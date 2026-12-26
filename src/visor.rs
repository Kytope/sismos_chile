//! Visor 3D: cámara orbital, selección con el mouse, puntos e interfaz (macroquad).

use macroquad::camera::Camera;
use macroquad::color::hsl_to_rgb;
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;
use nucleo::clustering::Punto;
use std::cell::RefCell;

/// km por unidad de escena.
const ESCALA: f32 = 100.0;
/// Exageración vertical: la profundidad (~0–650 km) es chica frente al largo de Chile.
const EXAGERACION: f32 = 2.0;
/// Profundidad (km) que corresponde al final de la escala de colores.
pub const PROF_MAX: f64 = 300.0;

pub const FONDO: Color = Color::new(0.02, 0.025, 0.05, 1.0);
// Tintas de la interfaz (modo oscuro). El texto nunca usa el color de una serie.
pub const TEXTO: Color = color_u8!(0xef, 0xef, 0xef, 255);
pub const TEXTO_2: Color = color_u8!(0x9c, 0x9c, 0x9c, 255);
pub const SUPERFICIE: Color = color_u8!(0x19, 0x19, 0x19, 235);
/// Paleta categórica validada (modo oscuro): azul, naranja, aqua, rojo.
pub const AZUL: Color = color_u8!(0x33, 0x8c, 0xed, 255);
pub const NARANJA: Color = color_u8!(0xe7, 0x66, 0x24, 255);
pub const AQUA: Color = color_u8!(0x00, 0xa8, 0x88, 255);
pub const ROJO: Color = color_u8!(0xeb, 0x62, 0x63, 255);

// ---------- Cámara ----------

pub struct Camara {
    objetivo: Vec3,
    yaw: f32,
    pitch: f32,
    distancia: f32,
    ultimo_mouse: Vec2,
    arrastre: f32,
    clic: Option<Vec2>,
    /// Centro y separación de los dos dedos en el cuadro anterior.
    pellizco: Option<(Vec2, f32)>,
    matriz: Mat4,
}

impl Camara {
    pub fn new(objetivo: Vec3) -> Self {
        Self {
            objetivo,
            yaw: 1.1,
            pitch: 0.45,
            distancia: 38.0,
            ultimo_mouse: Vec2::ZERO,
            arrastre: 0.0,
            clic: None,
            pellizco: None,
            matriz: Mat4::IDENTITY,
        }
    }

    /// Arrastrar izq. = rotar, arrastrar der. = desplazar, rueda = zoom.
    /// En pantallas táctiles: un dedo rota, dos dedos desplazan y hacen zoom.
    /// `mouse_libre = false` cuando el mouse está sobre un panel de la interfaz.
    pub fn actualizar(&mut self, mouse_libre: bool) {
        let mouse = Vec2::from(mouse_position());
        let mut d = mouse - self.ultimo_mouse;
        self.ultimo_mouse = mouse;
        if is_mouse_button_pressed(MouseButton::Left) {
            d = Vec2::ZERO; // un dedo que recién toca "salta" desde el toque anterior
        }
        self.clic = None;

        // Un "clic" es soltar el botón sin haber arrastrado (si no, era una rotación).
        if is_mouse_button_pressed(MouseButton::Left) {
            self.arrastre = if mouse_libre { 0.0 } else { f32::INFINITY };
        }
        if dos_dedos().is_some() {
            self.arrastre = f32::INFINITY; // con dos dedos no se rota ni se selecciona
        }
        if is_mouse_button_down(MouseButton::Left) {
            self.arrastre += d.length();
            if self.arrastre.is_finite() {
                self.yaw -= d.x * 0.005;
                self.pitch = (self.pitch + d.y * 0.005).clamp(-0.2, 1.5);
            }
        }
        if is_mouse_button_released(MouseButton::Left) && self.arrastre < 5.0 {
            self.clic = Some(mouse);
        }

        let dir = vec3(self.pitch.cos() * self.yaw.sin(), self.pitch.sin(), self.pitch.cos() * self.yaw.cos());
        let mut desplazar = Vec2::ZERO;
        if mouse_libre && is_mouse_button_down(MouseButton::Right) {
            desplazar = d;
        }
        let actual = dos_dedos();
        if let (Some((c0, s0)), Some((c1, s1))) = (self.pellizco, actual) {
            desplazar = c1 - c0;
            self.distancia = (self.distancia * s0 / s1).clamp(1.0, 200.0);
        }
        self.pellizco = actual;
        if desplazar != Vec2::ZERO {
            let derecha = dir.cross(Vec3::Y).normalize();
            let adelante = vec3(-dir.x, 0.0, -dir.z).normalize();
            let k = self.distancia * 0.0015;
            self.objetivo += derecha * desplazar.x * k + adelante * desplazar.y * k;
        }
        let rueda = mouse_wheel().1;
        if mouse_libre && rueda != 0.0 {
            self.distancia = (self.distancia * if rueda > 0.0 { 0.9 } else { 1.1 }).clamp(1.0, 200.0);
        }

        let camara = Camera3D {
            position: self.objetivo + dir * self.distancia,
            target: self.objetivo,
            up: Vec3::Y,
            fovy: 0.8,
            ..Default::default()
        };
        self.matriz = camara.matrix();
        set_camera(&camara);
    }

    /// Posición del clic de este cuadro, si hubo uno.
    pub fn clic(&self) -> Option<Vec2> {
        self.clic
    }

    /// Proyecta un punto 3D a píxeles de pantalla (None si queda detrás de la cámara).
    pub fn proyectar(&self, p: Vec3) -> Option<Vec2> {
        let c = self.matriz * p.extend(1.0);
        if c.w <= 0.0 {
            return None;
        }
        let ndc = c.truncate() / c.w;
        Some(vec2((ndc.x + 1.0) * 0.5 * screen_width(), (1.0 - ndc.y) * 0.5 * screen_height()))
    }

    /// Índice del punto visible más cercano al cursor (a menos de 10 px).
    pub fn elegir(&self, clic: Vec2, puntos: &[Punto], visible: impl Fn(usize) -> bool) -> Option<usize> {
        puntos
            .iter()
            .enumerate()
            .filter(|(i, _)| visible(*i))
            .filter_map(|(i, p)| Some((i, self.proyectar(a_escena(p))?.distance(clic))))
            .filter(|(_, d)| *d < 10.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

/// Centro y separación de dos dedos sobre la pantalla (None si no hay exactamente dos).
fn dos_dedos() -> Option<(Vec2, f32)> {
    let dedos: Vec<Vec2> = touches()
        .iter()
        .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
        .map(|t| t.position / screen_dpi_scale())
        .collect();
    let [a, b] = dedos[..] else { return None };
    Some(((a + b) / 2.0, a.distance(b).max(1.0)))
}

/// [este, norte, profundidad] en km -> coordenadas de escena (Y hacia arriba, -Z = norte).
pub fn a_escena(p: &Punto) -> Vec3 {
    vec3(p[0] as f32 / ESCALA, -p[2] as f32 * EXAGERACION / ESCALA, -p[1] as f32 / ESCALA)
}

/// Color por profundidad: amarillo (superficial) -> naranja -> rojo -> violeta (profundo).
pub fn color_profundidad(prof: f64) -> Color {
    let t = (prof / PROF_MAX).clamp(0.0, 1.0) as f32;
    let tono = (0.15 - 0.35 * t).rem_euclid(1.0);
    hsl_to_rgb(tono, 0.9, 0.55 - 0.1 * t)
}

/// Color de cluster: la razón áurea reparte los tonos para que clusters vecinos difieran.
pub fn color_cluster(c: usize) -> Color {
    hsl_to_rgb((c as f32 * 0.618_034).fract(), 0.75, 0.55)
}

/// Dibuja cada punto con el (color, tamaño) que diga `estilo`; None = no se dibuja.
///
/// Son ~22 000 cubos por cuadro. Como no llevan luz ni textura, basta con sus 8 esquinas
/// (`draw_cube` manda 24 vértices), y se envían en lotes a través de una malla reutilizada.
pub fn dibujar_puntos(malla: &mut Mesh, puntos: &[Punto], estilo: impl Fn(usize) -> Option<(Color, f32)>) {
    const CUBOS_POR_LOTE: usize = 4000; // 32 000 vértices: cabe en índices u16
    #[rustfmt::skip]
    const CARAS: [u16; 36] = [
        0, 1, 2, 1, 3, 2,  4, 6, 5, 5, 6, 7, // x−, x+
        0, 4, 1, 1, 4, 5,  2, 3, 6, 3, 7, 6, // y−, y+
        0, 2, 4, 2, 6, 4,  1, 5, 3, 3, 5, 7, // z−, z+
    ];
    let enviar = |malla: &mut Mesh| {
        if !malla.indices.is_empty() {
            draw_mesh(malla);
        }
        malla.vertices.clear();
        malla.indices.clear();
    };
    enviar(malla);
    for (i, p) in puntos.iter().enumerate() {
        let Some((color, tam)) = estilo(i) else { continue };
        let (c, m) = (a_escena(p), tam / 2.0);
        let base = malla.vertices.len() as u16;
        for esquina in 0..8 {
            // Los 3 bits de `esquina` dicen a qué lado va en cada eje.
            let lado = |bit: i32| if esquina & bit == 0 { -m } else { m };
            malla.vertices.push(Vertex::new(c.x + lado(4), c.y + lado(2), c.z + lado(1), 0.0, 0.0, color));
        }
        malla.indices.extend(CARAS.iter().map(|k| base + k));
        if malla.vertices.len() == CUBOS_POR_LOTE * 8 {
            enviar(malla);
        }
    }
    enviar(malla);
}

// ---------- Texto ----------

/// Inter (licencia OFL), recortada a los caracteres que usa la app.
const INTER: &[u8] = include_bytes!("../recursos/Inter.ttf");

thread_local! {
    static FUENTE: RefCell<Option<Font>> = const { RefCell::new(None) };
}

/// Si la fuente falla, macroquad usa la suya (sin acentos).
pub fn cargar_fuente() {
    if let Ok(f) = load_ttf_font_from_bytes(INTER) {
        FUENTE.with(|c| *c.borrow_mut() = Some(f));
    }
}

pub fn texto(s: &str, x: f32, y: f32, tam: f32, color: Color) {
    FUENTE.with(|c| {
        let fuente = c.borrow();
        draw_text_ex(s, x, y, TextParams { font: fuente.as_ref(), font_size: tam as u16, color, ..Default::default() });
    });
}

/// Como `texto`, pero achica la letra si no cabe en `ancho` (pantallas angostas).
pub fn texto_en(s: &str, x: f32, y: f32, tam: f32, color: Color, ancho: f32) {
    let factor = (ancho / ancho_texto(s, tam)).min(1.0);
    texto(s, x, y, (tam * factor).max(9.0), color);
}

pub fn ancho_texto(s: &str, tam: f32) -> f32 {
    FUENTE.with(|c| measure_text(s, c.borrow().as_ref(), tam as u16, 1.0).width)
}

// ---------- Paneles ----------

pub fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, SUPERFICIE);
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(1.0, 1.0, 1.0, 0.10));
}

pub fn raton_en(x: f32, y: f32, w: f32, h: f32) -> bool {
    let (mx, my) = mouse_position();
    mx >= x && mx <= x + w && my >= y && my <= y + h
}

/// Panel de información arriba a la izquierda. Devuelve dónde termina (y).
pub fn panel_info(lineas: &[(String, bool)], ancho: f32) -> f32 {
    let alto = 16.0 + lineas.len() as f32 * 23.0;
    panel(12.0, 12.0, ancho, alto);
    for (i, (s, titulo)) in lineas.iter().enumerate() {
        let (tam, color) = if *titulo { (22.0, TEXTO) } else { (17.0, TEXTO_2) };
        texto_en(s, 26.0, 36.0 + i as f32 * 23.0, tam, color, ancho - 28.0);
    }
    12.0 + alto
}

/// Barra de colores de profundidad.
pub fn leyenda_profundidad(x: f32, y: f32) {
    let (w, h) = (300.0, 68.0);
    panel(x, y, w, h);
    texto("Profundidad (km)", x + 14.0, y + 22.0, 17.0, TEXTO);
    let ancho = w - 28.0;
    for i in 0..ancho as usize {
        let t = i as f64 / ancho as f64;
        draw_rectangle(x + 14.0 + i as f32, y + 30.0, 1.0, 12.0, color_profundidad(t * PROF_MAX));
    }
    for (t, e) in [(0.0, "0"), (0.5, "150"), (1.0, "300+")] {
        texto(e, x + 14.0 + t * (ancho - ancho_texto(e, 15.0)), y + 60.0, 15.0, TEXTO_2);
    }
}

/// Ayuda completa, centrada.
pub fn ayuda(lineas: &[(&str, &str)]) {
    let (w, h) = ((screen_width() - 24.0).min(600.0), 30.0 + lineas.len() as f32 * 24.0);
    let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
    let columna = w * 0.33;
    panel(x, y, w, h);
    for (i, (tecla, accion)) in lineas.iter().enumerate() {
        let yy = y + 32.0 + i as f32 * 24.0;
        texto_en(tecla, x + 16.0, yy, 16.0, TEXTO, columna - 22.0);
        texto_en(accion, x + columna, yy, 16.0, TEXTO_2, w - columna - 14.0);
    }
}

/// Mensaje único en el centro de la pantalla.
pub fn mensaje(s: &str) {
    let ancho = screen_width() - 24.0;
    let x = (screen_width() - ancho_texto(s, 20.0).min(ancho)) / 2.0;
    texto_en(s, x, screen_height() / 2.0, 20.0, TEXTO_2, ancho);
}
