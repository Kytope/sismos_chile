//! Capas de referencia: ciudades, volcanes activos y línea de costa.

use crate::relieve;
use crate::visor::{Camara, ROJO, TEXTO, TEXTO_2, ancho_texto, texto};
use macroquad::prelude::*;
use nucleo::lugares::{CIUDADES, Lugar, VOLCANES};
use nucleo::relieve::Relieve;

pub struct Capas {
    costa: Vec<(Vec3, Vec3)>,
    ciudades: Vec<Vec3>,
    volcanes: Vec<Vec3>,
}

const ALTO_ALFILER: f32 = 0.35;

fn a_nivel_del_mar((lat, lon): (f64, f64)) -> Vec3 {
    relieve::superficie(lat, lon, 0.0) + vec3(0.0, 0.01, 0.0)
}

impl Capas {
    pub fn new(relieve: Option<&Relieve>) -> Self {
        // Cada lugar se apoya sobre el relieve (altura 0 si no hay relieve).
        let sobre_suelo = |lugares: &[Lugar]| -> Vec<Vec3> {
            lugares
                .iter()
                .map(|l| {
                    let h = relieve.map_or(0.0, |r| r.altura_en(l.lat, l.lon).max(0.0));
                    relieve::superficie(l.lat, l.lon, h)
                })
                .collect()
        };
        Self {
            costa: relieve
                .map(|r| r.linea_costa().iter().map(|s| (a_nivel_del_mar(s[0]), a_nivel_del_mar(s[1]))).collect())
                .unwrap_or_default(),
            ciudades: sobre_suelo(CIUDADES),
            volcanes: sobre_suelo(VOLCANES),
        }
    }

    pub fn dibujar_3d(&self) {
        let costa = Color::new(1.0, 1.0, 1.0, 0.75);
        for (a, b) in &self.costa {
            draw_line_3d(*a, *b, costa);
        }
        for p in &self.ciudades {
            let arriba = *p + vec3(0.0, ALTO_ALFILER, 0.0);
            draw_line_3d(*p, arriba, TEXTO);
            draw_cube(arriba, vec3(0.05, 0.05, 0.05), None, TEXTO);
        }
        for p in &self.volcanes {
            // un "cono" simple: dos cubos apilados
            draw_cube(*p + vec3(0.0, 0.03, 0.0), vec3(0.09, 0.06, 0.09), None, ROJO);
            draw_cube(*p + vec3(0.0, 0.08, 0.0), vec3(0.05, 0.05, 0.05), None, ROJO);
        }
    }

    /// Nombres en 2D (después de `set_default_camera`). Si dos se enciman queda el
    /// primero; las ciudades van antes que los volcanes.
    pub fn etiquetas(&self, camara: &Camara) {
        let ciudades = CIUDADES.iter().zip(&self.ciudades).map(|(l, p)| (l, p, ALTO_ALFILER, 16.0, TEXTO));
        let volcanes = VOLCANES.iter().zip(&self.volcanes).map(|(l, p)| (l, p, 0.1, 13.0, TEXTO_2));
        let mut ocupados: Vec<Rect> = Vec::new();
        for (lugar, p, alto, tam, color) in ciudades.chain(volcanes) {
            let Some(s) = camara.proyectar(*p + vec3(0.0, alto, 0.0)) else { continue };
            let (x, y) = (s.x + 6.0, s.y + 4.0);
            let r = Rect::new(x, y - tam * 0.8, ancho_texto(lugar.nombre, tam) + 4.0, tam);
            if ocupados.iter().all(|o| !o.overlaps(&r)) {
                texto(lugar.nombre, x, y, tam, color);
                ocupados.push(r);
            }
        }
    }
}
