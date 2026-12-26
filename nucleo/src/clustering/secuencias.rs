//! Resume los clusters de ST-DBSCAN como secuencias sísmicas.

use super::Etiquetas;
use std::collections::HashMap;

pub struct Secuencia {
    /// Índice del sismo de mayor magnitud.
    pub principal: usize,
    pub cantidad: usize,
}

/// Las `n` secuencias (clusters) con más sismos, de mayor a menor.
pub fn mayores_secuencias(et: &Etiquetas, mags: &[f32], n: usize) -> Vec<Secuencia> {
    let mut grupos: HashMap<usize, Secuencia> = HashMap::new();
    for (i, e) in et.iter().enumerate() {
        if let Some(c) = e {
            let s = grupos.entry(*c).or_insert(Secuencia { principal: i, cantidad: 0 });
            s.cantidad += 1;
            if mags[i] > mags[s.principal] {
                s.principal = i;
            }
        }
    }
    let mut lista: Vec<Secuencia> = grupos.into_values().collect();
    // El HashMap no tiene orden: a igual cantidad desempata el índice, para que sea determinista.
    lista.sort_by_key(|s| (std::cmp::Reverse(s.cantidad), s.principal));
    lista.truncate(n);
    lista
}
