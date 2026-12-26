//! Catálogo de sismos: lectura, escritura, validación y actualización.
//! No toca la red ni el disco: recibe y entrega bytes.

use crate::tiempo;
use serde::{Deserialize, Serialize};
use std::error::Error;

/// Primer año del catálogo.
pub const ANIO_INICIAL: i64 = 2000;
pub const MAG_MINIMA: f64 = 4.0;
const LAT: (f64, f64) = (-56.0, -17.0);
const LON: (f64, f64) = (-80.0, -64.0);

/// Un sismo. Los nombres de los campos coinciden con las columnas del CSV
/// del USGS; serde ignora automáticamente las columnas que no declaramos.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Sismo {
    pub time: String,
    pub latitude: f64,
    pub longitude: f64,
    pub depth: f64,       // km
    pub mag: Option<f64>, // Option: algunos registros vienen sin magnitud
}

pub fn leer_csv(lector: impl std::io::Read) -> Result<Vec<Sismo>, Box<dyn Error>> {
    let mut rdr = csv::Reader::from_reader(lector);
    // `collect` sobre un iterador de Result -> Result<Vec<_>, _>: se detiene en el primer error.
    let sismos = rdr.deserialize().collect::<Result<Vec<Sismo>, _>>()?;
    Ok(sismos)
}

pub fn escribir_csv(sismos: &[Sismo], salida: impl std::io::Write) -> Result<(), Box<dyn Error>> {
    let mut w = csv::Writer::from_writer(salida);
    for s in sismos {
        w.serialize(s)?;
    }
    w.flush()?;
    Ok(())
}

/// Consulta a la API del USGS por los sismos entre dos instantes (segundos Unix).
pub fn url_consulta(desde: f64, hasta: f64) -> String {
    format!(
        "https://earthquake.usgs.gov/fdsnws/event/1/query?format=csv\
         &starttime={}&endtime={}\
         &minlatitude={}&maxlatitude={}&minlongitude={}&maxlongitude={}\
         &minmagnitude={MAG_MINIMA}&orderby=time-asc",
        tiempo::formatear(desde),
        tiempo::formatear(hasta),
        LAT.0,
        LAT.1,
        LON.0,
        LON.1
    )
}

/// Reemplaza todo lo posterior a `desde` por lo recién descargado. Se reemplaza en
/// vez de agregar porque el USGS corrige (o elimina) sismos semanas después.
pub fn fusionar(viejos: Vec<Sismo>, nuevos: Vec<Sismo>, desde: f64) -> Vec<Sismo> {
    let segundos = |s: &Sismo| tiempo::parsear(&s.time).unwrap_or(f64::MAX);
    let mut v: Vec<Sismo> = viejos.into_iter().filter(|s| segundos(s) < desde).collect();
    v.extend(nuevos.into_iter().filter(|s| segundos(s) >= desde));
    v
}

/// Revisa el catálogo antes de publicarlo. Un error aquí detiene el despliegue
/// y deja en línea la versión anterior.
pub fn validar(sismos: &[Sismo], minimo: usize) -> Result<(), String> {
    if sismos.len() < minimo {
        return Err(format!("hay {} sismos, se esperaban al menos {minimo}", sismos.len()));
    }
    let mut previo = f64::MIN;
    for (i, s) in sismos.iter().enumerate() {
        let falla = |que: &str| Err(format!("fila {}: {que}: {s:?}", i + 2));
        let Some(t) = tiempo::parsear(&s.time) else {
            return falla("fecha inválida");
        };
        if t < previo {
            return falla("fuera de orden");
        }
        previo = t;
        if !(LAT.0..=LAT.1).contains(&s.latitude) || !(LON.0..=LON.1).contains(&s.longitude) {
            return falla("fuera de la zona");
        }
        // Profundidades levemente negativas son válidas: sobre el nivel del mar.
        if !(-10.0..=800.0).contains(&s.depth) {
            return falla("profundidad imposible");
        }
        if s.mag.is_some_and(|m| !(MAG_MINIMA..=10.0).contains(&m)) {
            return falla("magnitud imposible");
        }
    }
    if let Some(par) = sismos.windows(2).find(|p| p[0] == p[1]) {
        return Err(format!("sismo repetido: {:?}", par[0]));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sismo(time: &str, mag: f64) -> Sismo {
        Sismo { time: time.into(), latitude: -33.0, longitude: -71.0, depth: 30.0, mag: Some(mag) }
    }

    #[test]
    fn el_catalogo_del_repo_es_valido() {
        let csv = include_bytes!("../../datos/sismos.csv");
        validar(&leer_csv(&csv[..]).unwrap(), 20_000).unwrap();
    }

    #[test]
    fn csv_ida_y_vuelta() {
        let v = vec![sismo("2020-01-01T00:00:00.000Z", 5.1)];
        let mut bytes = Vec::new();
        escribir_csv(&v, &mut bytes).unwrap();
        assert_eq!(leer_csv(&bytes[..]).unwrap(), v);
    }

    #[test]
    fn validar_rechaza_datos_malos() {
        let bueno = sismo("2020-01-02T00:00:00Z", 5.0);
        assert!(validar(std::slice::from_ref(&bueno), 1).is_ok());
        assert!(validar(std::slice::from_ref(&bueno), 2).is_err()); // faltan sismos
        assert!(validar(&[bueno.clone(), bueno.clone()], 1).is_err()); // repetido
        assert!(validar(&[bueno.clone(), sismo("2020-01-01T00:00:00Z", 5.0)], 1).is_err()); // desorden
        assert!(validar(&[sismo("ayer", 5.0)], 1).is_err());
        assert!(validar(&[Sismo { latitude: 10.0, ..bueno }], 1).is_err());
    }

    #[test]
    fn fusionar_reemplaza_lo_reciente() {
        let viejos = vec![sismo("2020-01-01T00:00:00Z", 5.0), sismo("2020-03-01T00:00:00Z", 6.0)];
        let nuevos = vec![sismo("2020-03-01T00:00:00Z", 6.2), sismo("2020-04-01T00:00:00Z", 4.5)];
        let v = fusionar(viejos, nuevos, tiempo::parsear("2020-02-01T00:00:00Z").unwrap());
        let mags: Vec<f64> = v.iter().filter_map(|s| s.mag).collect();
        assert_eq!(mags, [5.0, 6.2, 4.5]); // la magnitud corregida reemplaza a la vieja
    }
}
