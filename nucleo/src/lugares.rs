//! Lugares de referencia: ciudades y volcanes activos.

pub struct Lugar {
    pub nombre: &'static str,
    pub lat: f64,
    pub lon: f64,
}

const fn l(nombre: &'static str, lat: f64, lon: f64) -> Lugar {
    Lugar { nombre, lat, lon }
}

/// En orden de prioridad: si dos nombres se enciman en pantalla, queda el primero.
pub const CIUDADES: &[Lugar] = &[
    l("Santiago", -33.45, -70.67),
    l("Concepción", -36.83, -73.05),
    l("Valparaíso", -33.05, -71.62),
    l("La Serena", -29.90, -71.25),
    l("Antofagasta", -23.65, -70.40),
    l("Temuco", -38.74, -72.60),
    l("Iquique", -20.21, -70.15),
    l("Puerto Montt", -41.47, -72.94),
    l("Arica", -18.48, -70.31),
    l("Rancagua", -34.17, -70.74),
    l("Talca", -35.43, -71.66),
    l("Calama", -22.46, -68.93),
    l("Copiapó", -27.37, -70.33),
    l("Valdivia", -39.81, -73.25),
    l("Punta Arenas", -53.16, -70.91),
    l("Coyhaique", -45.57, -72.07),
    l("Constitución", -35.33, -72.41),
    l("Illapel", -31.63, -71.17),
];

/// Volcanes activos (coordenadas aproximadas).
pub const VOLCANES: &[Lugar] = &[
    l("Parinacota", -18.17, -69.15),
    l("Isluga", -19.15, -68.83),
    l("Láscar", -23.37, -67.73),
    l("Lastarria", -25.17, -68.50),
    l("Tupungatito", -33.40, -69.80),
    l("San José", -33.78, -69.90),
    l("Planchón-Peteroa", -35.24, -70.57),
    l("Descabezado Grande", -35.58, -70.75),
    l("Nevados de Chillán", -36.86, -71.38),
    l("Antuco", -37.41, -71.35),
    l("Copahue", -37.86, -71.17),
    l("Lonquimay", -38.38, -71.59),
    l("Llaima", -38.69, -71.73),
    l("Villarrica", -39.42, -71.93),
    l("Mocho-Choshuenco", -39.93, -72.03),
    l("Puyehue-Cordón Caulle", -40.59, -72.12),
    l("Osorno", -41.10, -72.49),
    l("Calbuco", -41.33, -72.62),
    l("Chaitén", -42.83, -72.65),
    l("Hudson", -45.90, -72.97),
    l("Lautaro", -49.02, -73.55),
];
