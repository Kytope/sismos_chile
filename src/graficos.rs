//! Mini librería de gráficos 2D: ejes lineales/logarítmicos, puntos, curvas y tooltip.

use crate::visor::{SUPERFICIE, TEXTO, TEXTO_2, ancho_texto, panel, texto, texto_en};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Escala {
    Lineal,
    Log,
}

pub struct Eje {
    pub min: f64,
    pub max: f64,
    pub escala: Escala,
    pub nombre: &'static str,
}

impl Eje {
    /// Valor -> fracción 0..1 del eje.
    fn normalizar(&self, v: f64) -> f64 {
        match self.escala {
            Escala::Lineal => (v - self.min) / (self.max - self.min),
            Escala::Log => (v.log10() - self.min.log10()) / (self.max.log10() - self.min.log10()),
        }
    }

    /// Fracción 0..1 -> valor.
    fn valor(&self, f: f64) -> f64 {
        match self.escala {
            Escala::Lineal => self.min + f * (self.max - self.min),
            Escala::Log => 10f64.powf(self.min.log10() + f * (self.max.log10() - self.min.log10())),
        }
    }

    /// Marcas del eje: potencias de 10 (log) o pasos "redondos" 1-2-5 (lineal).
    fn marcas(&self) -> Vec<(f64, String)> {
        match self.escala {
            Escala::Log => {
                let (a, b) = (self.min.log10().ceil() as i32, self.max.log10().floor() as i32);
                (a..=b)
                    .map(|k| {
                        let v = 10f64.powi(k);
                        let e = if (-2..=4).contains(&k) { format!("{v}") } else { format!("1e{k}") };
                        (v, e)
                    })
                    .collect()
            }
            Escala::Lineal => {
                let bruto = (self.max - self.min) / 5.0;
                let base = 10f64.powf(bruto.log10().floor());
                let paso = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * base).find(|p| *p >= bruto).unwrap();
                let mut v = (self.min / paso).ceil() * paso;
                let mut marcas = Vec::new();
                while v <= self.max + 1e-9 {
                    marcas.push((v, format!("{}", (v * 100.0).round() / 100.0 + 0.0)));
                    v += paso;
                }
                marcas
            }
        }
    }
}

pub struct Grafico {
    area: Rect,
    x: Eje,
    y: Eje,
}

impl Grafico {
    /// Dibuja el marco, la grilla (discreta) y las etiquetas de los ejes.
    pub fn new(marco: Rect, titulo: &str, x: Eje, y: Eje) -> Self {
        panel(marco.x, marco.y, marco.w, marco.h);
        texto_en(titulo, marco.x + 14.0, marco.y + 24.0, 17.0, TEXTO, marco.w - 28.0);
        // El nombre del eje Y va en su propia línea, bajo el título.
        let arriba = if y.nombre.is_empty() { 38.0 } else { 56.0 };
        let area = Rect::new(marco.x + 56.0, marco.y + arriba, marco.w - 72.0, marco.h - arriba - 44.0);
        let g = Self { area, x, y };

        let grilla = Color::new(1.0, 1.0, 1.0, 0.07);
        for (v, e) in g.x.marcas() {
            let px = area.x + g.x.normalizar(v) as f32 * area.w;
            draw_line(px, area.y, px, area.bottom(), 1.0, grilla);
            texto(&e, px - ancho_texto(&e, 14.0) / 2.0, area.bottom() + 18.0, 14.0, TEXTO_2);
        }
        for (v, e) in g.y.marcas() {
            let py = area.bottom() - g.y.normalizar(v) as f32 * area.h;
            draw_line(area.x, py, area.right(), py, 1.0, grilla);
            texto(&e, area.x - 8.0 - ancho_texto(&e, 14.0), py + 5.0, 14.0, TEXTO_2);
        }
        draw_line(area.x, area.bottom(), area.right(), area.bottom(), 1.0, TEXTO_2);
        let nx = g.x.nombre;
        texto(nx, area.x + area.w / 2.0 - ancho_texto(nx, 15.0) / 2.0, area.bottom() + 38.0, 15.0, TEXTO_2);
        texto(g.y.nombre, marco.x + 14.0, area.y - 12.0, 14.0, TEXTO_2);
        g
    }

    pub fn a_pantalla(&self, x: f64, y: f64) -> Vec2 {
        vec2(
            self.area.x + self.x.normalizar(x) as f32 * self.area.w,
            self.area.bottom() - self.y.normalizar(y) as f32 * self.area.h,
        )
    }

    fn dentro(&self, p: Vec2) -> bool {
        p.x >= self.area.x - 0.5
            && p.x <= self.area.right() + 0.5
            && p.y >= self.area.y - 0.5
            && p.y <= self.area.bottom() + 0.5
    }

    /// Marcadores de 8 px con un anillo del color de fondo (separa puntos que se tocan).
    pub fn puntos(&self, datos: &[(f64, f64)], color: Color) {
        for &(x, y) in datos {
            let p = self.a_pantalla(x, y);
            if self.dentro(p) {
                draw_circle(p.x, p.y, 5.5, SUPERFICIE);
                draw_circle(p.x, p.y, 4.0, color);
            }
        }
    }

    /// Curva y = f(x), muestreada y recortada al área del gráfico. Línea de 2 px.
    pub fn funcion(&self, desde: f64, hasta: f64, f: impl Fn(f64) -> f64, color: Color) {
        let n = 120;
        let mut previo: Option<Vec2> = None;
        for k in 0..=n {
            let x = desde + (hasta - desde) * k as f64 / n as f64;
            let p = self.a_pantalla(x, f(x));
            let ok = self.dentro(p) && p.is_finite();
            if let (true, Some(q)) = (ok, previo) {
                draw_line(q.x, q.y, p.x, p.y, 2.0, color);
            }
            previo = ok.then_some(p);
        }
    }

    /// Etiqueta directa (en tinta de texto) junto a un punto del gráfico.
    pub fn etiqueta(&self, x: f64, y: f64, s: &str) {
        let p = self.a_pantalla(x, y);
        texto(s, p.x + 8.0, p.y - 8.0, 15.0, TEXTO);
    }

    /// Tooltip: el punto más cercano al cursor (zona de 14 px, mayor que la marca).
    pub fn tooltip(&self, datos: &[(f64, f64)], formato: impl Fn(f64, f64) -> String) {
        let m = Vec2::from(mouse_position());
        let cercano = datos
            .iter()
            .map(|&(x, y)| (x, y, self.a_pantalla(x, y)))
            .filter(|(_, _, p)| self.dentro(*p) && p.distance(m) < 14.0)
            .min_by(|a, b| a.2.distance(m).total_cmp(&b.2.distance(m)));
        if let Some((x, y, p)) = cercano {
            draw_circle_lines(p.x, p.y, 7.0, 2.0, TEXTO);
            let s = formato(x, y);
            let w = ancho_texto(&s, 15.0) + 16.0;
            let bx = (p.x + 12.0).min(screen_width() - w - 4.0);
            draw_rectangle(bx, p.y - 34.0, w, 24.0, Color::new(0.0, 0.0, 0.0, 0.9));
            texto(&s, bx + 8.0, p.y - 17.0, 15.0, TEXTO);
        }
    }

    /// Recorre el eje X en píxeles: útil para dibujar señales densas (sismogramas).
    pub fn columnas(&self) -> impl Iterator<Item = (f32, f64, f64)> + '_ {
        let w = self.area.w as usize;
        (0..w).map(move |i| {
            let x0 = self.x.valor(i as f64 / w as f64);
            let x1 = self.x.valor((i + 1) as f64 / w as f64);
            (self.area.x + i as f32, x0, x1)
        })
    }

    pub fn y_pantalla(&self, y: f64) -> f32 {
        self.area.bottom() - self.y.normalizar(y) as f32 * self.area.h
    }

    pub fn area(&self) -> Rect {
        self.area
    }
}
