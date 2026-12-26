//! Malla 3D del relieve (la lectura de la grilla está en `nucleo::relieve`).

use crate::visor;
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;
use nucleo::geo;
use nucleo::relieve::Relieve;

/// Exageración vertical del relieve (sobre la de los sismos), si no los Andes se ven planos.
const EXAGERACION_RELIEVE: f64 = 4.0;
/// Tomamos 1 de cada `PASO` muestras: la malla queda bajo 65 535 vértices (índices u16).
const PASO: usize = 2;

/// Construye la malla. `alfa_tierra` / `alfa_mar`: opacidad (0–1).
pub fn malla(r: &Relieve, alfa_tierra: f32, alfa_mar: f32) -> Mesh {
    let cols = r.ncols.div_ceil(PASO);
    let filas = r.nrows.div_ceil(PASO);

    // 1. Posiciones de cada vértice en la escena.
    let mut pos = Vec::with_capacity(cols * filas);
    let mut alt = Vec::with_capacity(cols * filas);
    for f in 0..filas {
        for c in 0..cols {
            let (fr, cr) = (f * PASO, c * PASO);
            let h = r.altura(fr, cr);
            let (lat, lon) = r.lat_lon(fr.min(r.nrows - 1) as f64, cr.min(r.ncols - 1) as f64);
            pos.push(superficie(lat, lon, h));
            alt.push(h);
        }
    }

    // 2. Color por altura + sombreado ("hillshade") con la normal de la superficie.
    let luz = vec3(-0.6, 0.7, -0.4).normalize();
    let idx = |f: usize, c: usize| f * cols + c;
    let mut vertices = Vec::with_capacity(pos.len());
    for f in 0..filas {
        for c in 0..cols {
            let dx = pos[idx(f, (c + 1).min(cols - 1))] - pos[idx(f, c.saturating_sub(1))];
            let dz = pos[idx((f + 1).min(filas - 1), c)] - pos[idx(f.saturating_sub(1), c)];
            let mut normal = dx.cross(dz).normalize_or_zero();
            if normal.y < 0.0 {
                normal = -normal;
            }
            let sombra = 0.45 + 0.55 * normal.dot(luz).max(0.0);

            let h = alt[idx(f, c)];
            let (base, alfa) = if h < 0.0 { (color_mar(h), alfa_mar) } else { (color_tierra(h), alfa_tierra) };
            let color = Color::new(base.r * sombra, base.g * sombra, base.b * sombra, alfa);
            let p = pos[idx(f, c)];
            vertices.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, color));
        }
    }

    // 3. Dos triángulos por cada cuadrito de la grilla.
    let mut indices = Vec::with_capacity((filas - 1) * (cols - 1) * 6);
    for f in 0..filas - 1 {
        for c in 0..cols - 1 {
            let (a, b) = (idx(f, c) as u16, idx(f, c + 1) as u16);
            let (d, e) = (idx(f + 1, c) as u16, idx(f + 1, c + 1) as u16);
            indices.extend_from_slice(&[a, b, d, b, e, d]);
        }
    }

    Mesh { vertices, indices, texture: None }
}

/// Posición en escena de un punto de la superficie (altura en metros, con la exageración del relieve).
pub fn superficie(lat: f64, lon: f64, altura_m: f32) -> Vec3 {
    let prof = -(altura_m as f64) / 1000.0 * EXAGERACION_RELIEVE;
    visor::a_escena(&geo::a_km(lat, lon, prof))
}

fn mezclar(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1.0)
}

fn color_mar(h: f32) -> Color {
    let somero = Color::new(0.30, 0.55, 0.75, 1.0);
    let profundo = Color::new(0.04, 0.10, 0.28, 1.0);
    mezclar(somero, profundo, -h / 6000.0)
}

fn color_tierra(h: f32) -> Color {
    let verde = Color::new(0.30, 0.50, 0.28, 1.0);
    let cafe = Color::new(0.55, 0.43, 0.30, 1.0);
    let roca = Color::new(0.58, 0.56, 0.54, 1.0);
    let nieve = Color::new(0.95, 0.95, 0.97, 1.0);
    match h {
        h if h < 1500.0 => mezclar(verde, cafe, h / 1500.0),
        h if h < 3500.0 => mezclar(cafe, roca, (h - 1500.0) / 2000.0),
        h => mezclar(roca, nieve, (h - 3500.0) / 1500.0),
    }
}
