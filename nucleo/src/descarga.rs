//! Descargas bloqueantes con `ureq` (escritorio y CI).

use crate::datos::{self, Sismo};
use crate::sismograma::{self, Origen, Sismograma};
use crate::tiempo;
use std::error::Error;
use std::io::Read;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// GET que devuelve el cuerpo; reintenta si el servidor falla.
pub fn obtener(url: &str) -> Result<Vec<u8>, String> {
    let agente = ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).build();
    let mut error = String::new();
    for intento in 0..3 {
        if intento > 0 {
            std::thread::sleep(Duration::from_secs(2 << intento));
        }
        match agente.get(url).call() {
            Ok(r) => {
                let mut bytes = Vec::new();
                match r.into_reader().read_to_end(&mut bytes) {
                    Ok(_) => return Ok(bytes),
                    Err(e) => error = e.to_string(),
                }
            }
            // 4xx: la consulta no va a mejorar por repetirla (salvo 429, "muy seguido").
            Err(ureq::Error::Status(c, _)) if c < 500 && c != 429 => return Err(format!("HTTP {c}")),
            Err(ureq::Error::Status(c, _)) => error = format!("HTTP {c}"),
            Err(e) => error = e.to_string(),
        }
    }
    Err(error)
}

pub fn ahora() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// Descarga el catálogo desde el instante `desde` hasta hoy.
pub fn catalogo(desde: f64) -> Result<Vec<Sismo>, Box<dyn Error>> {
    // La API devuelve máx. 20 000 eventos por consulta: pedimos por bloques de 3 años.
    const BLOQUE: f64 = 3.0 * 365.25 * 86_400.0;
    let fin = ahora();
    let mut todos = Vec::new();
    let mut ini = desde;
    while ini < fin {
        let hasta = (ini + BLOQUE).min(fin);
        println!("Descargando {} a {}...", tiempo::fecha(ini), tiempo::fecha(hasta));
        todos.append(&mut datos::leer_csv(&obtener(&datos::url_consulta(ini, hasta))?[..])?);
        ini = hasta;
    }
    // Un sismo justo en el límite entre dos bloques vendría en ambos.
    todos.dedup();
    Ok(todos)
}

pub fn catalogo_completo() -> Result<Vec<Sismo>, Box<dyn Error>> {
    catalogo(tiempo::dias_desde_civil(datos::ANIO_INICIAL, 1, 1) as f64 * 86_400.0)
}

/// Versión bloqueante de `sismograma::descargar`.
pub fn sismograma(origen: Origen) -> Result<Sismograma, String> {
    // `obtener` bloquea y nunca queda pendiente: el futuro termina en la primera consulta,
    // así que no hace falta un runtime como tokio.
    let futuro = pin!(sismograma::descargar(origen, async |url: String| obtener(&url)));
    match futuro.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(r) => r,
        Poll::Pending => Err("la descarga quedó pendiente".into()),
    }
}
