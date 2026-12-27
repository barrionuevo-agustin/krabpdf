---
title: NuGet y .NET
description: Renderizar HTML desde .NET con el motor nativo de KrabPdf.
---

# NuGet y .NET

El paquete `KrabPdf` requiere .NET 8 o posterior e incluye el motor nativo para Windows x64 y Linux x64. La publicación se verifica en Ubuntu 24.04 x64 y Windows x64. Descargá `KrabPdf.0.1.0-alpha.2.nupkg` de GitHub y guardalo en una carpeta para usarla como origen NuGet. [Descargar KrabPdf 0.1.0-alpha.2](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.2)

```shell
dotnet add package KrabPdf --version 0.1.0-alpha.2 --source /ruta/al/origen-local
```

`RenderAsync` recibe el HTML completo y devuelve los bytes del PDF.

```csharp
using KrabPdfNet;

byte[] pdf = await KrabPdf.RenderAsync("<!doctype html><h1>Hola, KrabPdf</h1>");
await File.WriteAllBytesAsync("documento.pdf", pdf);
```

Si ya usás Razor en .NET, pasá el resultado de `IRazorTemplateEngine.RenderAsync` directamente al motor. `ReadySelector` permite exigir un elemento que el documento agrega cuando termina el script. Se admite JavaScript inline con un conjunto limitado de APIs de DOM.

Para probar la factura de Mipyme en Linux, instalá Arial en el entorno de print-center antes de iniciar el servicio. Esa fuente reproduce los cortes de página de la factura verificada.

```csharp
string html = await razor.RenderAsync(viewPath, model);
byte[] pdf = await KrabPdf.RenderAsync(
    html,
    new RenderOptions { ReadySelector = "#ready-for-print" },
    cancellationToken);
```

Un error de renderizado produce `KrabPdfException`. La cancelación interrumpe el JavaScript y se verifica entre fases del renderizado. Para documentos estáticos que deban omitir JavaScript, usá `new RenderOptions { JavaScript = false }`.

Si necesitás devolver un `Stream` a otro componente, usá `new MemoryStream(pdf, writable: false)`. El stream queda listo para leer desde el inicio.
