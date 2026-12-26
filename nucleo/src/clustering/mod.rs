//! Algoritmos de clustering.

mod dbscan;
mod kmeans;
mod secuencias;
mod st_dbscan;

pub use dbscan::Dbscan;
pub use kmeans::KMeans;
pub use secuencias::{Secuencia, mayores_secuencias};
pub use st_dbscan::StDbscan;

/// Un punto en 3D: [este_km, norte_km, profundidad_km].
pub type Punto = [f64; 3];

/// Etiqueta de cada punto: `Some(id_cluster)` o `None` si es ruido / sin asignar.
pub type Etiquetas = Vec<Option<usize>>;

/// Todo algoritmo de clustering implementa este trait.
/// Así el visor puede usar cualquiera sin saber cuál es (polimorfismo).
pub trait Clusterer {
    fn nombre(&self) -> &str;
    fn agrupar(&self, puntos: &[Punto]) -> Etiquetas;
}

/// Distancia euclidiana al cuadrado (evita la raíz cuando solo comparas).
pub fn distancia2(a: &Punto, b: &Punto) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

// Tests: se ejecutan con `cargo test`. Solo se compilan en modo test.
#[cfg(test)]
mod tests {
    use super::*;

    /// Dos nubes separadas por 1000 km + un punto aislado.
    fn dos_nubes() -> Vec<Punto> {
        let mut puntos = Vec::new();
        for i in 0..50 {
            let d = (i % 7) as f64; // pequeño desorden
            puntos.push([d, i as f64 * 0.5, d * 2.0]);
            puntos.push([1000.0 + d, i as f64 * 0.5, d * 2.0]);
        }
        puntos.push([500.0, 500.0, 500.0]); // ruido
        puntos
    }

    #[test]
    fn dbscan_encuentra_dos_clusters_y_ruido() {
        let et = Dbscan { eps: 10.0, min_puntos: 4 }.agrupar(&dos_nubes());
        assert_eq!(et.iter().flatten().max(), Some(&1)); // clusters 0 y 1
        assert_eq!(*et.last().unwrap(), None); // el punto aislado es ruido
        assert_ne!(et[0], et[1]); // las nubes quedan separadas
    }

    #[test]
    fn kmeans_separa_las_nubes() {
        let puntos = dos_nubes();
        let et = KMeans { k: 2, max_iter: 50 }.agrupar(&puntos[..100]);
        assert!(et.iter().step_by(2).all(|e| *e == et[0])); // nube izquierda
        assert!(et.iter().skip(1).step_by(2).all(|e| *e == et[1])); // nube derecha
        assert_ne!(et[0], et[1]);
    }

    #[test]
    fn st_dbscan_separa_secuencias_en_el_tiempo() {
        // Dos ráfagas en el MISMO lugar, separadas por 100 días.
        let puntos: Vec<Punto> = (0..40).map(|i| [(i % 5) as f64, (i % 3) as f64, 10.0]).collect();
        let dias: Vec<f64> = (0..40).map(|i| if i < 20 { i as f64 * 0.1 } else { 100.0 + i as f64 * 0.1 }).collect();
        let et = StDbscan { eps_km: 10.0, eps_dias: 5.0, min_puntos: 4, dias }.agrupar(&puntos);
        assert!(et[..20].iter().all(|e| *e == et[0]));
        assert!(et[20..].iter().all(|e| *e == et[20]));
        assert_ne!(et[0], et[20]); // DBSCAN normal las uniría
    }

    /// Con el catálogo real, ST-DBSCAN debe encontrar los tres grandes terremotos.
    #[test]
    fn st_dbscan_encuentra_maule_illapel_e_iquique() {
        let sismos = crate::datos::leer_csv(&include_bytes!("../../../datos/sismos.csv")[..]).unwrap();
        let puntos: Vec<Punto> = sismos.iter().map(|s| crate::geo::a_km(s.latitude, s.longitude, s.depth)).collect();
        let mags: Vec<f32> = sismos.iter().map(|s| s.mag.unwrap_or(4.0) as f32).collect();
        let dias = sismos.iter().map(|s| crate::tiempo::parsear(&s.time).unwrap() / 86_400.0).collect();
        let et = StDbscan { eps_km: 30.0, eps_dias: 10.0, min_puntos: 8, dias }.agrupar(&puntos);
        let fechas: Vec<&str> =
            mayores_secuencias(&et, &mags, 3).iter().map(|s| &sismos[s.principal].time[..10]).collect();
        assert_eq!(fechas, ["2010-02-27", "2015-09-16", "2014-04-01"]);
    }
}
