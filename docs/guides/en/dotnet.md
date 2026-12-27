---
title: NuGet and .NET
description: Render HTML from .NET with the native KrabPdf engine.
---

# NuGet and .NET

The `KrabPdf` package requires .NET 8 or later and includes the native engine for Windows x64 and Linux x64. Save the `.nupkg` to a directory you can use as a NuGet source. [KrabPdf releases](https://github.com/barrionuevo-agustin/krabpdf/releases)

```shell
dotnet add package KrabPdf --version 0.1.0-alpha.3 --source /path/to/local/source
```

`RenderAsync` takes the full HTML document and returns the PDF bytes.

```csharp
using KrabPdfNet;

byte[] pdf = await KrabPdf.RenderAsync("<!doctype html><h1>Hello, KrabPdf</h1>");
await File.WriteAllBytesAsync("document.pdf", pdf);
```

If you already use Razor in .NET, pass the output of `IRazorTemplateEngine.RenderAsync` directly to the engine. With `ReadySelector`, you can require an element that the document adds when the script finishes. Inline JavaScript can use a limited set of DOM APIs.


```csharp
string html = await razor.RenderAsync(viewPath, model);
byte[] pdf = await KrabPdf.RenderAsync(
    html,
    new RenderOptions { ReadySelector = "#ready-for-print" },
    cancellationToken);
```

Rendering failures throw `KrabPdfException`. Cancellation interrupts JavaScript and is checked between rendering phases. For static documents that should skip JavaScript, use `new RenderOptions { JavaScript = false }`.

If you need to return a `Stream` to another component, use `new MemoryStream(pdf, writable: false)`. The stream is ready to read from the beginning.
