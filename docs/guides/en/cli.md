---
title: Command line
description: Generate PDFs from HTML files or standard input.
---

# Command line

Download and extract the [Windows x64 or Linux x64 release](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6). The Linux binary is verified on Ubuntu 24.04. The commands below assume the binary is on `PATH`. To run it from the extracted directory, use `./krabpdf` on Linux or `.\krabpdf.exe` in PowerShell.

You can also build the CLI from a checkout with Rust 1.101 or later.

```shell
cargo install --locked --path .
```

## Render a document

Pass the UTF-8 HTML file and the destination PDF path as arguments.

```sh
krabpdf render document.html document.pdf
```

Use `-` to read from standard input or write to standard output. For example, in Bash:

```sh
krabpdf render - document.pdf < document.html
krabpdf render document.html - > document.pdf
```

## Pass rendering options

Save render options as a JSON file and pass it as the final argument. For example, `{"readySelector":"#ready-for-print"}` requires a matching element when the renderer checks readiness.

```shell
krabpdf render invoice.html invoice.pdf options.json
```

See [HTML and CSS compatibility](https://barrionuevo-agustin.github.io/krabpdf/docs/compatibility/) for page settings and script limits.

The exit code is `0` when the PDF is written, `1` when reading, rendering, or writing fails, and `2` when the arguments are invalid. Error messages go to standard error.
