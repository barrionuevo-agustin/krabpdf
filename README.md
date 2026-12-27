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

See the [implementation plan](docs/mipyme-compatibility.md) for the Mipyme acceptance criteria and [verification results](docs/mipyme-results.md) for the tested documents and environments.
