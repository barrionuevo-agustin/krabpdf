# Reproducir el benchmark del Specimen Book

La suite mide los seis documentos del catálogo. La compilación de Astro exporta el HTML, CSS y las fuentes embebidas de la vista impresa en español. El informe guarda el SHA-256 de cada archivo.

```bash
npm --prefix site ci
npm --prefix site run build
docker build --platform linux/amd64 -t krabpdf-specimen-benchmark -f benchmarks/Dockerfile benchmarks
```

La imagen parte de Gotenberg 9.17.0 slim y prepara los siete motores en el mismo entorno Debian. Gotenberg convierte por `/forms/convert/html` y PdfPecker usa su herramienta oficial para .NET 10. Ajustá `0-3` a cuatro CPU lógicas disponibles en Docker.

```bash
docker run --rm --init --network none --cpuset-cpus 0-3 --shm-size 512m \
  --tmpfs /tmp:rw,size=512m \
  --mount "type=bind,source=$PWD/benchmarks,target=/repo/benchmarks,readonly" \
  --mount "type=bind,source=$PWD/site/dist/specimen-source,target=/specimen-source,readonly" \
  --mount "type=bind,source=$PWD/benchmarks/results,target=/results" \
  krabpdf-specimen-benchmark \
  --krabpdf /usr/local/bin/krabpdf \
  --server /usr/local/bin/krabpdf-server \
  --version 0.1.0-alpha.3 \
  --chromium /usr/bin/chromium-headless-shell \
  --weasyprint /usr/bin/weasyprint \
  --sghtmltopdf /usr/local/bin/sghtmltopdf \
  --html2pdf /usr/local/bin/htmltopdf \
  --html2pdf-server /usr/local/bin/htmltopdf-server \
  --html2pdf-revision e7606564d9a0a24e4f55e07cf0ab642bd62c04a5 \
  --pdfpecker /usr/local/bin/pdfpecker \
  --gotenberg /usr/bin/gotenberg \
  --source /specimen-source \
  --work /dev/shm/specimens \
  --output /results/specimens-linux.json
```

Agregá `--preflight` y elegí otra ruta de salida para revisar la paginación, el tamaño, el texto y el código de barras antes de medir. [Metodología](../docs/guides/rendimiento.md)

Para medir solo el informe financiero, agregá `--specimen informe` y guardá el resultado en otro JSON. La repetición con el arreglo de ligaduras usó los binarios Linux amd64 compilados con `cargo +1.101.0 build --release --locked -p krabpdf -p krabpdf-server`. Montá el directorio de esos binarios en el contenedor y pasá sus rutas en `--krabpdf` y `--server`. La corrida registra esa compilación como `0.1.0-alpha.3+ligatures` en `--version`.
