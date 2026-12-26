//! Detección automática de la llegada de la onda P.
//!
//! 1. STA/LTA: compara la energía de una ventana corta (señal) con la de una larga
//!    anterior (ruido). Donde la razón es máxima (y supera un umbral), algo llegó.
//! 2. AIC: ese máximo ocurre un poco tarde, así que alrededor buscamos el instante que
//!    mejor separa la señal en dos tramos de distinta varianza (Maeda, 1985).

const STA: f64 = 0.5; // s
const LTA: f64 = 10.0; // s
const UMBRAL: f64 = 5.0;
const ANTES_DEL_GATILLO: f64 = 4.0; // s de señal que revisa el AIC
const DESPUES_DEL_GATILLO: f64 = 1.0;

pub struct Deteccion {
    /// Segundos desde el origen del sismo.
    pub t: f64,
    /// Razón STA/LTA al gatillar: cuánto sobresale la señal del ruido.
    pub razon: f64,
}

/// `t0`: tiempo de la primera muestra respecto al origen; `dt`: segundos entre muestras.
/// Solo busca en `ventana` (desde, hasta): fuera de ella lo que gatilla es otra cosa,
/// por ejemplo una réplica anterior.
pub fn detectar_p(muestras: &[f32], t0: f64, dt: f64, ventana: (f64, f64)) -> Option<Deteccion> {
    let muestras_en = |s: f64| (s / dt).round().max(1.0) as usize;
    let (corta, larga) = (muestras_en(STA), muestras_en(LTA));

    // Sumas acumuladas de x²: la energía de cualquier ventana sale con una resta.
    let mut acumulada = vec![0.0; muestras.len() + 1];
    for (i, &x) in muestras.iter().enumerate() {
        acumulada[i + 1] = acumulada[i] + (x as f64).powi(2);
    }
    let energia = |a: usize, b: usize| (acumulada[b] - acumulada[a]) / (b - a) as f64;

    let indice = |t: f64| ((t - t0) / dt).ceil().max(0.0) as usize;
    let desde = indice(ventana.0).max(corta + larga);
    let hasta = indice(ventana.1).min(muestras.len());
    // El máximo y no el primer cruce del umbral: el ruido también lo cruza de vez en cuando.
    let (gatillo, razon) = (desde..=hasta)
        .map(|i| (i, energia(i - corta, i) / energia(i - corta - larga, i - corta).max(1e-20)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, razon)| *razon > UMBRAL)?;

    let a = gatillo.saturating_sub(muestras_en(ANTES_DEL_GATILLO)).max(desde - corta);
    let b = (gatillo + muestras_en(DESPUES_DEL_GATILLO)).min(muestras.len());
    let inicio = a + quiebre_aic(&muestras[a..b]);
    Some(Deteccion { t: t0 + inicio as f64 * dt, razon })
}

/// Índice que minimiza AIC(k) = k·ln var(x[..k]) + (n−k−1)·ln var(x[k..]).
fn quiebre_aic(x: &[f32]) -> usize {
    let n = x.len();
    // Sumas acumuladas de x y x²: var = E[x²] − E[x]².
    let mut s = vec![(0.0, 0.0); n + 1];
    for (i, &v) in x.iter().enumerate() {
        s[i + 1] = (s[i].0 + v as f64, s[i].1 + (v as f64).powi(2));
    }
    let ln_var = |a: usize, b: usize| {
        let m = (b - a) as f64;
        ((s[b].1 - s[a].1) / m - ((s[b].0 - s[a].0) / m).powi(2)).max(1e-20).ln()
    };
    let aic = |k: usize| k as f64 * ln_var(0, k) + (n - k - 1) as f64 * ln_var(k, n);
    (2..n.saturating_sub(2)).min_by(|&a, &b| aic(a).total_cmp(&aic(b))).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 0.025; // 40 muestras por segundo

    /// Ruido pseudoaleatorio reproducible en [-0.02, 0.02] (generador congruencial).
    fn ruido(n: usize) -> Vec<f32> {
        let mut x = 12_345u32;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (x as f32 / u32::MAX as f32 - 0.5) * 0.04
            })
            .collect()
    }

    #[test]
    fn encuentra_el_inicio_de_la_onda() {
        let mut señal = ruido(4000); // de -30 a 70 s
        for (i, v) in señal.iter_mut().enumerate() {
            let t = -30.0 + i as f64 * DT - 21.0; // la onda llega en t = 21 s
            if t >= 0.0 {
                *v += ((t * 25.0).sin() * (-t / 10.0).exp()) as f32;
            }
        }
        let d = detectar_p(&señal, -30.0, DT, (0.0, 60.0)).unwrap();
        assert!((d.t - 21.0).abs() < 0.15, "t = {}", d.t);
        assert!(detectar_p(&señal, -30.0, DT, (0.0, 15.0)).is_none()); // la ventana termina antes
    }

    #[test]
    fn no_inventa_ondas_en_el_ruido() {
        assert!(detectar_p(&ruido(12_000), -30.0, DT, (0.0, 270.0)).is_none());
        assert!(detectar_p(&[], -30.0, DT, (0.0, 270.0)).is_none());
        assert!(detectar_p(&ruido(300), -30.0, DT, (0.0, 270.0)).is_none()); // termina antes del origen
    }
}
