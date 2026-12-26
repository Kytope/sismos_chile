//! Animación de las ondas P y S y tabla de llegadas (el modelo está en `nucleo::ondas`).

use crate::visor::{self, AQUA, NARANJA, TEXTO, TEXTO_2, panel, texto};
use macroquad::prelude::*;
use nucleo::clustering::Punto;
use nucleo::ondas::{Llegada, VP, VS, radio_en_superficie};
use std::f64::consts::TAU;

/// Segundos simulados por segundo real.
pub const ACELERACION: f64 = 10.0;
pub const COLOR_P: Color = AQUA;
pub const COLOR_S: Color = NARANJA;

pub struct Onda {
    pub indice: usize, // sismo seleccionado
    pub t: f64,        // segundos desde el origen
}

impl Onda {
    pub fn new(indice: usize) -> Self {
        Self { indice, t: 0.0 }
    }

    pub fn avanzar(&mut self, dt: f32) {
        self.t += dt as f64 * ACELERACION;
    }

    /// Dibuja el hipocentro y los anillos donde cada frente corta la superficie.
    pub fn dibujar(&self, hipo: &Punto, y_anillos: f32) {
        let epi = [hipo[0], hipo[1], 0.0];
        let h = visor::a_escena(hipo);
        let mut sup = visor::a_escena(&epi);
        sup.y = y_anillos;
        draw_line_3d(sup, h, TEXTO);
        draw_sphere(h, 0.07, None, TEXTO);

        for (v, color) in [(VP, COLOR_P), (VS, COLOR_S)] {
            let Some(radio) = radio_en_superficie(v, self.t, hipo[2]) else { continue };
            let alfa = (1.0 - radio / 2000.0).clamp(0.15, 1.0) as f32;
            anillo(&epi, radio, y_anillos, Color { a: alfa, ..color });
        }
    }
}

/// Círculo horizontal de radio `radio_km` alrededor de `centro`, a altura `y` de la escena.
pub fn anillo(centro: &Punto, radio_km: f64, y: f32, color: Color) {
    const N: usize = 128;
    let mut previo: Option<Vec3> = None;
    for k in 0..=N {
        let a = k as f64 / N as f64 * TAU;
        let mut p = visor::a_escena(&[centro[0] + radio_km * a.cos(), centro[1] + radio_km * a.sin(), 0.0]);
        p.y = y;
        if let Some(q) = previo {
            draw_line_3d(q, p, color);
        }
        previo = Some(p);
    }
}

/// Tabla de llegadas. Un cuadradito de color indica qué onda ya llegó.
pub fn panel_llegadas(onda: &Onda, titulo: &str, llegadas: &[Llegada], x: f32, y: f32) -> f32 {
    let w = 440.0;
    let h = 110.0 + llegadas.len() as f32 * 22.0;
    panel(x, y, w, h);
    texto(titulo, x + 14.0, y + 24.0, 17.0, TEXTO);
    texto(&format!("t = {:.0} s desde el origen  (×{ACELERACION:.0})", onda.t), x + 14.0, y + 46.0, 15.0, TEXTO_2);
    let cols = [x + 34.0, x + 200.0, x + 262.0, x + 322.0, x + 382.0];
    for (cx, e) in cols.iter().zip(["Lugar", "km", "P (s)", "S (s)", "S−P"]) {
        texto(e, *cx, y + 72.0, 14.0, TEXTO_2);
    }
    for (i, l) in llegadas.iter().enumerate() {
        let yy = y + 94.0 + i as f32 * 22.0;
        let marca = if onda.t >= l.ts {
            Some(COLOR_S)
        } else if onda.t >= l.tp {
            Some(COLOR_P)
        } else {
            None
        };
        if let Some(c) = marca {
            draw_rectangle(x + 16.0, yy - 11.0, 10.0, 10.0, c);
        }
        let tinta = if marca.is_some() { TEXTO } else { TEXTO_2 };
        let valores = [
            l.nombre.to_string(),
            format!("{:.0}", l.dist),
            format!("{:.1}", l.tp),
            format!("{:.1}", l.ts),
            format!("{:.1}", l.ts - l.tp),
        ];
        for (cx, v) in cols.iter().zip(&valores) {
            texto(v, *cx, yy, 15.0, tinta);
        }
    }
    let ley = y + h - 8.0;
    draw_rectangle(x + 16.0, ley - 10.0, 10.0, 10.0, COLOR_P);
    texto(&format!("llegó P ({VP} km/s)"), x + 32.0, ley, 14.0, TEXTO_2);
    draw_rectangle(x + 196.0, ley - 10.0, 10.0, 10.0, COLOR_S);
    texto(&format!("llegó S ({VS} km/s)"), x + 212.0, ley, 14.0, TEXTO_2);
    y + h
}
