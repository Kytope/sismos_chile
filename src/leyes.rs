//! Gráficos de las leyes de Gutenberg-Richter y Omori (el cálculo está en `nucleo::leyes`).

use crate::graficos::{Eje, Escala, Grafico};
use crate::visor::{AZUL, NARANJA, TEXTO_2};
use macroquad::prelude::*;
use nucleo::leyes::{GutenbergRichter, Omori, T_MIN_AJUSTE};

/// Dos gráficos apilados dentro de `marco`.
pub fn dibujar(gr: &GutenbergRichter, om: &Omori, titulo_omori: &str, marco: Rect) {
    let (x, y, w) = (marco.x, marco.y, marco.w);
    let h = (marco.h - 12.0) / 2.0;

    // --- Gutenberg-Richter ---
    let n_max = gr.curva.iter().map(|c| c.1).fold(1.0, f64::max);
    let g = Grafico::new(
        Rect::new(x, y, w, h),
        "Gutenberg-Richter: cuántos sismos superan cada magnitud",
        Eje { min: 4.0, max: 9.0, escala: Escala::Lineal, nombre: "magnitud M" },
        Eje { min: 1.0, max: 10f64.powf(n_max.log10().ceil()), escala: Escala::Log, nombre: "N (≥ M)" },
    );
    g.funcion(gr.mc, 9.0, |m| 10f64.powf(gr.a - gr.b * m), NARANJA);
    g.puntos(&gr.curva, AZUL);
    let m_etq = gr.mc + 1.6;
    g.etiqueta(m_etq, 10f64.powf(gr.a - gr.b * m_etq), &format!("b = {:.2}  (Mc = {:.1})", gr.b, gr.mc));
    g.tooltip(&gr.curva, |m, n| format!("M ≥ {m:.1}: {n:.0} sismos"));

    // --- Omori ---
    let y2 = y + h + 12.0;
    let todos: Vec<(f64, f64)> = om.excluidos.iter().chain(&om.usados).copied().collect();
    let (rmin, rmax) = todos.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let (rmin, rmax) = if todos.is_empty() { (0.1, 10.0) } else { (rmin, rmax) };
    let g = Grafico::new(
        Rect::new(x, y2, w, h),
        titulo_omori,
        Eje { min: 0.01, max: 1000.0, escala: Escala::Log, nombre: "días después del sismo principal" },
        Eje {
            min: 10f64.powf(rmin.log10().floor()),
            max: 10f64.powf(rmax.log10().ceil()),
            escala: Escala::Log,
            nombre: "réplicas por día",
        },
    );
    if let Some(p) = om.p {
        g.funcion(T_MIN_AJUSTE, 365.0, |t| om.k / t.powf(p), NARANJA);
        g.etiqueta(20.0, om.k / 20f64.powf(p), &format!("p = {p:.2}"));
    }
    g.puntos(&om.excluidos, TEXTO_2);
    g.puntos(&om.usados, AZUL);
    g.tooltip(&todos, |t, r| format!("día {t:.2}: {r:.1} réplicas/día"));
}
