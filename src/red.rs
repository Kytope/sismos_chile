//! Descargas que no congelan la ventana, en escritorio y en el navegador.

use nucleo::datos::{self, Sismo};
use nucleo::relieve::Relieve;

/// GET asíncrono. En la web, macroquad usa el `fetch` del navegador.
#[cfg(target_arch = "wasm32")]
pub async fn obtener(url: String) -> Result<Vec<u8>, String> {
    macroquad::file::load_file(&url).await.map_err(|_| "sin respuesta del servidor".into())
}

/// En escritorio la descarga corre en otro hilo y el resultado vuelve por un canal;
/// mientras no llega, cedemos el control cuadro a cuadro.
#[cfg(not(target_arch = "wasm32"))]
pub async fn obtener(url: String) -> Result<Vec<u8>, String> {
    use std::sync::mpsc::{self, TryRecvError};
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(nucleo::descarga::obtener(&url));
    });
    loop {
        match rx.try_recv() {
            Ok(resultado) => return resultado,
            Err(TryRecvError::Empty) => macroquad::window::next_frame().await,
            Err(TryRecvError::Disconnected) => return Err("el hilo terminó sin respuesta".into()),
        }
    }
}

const CATALOGO: &str = "datos/sismos.csv";
const RELIEVE: &str = "datos/relieve.asc";

/// En la web los datos vienen publicados junto a la página (los deja ahí GitHub Actions).
/// En escritorio están en el repo; si faltan, se descargan.
pub async fn cargar_catalogo() -> Result<Vec<Sismo>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    if !std::path::Path::new(CATALOGO).exists() {
        let sismos = nucleo::descarga::catalogo_completo().map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        datos::escribir_csv(&sismos, &mut bytes).map_err(|e| e.to_string())?;
        guardar(CATALOGO, &bytes)?;
    }
    let bytes = leer(CATALOGO).await?;
    datos::leer_csv(&bytes[..]).map_err(|e| e.to_string())
}

pub async fn cargar_relieve() -> Result<Relieve, String> {
    #[cfg(not(target_arch = "wasm32"))]
    if !std::path::Path::new(RELIEVE).exists() {
        println!("Descargando relieve (GMRT)...");
        guardar(RELIEVE, &nucleo::descarga::obtener(nucleo::relieve::URL)?)?;
    }
    let bytes = leer(RELIEVE).await?;
    Relieve::parsear(&String::from_utf8_lossy(&bytes)).map_err(|e| e.to_string())
}

/// Un archivo local en escritorio, una descarga relativa a la página en la web.
async fn leer(ruta: &str) -> Result<Vec<u8>, String> {
    macroquad::file::load_file(ruta).await.map_err(|e| format!("{ruta}: {e}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn guardar(ruta: &str, bytes: &[u8]) -> Result<(), String> {
    std::fs::create_dir_all("datos").and_then(|()| std::fs::write(ruta, bytes)).map_err(|e| e.to_string())
}
