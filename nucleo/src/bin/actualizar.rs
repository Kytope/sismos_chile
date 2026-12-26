//! Actualiza `datos/sismos.csv` con los sismos nuevos: `cargo run -p nucleo --bin actualizar`
//!
//! Vuelve a pedir los últimos meses (el USGS corrige sismos recientes), valida el
//! resultado y recién entonces reemplaza el archivo. Con `--todo` descarga desde el 2000.

use nucleo::{datos, descarga, tiempo};
use std::error::Error;

const ARCHIVO: &str = "datos/sismos.csv";
/// Días previos al último sismo que se vuelven a descargar.
const TRASLAPE_DIAS: f64 = 90.0;

fn main() -> Result<(), Box<dyn Error>> {
    let todo = std::env::args().any(|a| a == "--todo");
    let viejos = match std::fs::File::open(ARCHIVO) {
        Ok(f) => datos::leer_csv(f)?,
        Err(_) => Vec::new(),
    };
    let antes = viejos.len();
    let ultimo = viejos.last().and_then(|s| tiempo::parsear(&s.time));

    let sismos = match ultimo {
        Some(t) if !todo => {
            let desde = t - TRASLAPE_DIAS * 86_400.0;
            datos::fusionar(viejos, descarga::catalogo(desde)?, desde)
        }
        _ => descarga::catalogo_completo()?,
    };

    // Las correcciones quitan algún sismo, pero perder más del 1 % es señal de un error.
    datos::validar(&sismos, antes - antes / 100)?;
    let temporal = format!("{ARCHIVO}.tmp");
    datos::escribir_csv(&sismos, std::fs::File::create(&temporal)?)?;
    std::fs::rename(&temporal, ARCHIVO)?;

    let hasta = sismos.last().map_or("-", |s| &s.time);
    println!("{} sismos ({:+}), el último: {hasta}", sismos.len(), sismos.len() as i64 - antes as i64);
    Ok(())
}
