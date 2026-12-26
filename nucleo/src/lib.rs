//! Núcleo de cálculo: datos, clustering, estadística y señales sísmicas.
//!
//! No depende de macroquad ni dibuja nada. Así el mismo código corre en el visor
//! de escritorio, en el navegador (WASM) y en los comandos que usa GitHub Actions.

pub mod clustering;
pub mod datos;
pub mod deteccion;
pub mod filtro;
pub mod geo;
pub mod leyes;
pub mod lugares;
pub mod miniseed;
pub mod ondas;
pub mod placa;
pub mod relieve;
pub mod sismograma;
pub mod tiempo;

/// Descargas bloqueantes: solo en escritorio y en CI.
#[cfg(not(target_arch = "wasm32"))]
pub mod descarga;
