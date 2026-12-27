# KrabPdf

An open-source HTML-to-PDF engine in Rust, without Chromium. KrabPdf is under development. The CLI, .NET bindings, and REST/gRPC server share one renderer.

[Documentation website](https://barrionuevo-agustin.github.io/krabpdf/) · [GitHub releases](https://github.com/barrionuevo-agustin/krabpdf/releases)

With Rust 1.101 or later, pass a UTF-8 HTML file to the CLI.

```shell
cargo run --locked -- render document.html document.pdf
```

- [NuGet and .NET](docs/guides/dotnet.md)
- [Command-line usage](docs/guides/cli.md)
- [REST and gRPC server](docs/guides/server.md)
- [HTML and CSS compatibility](docs/guides/compatibility.md)
- [Alpha.2 benchmarks on Linux](docs/guides/en/rendimiento-alpha2.md)
- [Benchmarks and methodology](docs/guides/rendimiento.md)
- [Linux throughput and memory under concurrent load](docs/guides/rendimiento-linux.md)
- [Linux profiling and before-and-after optimization results](docs/guides/perfil-linux.md)
- [Mipyme invoice benchmark and print verification](docs/guides/factura-linux.md)

With four concurrent REST requests on Linux, **0.1.0-alpha.2** generated **841.82 one-page delivery notes/s** and **1.75 ten-page Mipyme invoices/s**. The invoice measured **2,484.4 ms at p95** and **189.4 MiB peak server RSS**. The report includes results at 1, 4, and 8 concurrent clients, measurements from the installed NuGet, and the comparison with the build before the footer fix. [Benchmark report](docs/guides/en/rendimiento-alpha2.md) · [Informe en español](docs/guides/rendimiento-alpha2.md) · [Trial data](benchmarks/results/alpha2)

In the Windows x64 benchmark, KrabPdf rendered the three-page JavaScript report in **30.5 ms** from the installed NuGet and **36.3 ms** through a persistent REST server at p50. Persistent Chrome measured **47.9 ms** (159) and **106.2 ms** (135, the Mipyme baseline). [Reproduce the benchmark](benchmarks/README.md) · [Raw samples](benchmarks/results/windows-x64.json)

On Ubuntu x64 with 4 vCPUs and four simultaneous conversions, the optimized KrabPdf server raised throughput from **171.4 to 672.5 one-page PDFs/s**, **32.0 to 149.7 three-page reports/s**, and **50.0 to 63.5 eight-page ledgers/s**. The report used **80% less CPU time per PDF** and peak RSS moved from **57.8 to 64.5 MiB**. The paired run compared the published v0.1.0-alpha.1 binary and commit `e67f0b4` on the same runner. [CPU profiles and methodology](docs/guides/perfil-linux.md) · [Paired trial data](benchmarks/results/linux-optimization-x64.json) · [Original comparison with Chrome](docs/guides/rendimiento-linux.md)

In the four-way Linux benchmark at four simultaneous requests, KrabPdf rendered a 10-page Mipyme invoice at **1.69 PDF/s** on the control build, **2.06 PDF/s** with cached CSS, **2.67 PDF/s** with the shared PDF writer, and **2.59 PDF/s** with both changes. The shared writer reduced the file from **527,178 to 92,311 bytes** while preserving printed pixels, text, and links. [Invoice benchmark](docs/guides/factura-linux.md) · [Trial data](benchmarks/results/linux-sheet-prototypes-x64.json)

See the [implementation plan](docs/mipyme-compatibility.md) for the Mipyme acceptance criteria and [verification results](docs/mipyme-results.md) for the tested documents and environments.
