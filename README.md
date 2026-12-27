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
- [Benchmarks and methodology](docs/guides/rendimiento.md)
- [Linux throughput and memory under concurrent load](docs/guides/rendimiento-linux.md)

In the Windows x64 benchmark, KrabPdf rendered the three-page JavaScript report in **30.5 ms** from the installed NuGet and **36.3 ms** through a persistent REST server at p50. Persistent Chrome measured **47.9 ms** (159) and **106.2 ms** (135, the Mipyme baseline). [Reproduce the benchmark](benchmarks/README.md) · [Raw samples](benchmarks/results/windows-x64.json)

On Ubuntu x64 with 4 vCPUs and four simultaneous conversions, KrabPdf REST produced **130.0 one-page PDFs/s** at **43.1 MiB** peak RSS, **24.0 three-page reports/s** at **57.6 MiB**, and **36.7 eight-page ledgers/s** at **166.1 MiB**. [Linux benchmark and Chrome comparison](docs/guides/rendimiento-linux.md) · [Concurrent trial data](benchmarks/results/linux-load-x64.json)

See the [implementation plan](docs/mipyme-compatibility.md) for the Mipyme acceptance criteria and [verification results](docs/mipyme-results.md) for the tested documents and environments.
