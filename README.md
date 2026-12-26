# Sismos de Chile en 3D

Más de 22.000 sismos de magnitud 4 o más, desde el año 2000, en un visor 3D escrito en Rust.
Corre como aplicación de escritorio y en el navegador con WebAssembly.

**[Ver la demo](https://kytope.github.io/sismos_chile/)** (funciona también en el teléfono)

![Al elegir un sismo se animan sus ondas y se descarga su sismograma real](docs/demo.gif)

## Qué se puede hacer

- **Tocar un sismo** para ver avanzar sus ondas P y S y descargar el sismograma real de la estación más cercana.
- **Agrupar los sismos** con K-means, DBSCAN o ST-DBSCAN. Este último encuentra por sí solo las secuencias de
  Maule 2010, Illapel 2015 e Iquique 2014.
- **Recorrer el tiempo** y ver aparecer los sismos día a día.
- **Ver la placa de Nazca** ajustada a partir de la profundidad de los sismos.
- **Revisar las leyes de la sismología**: Gutenberg-Richter (frecuencia según magnitud) y Omori (réplicas en el tiempo).

## ¿Qué tan bueno es el modelo de ondas?

El visor predice la llegada de la onda P con una velocidad constante de 6,8 km/s. Para medir cuánto se equivoca, un
detector (STA/LTA más AIC) busca la llegada real en los sismogramas. El detector se ajustó con unos sismos y se midió
con otros:

| Distancia al sismo | Sismos | Error absoluto mediano | Dentro de ±2 s |
|---|---|---|---|
| Menos de 100 km | 13 | 1,1 s | 84 % |
| 100 km o más | 34 | 2,2 s | 47 % |
| Todos | 47 | 1,5 s | 57 % |

El modelo sirve cerca del sismo y empeora con la distancia. Es lo esperable: las ondas que llegan más lejos viajan por
zonas profundas, donde la velocidad es otra. La muestra es pequeña (M5,5 o más, 2013–2024) y el error incluye también
el del detector y el de la ubicación del sismo. Se repite con `cargo run --release -p nucleo --bin evaluar_p`.

## Cómo está hecho

```
nucleo/     datos y cálculo, sin nada de dibujo
src/        visor 3D (macroquad), el mismo para escritorio y web
web/        página y script que arma el sitio
```

- **Un solo núcleo.** El visor, la web y la actualización diaria usan el mismo código. La descarga del sismograma
  recibe como parámetro la función que hace la petición: hilos en escritorio, el navegador en la web.
- **Algoritmos escritos a mano**: clustering con índice espacial, regresión por núcleo para la placa, línea de costa con
  *marching squares* y lector de miniSEED con compresión Steim. Este último se contrasta en los tests con la
  biblioteca oficial.
- **Datos validados.** Cada día GitHub Actions descarga los sismos nuevos y las correcciones del USGS, y revisa fechas,
  rangos y duplicados. Si algo falla, el sitio anterior sigue en línea.

## Usarlo en tu computador

Necesitas [Rust](https://rustup.rs).

```bash
cargo run --release                               # visor de escritorio
cargo run --release -p nucleo --bin actualizar    # traer los sismos nuevos
cargo test --workspace                            # tests, sin red
```

Versión web (requiere `rustup target add wasm32-unknown-unknown`):

```bash
bash web/construir.sh
python -m http.server -d sitio
```

## Limitaciones

- Bajo M4,3 el catálogo parece incompleto.
- Cerca del 15 % de los sismos tiene una profundidad de exactamente 10, 33 o 35 km. Suele ser un valor asignado por
  defecto, no medido, y afecta al clustering y a la forma de la placa.
- Esto describe sismos pasados: no los predice.

## Fuentes

Sismos: [USGS](https://earthquake.usgs.gov). Sismogramas: [EarthScope](https://www.earthscope.org), con redes chilenas
(C, C1) y globales. Relieve: [GMRT](https://www.gmrt.org). Tipografía: Inter (licencia OFL).
