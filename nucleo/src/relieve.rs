//! Relieve real (montañas + fondo marino) desde GMRT: lectura de la grilla y línea de costa.

use std::error::Error;

pub const URL: &str = "https://www.gmrt.org/services/GridServer?minlongitude=-80&maxlongitude=-64\
                       &minlatitude=-56&maxlatitude=-17&format=esriascii&resolution=low";

/// Grilla de alturas en formato "ESRI ASCII": una cabecera y luego filas de números,
/// la primera fila es la más al norte.
pub struct Relieve {
    pub ncols: usize,
    pub nrows: usize,
    xll: f64,
    yll: f64,
    celda: f64,
    alturas: Vec<f32>, // metros, fila por fila
}

impl Relieve {
    pub fn parsear(texto: &str) -> Result<Self, Box<dyn Error>> {
        let mut lineas = texto.lines();
        // Lee "clave valor" de la cabecera. Un closure que captura `lineas` de forma mutable.
        let mut cabecera = || -> Result<f64, Box<dyn Error>> {
            let linea = lineas.next().ok_or("cabecera incompleta")?;
            let valor = linea.split_whitespace().nth(1).ok_or("cabecera inválida")?;
            Ok(valor.parse()?)
        };
        let ncols = cabecera()? as usize;
        let nrows = cabecera()? as usize;
        let xll = cabecera()?;
        let yll = cabecera()?;
        let celda = cabecera()?;
        let nodata = cabecera()? as f32;

        let alturas: Vec<f32> = lineas
            .flat_map(|l| l.split_whitespace())
            .map(|v| v.parse::<f32>().map(|h| if h == nodata { 0.0 } else { h }))
            .collect::<Result<_, _>>()?;
        if alturas.len() != ncols * nrows {
            return Err(format!("esperaba {} alturas, hay {}", ncols * nrows, alturas.len()).into());
        }
        Ok(Self { ncols, nrows, xll, yll, celda, alturas })
    }

    pub fn altura(&self, fila: usize, col: usize) -> f32 {
        self.alturas[fila.min(self.nrows - 1) * self.ncols + col.min(self.ncols - 1)]
    }

    /// Altura (m) en la muestra de la grilla más cercana a (lat, lon).
    pub fn altura_en(&self, lat: f64, lon: f64) -> f32 {
        let col = ((lon - self.xll) / self.celda).round().clamp(0.0, (self.ncols - 1) as f64) as usize;
        let desde_sur = ((lat - self.yll) / self.celda).round().clamp(0.0, (self.nrows - 1) as f64) as usize;
        self.altura(self.nrows - 1 - desde_sur, col)
    }

    /// (lat, lon) de una posición de la grilla; admite fracciones de fila y columna.
    pub fn lat_lon(&self, fila: f64, col: f64) -> (f64, f64) {
        (self.yll + (self.nrows as f64 - 1.0 - fila) * self.celda, self.xll + col * self.celda)
    }

    /// Línea de costa = curva de nivel 0 m, con "marching squares":
    /// en cada cuadrito de la grilla, si las esquinas tienen distinto signo
    /// (tierra/mar), la costa cruza ese borde; interpolamos dónde.
    /// Devuelve segmentos en (lat, lon).
    pub fn linea_costa(&self) -> Vec<[(f64, f64); 2]> {
        let mut segmentos = Vec::new();
        for f in 0..self.nrows - 1 {
            for c in 0..self.ncols - 1 {
                let esquinas = [(f, c), (f, c + 1), (f + 1, c + 1), (f + 1, c)];
                let h = esquinas.map(|(f, c)| self.altura(f, c));
                let mut cruces = [(0.0, 0.0); 4];
                let mut n = 0;
                for k in 0..4 {
                    let (a, b) = (k, (k + 1) % 4);
                    if (h[a] >= 0.0) != (h[b] >= 0.0) {
                        let t = (h[a] / (h[a] - h[b])) as f64; // dónde cruza el 0
                        let (fa, ca) = (esquinas[a].0 as f64, esquinas[a].1 as f64);
                        let (fb, cb) = (esquinas[b].0 as f64, esquinas[b].1 as f64);
                        cruces[n] = self.lat_lon(fa + t * (fb - fa), ca + t * (cb - ca));
                        n += 1;
                    }
                }
                if n >= 2 {
                    segmentos.push([cruces[0], cruces[1]]);
                }
                if n == 4 {
                    segmentos.push([cruces[2], cruces[3]]); // "punto de silla"
                }
            }
        }
        segmentos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2×2: mar al oeste (−100 m), tierra al este (300 m).
    const GRILLA: &str = "ncols 2\nnrows 2\nxllcorner -72\nyllcorner -34\ncellsize 1\nnodata_value -9\n\
                          -100 300\n-100 300";

    #[test]
    fn la_costa_cruza_donde_la_altura_es_cero() {
        let costa = Relieve::parsear(GRILLA).unwrap().linea_costa();
        assert_eq!(costa.len(), 1);
        assert!(costa[0].iter().all(|(_, lon)| (lon + 71.75).abs() < 1e-6)); // a 1/4 de la celda
    }

    #[test]
    fn rechaza_grillas_incompletas() {
        assert!(Relieve::parsear("ncols 2").is_err());
        assert!(Relieve::parsear(GRILLA.trim_end_matches("300")).is_err());
    }
}
