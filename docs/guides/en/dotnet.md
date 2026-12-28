---
title: NuGet and .NET
description: Render HTML from .NET with the native KrabPdf engine.
---

# NuGet and .NET

The [KrabPdf NuGet package](https://www.nuget.org/packages/KrabPdf/0.1.0-alpha.6) requires .NET 8 or later. It includes the native renderer for Windows x64 and Linux x64 with glibc or musl (Alpine). Install it from your project directory.

```shell
dotnet add package KrabPdf --version 0.1.0-alpha.6
```

`RenderAsync` takes the full HTML document and returns the PDF bytes.

```csharp
using KrabPdfNet;

byte[] pdf = await KrabPdf.RenderAsync("<!doctype html><h1>Hello, KrabPdf</h1>");
await File.WriteAllBytesAsync("document.pdf", pdf);
```

## Options and cancellation

Pass the HTML returned by your Razor or other template engine. You can also read it from a file, as shown below. Pass your caller’s cancellation token and set `ReadySelector` if an inline script adds an element that marks the document as ready to print.

```csharp
string html = await File.ReadAllTextAsync("document.html", cancellationToken);
byte[] pdf = await KrabPdf.RenderAsync(
    html,
    new RenderOptions { ReadySelector = "#ready-for-print" },
    cancellationToken);
```

In this example, `document.html` must produce an element with `id="ready-for-print"`. Rendering failures throw `KrabPdfException`. The renderer checks cancellation during JavaScript execution and between rendering phases.

Use `new RenderOptions { JavaScript = false }` for static HTML when scripts should be skipped. See [HTML and CSS compatibility](https://barrionuevo-agustin.github.io/krabpdf/docs/compatibility/) for supported DOM operations, page options, and limits.

If another component needs a readable stream, use `new MemoryStream(pdf, writable: false)`.
