//! Superficie de la placa de Nazca ajustada a los sismos (zona de Wadati-Benioff).
//!
//! Regresión por núcleo (Nadaraya-Watson): en cada nodo de una grilla horizontal,
//! la profundidad de la placa es el promedio de las profundidades de los sismos
//! cercanos, ponderado por exp(−d²/2σ²). Nodos con pocos datos quedan vacíos.

use crate::clustering::Punto;
use std::collections::HashMap;

pub const PROF_MIN: f64 = 20.0; // descarta sismos corticales superficiales
pub const PROF_MAX: f64 = 350.0; // descarta el grupo aislado de sismos muy profundos (~600 km)
pub const PASO_KM: f64 = 40.0;
const SIGMA_KM: f64 = 45.0;
const PESO_MIN: f64 = 4.0; // "cantidad efectiva" mínima de sismos para confiar en un nodo

/// Grilla horizontal de nodos cada `PASO_KM`; None = muy pocos sismos cerca.
pub struct Placa {
    xmin: f64,
    ymin: f64,
    pub nx: usize,
    pub ny: usize,
    prof: Vec<Option<f64>>,
}

impl Placa {
    pub fn profundidad(&self, i: usize, j: usize) -> Option<f64> {
        self.prof[j * self.nx + i]
    }

    /// Posición [este, norte] en km del nodo (i, j).
    pub fn posicion(&self, i: usize, j: usize) -> (f64, f64) {
        (self.xmin + i as f64 * PASO_KM, self.ymin + j as f64 * PASO_KM)
    }
}

pub fn ajustar(puntos: &[Punto]) -> Option<Placa> {
    let sel: Vec<&Punto> = puntos.iter().filter(|p| (PROF_MIN..=PROF_MAX).contains(&p[2])).collect();
    if sel.is_empty() {
        return None;
    }
    let (xmin, xmax) = sel.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    let (ymin, ymax) = sel.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));

    // Cubetas de 2σ para encontrar rápido los sismos cercanos a cada nodo.
    let cubeta = 2.0 * SIGMA_KM;
    let clave = |x: f64, y: f64| ((x / cubeta).floor() as i64, (y / cubeta).floor() as i64);
    let mut cubetas: HashMap<(i64, i64), Vec<&Punto>> = HashMap::new();
    for p in &sel {
        cubetas.entry(clave(p[0], p[1])).or_default().push(p);
    }

    let nx = ((xmax - xmin) / PASO_KM) as usize + 1;
    let ny = ((ymax - ymin) / PASO_KM) as usize + 1;
    let mut prof: Vec<Option<f64>> = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (xmin + i as f64 * PASO_KM, ymin + j as f64 * PASO_KM);
            let (cx, cy) = clave(x, y);
            let (mut sw, mut swz) = (0.0, 0.0);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for p in cubetas.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                        let d2 = (p[0] - x).powi(2) + (p[1] - y).powi(2);
                        let w = (-d2 / (2.0 * SIGMA_KM * SIGMA_KM)).exp();
                        sw += w;
                        swz += w * p[2];
                    }
                }
            }
            prof.push((sw >= PESO_MIN).then_some(swz / sw));
        }
    }
    Some(Placa { xmin, ymin, nx, ny, prof })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recupera_un_plano_inclinado() {
        // Sismos sobre una placa que baja 0.3 km por cada km hacia el este.
        let puntos: Vec<Punto> = (0..60)
            .flat_map(|i| (0..60).map(move |j| (i as f64 * 10.0, j as f64 * 10.0)))
            .map(|(x, y)| [x, y, 60.0 + 0.3 * x])
            .collect();
        let placa = ajustar(&puntos).unwrap();
        let (i, j) = (placa.nx / 2, placa.ny / 2); // lejos de los bordes, donde no hay sesgo
        let esperada = 60.0 + 0.3 * placa.posicion(i, j).0;
        assert!((placa.profundidad(i, j).unwrap() - esperada).abs() < 1.0);
    }

    #[test]
    fn sin_sismos_no_hay_placa() {
        assert!(ajustar(&[]).is_none());
    }
}
