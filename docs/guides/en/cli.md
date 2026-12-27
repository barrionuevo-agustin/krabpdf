---
title: Command line
description: Generate PDFs from HTML files or standard input.
---

# Command line

Download and extract the Windows x64 or Linux x64 binary. The Linux binary is verified on Ubuntu 24.04. Add the directory to `PATH` to use `krabpdf` from any folder. [Download KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.3)

You can also build the CLI from a checkout with Rust 1.101 or later.

```shell
cargo install --locked --path .
```

Pass the HTML file and the destination PDF path as arguments. Use `-` to read from standard input or write to standard output.

```shell
krabpdf render document.html document.pdf
krabpdf render - document.pdf < document.html
```

You can pass a JSON options file. For example, `{"readySelector":"#ready-for-print"}` requires the document to contain that selector after its inline scripts run.

```shell
krabpdf render invoice.html invoice.pdf options.json
```

The exit code is `0` when the PDF is written, `1` when reading, rendering, or writing fails, and `2` when the arguments are invalid. Error messages go to standard error.
