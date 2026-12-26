//! Malla 3D de la placa de Nazca (el ajuste está en `nucleo::placa`).

use crate::visor;
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;
use nucleo::placa::{PROF_MAX, PROF_MIN, Placa};

pub struct MallaPlaca {
    malla: Mesh,
    lineas: Vec<(Vec3, Vec3)>,
}

/// Vértices en cada nodo; triángulos solo donde las 4 esquinas tienen dato.
pub fn malla(p: &Placa) -> Option<MallaPlaca> {
    let somera = color_u8!(0x84, 0xb9, 0xf3, 255); // rampa secuencial azul: claro = somero
    let profunda = color_u8!(0x1b, 0x64, 0xbe, 255);
    let mut vertices = Vec::with_capacity(p.nx * p.ny);
    for j in 0..p.ny {
        for i in 0..p.nx {
            let z = p.profundidad(i, j).unwrap_or(0.0);
            let t = ((z - PROF_MIN) / (PROF_MAX - PROF_MIN)).clamp(0.0, 1.0) as f32;
            let c = Color::new(
                somera.r + (profunda.r - somera.r) * t,
                somera.g + (profunda.g - somera.g) * t,
                somera.b + (profunda.b - somera.b) * t,
                0.45,
            );
            let (x, y) = p.posicion(i, j);
            let v = visor::a_escena(&[x, y, z]);
            vertices.push(Vertex::new(v.x, v.y, v.z, 0.0, 0.0, c));
        }
    }
    let mut indices = Vec::new();
    let mut lineas = Vec::new();
    for j in 0..p.ny - 1 {
        for i in 0..p.nx - 1 {
            let esquinas = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if esquinas.iter().all(|&(i, j)| p.profundidad(i, j).is_some()) {
                let q = esquinas.map(|(i, j)| j * p.nx + i);
                let q16 = q.map(|k| k as u16);
                indices.extend_from_slice(&[q16[0], q16[1], q16[2], q16[0], q16[2], q16[3]]);
                // malla de alambre cada 2 nodos, para dar sensación de volumen
                if i % 2 == 0 {
                    lineas.push((vertices[q[0]].position, vertices[q[3]].position));
                }
                if j % 2 == 0 {
                    lineas.push((vertices[q[0]].position, vertices[q[1]].position));
                }
            }
        }
    }
    if vertices.len() > u16::MAX as usize {
        return None;
    }
    Some(MallaPlaca { malla: Mesh { vertices, indices, texture: None }, lineas })
}

impl MallaPlaca {
    pub fn dibujar(&self) {
        draw_mesh(&self.malla);
        let c = Color::new(0.75, 0.85, 1.0, 0.35);
        for (a, b) in &self.lineas {
            draw_line_3d(*a, *b, c);
        }
    }
}
