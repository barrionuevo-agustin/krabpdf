# Reproducir el benchmark del Specimen Book

La suite mide los seis documentos del catálogo. La compilación de Astro exporta el HTML, CSS y las fuentes embebidas de la vista impresa en español. El informe guarda el SHA-256 de cada archivo.

El ejemplo mide la beta actual. Para reproducir la medición publicada, usá el checkout de `v0.1.0-alpha.6` y pasá `--version 0.1.0-alpha.6`.

```bash
npm --prefix site ci
npm --prefix site run build
docker build --platform linux/amd64 -t krabpdf-specimen-benchmark -f benchmarks/Dockerfile .
```

La imagen parte de Gotenberg 9.17.0 slim y prepara los siete motores en el mismo entorno Debian. Compila el CLI y el servidor de KrabPdf con Rust 1.101.0 a partir del checkout. Gotenberg convierte por `/forms/convert/html` y PdfPecker usa su herramienta oficial para .NET 10. Ajustá `0-3` a cuatro CPU lógicas disponibles en Docker y `--version` a la compilación que estés midiendo.

```bash
docker run --rm --init --network none --cpuset-cpus 0-3 --shm-size 512m \
  --tmpfs /tmp:rw,size=512m \
  --mount "type=bind,source=$PWD/benchmarks,target=/repo/benchmarks,readonly" \
  --mount "type=bind,source=$PWD/site/dist/specimen-source,target=/specimen-source,readonly" \
  --mount "type=bind,source=$PWD/benchmarks/results,target=/results" \
  krabpdf-specimen-benchmark \
  --krabpdf /usr/local/bin/krabpdf \
  --server /usr/local/bin/krabpdf-server \
  --version 0.1.0-beta.1 \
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

La comparación de la portada usa `results/specimens-linux.json`. Conservá ahí solo la última corrida completa. Usá otra ruta de salida si limitás la ejecución a la comprobación previa con `--preflight` o a un solo documento con `--specimen`. [Metodología](../docs/guides/rendimiento.md)
