# <picture><source media="(prefers-color-scheme: dark)" srcset="site/public/brand/krabpdf-symbol-dark.svg"><img src="site/public/brand/krabpdf-symbol.svg" width="42" height="42" alt=""></picture> KrabPdf

An open-source Rust engine for rendering HTML and CSS to PDF without Chromium. The CLI, .NET bindings, and REST/gRPC server share the renderer.

[Documentation website](https://barrionuevo-agustin.github.io/krabpdf/) · [GitHub releases](https://github.com/barrionuevo-agustin/krabpdf/releases)

With Rust 1.101 or later, pass a UTF-8 HTML file to the CLI.

```shell
cargo run --locked -- render document.html document.pdf
```

- [NuGet and .NET](docs/guides/en/dotnet.md)
- [Command-line usage](docs/guides/en/cli.md)
- [REST and gRPC server](docs/guides/en/server.md)
- [HTML and CSS compatibility](docs/guides/en/compatibility.md)

## Specimen Book benchmarks

The current comparison uses the six HTML documents from the Specimen Book, with the same input bytes on Debian 12 x64 and four assigned logical CPUs. These results use four simultaneous conversions with a new process per PDF.

Each cell shows **PDF/s / p95 in ms / peak RSS in MiB**.

| Specimen | KrabPdf 0.1.0-alpha.3 | Chromium 156.0.8078.159 | WeasyPrint 57.2 |
| --- | ---: | ---: | ---: |
| [Editorial invoice](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/factura.html) | 205.39 / 27.05 / 45.68 | 11.03 / 416.78 / 2,150.77 | 6.98 / 611.19 / 239.68 |
| [Financial report](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/informe.html) | 174.20 / 30.46 / 58.61 | 10.77 / 452.74 / 2,172.30 | 6.60 / 703.06 / 247.14 |
| [Shipping label](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/etiqueta.html) | 168.91 / 33.50 / 33.81 | 10.82 / 410.36 / 2,139.90 | 7.08 / 661.23 / 243.50 |
| [Technical datasheet](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/ficha.html) | 177.25 / 28.73 / 38.94 | 10.79 / 404.18 / 2,158.20 | 6.91 / 648.62 / 266.59 |
| [Project plan](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/proyecto.html) | 211.65 / 24.33 / 44.08 | 11.06 / 406.51 / 2,127.14 | 6.51 / 659.36 / 247.92 |
| [Certificate](https://barrionuevo-agustin.github.io/krabpdf/specimen-source/certificado.html) | 215.87 / 22.05 / 35.20 | 11.27 / 434.37 / 2,135.28 | 6.32 / 733.21 / 249.57 |

The resident-process suite also measures KrabPdf REST and Chromium CDP at one and four concurrent jobs. Across both modes, 180 trials produced 32,662 validated PDFs. The tested wkhtmltopdf 0.12.6 build returned one-page PDFs that failed the extractable-text check, so the suite records its validation results without speed or memory figures.

[Interactive comparison and Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#rendimiento) · [Method](docs/guides/en/rendimiento.md) · [Trial data](benchmarks/results/specimens-linux.json) · [Reproduce the benchmark](benchmarks/README.md)
