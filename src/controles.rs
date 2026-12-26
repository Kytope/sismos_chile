//! Botones en pantalla y teclado. Ambos producen las mismas `Accion`es, así la app
//! se puede usar completa en un teléfono, donde no hay teclas.

use crate::visor::{AZUL, SUPERFICIE, TEXTO, TEXTO_2, ancho_texto, texto};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Modo {
    Profundidad,
    KMeans,
    Dbscan,
    StDbscan,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Accion {
    Modo(Modo),
    /// k, eps o días, según el modo: +1 o -1 paso.
    Parametro(i32),
    /// Kilómetros de ST-DBSCAN: +1 o -1 paso.
    Distancia(i32),
    Relieve,
    Placa,
    Capas,
    Leyes,
    Ayuda,
    Tiempo,
    Pausa,
    Velocidad(f64),
    RepetirOnda,
    Cerrar,
}

/// Acciones de las teclas presionadas en este cuadro.
pub fn teclado() -> impl Iterator<Item = Accion> {
    [
        (KeyCode::Key1, Accion::Modo(Modo::Profundidad)),
        (KeyCode::Key2, Accion::Modo(Modo::KMeans)),
        (KeyCode::Key3, Accion::Modo(Modo::Dbscan)),
        (KeyCode::Key4, Accion::Modo(Modo::StDbscan)),
        (KeyCode::Right, Accion::Parametro(1)),
        (KeyCode::Left, Accion::Parametro(-1)),
        (KeyCode::Up, Accion::Distancia(1)),
        (KeyCode::Down, Accion::Distancia(-1)),
        (KeyCode::R, Accion::Relieve),
        (KeyCode::N, Accion::Placa),
        (KeyCode::C, Accion::Capas),
        (KeyCode::G, Accion::Leyes),
        (KeyCode::H, Accion::Ayuda),
        (KeyCode::T, Accion::Tiempo),
        (KeyCode::P, Accion::Pausa),
        (KeyCode::Equal, Accion::Velocidad(2.0)),
        (KeyCode::KpAdd, Accion::Velocidad(2.0)),
        (KeyCode::Minus, Accion::Velocidad(0.5)),
        (KeyCode::KpSubtract, Accion::Velocidad(0.5)),
        (KeyCode::Space, Accion::RepetirOnda),
        (KeyCode::Escape, Accion::Cerrar),
    ]
    .into_iter()
    .filter(|(tecla, _)| is_key_pressed(*tecla))
    .map(|(_, accion)| accion)
}

struct Boton {
    texto: &'static str,
    accion: Accion,
    encendido: bool,
    rect: Rect,
}

/// Barra de botones abajo de la pantalla; si no caben, usa varias filas.
pub struct Botonera {
    botones: Vec<Boton>,
    /// Borde superior de la barra.
    pub y: f32,
}

const ALTO: f32 = 34.0;
const SEPARACION: f32 = 6.0;
const LETRA: f32 = 16.0;

impl Botonera {
    /// `items`: (texto, acción, encendido).
    pub fn new(items: &[(&'static str, Accion, bool)]) -> Self {
        let (margen, derecha) = (12.0, screen_width() - 12.0);
        let (mut x, mut fila) = (margen, 0);
        let mut botones: Vec<(Boton, i32)> = Vec::new();
        for &(texto, accion, encendido) in items {
            let ancho = (ancho_texto(texto, LETRA) + 22.0).max(ALTO);
            if x + ancho > derecha && x > margen {
                x = margen;
                fila += 1;
            }
            botones.push((Boton { texto, accion, encendido, rect: Rect::new(x, 0.0, ancho, ALTO) }, fila));
            x += ancho + SEPARACION;
        }
        // La última fila va pegada abajo; con el total de filas ya se conoce la altura de cada una.
        let y = screen_height() - 12.0 - (fila + 1) as f32 * (ALTO + SEPARACION) + SEPARACION;
        let botones = botones
            .into_iter()
            .map(|(mut b, f)| {
                b.rect.y = y + f as f32 * (ALTO + SEPARACION);
                b
            })
            .collect();
        Self { botones, y }
    }

    pub fn contiene(&self, p: Vec2) -> bool {
        self.botones.iter().any(|b| b.rect.contains(p))
    }

    /// Acción del botón presionado en este cuadro, si hubo uno.
    pub fn presionado(&self) -> Option<Accion> {
        let m = Vec2::from(mouse_position());
        let boton = self.botones.iter().find(|b| b.rect.contains(m))?;
        is_mouse_button_pressed(MouseButton::Left).then_some(boton.accion)
    }

    pub fn dibujar(&self) {
        let m = Vec2::from(mouse_position());
        for b in &self.botones {
            let r = b.rect;
            draw_rectangle(r.x, r.y, r.w, r.h, SUPERFICIE);
            let borde = if b.encendido { AZUL } else { Color::new(1.0, 1.0, 1.0, 0.18) };
            if b.encendido {
                draw_rectangle(r.x, r.y, r.w, r.h, Color { a: 0.28, ..AZUL });
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, borde);
            let tinta = if b.encendido || r.contains(m) { TEXTO } else { TEXTO_2 };
            let x = r.x + (r.w - ancho_texto(b.texto, LETRA)) / 2.0;
            texto(b.texto, x, r.y + 22.5, LETRA, tinta);
        }
    }
}
