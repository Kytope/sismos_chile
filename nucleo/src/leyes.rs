//! Leyes estadísticas de la sismología.
//!
//! - Gutenberg-Richter: log10 N(≥M) = a − b·M. Por cada sismo M6 hay ~10 M5, ~100 M4 (b ≈ 1).
//! - Omori (Utsu): la tasa de réplicas decae como n(t) = K / t^p, con p ≈ 1.

use crate::clustering::Punto;

pub struct GutenbergRichter {
    pub curva: Vec<(f64, f64)>, // (M, número de sismos con magnitud ≥ M)
    pub mc: f64,                // magnitud de completitud
    pub b: f64,
    pub a: f64,
}

pub fn gutenberg_richter(mags: &[f32]) -> GutenbergRichter {
    // Histograma en intervalos de 0.1 (magnitud × 10 redondeada).
    let indice = |m: f32| (m as f64 * 10.0).round() as usize;
    let max = mags.iter().map(|&m| indice(m)).max().unwrap_or(0);
    let mut hist = vec![0usize; max + 1];
    for &m in mags {
        hist[indice(m)] += 1;
    }
    // Completitud por "máxima curvatura": el intervalo con más sismos.
    // Debajo de Mc el catálogo pierde sismos (la red no detecta todos los pequeños).
    let k_mc = (0..hist.len()).max_by_key(|&k| hist[k]).unwrap_or(0);
    let mc = k_mc as f64 / 10.0;

    // b por máxima verosimilitud (Aki 1965), con corrección por intervalos de 0.1.
    let sobre: Vec<f64> = mags.iter().map(|&m| indice(m) as f64 / 10.0).filter(|&m| m >= mc).collect();
    let media = sobre.iter().sum::<f64>() / sobre.len() as f64;
    let b = std::f64::consts::LOG10_E / (media - (mc - 0.05));
    let a = (sobre.len() as f64).log10() + b * mc;

    let mut curva = Vec::new();
    let mut acumulado = 0;
    for k in (0..hist.len()).rev() {
        acumulado += hist[k];
        if hist[k] > 0 && k as f64 / 10.0 >= 4.0 {
            curva.push((k as f64 / 10.0, acumulado as f64));
        }
    }
    GutenbergRichter { curva, mc, b, a }
}

pub struct Omori {
    pub principal: usize,
    pub radio_km: f64,
    pub n: usize,
    pub usados: Vec<(f64, f64)>,    // (días, réplicas/día) usados en el ajuste
    pub excluidos: Vec<(f64, f64)>, // primeras horas: el catálogo está incompleto
    pub p: Option<f64>,
    pub k: f64,
}

pub const T_MIN_AJUSTE: f64 = 0.1; // días

pub fn omori(principal: usize, puntos: &[Punto], tiempos: &[f64], mags: &[f32]) -> Omori {
    // Largo de ruptura aproximado (Wells & Coppersmith 1994) -> radio de búsqueda.
    let largo = 10f64.powf(-2.44 + 0.59 * mags[principal] as f64);
    let radio_km = (0.6 * largo).max(50.0);
    let (p0, t0) = (puntos[principal], tiempos[principal]);

    let dts: Vec<f64> = (0..puntos.len())
        .filter_map(|i| {
            let dt = (tiempos[i] - t0) / 86_400.0;
            let d = ((puntos[i][0] - p0[0]).powi(2) + (puntos[i][1] - p0[1]).powi(2)).sqrt();
            (dt > 0.0 && dt <= 365.0 && d <= radio_km).then_some(dt)
        })
        .collect();

    // Intervalos logarítmicos: 4 por década, de 0.01 a 365 días.
    let mut bordes: Vec<f64> = (0..=18).map(|k| 10f64.powf(-2.0 + k as f64 * 0.25)).collect();
    bordes.push(365.0);
    let (mut usados, mut excluidos) = (Vec::new(), Vec::new());
    for par in bordes.windows(2) {
        let (b0, b1) = (par[0], par[1]);
        let c = dts.iter().filter(|&&t| t > b0 && t <= b1).count();
        if c > 0 {
            let punto = ((b0 * b1).sqrt(), c as f64 / (b1 - b0));
            if punto.0 >= T_MIN_AJUSTE { usados.push(punto) } else { excluidos.push(punto) }
        }
    }

    // Regresión lineal en log-log: log n = log K − p·log t.
    let (p, k) = if usados.len() >= 3 {
        let xs: Vec<f64> = usados.iter().map(|(t, _)| t.log10()).collect();
        let ys: Vec<f64> = usados.iter().map(|(_, r)| r.log10()).collect();
        let n = xs.len() as f64;
        let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
        let cov: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
        let var: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
        let pendiente = cov / var;
        (Some(-pendiente), 10f64.powf(my - pendiente * mx))
    } else {
        (None, 0.0)
    };
    Omori { principal, radio_km, n: dts.len(), usados, excluidos, p, k }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recupera_un_b_conocido() {
        // Catálogo sintético: 10^(9 − M) sismos con magnitud ≥ M (b = 1).
        let n = |m: f64| 10f64.powf(9.0 - m).round() as usize;
        let mut mags = Vec::new();
        for k in 40..80 {
            let m = k as f64 / 10.0;
            mags.extend(std::iter::repeat_n(m as f32, n(m) - n(m + 0.1)));
        }
        let gr = gutenberg_richter(&mags);
        assert_eq!(gr.mc, 4.0);
        assert!((gr.b - 1.0).abs() < 0.02, "b = {}", gr.b);
    }

    #[test]
    fn recupera_un_p_conocido() {
        // Réplicas con tasa 100/t: el número acumulado crece como 100·ln(t).
        let mut tiempos = vec![0.0];
        tiempos.extend((0..900).map(|i| 0.05 * (i as f64 / 100.0).exp() * 86_400.0));
        let puntos = vec![[0.0; 3]; tiempos.len()];
        let mut mags = vec![4.5; tiempos.len()];
        mags[0] = 8.0;
        let om = omori(0, &puntos, &tiempos, &mags);
        assert!((om.p.unwrap() - 1.0).abs() < 0.05, "p = {:?}", om.p);
    }
}
