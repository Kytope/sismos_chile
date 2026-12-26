//! Modelo simple de ondas P y S: velocidades constantes (promedio corteza + manto superior).
//!
//! La onda P (compresión) llega primero; la S (corte) después y es la que más daña.
//! La diferencia S−P crece con la distancia: así se estima a qué distancia fue el sismo.

use crate::clustering::Punto;
use crate::geo;
use crate::lugares::Lugar;

pub const VP: f64 = 6.8; // km/s
pub const VS: f64 = 3.9; // km/s

pub struct Llegada {
    pub nombre: &'static str,
    pub dist: f64,
    pub tp: f64,
    pub ts: f64,
}

/// Tiempos de llegada a los `n` lugares más cercanos al hipocentro.
pub fn llegadas(hipo: &Punto, lugares: &[Lugar], n: usize) -> Vec<Llegada> {
    let mut v: Vec<Llegada> = lugares
        .iter()
        .map(|l| {
            let dist = distancia_hipocentral(hipo, l.lat, l.lon);
            Llegada { nombre: l.nombre, dist, tp: dist / VP, ts: dist / VS }
        })
        .collect();
    v.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    v.truncate(n);
    v
}

/// Distancia (km) en línea recta desde el hipocentro a un lugar de la superficie.
pub fn distancia_hipocentral(hipo: &Punto, lat: f64, lon: f64) -> f64 {
    let p = geo::a_km(lat, lon, 0.0);
    ((p[0] - hipo[0]).powi(2) + (p[1] - hipo[1]).powi(2) + hipo[2].powi(2)).sqrt()
}

/// Radio (km) del círculo donde un frente de velocidad `v` corta la superficie a los
/// `t` segundos: una esfera de radio v·t vista a profundidad z (Pitágoras).
/// None = el frente todavía no llega arriba.
pub fn radio_en_superficie(v: f64, t: f64, profundidad: f64) -> Option<f64> {
    let r = v * t;
    (r > profundidad).then(|| (r * r - profundidad * profundidad).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_frente_tarda_en_llegar_a_la_superficie() {
        assert_eq!(radio_en_superficie(5.0, 5.0, 30.0), None);
        assert_eq!(radio_en_superficie(5.0, 10.0, 30.0), Some(40.0)); // triángulo 30-40-50
    }

    #[test]
    fn llegadas_ordenadas_y_p_antes_que_s() {
        let v = llegadas(&geo::a_km(-33.45, -70.67, 50.0), crate::lugares::CIUDADES, 3);
        assert_eq!((v.len(), v[0].nombre), (3, "Santiago"));
        assert!((v[0].dist - 50.0).abs() < 1.0);
        assert!(v.iter().all(|l| l.tp < l.ts));
    }
}
