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

The benchmark used the same six Specimen Book HTML documents on Debian 13 x64 with four assigned logical CPUs. The reported results combine 294 trials and 50,709 validated PDFs. The financial report was rerun with the local KrabPdf `0.1.0-alpha.3+ligatures` build. The other specimens use the published `0.1.0-alpha.3` build.

Each listed competitor passed all six documents in its benchmark mode. The tables compare documents where KrabPdf also passed at four concurrent conversions. Each cell shows **PDF/s / p95 (ms) / peak RSS (MiB)**.

### New process per PDF

| Specimen | KrabPdf 0.1.0-alpha.3 | Chromium 156.0.8078.159 | PdfPecker 1.26.1 (.NET 10) |
| --- | ---: | ---: | ---: |
| Editorial invoice | 143.92 / 33.35 / 79.45 | 12.54 / 383.25 / 2,079.88 | 10.67 / 404.38 / 242.76 |
| Financial report | 91.39 / 55.21 / 76.84 | 9.74 / 475.91 / 2,034.54 | 7.70 / 682.81 / 239.73 |
| Shipping label | 96.58 / 47.96 / 80.71 | 12.56 / 373.57 / 2,083.95 | 11.47 / 387.46 / 238.48 |
| Technical datasheet | 110.02 / 37.48 / 88.86 | 11.83 / 400.23 / 2,073.56 | 10.34 / 414.09 / 243.51 |
| Project plan | 141.42 / 31.44 / 76.38 | 12.54 / 370.33 / 2,065.61 | 11.82 / 377.08 / 239.08 |
| Certificate | 154.09 / 29.91 / 78.21 | 11.86 / 369.83 / 2,069.63 | 11.20 / 396.71 / 243.32 |

### Resident process

| Specimen | KrabPdf 0.1.0-alpha.3 | Chromium 156.0.8078.159 | Gotenberg 9.17.0 slim |
| --- | ---: | ---: | ---: |
| Editorial invoice | 603.48 / 9.78 / 49.35 | 111.27 / 49.84 / 1,009.09 | 207.50 / 24.31 / 110.86 |
| Financial report | 505.19 / 11.61 / 49.04 | 105.63 / 55.88 / 995.96 | 185.33 / 28.23 / 105.30 |
| Shipping label | 649.29 / 9.20 / 43.14 | 160.65 / 32.25 / 1,036.97 | 289.75 / 17.82 / 97.76 |
| Technical datasheet | 549.08 / 10.77 / 44.48 | 106.62 / 51.85 / 994.99 | 229.11 / 21.69 / 102.80 |
| Project plan | 671.12 / 9.16 / 46.29 | 136.14 / 39.99 / 1,106.29 | 301.96 / 16.89 / 94.59 |
| Certificate | 568.59 / 10.23 / 46.43 | 83.73 / 64.90 / 947.00 | 239.58 / 20.79 / 103.98 |

[Interactive comparison and Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#rendimiento) · [Method](docs/guides/en/rendimiento.md) · [Trial data](benchmarks/results/specimens-linux.json) · [Reproduce the benchmark](benchmarks/README.md)
