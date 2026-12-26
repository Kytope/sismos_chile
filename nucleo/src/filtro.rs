//! Filtro digital para limpiar el ruido de baja frecuencia de los sismogramas.

/// Filtro IIR de 2º orden ("biquad", recetas de R. Bristow-Johnson).
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Biquad {
    fn new(fc: f64, fs: f64, pasa_altos: bool) -> Self {
        let w0 = std::f64::consts::TAU * fc / fs;
        let (cos, alfa) = (w0.cos(), w0.sin() / (2.0 * std::f64::consts::FRAC_1_SQRT_2));
        let a0 = 1.0 + alfa;
        let b = if pasa_altos {
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0]
        } else {
            [(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0]
        };
        Self { b: b.map(|v| v / a0), a: [-2.0 * cos / a0, (1.0 - alfa) / a0], x: [0.0; 2], y: [0.0; 2] }
    }

    fn paso(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// Quita la media, filtra 1–8 Hz y normaliza a [-1, 1].
pub fn filtrar(muestras: &[i32], fs: f64) -> Vec<f32> {
    let media = muestras.iter().map(|&v| v as f64).sum::<f64>() / muestras.len() as f64;
    let mut altos = Biquad::new(1.0, fs, true);
    let mut bajos = Biquad::new(8.0_f64.min(fs * 0.4), fs, false);
    let y: Vec<f64> = muestras.iter().map(|&v| bajos.paso(altos.paso(v as f64 - media))).collect();
    let max = y.iter().fold(1e-12_f64, |m, v| m.max(v.abs()));
    y.iter().map(|v| (v / max) as f32).collect()
}
