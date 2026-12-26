use super::{Clusterer, Etiquetas, Punto, distancia2};
use std::collections::{HashMap, VecDeque};

pub struct Dbscan {
    /// Radio de vecindad en km.
    pub eps: f64,
    /// Mínimo de vecinos (incluyéndose) para ser punto "núcleo".
    pub min_puntos: usize,
}

/// Índice espacial: divide el espacio en cubos de lado `eps`.
/// Los vecinos de un punto solo pueden estar en su cubo o en los 26 adyacentes,
/// así evitamos comparar contra TODOS los puntos (O(n²) -> casi O(n)).
pub(super) struct Grilla<'a> {
    puntos: &'a [Punto], // referencia prestada: la grilla no es dueña de los puntos
    celda: f64,
    mapa: HashMap<[i64; 3], Vec<usize>>,
}

impl<'a> Grilla<'a> {
    pub(super) fn new(puntos: &'a [Punto], celda: f64) -> Self {
        let mut mapa: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, p) in puntos.iter().enumerate() {
            mapa.entry(clave(p, celda)).or_default().push(i);
        }
        Self { puntos, celda, mapa }
    }

    pub(super) fn vecinos(&self, i: usize) -> Vec<usize> {
        let p = &self.puntos[i];
        let c = clave(p, self.celda);
        let eps2 = self.celda * self.celda;
        let mut resultado = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(lista) = self.mapa.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                        resultado.extend(lista.iter().copied().filter(|&j| distancia2(p, &self.puntos[j]) <= eps2));
                    }
                }
            }
        }
        resultado
    }
}

fn clave(p: &Punto, celda: f64) -> [i64; 3] {
    p.map(|x| (x / celda).floor() as i64)
}

/// El corazón de DBSCAN, independiente de cómo se definan los vecinos.
/// Recibe la función de vecindad como parámetro genérico (`impl Fn`), así
/// DBSCAN y ST-DBSCAN comparten exactamente el mismo algoritmo.
pub(super) fn expandir_clusters(n: usize, min_puntos: usize, vecinos: impl Fn(usize) -> Vec<usize>) -> Etiquetas {
    let mut etiquetas: Etiquetas = vec![None; n];
    let mut visitado = vec![false; n];
    let mut cluster = 0;

    for i in 0..n {
        if visitado[i] {
            continue;
        }
        visitado[i] = true;
        let v = vecinos(i);
        if v.len() < min_puntos {
            continue; // ruido (por ahora: puede volverse "borde" de otro cluster)
        }

        // Punto núcleo: nace un cluster y lo expandimos con una cola (BFS).
        etiquetas[i] = Some(cluster);
        let mut cola: VecDeque<usize> = v.into();
        while let Some(j) = cola.pop_front() {
            if etiquetas[j].is_none() {
                etiquetas[j] = Some(cluster); // núcleo o borde
            }
            if visitado[j] {
                continue;
            }
            visitado[j] = true;
            let vj = vecinos(j);
            if vj.len() >= min_puntos {
                cola.extend(vj); // j también es núcleo: el cluster crece
            }
        }
        cluster += 1;
    }
    etiquetas
}

impl Clusterer for Dbscan {
    fn nombre(&self) -> &str {
        "DBSCAN"
    }

    fn agrupar(&self, puntos: &[Punto]) -> Etiquetas {
        let grilla = Grilla::new(puntos, self.eps);
        expandir_clusters(puntos.len(), self.min_puntos, |i| grilla.vecinos(i))
    }
}
