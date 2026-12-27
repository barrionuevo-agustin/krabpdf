# Reproducir el benchmark del Specimen Book

La suite mide los seis documentos del catálogo. La compilación de Astro exporta el mismo HTML, CSS y fuentes embebidas que la vista impresa en español. Conservá el resultado en un directorio con espacio para los PDF y perfiles temporales. En la corrida publicada se usó `/dev/shm` para ese almacenamiento.

```bash
npm --prefix site ci
npm --prefix site run build
cargo +1.101.0 build --release --locked -p krabpdf -p krabpdf-server
python3 -m pip install -r benchmarks/requirements.txt
```

Instalá Chromium Headless Shell, WeasyPrint y wkhtmltopdf en el mismo entorno. Para repetir la asignación del ensayo, ajustá `0-3` a cuatro CPU lógicas disponibles. En Debian, la variante de wkhtmltopdf permite usar Qt sin pantalla.

```bash
QT_QPA_PLATFORM=offscreen taskset -c 0-3 python3 benchmarks/specimens.py \
  --krabpdf target/release/krabpdf \
  --server target/release/krabpdf-server \
  --chromium "$(command -v chromium-headless-shell)" \
  --weasyprint "$(command -v weasyprint)" \
  --wkhtmltopdf "$(command -v wkhtmltopdf)" \
  --version 0.1.0-alpha.3 \
  --source site/dist/specimen-source \
  --work /dev/shm/krab-specimen-benchmark \
  --output benchmarks/results/specimens-linux.json
```

Usá `--preflight` y una ruta de salida diferente para verificar la paginación, el tamaño, el texto y el código de barras antes de medir. [Metodología](../docs/guides/rendimiento.md)
