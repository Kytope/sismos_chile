//! Panel del sismograma (la descarga y el proceso están en `nucleo::sismograma`).

use crate::graficos::{Eje, Escala, Grafico};
use crate::ondas::{COLOR_P, COLOR_S};
use crate::red;
use crate::visor::{AZUL, TEXTO, TEXTO_2, texto};
use macroquad::experimental::coroutines::{Coroutine, start_coroutine};
use macroquad::prelude::*;
use nucleo::sismograma::{ANTES, DESPUES, Origen, Sismograma, descargar};

pub enum Estado {
    Descargando(Coroutine<Result<Sismograma, String>>),
    Listo(Sismograma),
    Error(String),
}

impl Estado {
    /// Lanza la descarga en segundo plano: una corrutina que avanza un poco en cada cuadro.
    pub fn solicitar(origen: Origen) -> Self {
        Estado::Descargando(start_coroutine(descargar(origen, red::obtener)))
    }

    /// Revisa (sin bloquear) si la descarga terminó.
    pub fn actualizar(&mut self) {
        if let Estado::Descargando(corrutina) = self {
            match corrutina.retrieve() {
                Some(Ok(s)) => *self = Estado::Listo(s),
                Some(Err(e)) => *self = Estado::Error(e),
                None => {}
            }
        }
    }
}

pub fn dibujar(estado: &Estado, marco: Rect, t_onda: Option<f64>) {
    let s = match estado {
        Estado::Listo(s) => s,
        Estado::Descargando(_) | Estado::Error(_) => {
            crate::visor::panel(marco.x, marco.y, marco.w, 44.0);
            let msg = match estado {
                Estado::Error(e) => format!("Sismograma: {e}"),
                _ => "Descargando sismograma real (EarthScope)…".to_string(),
            };
            texto(&msg, marco.x + 14.0, marco.y + 28.0, 16.0, TEXTO_2);
            return;
        }
    };

    let titulo =
        format!("Sismograma real · {} · {:.0} km del hipocentro · vertical, filtro 1–8 Hz", s.estacion, s.dist_km);
    let g = Grafico::new(
        marco,
        &titulo,
        Eje { min: -ANTES, max: DESPUES, escala: Escala::Lineal, nombre: "segundos desde el origen del sismo" },
        Eje { min: -1.0, max: 1.0, escala: Escala::Lineal, nombre: "" },
    );

    // Señal densa: por cada columna de píxeles dibujamos el rango mín–máx (envolvente).
    for (px, t0, t1) in g.columnas() {
        let i0 = ((t0 - s.t0) / s.dt).floor().max(0.0) as usize;
        let i1 = (((t1 - s.t0) / s.dt).ceil().max(0.0) as usize).min(s.muestras.len());
        if i0 >= i1 {
            continue;
        }
        let (mn, mx) = s.muestras[i0..i1].iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        let (y0, y1) = (g.y_pantalla(mn as f64), g.y_pantalla(mx as f64));
        draw_line(px, y0, px, y1.min(y0 - 1.0), 1.0, AZUL);
    }

    // Llegadas predichas por el modelo y la P medida en la señal, cada nombre en su fila.
    let area = g.area();
    let medida = s.p_detectada.as_ref().map(|d| (d.t, TEXTO, format!("P detectada ({:+.1} s)", d.t - s.tp)));
    let predichas = [(s.tp, COLOR_P, "P predicha".to_string()), (s.ts, COLOR_S, "S predicha".to_string())];
    for (fila, (t, color, nombre)) in predichas.into_iter().chain(medida).enumerate() {
        let x = g.a_pantalla(t, 0.0).x;
        if x >= area.x && x <= area.right() {
            draw_line(x, area.y, x, area.bottom(), 2.0, color);
            texto(&nombre, x + 5.0, area.y + 14.0 + fila as f32 * 16.0, 14.0, TEXTO);
        }
    }
    // Cursor sincronizado con la animación de ondas.
    if let Some(t) = t_onda.filter(|t| *t <= DESPUES) {
        let x = g.a_pantalla(t, 0.0).x;
        draw_line(x, area.y, x, area.bottom(), 1.0, TEXTO_2);
    }
}
