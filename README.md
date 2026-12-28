# <picture><source media="(prefers-color-scheme: dark)" srcset="site/public/brand/krabpdf-dark.svg"><img src="site/public/brand/krabpdf.svg" width="186" alt="KrabPdf"></picture>

An open-source Rust engine for rendering HTML and CSS to PDF without Chromium. The CLI, .NET bindings, and REST/gRPC server share the renderer.

[Documentation website](https://barrionuevo-agustin.github.io/krabpdf/) · [GitHub releases](https://github.com/barrionuevo-agustin/krabpdf/releases)

## Quick start

Download and extract the `v0.1.0-alpha.3` archive for your platform. You can run the included CLI without installing Rust.

- [Windows x64 (.zip)](https://github.com/barrionuevo-agustin/krabpdf/releases/download/v0.1.0-alpha.3/krabpdf-win-x64.zip)
- [Linux x64 (.tar.gz, verified on Ubuntu 24.04)](https://github.com/barrionuevo-agustin/krabpdf/releases/download/v0.1.0-alpha.3/krabpdf-linux-x64.tar.gz)

In the extracted folder, save this as `hello.html` in UTF-8.

```html
<!doctype html>
<meta charset="utf-8">
<title>Hello, KrabPdf</title>
<h1>Hello, KrabPdf</h1>
```

In PowerShell on Windows, run

```powershell
.\krabpdf.exe render hello.html hello.pdf
```

On Linux, run

```sh
./krabpdf render hello.html hello.pdf
```

Open `hello.pdf` to see the rendered heading.

## Documentation

To run from a source checkout, use Rust 1.101 or later.

```shell
cargo run --locked -- render document.html document.pdf
```

- [NuGet and .NET](docs/guides/en/dotnet.md)
- [Command-line usage](docs/guides/en/cli.md)
- [REST and gRPC server](docs/guides/en/server.md)
- [HTML and CSS compatibility](docs/guides/en/compatibility.md)

If a document renders incorrectly, [report a rendering bug](https://github.com/barrionuevo-agustin/krabpdf/issues/new?template=render-bug.yml) with the smallest HTML file that reproduces it.

## Specimen Book benchmarks

The 2026-12-28 run used the same six one-page HTML documents on Debian 13 x64 with four assigned logical CPUs. It recorded 294 trials and 61,580 validated PDFs. KrabPdf was compiled from the local development source with Rust 1.101.0.

Each listed engine passed all six documents at one and four concurrent conversions in its benchmark mode. The tables show four concurrent conversions. Each cell reports **PDF/s / p95 (ms) / peak RSS (MiB)**.

### New process per PDF

| Specimen | KrabPdf 0.1.0-alpha.3+workspace | Chromium 156.0.8078.159 | PdfPecker 1.26.1 (.NET 10) |
| --- | ---: | ---: | ---: |
| Editorial invoice | 164.66 / 25.20 / 75.77 | 12.07 / 395.56 / 2,037.76 | 11.62 / 370.45 / 239.43 |
| Financial report | 107.77 / 44.98 / 87.10 | 11.99 / 366.32 / 2,029.96 | 11.15 / 378.02 / 239.69 |
| Shipping label | 114.11 / 38.77 / 86.05 | 11.90 / 383.05 / 2,016.65 | 11.63 / 373.60 / 233.84 |
| Technical datasheet | 116.08 / 36.29 / 83.62 | 11.62 / 388.86 / 2,036.00 | 11.30 / 395.58 / 240.14 |
| Project plan | 171.72 / 26.00 / 65.62 | 12.17 / 380.76 / 2,033.91 | 11.39 / 394.18 / 226.91 |
| Certificate | 156.37 / 27.35 / 78.54 | 11.59 / 399.09 / 2,035.76 | 11.35 / 374.13 / 240.75 |

### Resident process

| Specimen | KrabPdf 0.1.0-alpha.3+workspace | Chromium 156.0.8078.159 | Gotenberg 9.17.0 slim |
| --- | ---: | ---: | ---: |
| Editorial invoice | 806.00 / 7.75 / 51.74 | 111.87 / 49.19 / 1,000.16 | 210.00 / 23.50 / 106.49 |
| Financial report | 795.31 / 7.82 / 52.34 | 116.87 / 45.53 / 1,004.36 | 209.57 / 23.53 / 103.55 |
| Shipping label | 830.90 / 7.43 / 46.28 | 160.14 / 33.17 / 1,023.85 | 290.90 / 17.48 / 100.88 |
| Technical datasheet | 698.28 / 8.57 / 46.11 | 107.98 / 50.34 / 977.08 | 231.38 / 21.45 / 102.99 |
| Project plan | 852.30 / 7.39 / 51.18 | 135.99 / 39.35 / 1,079.91 | 305.55 / 17.17 / 96.04 |
| Certificate | 774.77 / 7.76 / 50.57 | 85.74 / 61.30 / 932.96 | 232.79 / 21.37 / 105.22 |

WeasyPrint, sghtmltopdf, and HTML2PDF had output validation failures. Their results and failed checks are included in the trial data.

[Interactive comparison and Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#rendimiento) · [Method](docs/guides/en/rendimiento.md) · [Trial data](benchmarks/results/specimens-linux.json) · [Reproduce the benchmark](benchmarks/README.md)
