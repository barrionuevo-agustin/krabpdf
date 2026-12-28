---
title: Primeros pasos
description: Generá tu primer PDF y elegí cómo integrar KrabPdf.
---

# Primeros pasos

KrabPdf es un motor de código abierto escrito en Rust que convierte HTML y CSS a PDF sin Chromium. Podés usarlo desde la terminal, desde .NET o Rust, o como servicio REST y gRPC.

## Generá tu primer PDF

1. Descargá y descomprimí la [versión v0.1.0-alpha.3](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.3) para Windows x64 o Linux x64. El binario de Linux se verifica en Ubuntu 24.04. La CLI funciona sin instalar Rust.
2. Guardá este archivo en UTF-8 como `hello.html` en la carpeta descomprimida.

```html
<!doctype html>
<html lang="es">
  <meta charset="utf-8">
  <title>Hola, KrabPdf</title>
  <style>@page { size: A4; margin: 20mm; }</style>
  <h1>Hola, KrabPdf</h1>
</html>
```

En Windows, ejecutá este comando en PowerShell.

```powershell
.\krabpdf.exe render hello.html hello.pdf
```

En Linux, ejecutá

```sh
./krabpdf render hello.html hello.pdf
```

Abrí `hello.pdf`. Deberías ver una página A4 con un título y márgenes de 20 mm.

## Elegí cómo integrarlo

- [CLI](https://barrionuevo-agustin.github.io/krabpdf/es/docs/cli/) para la terminal, scripts o procesos que usan archivos o la entrada estándar.
- [.NET](https://barrionuevo-agustin.github.io/krabpdf/es/docs/dotnet/) para generar PDF dentro de una aplicación .NET 8 o posterior.
- [REST y gRPC](https://barrionuevo-agustin.github.io/krabpdf/es/docs/server/) para ejecutar un servicio compartido separado de tu aplicación.

## Rust

Para probar la API de la biblioteca desde una copia del repositorio, usá Rust 1.101 o posterior. Guardá el ejemplo como `examples/hello.rs` y poné `hello.html` en la raíz del repositorio.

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

## Prepará tu propio HTML

Incluí el CSS en el HTML y embebé las imágenes con URI `data:`. Consultá la [compatibilidad HTML y CSS](https://barrionuevo-agustin.github.io/krabpdf/es/docs/compatibility/) para conocer las opciones de impresión, el manejo de fuentes y los límites de JavaScript. El [catálogo de ejemplos](https://barrionuevo-agustin.github.io/krabpdf/es/#specimens) ofrece documentos completos junto a sus PDF.
