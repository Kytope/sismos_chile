//! Mide cuánto se equivoca el modelo de velocidad constante (`VP`) comparándolo con la
//! onda P detectada en sismogramas reales: `cargo run --release -p nucleo --bin evaluar_p`

use nucleo::datos::{self, Sismo};
use nucleo::ondas::VP;
use nucleo::sismograma::{Origen, Sismograma};
use nucleo::{descarga, tiempo};
use std::error::Error;
use std::sync::atomic::{AtomicUsize, Ordering};

const MAG_MINIMA: f64 = 5.5; // sismos grandes: la P sobresale con claridad
const DESDE: &str = "2013-01-01"; // antes hay pocas estaciones chilenas disponibles
const CANTIDAD: usize = 48;
const HILOS: usize = 6; // pocos, para no abusar del servicio público

struct Medicion {
    dist_km: f64,
    t: f64,
    residuo: f64, // observada − predicha
}

fn main() -> Result<(), Box<dyn Error>> {
    let sismos = datos::leer_csv(std::fs::File::open("datos/sismos.csv")?)?;
    let candidatos: Vec<_> = sismos.iter().filter(|s| s.mag >= Some(MAG_MINIMA) && s.time.as_str() >= DESDE).collect();
    // Muestra repartida en el tiempo, siempre la misma para el mismo catálogo. Parte en
    // 1 porque los sismos que parten en 0 se usaron para ajustar el detector
    // (se pueden repetir con `--desarrollo`): medir con ellos sería hacer trampa.
    let paso = (candidatos.len() / CANTIDAD).max(1);
    let inicio = if std::env::args().any(|a| a == "--desarrollo") { 0 } else { 1 };
    let muestra: Vec<&Sismo> = candidatos.into_iter().skip(inicio).step_by(paso).take(CANTIDAD).collect();

    println!("{:<20} {:>4} {:<12} {:>5} {:>7} {:>7} {:>7}", "sismo", "M", "estación", "km", "P pred", "P real", "dif");
    // Cola compartida: cada hilo toma el siguiente sismo pendiente apenas se desocupa.
    let siguiente = AtomicUsize::new(0);
    let trabajar = || {
        let mut propios = Vec::new();
        while let Some(s) = muestra.get(siguiente.fetch_add(1, Ordering::Relaxed)) {
            let origen = |t| Origen { t, lat: s.latitude, lon: s.longitude, prof: s.depth };
            let senal = tiempo::parsear(&s.time).and_then(|t| descarga::sismograma(origen(t)).ok());
            propios.push((*s, senal));
        }
        propios
    };
    let mut resultados: Vec<(&Sismo, Option<Sismograma>)> = std::thread::scope(|ambito| {
        let hilos: Vec<_> = (0..HILOS).map(|_| ambito.spawn(trabajar)).collect();
        hilos.into_iter().flat_map(|h| h.join().expect("falló un hilo de descarga")).collect()
    });
    resultados.sort_by(|a, b| a.0.time.cmp(&b.0.time));

    let mut mediciones = Vec::new();
    for (sismo, r) in &resultados {
        let Some(s) = r else { continue };
        let (real, dif) = match &s.p_detectada {
            Some(d) => (format!("{:.1}", d.t), format!("{:+.1}", d.t - s.tp)),
            None => ("-".into(), "-".into()),
        };
        println!(
            "{:<20} {:>4.1} {:<12} {:>5.0} {:>7.1} {:>7} {:>7}",
            &sismo.time[..19],
            sismo.mag.unwrap_or(0.0),
            s.estacion.trim_end_matches(" BHZ"),
            s.dist_km,
            s.tp,
            real,
            dif
        );
        if let Some(d) = &s.p_detectada {
            mediciones.push(Medicion { dist_km: s.dist_km, t: d.t, residuo: d.t - s.tp });
        }
    }

    let con_datos = resultados.iter().filter(|(_, r)| r.is_some()).count();
    println!("\n{} sismos, {con_datos} con sismograma, {} con P detectada", muestra.len(), mediciones.len());
    resumir("todos", mediciones.iter());
    resumir("a menos de 100 km", mediciones.iter().filter(|m| m.dist_km < 100.0));
    resumir("a 100 km o más", mediciones.iter().filter(|m| m.dist_km >= 100.0));
    println!("(modelo: Vp = {VP} km/s)");
    Ok(())
}

/// Usa medianas: una detección equivocada no arrastra el resultado como con el promedio.
fn resumir<'a>(nombre: &str, grupo: impl Iterator<Item = &'a Medicion>) {
    let grupo: Vec<&Medicion> = grupo.collect();
    if grupo.is_empty() {
        return println!("{nombre}: sin mediciones");
    }
    let sesgo = mediana(grupo.iter().map(|m| m.residuo));
    let error = mediana(grupo.iter().map(|m| m.residuo.abs()));
    let vp = mediana(grupo.iter().map(|m| m.dist_km / m.t));
    let cerca = grupo.iter().filter(|m| m.residuo.abs() <= 2.0).count();
    println!(
        "{nombre} (n = {}): sesgo {sesgo:+.2} s, error absoluto mediano {error:.2} s, \
         {} % dentro de ±2 s, Vp aparente {vp:.2} km/s",
        grupo.len(),
        100 * cerca / grupo.len()
    );
}

fn mediana(valores: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = valores.collect();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (v[(n - 1) / 2] + v[n / 2]) / 2.0
}
