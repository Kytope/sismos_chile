//! ST-DBSCAN (espacio-temporal): dos sismos son vecinos si están cerca
//! en el espacio Y en el tiempo. Así cada secuencia de réplicas queda como
//! un cluster propio, aunque ocurra en el mismo lugar que otra años antes.

use super::dbscan::{Grilla, expandir_clusters};
use super::{Clusterer, Etiquetas, Punto};

pub struct StDbscan {
    pub eps_km: f64,
    pub eps_dias: f64,
    pub min_puntos: usize,
    /// Tiempo de cada sismo en días (mismo orden que los puntos).
    pub dias: Vec<f64>,
}

impl Clusterer for StDbscan {
    fn nombre(&self) -> &str {
        "ST-DBSCAN"
    }

    fn agrupar(&self, puntos: &[Punto]) -> Etiquetas {
        let grilla = Grilla::new(puntos, self.eps_km);
        expandir_clusters(puntos.len(), self.min_puntos, |i| {
            let mut v = grilla.vecinos(i);
            // `retain` filtra en el lugar: quedan solo los cercanos en el tiempo.
            v.retain(|&j| (self.dias[j] - self.dias[i]).abs() <= self.eps_dias);
            v
        })
    }
}
