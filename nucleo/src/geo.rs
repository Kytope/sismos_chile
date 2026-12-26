//! Conversión de coordenadas geográficas a kilómetros.

/// Punto de referencia (aprox. Santiago).
const LAT0: f64 = -33.0;
const LON0: f64 = -71.0;

/// Convierte (lat, lon, profundidad) a [este_km, norte_km, profundidad_km].
///
/// Aproximación plana ("equirectangular"): un grado de latitud mide ~110.57 km,
/// y uno de longitud ~111.32·cos(lat) km (se achica hacia los polos).
/// Suficiente para clustering a escala de Chile.
pub fn a_km(lat: f64, lon: f64, profundidad: f64) -> [f64; 3] {
    let este = (lon - LON0) * 111.32 * lat.to_radians().cos();
    let norte = (lat - LAT0) * 110.57;
    [este, norte, profundidad]
}
