# <picture><source media="(prefers-color-scheme: dark)" srcset="site/public/brand/krabpdf-dark.svg"><img src="site/public/brand/krabpdf.svg" width="186" alt="KrabPdf"></picture>

KrabPdf is an open-source Rust engine for converting HTML and CSS to PDF without Chromium. Use it from the command line, from .NET or Rust, or as a REST and gRPC service.

[Documentation](https://barrionuevo-agustin.github.io/krabpdf/docs/getting-started/) · [Documentación en español](https://barrionuevo-agustin.github.io/krabpdf/es/docs/primeros-pasos/) · [Example PDFs](https://barrionuevo-agustin.github.io/krabpdf/#specimens) · [Releases](https://github.com/barrionuevo-agustin/krabpdf/releases)

## Render your first PDF

Download and extract `v0.1.0-beta.1` for [Windows x64](https://github.com/barrionuevo-agustin/krabpdf/releases/download/v0.1.0-beta.1/krabpdf-win-x64.zip) or [Linux x64](https://github.com/barrionuevo-agustin/krabpdf/releases/download/v0.1.0-beta.1/krabpdf-linux-x64.tar.gz). The CLI runs without a Rust installation. The Linux archive is verified on Ubuntu 24.04.

Save this as `hello.html` in the extracted directory.

```html
<!doctype html>
<html lang="en">
  <meta charset="utf-8">
  <title>Hello, KrabPdf</title>
  <style>@page { size: A4; margin: 20mm; }</style>
  <h1>Hello, KrabPdf</h1>
</html>
```

On Windows, run this in PowerShell.

```powershell
.\krabpdf.exe render hello.html hello.pdf
```

On Linux, run

```sh
./krabpdf render hello.html hello.pdf
```

## Integrations

| Interface | Use it for | Guide |
| --- | --- | --- |
| CLI | Local conversion and shell pipelines | [Command line](docs/guides/en/cli.md) |
| .NET | In-process rendering on .NET 8 or later | [NuGet and .NET](docs/guides/en/dotnet.md) |
| REST and gRPC | Rendering from a separate service | [Server](docs/guides/en/server.md) |
| Rust | Calling the renderer directly from a checkout | [Rust example](docs/guides/en/getting-started.md#rust) |

KrabPdf is in beta for controlled print templates. The [compatibility guide](docs/guides/en/compatibility.md) describes HTML, CSS, and JavaScript coverage and the limits of each interface.

## Examples and benchmarks

The [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens) includes invoices, reports, labels, and other PDFs with their source HTML. The [interactive benchmarks](https://barrionuevo-agustin.github.io/krabpdf/#rendimiento) compare throughput, p95 latency, and peak memory for six documents on Linux. The latest run measures `0.1.0-alpha.6` in Debian Linux with four logical CPUs.

KrabPdf medians across the six specimens with four concurrent conversions.

| Mode | PDF/s | p95 (ms) | Peak RSS (MiB) |
| --- | ---: | ---: | ---: |
| New process per PDF | 146.44 | 31.53 | 76.98 |
| Resident REST server | 931.43 | 6.94 | 39.51 |

[Methodology](docs/guides/en/rendimiento.md) · [Trial data](benchmarks/results/specimens-linux.json) · [Reproduction steps](benchmarks/README.md)

## Contributing

See the [contributing guide](CONTRIBUTING.md) to build the project, check the website, or submit a change. For an incorrect PDF or a render failure, [open a rendering bug](https://github.com/barrionuevo-agustin/krabpdf/issues/new?template=render-bug.yml) with a minimal HTML example.

KrabPdf is available under the [MIT license](LICENSE).
