#!/usr/bin/env bash
# Arma el sitio completo en `sitio/`. Lo usan GitHub Actions y las pruebas locales:
#   ./web/construir.sh && python -m http.server -d sitio
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --locked --target wasm32-unknown-unknown -p sismos_chile

rm -rf sitio
mkdir -p sitio/datos
cp web/index.html web/gl.js target/wasm32-unknown-unknown/release/sismos_chile.wasm sitio/
cp datos/sismos.csv datos/relieve.asc sitio/datos/
cp recursos/Inter-OFL.txt sitio/
echo "Sitio listo en sitio/"
