//! Sismogramas reales desde EarthScope (servicios FDSN).
//!
//! 1. `fdsnws/station`: estaciones cercanas al epicentro con canal BHZ (vertical).
//! 2. `fdsnws/dataselect`: la señal en formato binario miniSEED.
//! 3. Decodificamos miniSEED (ver `miniseed`) y filtramos 1–8 Hz (ver `filtro`).
//!
//! Este módulo no sabe cómo se descarga: recibe una función `obtener(url)`. El visor
//! usa hilos en escritorio y `fetch` en el navegador, con este mismo código.

use crate::deteccion::{Deteccion, detectar_p};
use crate::ondas::{VP, VS, distancia_hipocentral};
use crate::{filtro, geo, miniseed, tiempo};

pub const ANTES: f64 = 30.0; // s antes del origen
pub const DESPUES: f64 = 270.0; // s después del origen
const SERVICIO: &str = "https://service.earthscope.org/fdsnws";
const ESTACIONES_A_PROBAR: usize = 6;
/// Ninguna onda P viaja más rápido que esto en la corteza y el manto superior (km/s).
const VP_MAXIMA: f64 = 8.5;
/// Holgura (s) por el error en la hora de origen del catálogo.
const HOLGURA: f64 = 2.0;

/// Origen de un sismo: dónde y cuándo empezó la ruptura.
#[derive(Clone, Copy)]
pub struct Origen {
    pub t: f64, // segundos Unix
    pub lat: f64,
    pub lon: f64,
    pub prof: f64, // km
}

pub struct Sismograma {
    pub estacion: String,
    pub dist_km: f64,
    /// Primera muestra, en segundos desde el origen del sismo.
    pub t0: f64,
    pub dt: f64,
    /// Amplitud normalizada a -1..1
    pub muestras: Vec<f32>,
    /// Llegadas predichas por el modelo de velocidad constante (s desde el origen).
    pub tp: f64,
    pub ts: f64,
    /// Llegada de la onda P medida en la señal, si se distingue del ruido.
    pub p_detectada: Option<Deteccion>,
}

#[derive(Debug, PartialEq)]
struct Estacion {
    red: String,
    codigo: String,
    loc: String,
    dist_km: f64,
}

/// Busca la estación más cercana que tenga datos y devuelve su señal filtrada.
pub async fn descargar(
    o: Origen,
    obtener: impl AsyncFn(String) -> Result<Vec<u8>, String>,
) -> Result<Sismograma, String> {
    let ini = tiempo::formatear(o.t - ANTES);
    let fin = tiempo::formatear(o.t + DESPUES);
    let url = format!(
        "{SERVICIO}/station/1/query?network=C1,C,IU,GT,II&channel=BHZ\
         &latitude={}&longitude={}&maxradius=6&starttime={ini}&endtime={fin}\
         &level=channel&format=text",
        o.lat, o.lon
    );
    let texto = obtener(url).await.map_err(|e| format!("no se pudo consultar estaciones ({e})"))?;
    let estaciones = leer_estaciones(&String::from_utf8_lossy(&texto), &o);

    for e in estaciones.iter().take(ESTACIONES_A_PROBAR) {
        let loc = if e.loc.is_empty() { "--" } else { &e.loc };
        let url = format!(
            "{SERVICIO}/dataselect/1/query?net={}&sta={}&loc={loc}&cha=BHZ&start={ini}&end={fin}",
            e.red, e.codigo
        );
        let Ok(bytes) = obtener(url).await else { continue };
        // Sin datos, con huecos o en un formato raro: probamos la siguiente.
        if let Ok(s) = construir(&bytes, e, o.t) {
            return Ok(s);
        }
    }
    Err(format!("ninguna de {} estaciones cercanas tenía datos", estaciones.len().min(ESTACIONES_A_PROBAR)))
}

/// Formato: Red|Estación|Loc|Canal|Lat|Lon|... Una por estación, de más cerca a más lejos.
fn leer_estaciones(texto: &str, o: &Origen) -> Vec<Estacion> {
    let hipo = geo::a_km(o.lat, o.lon, o.prof);
    let mut v: Vec<Estacion> = texto
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let c: Vec<&str> = l.split('|').collect();
            let (lat, lon) = (c.get(4)?.parse().ok()?, c.get(5)?.parse().ok()?);
            Some(Estacion {
                red: c[0].into(),
                codigo: c[1].into(),
                loc: c[2].into(),
                dist_km: distancia_hipocentral(&hipo, lat, lon),
            })
        })
        .collect();
    v.sort_by(|a, b| a.dist_km.total_cmp(&b.dist_km));
    v.dedup_by(|a, b| a.red == b.red && a.codigo == b.codigo);
    v
}

fn construir(bytes: &[u8], e: &Estacion, t_origen: f64) -> Result<Sismograma, String> {
    let traza = miniseed::leer(bytes)?;
    if traza.muestras.len() < 200 || !traza.tasa.is_finite() || traza.tasa <= 0.0 {
        return Err("señal demasiado corta".into());
    }
    let (t0, dt) = (traza.inicio - t_origen, 1.0 / traza.tasa);
    let muestras = filtro::filtrar(&traza.muestras, traza.tasa);
    let (tp, ts) = (e.dist_km / VP, e.dist_km / VS);
    let ventana = ((e.dist_km / VP_MAXIMA - HOLGURA).max(0.0), ts);
    Ok(Sismograma {
        estacion: format!("{}.{} BHZ", e.red, e.codigo),
        dist_km: e.dist_km,
        t0,
        dt,
        p_detectada: detectar_p(&muestras, t0, dt, ventana),
        muestras,
        tp,
        ts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ILLAPEL: Origen = Origen { t: 0.0, lat: -31.57, lon: -71.67, prof: 22.4 };

    #[test]
    fn estaciones_por_distancia_y_sin_repetir() {
        let texto = "#Network|Station|Location|Channel|Latitude|Longitude\n\
                     C1|LEJOS||BHZ|-35.0|-71.0|\n\
                     C1|CERCA|10|BHZ|-31.6|-71.5|\n\
                     C1|CERCA|00|BHZ|-31.6|-71.5|\n\
                     línea rota";
        let codigos: Vec<String> = leer_estaciones(texto, &ILLAPEL).into_iter().map(|e| e.codigo).collect();
        assert_eq!(codigos, ["CERCA", "LEJOS"]);
    }
}
