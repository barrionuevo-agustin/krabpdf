---
title: NuGet y .NET
description: Renderizar HTML desde .NET con el motor nativo de KrabPdf.
---

# NuGet y .NET

El [paquete NuGet de KrabPdf](https://www.nuget.org/packages/KrabPdf/0.1.0-alpha.3) requiere .NET 8 o posterior. Esta versión alfa incluye el motor nativo para Windows x64 y Linux x64 con glibc. Instalalo desde la carpeta de tu proyecto.

```shell
dotnet add package KrabPdf --version 0.1.0-alpha.3
```

`RenderAsync` recibe el HTML completo y devuelve los bytes del PDF.

```csharp
using KrabPdfNet;

byte[] pdf = await KrabPdf.RenderAsync("<!doctype html><h1>Hola, KrabPdf</h1>");
await File.WriteAllBytesAsync("documento.pdf", pdf);
```

## Opciones y cancelación

Pasá el HTML que devuelve Razor o tu motor de plantillas. También podés leerlo de un archivo, como en el ejemplo. Usá el token de cancelación de tu aplicación y configurá `ReadySelector` si un script inline agrega un elemento para indicar que el documento está listo.

```csharp
string html = await File.ReadAllTextAsync("document.html", cancellationToken);
byte[] pdf = await KrabPdf.RenderAsync(
    html,
    new RenderOptions { ReadySelector = "#ready-for-print" },
    cancellationToken);
```

En este ejemplo, `document.html` tiene que producir un elemento con `id="ready-for-print"`. Los fallos de renderizado lanzan `KrabPdfException`. El motor comprueba la cancelación durante la ejecución de JavaScript y entre fases del renderizado.

Usá `new RenderOptions { JavaScript = false }` si querés omitir los scripts en un documento estático. Consultá la [compatibilidad HTML y CSS](https://barrionuevo-agustin.github.io/krabpdf/es/docs/compatibility/) para conocer las operaciones de DOM, las opciones de página y los límites.

Si otro componente necesita un stream de lectura, usá `new MemoryStream(pdf, writable: false)`.
