use super::{Clusterer, Etiquetas, Punto, distancia2};

pub struct KMeans {
    pub k: usize,
    pub max_iter: usize,
}

impl KMeans {
    /// Inicialización "farthest-first": el primer centroide es un punto cualquiera,
    /// cada siguiente es el punto MÁS LEJANO de los centroides ya elegidos.
    /// Determinista (no necesita `rand`) y reparte bien los centroides.
    fn centroides_iniciales(&self, puntos: &[Punto], k: usize) -> Vec<Punto> {
        let mut centroides = vec![puntos[0]];
        // d_min[i] = distancia² de puntos[i] a su centroide más cercano hasta ahora
        let mut d_min: Vec<f64> = puntos.iter().map(|p| distancia2(p, &puntos[0])).collect();

        while centroides.len() < k {
            let (lejano, _) = d_min.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
            let c = puntos[lejano];
            centroides.push(c);
            // iter_mut: modificamos cada elemento en su lugar
            for (d, p) in d_min.iter_mut().zip(puntos) {
                *d = d.min(distancia2(p, &c));
            }
        }
        centroides
    }
}

impl Clusterer for KMeans {
    fn nombre(&self) -> &str {
        "K-means"
    }

    fn agrupar(&self, puntos: &[Punto]) -> Etiquetas {
        let n = puntos.len();
        if n == 0 || self.k == 0 {
            return vec![None; n];
        }
        let k = self.k.min(n);
        let mut centroides = self.centroides_iniciales(puntos, k);
        let mut asignacion = vec![usize::MAX; n];

        for _ in 0..self.max_iter {
            // 1. Asignación: cada punto al centroide más cercano.
            let mut cambios = 0;
            for (a, p) in asignacion.iter_mut().zip(puntos) {
                let mejor = (0..k)
                    .min_by(|&i, &j| distancia2(p, &centroides[i]).total_cmp(&distancia2(p, &centroides[j])))
                    .unwrap();
                if *a != mejor {
                    *a = mejor;
                    cambios += 1;
                }
            }
            if cambios == 0 {
                break; // convergió
            }

            // 2. Actualización: cada centroide = promedio de sus puntos.
            let mut sumas = vec![[0.0; 3]; k];
            let mut cuentas = vec![0usize; k];
            for (&a, p) in asignacion.iter().zip(puntos) {
                for d in 0..3 {
                    sumas[a][d] += p[d];
                }
                cuentas[a] += 1;
            }
            for c in 0..k {
                if cuentas[c] > 0 {
                    centroides[c] = sumas[c].map(|s| s / cuentas[c] as f64);
                }
            }
        }

        asignacion.into_iter().map(Some).collect()
    }
}
