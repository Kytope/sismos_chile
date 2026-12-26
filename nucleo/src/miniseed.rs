//! Lector de miniSEED v2 con compresión Steim1/Steim2, escrito a mano.

use crate::tiempo;

pub struct Traza {
    pub inicio: f64, // segundos Unix
    pub tasa: f64,   // muestras por segundo
    pub muestras: Vec<i32>,
}

/// Lee registros miniSEED v2: cabecera fija de 48 bytes + blockettes + datos.
/// Todo en big-endian (byte más significativo primero).
pub fn leer(bytes: &[u8]) -> Result<Traza, String> {
    let mut traza: Option<Traza> = None;
    let mut off = 0;
    while off + 64 <= bytes.len() {
        let r = &bytes[off..];
        let u16be = |i: usize| u16::from_be_bytes([r[i], r[i + 1]]);

        let nsamp = u16be(30) as usize;
        let tasa = tasa_muestreo(u16be(32) as i16, u16be(34) as i16);
        let data_off = u16be(44) as usize;

        // Recorremos la cadena de blockettes buscando la 1000 (codificación + largo del registro).
        let (mut codificacion, mut largo) = (11u8, 512usize);
        let mut b = u16be(46) as usize;
        let mut saltos = 0;
        while b != 0 && b + 8 <= r.len() && saltos < 8 {
            if u16be(b) == 1000 {
                codificacion = r[b + 4];
                if r[b + 5] != 1 {
                    return Err("solo se soporta big-endian".into());
                }
                largo = 1usize.checked_shl(r[b + 6] as u32).ok_or("largo de registro inválido")?;
            }
            b = u16be(b + 2) as usize;
            saltos += 1;
        }
        if off + largo > bytes.len() || data_off >= largo {
            break;
        }
        let datos = &r[data_off..largo];
        let muestras = match codificacion {
            10 => steim(datos, nsamp, 1)?,
            11 => steim(datos, nsamp, 2)?,
            3 => datos.as_chunks().0.iter().take(nsamp).map(|c| i32::from_be_bytes(*c)).collect(),
            1 => datos.as_chunks().0.iter().take(nsamp).map(|c| i16::from_be_bytes(*c) as i32).collect(),
            e => return Err(format!("codificación {e} no soportada")),
        };

        let inicio = btime(&r[20..30]);
        match &mut traza {
            None => traza = Some(Traza { inicio, tasa, muestras }),
            Some(t) => {
                // Pegar registros con un hueco entre medio correría en el tiempo todo lo que sigue.
                let esperado = t.inicio + t.muestras.len() as f64 / t.tasa;
                if (inicio - esperado).abs() > 1.5 / t.tasa {
                    return Err("la señal tiene huecos".into());
                }
                t.muestras.extend(muestras);
            }
        }
        off += largo;
    }
    traza.filter(|t| !t.muestras.is_empty()).ok_or_else(|| "sin registros".into())
}

/// Fecha BTIME de 10 bytes: año, día del año, hora, min, seg, -, diezmilésimas.
fn btime(b: &[u8]) -> f64 {
    let anio = u16::from_be_bytes([b[0], b[1]]) as i64;
    let dia_anio = u16::from_be_bytes([b[2], b[3]]) as i64;
    let frac = u16::from_be_bytes([b[8], b[9]]) as f64 * 1e-4;
    let dias = tiempo::dias_desde_civil(anio, 1, 1) + dia_anio - 1;
    dias as f64 * 86_400.0 + b[4] as f64 * 3600.0 + b[5] as f64 * 60.0 + b[6] as f64 + frac
}

fn tasa_muestreo(factor: i16, mult: i16) -> f64 {
    let (f, m) = (factor as f64, mult as f64);
    match (factor > 0, mult > 0) {
        (true, true) => f * m,
        (true, false) => -f / m,
        (false, true) => -m / f,
        (false, false) => 1.0 / (f * m),
    }
}

/// Descompresión Steim: los datos son DIFERENCIAS entre muestras consecutivas,
/// empaquetadas en palabras de 32 bits con el mínimo de bits necesario.
/// Cada "marco" = 16 palabras; la palabra 0 dice (2 bits por palabra) cómo leer las otras 15.
fn steim(datos: &[u8], nsamp: usize, version: u8) -> Result<Vec<i32>, String> {
    if nsamp == 0 {
        return Ok(Vec::new());
    }
    let palabras: Vec<u32> = datos.as_chunks().0.iter().map(|c| u32::from_be_bytes(*c)).collect();
    let mut difs: Vec<i32> = Vec::with_capacity(nsamp + 8);
    let (mut x0, mut xn) = (0i32, 0i32);

    'marcos: for (f, marco) in palabras.as_chunks::<16>().0.iter().enumerate() {
        let control = marco[0];
        for (i, &w) in marco.iter().enumerate().skip(1) {
            // En el primer marco, las palabras 1 y 2 son la primera y la última muestra.
            if f == 0 && i == 1 {
                x0 = w as i32;
                continue;
            }
            if f == 0 && i == 2 {
                xn = w as i32;
                continue;
            }
            let codigo = (control >> (30 - 2 * i)) & 0b11;
            let dnib = w >> 30; // en Steim2, 2 bits extra dentro de la palabra
            match (version, codigo, dnib) {
                (_, 0, _) => {}
                (_, 1, _) => desempacar(w, 8, 4, &mut difs),
                (1, 2, _) => desempacar(w, 16, 2, &mut difs),
                (1, 3, _) => difs.push(w as i32),
                (2, 2, 1) => desempacar(w, 30, 1, &mut difs),
                (2, 2, 2) => desempacar(w, 15, 2, &mut difs),
                (2, 2, 3) => desempacar(w, 10, 3, &mut difs),
                (2, 3, 0) => desempacar(w, 6, 5, &mut difs),
                (2, 3, 1) => desempacar(w, 5, 6, &mut difs),
                (2, 3, 2) => desempacar(w, 4, 7, &mut difs),
                _ => return Err(format!("Steim{version}: código inválido {codigo}/{dnib}")),
            }
            if difs.len() >= nsamp {
                break 'marcos;
            }
        }
    }

    // Integramos: x[0] = x0, x[i] = x[i-1] + dif[i]. (dif[0] es respecto al registro anterior.)
    let mut muestras = Vec::with_capacity(nsamp);
    let mut x = x0;
    muestras.push(x);
    for d in difs.iter().skip(1).take(nsamp - 1) {
        x = x.wrapping_add(*d);
        muestras.push(x);
    }
    // Verificación incluida en el formato: la última muestra debe ser xn.
    if muestras.len() == nsamp && *muestras.last().unwrap() != xn {
        return Err("Steim: la verificación de la última muestra falló".into());
    }
    Ok(muestras)
}

/// Extrae `n` enteros con signo de `bits` bits cada uno, alineados a la derecha.
fn desempacar(w: u32, bits: u32, n: u32, salida: &mut Vec<i32>) {
    let mascara = (1u32 << bits) - 1;
    for k in 0..n {
        let v = (w >> (bits * (n - 1 - k))) & mascara;
        // Extensión de signo: corremos a la izquierda y volvemos con desplazamiento aritmético.
        salida.push(((v << (32 - bits)) as i32) >> (32 - bits));
    }
}
