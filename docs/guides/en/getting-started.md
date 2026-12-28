---
title: Getting started
description: Render your first PDF and choose a KrabPdf integration.
---

# Getting started

KrabPdf is an open-source Rust engine for converting HTML and CSS to PDF without Chromium. Use it from the command line, from .NET or Rust, or as a REST and gRPC service.

## Render your first PDF

1. Download and extract the [v0.1.0-alpha.5 release](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.5) for Windows x64 or Linux x64. The Linux archive is verified on Ubuntu 24.04. The CLI runs without a Rust installation.
2. Save this UTF-8 file as `hello.html` in the extracted directory.

```html
<!doctype html>
<html lang="en">
  <meta charset="utf-8">
  <title>Hello, KrabPdf</title>
  <style>@page { size: A4; margin: 20mm; }</style>
  <h1>Hello, KrabPdf</h1>
</html>
```

In PowerShell on Windows, run

```powershell
.\krabpdf.exe render hello.html hello.pdf
```

On Linux, run

```sh
./krabpdf render hello.html hello.pdf
```

Open `hello.pdf`. It should have one A4 page with a heading and 20 mm page margins.

## Choose an integration

- [CLI](https://barrionuevo-agustin.github.io/krabpdf/docs/cli/) for a terminal, scripts, or a pipeline that works with files or standard input.
- [.NET](https://barrionuevo-agustin.github.io/krabpdf/docs/dotnet/) for rendering inside a .NET 8 or later application.
- [REST and gRPC](https://barrionuevo-agustin.github.io/krabpdf/docs/server/) for a shared service that can run separately from your application.

## Rust

To try the library API from a repository checkout, use Rust 1.101 or later. Save the example as `examples/hello.rs` and place `hello.html` in the repository root.

```rust
use krabpdf::{RenderOptions, render};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = std::fs::read_to_string("hello.html")?;
    let pdf = render(&html, &RenderOptions::default())?;
    std::fs::write("hello.pdf", pdf)?;
    Ok(())
}
```

```sh
cargo run --locked --example hello
```

## Prepare your own HTML

Include CSS in the HTML and embed images with `data:` URLs. For print settings, font handling, and JavaScript limits, see [HTML and CSS compatibility](https://barrionuevo-agustin.github.io/krabpdf/docs/compatibility/). The [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens) provides complete documents alongside their PDFs.
