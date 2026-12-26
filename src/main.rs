mod capas;
mod controles;
mod graficos;
mod leyes;
mod linea_tiempo;
mod ondas;
mod placa;
mod red;
mod relieve;
mod sismograma;
mod visor;

use controles::{Accion, Botonera, Modo};
use macroquad::models::Mesh;
use macroquad::prelude::*;
use nucleo::clustering::{Clusterer, Dbscan, Etiquetas, KMeans, Punto, StDbscan, mayores_secuencias};
use nucleo::datos::Sismo;
use nucleo::lugares::CIUDADES;
use nucleo::relieve::Relieve;
use nucleo::sismograma::Origen;
use nucleo::{geo, tiempo};
use visor::{color_cluster, color_profundidad};

fn config_ventana() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Sismos de Chile — clustering 3D".into(),
            window_width: 1500,
            window_height: 900,
            sample_count: 4,
            // En teléfonos, sin esto el texto se ve borroso.
            high_dpi: cfg!(target_arch = "wasm32"),
            ..Default::default()
        },
        // La malla del relieve (~32 000 vértices) no cabe en el búfer por defecto.
        draw_call_vertex_capacity: 40_000,
        draw_call_index_capacity: 200_000,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ModoRelieve {
    Translucido,
    Opaco,
    Oculto,
}

impl ModoRelieve {
    fn siguiente(self) -> Self {
        match self {
            Self::Translucido => Self::Opaco,
            Self::Opaco => Self::Oculto,
            Self::Oculto => Self::Translucido,
        }
    }
    fn alfas(self) -> (f32, f32) {
        match self {
            Self::Translucido => (0.55, 0.30),
            Self::Opaco => (1.0, 0.85),
            Self::Oculto => (0.0, 0.0),
        }
    }
}

/// El sismo elegido con el mouse: su animación de ondas y su sismograma real.
struct Seleccion {
    onda: ondas::Onda,
    titulo: String,
    llegadas: Vec<nucleo::ondas::Llegada>,
    sismograma: sismograma::Estado,
}

#[macroquad::main(config_ventana)]
async fn main() {
    visor::cargar_fuente();
    clear_background(visor::FONDO);
    visor::mensaje("Cargando sismos…");
    next_frame().await;

    let error = match red::cargar_catalogo().await {
        Ok(sismos) if !sismos.is_empty() => {
            let relieve = red::cargar_relieve().await.inspect_err(|e| eprintln!("Sin relieve: {e}")).ok();
            return visor_3d(sismos, relieve).await;
        }
        Ok(_) => "el catálogo está vacío".to_string(),
        Err(e) => e,
    };
    eprintln!("Error cargando sismos: {error}");
    loop {
        clear_background(visor::FONDO);
        visor::mensaje(&format!("No se pudo cargar el catálogo: {error}"));
        next_frame().await;
    }
}

async fn visor_3d(sismos: Vec<Sismo>, relieve: Option<Relieve>) {
    let puntos: Vec<Punto> = sismos.iter().map(|s| geo::a_km(s.latitude, s.longitude, s.depth)).collect();
    let mags: Vec<f32> = sismos.iter().map(|s| s.mag.unwrap_or(4.0) as f32).collect();
    let tiempos: Vec<f64> = sismos.iter().map(|s| tiempo::parsear(&s.time).unwrap_or(0.0)).collect();
    let dias: Vec<f64> = tiempos.iter().map(|t| t / 86_400.0).collect();
    let (primero, ultimo) = (tiempo::fecha(tiempos[0]), tiempo::fecha(tiempos[tiempos.len() - 1]));

    let centro = puntos.iter().map(visor::a_escena).fold(Vec3::ZERO, |a, b| a + b) / puntos.len() as f32;
    let mut camara = visor::Camara::new(centro);
    let mut malla_puntos = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };

    // Capas
    let mut modo_relieve = ModoRelieve::Translucido;
    let construir_malla = |m: ModoRelieve| {
        let (tierra, mar) = m.alfas();
        relieve.as_ref().map(|r| relieve::malla(r, tierra, mar))
    };
    let mut malla = construir_malla(modo_relieve);
    let capas = capas::Capas::new(relieve.as_ref());
    let placa = nucleo::placa::ajustar(&puntos).and_then(|p| placa::malla(&p));
    let (mut ver_capas, mut ver_placa, mut ver_leyes, mut ver_ayuda) = (true, false, false, false);

    // Ciencia de datos
    let mut linea = linea_tiempo::LineaTiempo::new(&tiempos, &mags);
    let gr = nucleo::leyes::gutenberg_richter(&mags);
    let mayor = (0..mags.len()).max_by(|&a, &b| mags[a].total_cmp(&mags[b])).unwrap_or(0);
    let mut omori = nucleo::leyes::omori(mayor, &puntos, &tiempos, &mags);

    // Clustering
    let mut modo = Modo::Profundidad;
    let (mut k, mut eps) = (8, 40.0);
    let (mut st_km, mut st_dias) = (30.0, 10.0);
    let mut etiquetas: Option<Etiquetas> = None;
    let mut resultado = String::new();
    let mut secuencias: Vec<String> = Vec::new();

    let mut seleccion: Option<Seleccion> = None;

    loop {
        let dt = get_frame_time();
        let sw = screen_width();
        let compacto = sw < 900.0; // teléfonos: un panel a la vez

        // ----- Controles -----
        let mut botones = vec![
            ("Profundidad", Accion::Modo(Modo::Profundidad), modo == Modo::Profundidad),
            ("K-means", Accion::Modo(Modo::KMeans), modo == Modo::KMeans),
            ("DBSCAN", Accion::Modo(Modo::Dbscan), modo == Modo::Dbscan),
            ("ST-DBSCAN", Accion::Modo(Modo::StDbscan), modo == Modo::StDbscan),
        ];
        match modo {
            Modo::Profundidad => {}
            Modo::KMeans => {
                botones.extend([("k −", Accion::Parametro(-1), false), ("k +", Accion::Parametro(1), false)]);
            }
            Modo::Dbscan => {
                botones.extend([("km −", Accion::Parametro(-1), false), ("km +", Accion::Parametro(1), false)]);
            }
            Modo::StDbscan => botones.extend([
                ("km −", Accion::Distancia(-1), false),
                ("km +", Accion::Distancia(1), false),
                ("días −", Accion::Parametro(-1), false),
                ("días +", Accion::Parametro(1), false),
            ]),
        }
        botones.extend([
            ("Tiempo", Accion::Tiempo, linea.activa),
            ("Leyes", Accion::Leyes, ver_leyes),
            ("Placa", Accion::Placa, ver_placa),
            ("Relieve", Accion::Relieve, modo_relieve != ModoRelieve::Oculto),
            ("Lugares", Accion::Capas, ver_capas),
            ("Ayuda", Accion::Ayuda, ver_ayuda),
        ]);
        if linea.activa {
            botones.extend([
                (if linea.en_pausa() { "Reproducir" } else { "Pausa" }, Accion::Pausa, false),
                ("Más lento", Accion::Velocidad(0.5), false),
                ("Más rápido", Accion::Velocidad(2.0), false),
            ]);
        }
        if seleccion.is_some() {
            botones.extend([("Repetir onda", Accion::RepetirOnda, false), ("Cerrar sismo", Accion::Cerrar, false)]);
        }
        let botonera = Botonera::new(&botones);

        let mut recalcular = false;
        for accion in controles::teclado().chain(botonera.presionado()) {
            match accion {
                Accion::Modo(m) => {
                    modo = m;
                    recalcular = true;
                }
                Accion::Parametro(paso) => {
                    match modo {
                        Modo::Profundidad => continue,
                        Modo::KMeans => k = (k + paso).max(1),
                        Modo::Dbscan => eps = (eps + 5.0 * paso as f64).max(5.0),
                        Modo::StDbscan => st_dias = (st_dias + paso as f64).max(1.0),
                    }
                    recalcular = true;
                }
                Accion::Distancia(paso) if modo == Modo::StDbscan => {
                    st_km = (st_km + 5.0 * paso as f64).max(5.0);
                    recalcular = true;
                }
                Accion::Distancia(_) => {}
                Accion::Relieve => {
                    modo_relieve = modo_relieve.siguiente();
                    malla = construir_malla(modo_relieve);
                }
                Accion::Placa => ver_placa = !ver_placa,
                Accion::Capas => ver_capas = !ver_capas,
                Accion::Leyes => ver_leyes = !ver_leyes,
                Accion::Ayuda => ver_ayuda = !ver_ayuda,
                Accion::Tiempo => linea.alternar(),
                Accion::Pausa if linea.activa => linea.pausar(),
                Accion::Velocidad(factor) if linea.activa => linea.acelerar(factor),
                Accion::Pausa | Accion::Velocidad(_) => {}
                Accion::RepetirOnda => {
                    if let Some(s) = &mut seleccion {
                        s.onda.t = 0.0;
                    }
                }
                Accion::Cerrar => {
                    seleccion = None;
                    ver_ayuda = false;
                }
            }
        }
        linea.avanzar(dt);

        // ----- Clustering -----
        if recalcular {
            let alg: Option<Box<dyn Clusterer>> = match modo {
                Modo::Profundidad => None,
                Modo::KMeans => Some(Box::new(KMeans { k: k as usize, max_iter: 100 })),
                Modo::Dbscan => Some(Box::new(Dbscan { eps, min_puntos: 10 })),
                Modo::StDbscan => {
                    Some(Box::new(StDbscan { eps_km: st_km, eps_dias: st_dias, min_puntos: 8, dias: dias.clone() }))
                }
            };
            etiquetas = alg.map(|alg| {
                let t = get_time();
                let et = alg.agrupar(&puntos);
                let ms = (get_time() - t) * 1000.0;
                let n_clusters = et.iter().flatten().max().map_or(0, |m| m + 1);
                let ruido = et.iter().filter(|e| e.is_none()).count();
                resultado = format!("{}: {n_clusters} clusters, {ruido} ruido, {ms:.0} ms", alg.nombre());
                et
            });
            secuencias = match (&etiquetas, modo) {
                (Some(et), Modo::StDbscan) => mayores_secuencias(et, &mags, 5)
                    .iter()
                    .map(|s| {
                        let i = s.principal;
                        format!("{}  M{:.1}  {} sismos", tiempo::fecha(tiempos[i]), mags[i], s.cantidad)
                    })
                    .collect(),
                _ => Vec::new(),
            };
        }

        // ----- Zonas de interfaz (el mouse ahí no mueve la cámara) -----
        let ancho_panel = (sw - 24.0).min(440.0);
        let rect_barra = Rect::new(12.0, botonera.y - 82.0, sw - 24.0, 74.0);
        let base_y = if linea.activa { rect_barra.y - 8.0 } else { botonera.y - 8.0 };
        let rect_leyes = Rect::new(sw - 12.0 - ancho_panel, 12.0, ancho_panel, (base_y - 12.0).min(552.0));
        let rect_sismo = if compacto {
            Rect::new(12.0, base_y - 190.0, sw - 24.0, 190.0)
        } else {
            let ancho = sw - 476.0 - if ver_leyes { 452.0 } else { 0.0 };
            Rect::new(464.0, base_y - 220.0, ancho, 220.0)
        };
        // En pantallas angostas las leyes tapan todo lo demás.
        let solo_leyes = compacto && ver_leyes;
        let m = Vec2::from(mouse_position());
        let sobre_ui = botonera.contiene(m)
            || (linea.activa && rect_barra.contains(m))
            || (ver_leyes && rect_leyes.contains(m))
            || (seleccion.is_some() && !solo_leyes && rect_sismo.contains(m));
        camara.actualizar(!sobre_ui);

        // ----- Selección con clic -----
        if let Some(c) = camara.clic()
            && let Some(i) = camara.elegir(c, &puntos, |i| linea.estilo(tiempos[i]).is_some())
        {
            let s = &sismos[i];
            seleccion = Some(Seleccion {
                onda: ondas::Onda::new(i),
                titulo: format!(
                    "M{:.1} · {} UTC · {:.0} km prof.",
                    mags[i],
                    tiempo::formatear(tiempos[i]).replace('T', " "),
                    s.depth
                ),
                llegadas: nucleo::ondas::llegadas(&puntos[i], CIUDADES, 7),
                sismograma: sismograma::Estado::solicitar(Origen {
                    t: tiempos[i],
                    lat: s.latitude,
                    lon: s.longitude,
                    prof: s.depth,
                }),
            });
            if mags[i] >= 6.0 {
                omori = nucleo::leyes::omori(i, &puntos, &tiempos, &mags);
            }
        }
        if let Some(s) = &mut seleccion {
            s.onda.avanzar(dt);
            s.sismograma.actualizar();
        }

        // ----- Dibujo 3D -----
        clear_background(visor::FONDO);
        visor::dibujar_puntos(&mut malla_puntos, &puntos, |i| {
            let (blanco, escala, alfa) = linea.estilo(tiempos[i])?; // `?` en Option: None = no dibujar
            let base = match &etiquetas {
                None => color_profundidad(puntos[i][2]),
                Some(et) => match et[i] {
                    Some(c) => color_cluster(c),
                    None => Color::new(0.5, 0.5, 0.55, 0.35),
                },
            };
            let c = Color::new(
                base.r + (1.0 - base.r) * blanco,
                base.g + (1.0 - base.g) * blanco,
                base.b + (1.0 - base.b) * blanco,
                base.a * alfa,
            );
            Some((c, (0.025 + (mags[i] - 4.0).max(0.0) * 0.035) * escala))
        });
        let y_anillos = if modo_relieve == ModoRelieve::Oculto { 0.01 } else { 0.6 };
        linea.destellos(&puntos, &tiempos, y_anillos);
        if let Some(s) = &seleccion {
            s.onda.dibujar(&puntos[s.onda.indice], y_anillos);
        }
        if ver_capas {
            capas.dibujar_3d();
        }
        // Lo transparente al final: placa y relieve.
        if let (true, Some(p)) = (ver_placa, &placa) {
            p.dibujar();
        }
        if let (Some(m), false) = (&malla, modo_relieve == ModoRelieve::Oculto) {
            draw_mesh(m);
        }

        // ----- Interfaz 2D -----
        set_default_camera();
        if ver_capas {
            capas.etiquetas(&camara);
        }

        let mut info = vec![
            (format!("Sismos de Chile {}–{}", &primero[..4], &ultimo[..4]), true),
            (format!("{} eventos M4+ · USGS · hasta {ultimo}", puntos.len()), false),
        ];
        match modo {
            Modo::Profundidad => info.push(("Color: profundidad del sismo".into(), false)),
            Modo::KMeans => info.push((format!("K-means (k = {k})"), false)),
            Modo::Dbscan => info.push((format!("DBSCAN (eps = {eps} km, mín. 10 vecinos)"), false)),
            Modo::StDbscan => info.push((format!("ST-DBSCAN ({st_km} km, {st_dias} días, mín. 8 vecinos)"), false)),
        }
        if modo != Modo::Profundidad {
            info.push((resultado.clone(), false));
        }
        if !secuencias.is_empty() && !(compacto && seleccion.is_some()) {
            info.push(("Secuencias más grandes:".into(), false));
            info.extend(secuencias.iter().map(|s| (format!("   {s}"), false)));
        }
        match &seleccion {
            // Sin espacio para la tabla de llegadas, al menos decimos qué sismo es.
            Some(s) if compacto => info.push((s.titulo.clone(), false)),
            Some(_) => {}
            None => info.push(("Toca un sismo para ver sus ondas y su sismograma".into(), false)),
        }
        let mut y = 12.0;
        if !solo_leyes {
            y = visor::panel_info(&info, ancho_panel) + 10.0;
            if let Some(s) = &seleccion {
                if !compacto {
                    y = ondas::panel_llegadas(&s.onda, &s.titulo, &s.llegadas, 12.0, y) + 10.0;
                }
                sismograma::dibujar(&s.sismograma, rect_sismo, Some(s.onda.t));
            }
        }
        let espacio_leyenda = !solo_leyes && !(compacto && seleccion.is_some()) && y < base_y - 78.0;
        if modo == Modo::Profundidad && espacio_leyenda {
            visor::leyenda_profundidad(12.0, base_y - 68.0);
        }
        if ver_leyes {
            let titulo = format!(
                "Omori: réplicas de M{:.1} del {} ({} en {:.0} km)",
                mags[omori.principal],
                tiempo::fecha(tiempos[omori.principal]),
                omori.n,
                omori.radio_km
            );
            leyes::dibujar(&gr, &omori, &titulo, rect_leyes);
        }
        if linea.activa {
            linea.barra(rect_barra, &mags, &tiempos);
        }
        botonera.dibujar();
        if ver_ayuda {
            visor::ayuda(&[
                ("Arrastrar", "rotar · con botón derecho o dos dedos: mover"),
                ("Rueda / pellizco", "acercar y alejar"),
                ("Tocar un sismo", "ondas P y S + sismograma real"),
                ("1 2 3 4", "profundidad / K-means / DBSCAN / ST-DBSCAN"),
                ("← →", "k, km o días del clustering"),
                ("↑ ↓", "km de ST-DBSCAN"),
                ("T", "línea de tiempo (P pausa, +/− velocidad)"),
                ("G", "leyes de Gutenberg-Richter y Omori"),
                ("N", "superficie de la placa de Nazca"),
                ("R", "relieve: translúcido / opaco / oculto"),
                ("C", "ciudades, volcanes y costa"),
                ("Espacio / Esc", "repetir la onda / cerrar"),
            ]);
        }

        next_frame().await;
    }
}
