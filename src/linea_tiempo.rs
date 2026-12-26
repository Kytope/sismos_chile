//! Línea de tiempo: los sismos aparecen día a día; los grandes (M7+) destellan.

use crate::ondas;
use crate::visor::{AZUL, TEXTO, TEXTO_2, ancho_texto, panel, raton_en, texto, texto_en};
use macroquad::prelude::*;
use nucleo::clustering::Punto;
use nucleo::tiempo;

const DIA: f64 = 86_400.0;
const BIN_DIAS: f64 = 30.0; // barras del histograma: ~1 mes
const MAG_GRANDE: f32 = 7.0;
const DURACION_DESTELLO: f64 = 12.0; // días

pub struct LineaTiempo {
    pub activa: bool,
    pausa: bool,
    t: f64,
    dias_por_seg: f64,
    t_ini: f64,
    t_fin: f64,
    conteos: Vec<u32>,
    grandes: Vec<usize>, // índices de sismos M7+
}

impl LineaTiempo {
    pub fn new(tiempos: &[f64], mags: &[f32]) -> Self {
        let t_ini = tiempos.iter().copied().fold(f64::MAX, f64::min);
        let t_fin = tiempos.iter().copied().fold(f64::MIN, f64::max);
        let n_bins = ((t_fin - t_ini) / (BIN_DIAS * DIA)) as usize + 1;
        let mut conteos = vec![0u32; n_bins];
        for t in tiempos {
            conteos[((t - t_ini) / (BIN_DIAS * DIA)) as usize] += 1;
        }
        let grandes = (0..mags.len()).filter(|&i| mags[i] >= MAG_GRANDE).collect();
        Self { activa: false, pausa: false, t: t_ini, dias_por_seg: 60.0, t_ini, t_fin, conteos, grandes }
    }

    pub fn alternar(&mut self) {
        self.activa = !self.activa;
        if self.activa {
            self.t = self.t_ini;
            self.pausa = false;
        }
    }

    pub fn pausar(&mut self) {
        self.pausa = !self.pausa;
        if self.t >= self.t_fin {
            self.t = self.t_ini;
        }
    }

    pub fn en_pausa(&self) -> bool {
        self.pausa
    }

    pub fn acelerar(&mut self, factor: f64) {
        self.dias_por_seg = (self.dias_por_seg * factor).clamp(0.5, 1920.0);
    }

    pub fn avanzar(&mut self, dt: f32) {
        if self.activa && !self.pausa {
            self.t += dt as f64 * self.dias_por_seg * DIA;
            if self.t >= self.t_fin {
                self.t = self.t_fin;
                self.pausa = true;
            }
        }
    }

    /// Estilo de un sismo según su edad: None = todavía no ocurre.
    /// Devuelve (mezcla hacia blanco, factor de tamaño, opacidad).
    pub fn estilo(&self, t_i: f64) -> Option<(f32, f32, f32)> {
        if !self.activa {
            return Some((0.0, 1.0, 1.0));
        }
        if t_i > self.t {
            return None;
        }
        let edad = ((self.t - t_i) / DIA) as f32;
        if edad < 3.0 {
            let k = 1.0 - edad / 3.0; // recién ocurrido: brillante y grande
            Some((0.6 * k, 1.0 + 2.5 * k, 1.0))
        } else {
            Some((0.0, 1.0, 0.35))
        }
    }

    /// Anillos que se expanden y desvanecen alrededor de cada sismo grande.
    pub fn destellos(&self, puntos: &[Punto], tiempos: &[f64], y: f32) {
        if !self.activa {
            return;
        }
        for &i in &self.grandes {
            let edad = (self.t - tiempos[i]) / DIA;
            if (0.0..DURACION_DESTELLO).contains(&edad) {
                let alfa = (1.0 - edad / DURACION_DESTELLO) as f32;
                let epi = [puntos[i][0], puntos[i][1], 0.0];
                ondas::anillo(&epi, 30.0 + edad * 60.0, y, Color { a: alfa, ..TEXTO });
                ondas::anillo(&epi, 15.0 + edad * 30.0, y, Color { a: alfa * 0.6, ..TEXTO });
            }
        }
    }

    /// Barra inferior: histograma mensual, cursor y fechas. Clic/arrastre = saltar a esa fecha.
    pub fn barra(&mut self, marco: Rect, mags: &[f32], tiempos: &[f64]) {
        panel(marco.x, marco.y, marco.w, marco.h);
        let estado = if self.pausa { "pausa" } else { "reproduciendo" };
        let fecha = tiempo::fecha(self.t);
        texto(&fecha, marco.x + 14.0, marco.y + 24.0, 20.0, TEXTO);
        let x = marco.x + 28.0 + ancho_texto(&fecha, 20.0);
        let detalle = format!("{estado} · {} días/s · arrastra para saltar a otra fecha", self.dias_por_seg);
        texto_en(&detalle, x, marco.y + 23.0, 15.0, TEXTO_2, marco.right() - x - 14.0);

        let area = Rect::new(marco.x + 14.0, marco.y + 34.0, marco.w - 28.0, marco.h - 50.0);
        let a_x = |t: f64| area.x + ((t - self.t_ini) / (self.t_fin - self.t_ini)) as f32 * area.w;
        let max = *self.conteos.iter().max().unwrap_or(&1) as f32;
        let ancho = area.w / self.conteos.len() as f32;
        for (k, &c) in self.conteos.iter().enumerate() {
            let t_bin = self.t_ini + k as f64 * BIN_DIAS * DIA;
            let h = (c as f32 / max) * area.h;
            let color = if t_bin <= self.t { AZUL } else { Color { a: 0.3, ..AZUL } };
            draw_rectangle(area.x + k as f32 * ancho, area.bottom() - h, (ancho - 1.0).max(1.0), h, color);
        }
        // Años
        let (anio_ini, anio_fin) = (
            tiempo::fecha(self.t_ini)[..4].parse::<i64>().unwrap_or(2000),
            tiempo::fecha(self.t_fin)[..4].parse::<i64>().unwrap_or(2026),
        );
        // Un año cada tantos, para que las etiquetas no se toquen.
        let px_por_anio = area.w / (anio_fin - anio_ini + 1) as f32;
        let cada = ((42.0 / px_por_anio).ceil() as i64).max(1);
        for anio in (anio_ini..=anio_fin).filter(|a| (a - anio_ini) % cada == 0) {
            let t = tiempo::dias_desde_civil(anio, 1, 1) as f64 * DIA;
            if t >= self.t_ini {
                texto(&anio.to_string(), a_x(t) - 14.0, area.bottom() + 14.0, 13.0, TEXTO_2);
            }
        }
        // Etiquetas de los sismos grandes (solo M8+ para no amontonar)
        for &i in self.grandes.iter().filter(|&&i| mags[i] >= 8.0) {
            let x = a_x(tiempos[i]);
            let e = format!("M{:.1}", mags[i]);
            texto(&e, x - ancho_texto(&e, 13.0) / 2.0, area.y + 10.0, 13.0, TEXTO);
        }
        let xc = a_x(self.t);
        draw_line(xc, area.y - 2.0, xc, area.bottom(), 2.0, TEXTO);

        if is_mouse_button_down(MouseButton::Left) && raton_en(area.x, marco.y, area.w, marco.h) {
            let f = ((mouse_position().0 - area.x) / area.w).clamp(0.0, 1.0) as f64;
            self.t = self.t_ini + f * (self.t_fin - self.t_ini);
        }
    }
}
