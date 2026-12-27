---
title: NuGet and .NET
description: Render HTML from .NET with the native KrabPdf engine.
---

# NuGet and .NET

The `KrabPdf` package requires .NET 8 or later and includes the native engine for Windows x64 and Linux x64. The release is verified on Ubuntu 24.04 x64 and Windows x64. Download `KrabPdf.0.1.0-alpha.2.nupkg` from GitHub and save it in a directory you can use as a NuGet package source. [Download KrabPdf 0.1.0-alpha.2](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.2)

```shell
dotnet add package KrabPdf --version 0.1.0-alpha.2 --source /path/to/local/source
```

`RenderAsync` takes the full HTML document and returns the PDF bytes.

```csharp
using KrabPdfNet;

byte[] pdf = await KrabPdf.RenderAsync("<!doctype html><h1>Hello, KrabPdf</h1>");
await File.WriteAllBytesAsync("document.pdf", pdf);
```

If you already use Razor in .NET, pass the output of `IRazorTemplateEngine.RenderAsync` directly to the engine. With `ReadySelector`, you can require an element that the document adds when the script finishes. Inline JavaScript can use a limited set of DOM APIs.

To test the Mipyme invoice on Linux, install Arial in the print-center environment before starting the service. This reproduces the page breaks of the verified invoice.

```csharp
string html = await razor.RenderAsync(viewPath, model);
byte[] pdf = await KrabPdf.RenderAsync(
    html,
    new RenderOptions { ReadySelector = "#ready-for-print" },
    cancellationToken);
```

Rendering failures throw `KrabPdfException`. Cancellation interrupts JavaScript and is checked between rendering phases. For static documents that should skip JavaScript, use `new RenderOptions { JavaScript = false }`.

If you need to return a `Stream` to another component, use `new MemoryStream(pdf, writable: false)`. The stream is ready to read from the beginning.
