//! Fechas sin dependencias externas: "2015-09-16T22:54:32.530Z" <-> segundos Unix.

/// Días desde 1970-01-01 para una fecha gregoriana (algoritmo de Howard Hinnant).
pub fn dias_desde_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400; // año dentro de la era de 400 años
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverso de `dias_desde_civil`: (año, mes, día).
pub fn civil_desde_dias(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// "YYYY-MM-DDTHH:MM:SS(.fff)Z" -> segundos desde 1970.
pub fn parsear(s: &str) -> Option<f64> {
    let (fecha, hora) = s.trim_end_matches('Z').split_once('T')?;
    let mut f = fecha.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (f.next()??, f.next()??, f.next()??);
    let mut h = hora.split(':').map(|x| x.parse::<f64>().ok());
    let (hh, mm, ss) = (h.next()??, h.next()??, h.next()??);
    Some(dias_desde_civil(y, m as u32, d as u32) as f64 * 86_400.0 + hh * 3600.0 + mm * 60.0 + ss)
}

/// Segundos desde 1970 -> "YYYY-MM-DDTHH:MM:SS" (formato que piden las APIs FDSN).
pub fn formatear(t: f64) -> String {
    let s = t.floor() as i64;
    let (y, m, d) = civil_desde_dias(s.div_euclid(86_400));
    let r = s.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}", r / 3600, r % 3600 / 60, r % 60)
}

/// Solo la fecha: "YYYY-MM-DD".
pub fn fecha(t: f64) -> String {
    formatear(t)[..10].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoca_conocida() {
        assert_eq!(parsear("2000-01-01T00:00:00Z"), Some(946_684_800.0));
    }

    #[test]
    fn ida_y_vuelta() {
        for s in ["2010-02-27T06:34:11", "2015-09-16T22:54:32", "2024-02-29T23:59:59"] {
            assert_eq!(formatear(parsear(s).unwrap()), s);
        }
    }
}
