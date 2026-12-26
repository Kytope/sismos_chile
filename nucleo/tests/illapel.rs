//! Prueba de punta a punta, sin red, con un minuto de señal real del terremoto de
//! Illapel (M8.3, 2015) en la estación C1.CO02, a unos 79 km del hipocentro.

use nucleo::{deteccion, filtro, miniseed, tiempo};

const SENAL: &[u8] = include_bytes!("datos/illapel_2015.mseed");

/// Los valores esperados vienen de libmseed, la biblioteca oficial de EarthScope.
#[test]
fn steim2_coincide_con_la_biblioteca_oficial() {
    let t = miniseed::leer(SENAL).unwrap();
    assert_eq!(t.tasa, 40.0);
    assert_eq!(tiempo::formatear(t.inicio), "2015-09-16T22:54:02");
    assert_eq!(t.muestras.len(), 2401);
    assert_eq!(t.muestras[..4], [68, 44, 64, 74]);
    assert_eq!(t.muestras[2398..], [4_740_603, 6_896_793, 8_666_617]);
    assert_eq!(t.muestras.iter().map(|&v| v as i64).sum::<i64>(), 1_012_331_718);
}

#[test]
fn detecta_la_onda_p_de_illapel() {
    let t = miniseed::leer(SENAL).unwrap();
    let origen = tiempo::parsear("2015-09-16T22:54:32.860Z").unwrap();
    let senal = filtro::filtrar(&t.muestras, t.tasa);
    let p = deteccion::detectar_p(&senal, t.inicio - origen, 1.0 / t.tasa, (7.0, 20.0)).unwrap();
    // En la señal cruda el salto se ve a simple vista poco después de los 13 s.
    assert!((12.8..13.8).contains(&p.t), "P detectada a los {:.1} s", p.t);
}

#[test]
fn rechaza_archivos_danados_sin_caerse() {
    assert!(miniseed::leer(&[]).is_err());
    assert!(miniseed::leer(&[0; 600]).is_err());
    let mut roto = SENAL.to_vec();
    roto[200] ^= 0xff; // un byte cambiado: lo delata la verificación de Steim
    assert!(miniseed::leer(&roto).is_err());
    let con_hueco = [&SENAL[..512], &SENAL[1024..]].concat();
    assert!(miniseed::leer(&con_hueco).is_err());
}
