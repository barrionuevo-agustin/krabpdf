---
title: Benchmarks de alpha.2 en Linux
description: Rendimiento, latencia, memoria y CPU de KrabPdf alpha.2 con REST concurrente y NuGet, incluida la factura larga de Mipyme.
---

# KrabPdf alpha.2 en Linux

Con cuatro solicitudes simultáneas, KrabPdf **0.1.0-alpha.2** generó **841,82 remitos de una página por segundo** y **1,75 facturas de Mipyme de diez páginas por segundo**. La factura alcanzó **2.484,4 ms de p95** y **189,4 MiB** de RAM pico del servidor.

## REST con uno, cuatro y ocho clientes

La corrida del 27 de diciembre de 2026 usó Debian 12 x64 en Docker sobre WSL2, con cuatro CPU lógicas asignadas de un AMD Ryzen AI Max+ 392. La factura A de 65 ítems se generó con Razor, las plantillas de Mipyme y datos sintéticos. Se pasó el HTML a KrabPdf tal como lo devolvió Razor. Se usó Arial para reproducir los cortes en diez páginas. [Generación local de la factura](https://github.com/barrionuevo-agustin/krabpdf/tree/master/tests/mipyme)

Ejecutamos el binario publicado de alpha.2 y una compilación optimizada anterior a la corrección del pie, del commit `50db86c`. Ambos corrieron en el mismo contenedor, con conexiones persistentes y un trabajador por cliente. Se intercalaron las variantes, documentos y concurrencias. Cada celda tiene tres ensayos. Remito, informe y libro tuvieron ventanas de cuatro segundos y tres conversiones de calentamiento por cliente. La factura tuvo ventanas de diez segundos y una conversión de calentamiento por cliente. [Release v0.1.0-alpha.2](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.2) · [Código del control](https://github.com/barrionuevo-agustin/krabpdf/commit/50db86c31dc9742ce0ffc3bc1c6198798d0c90ac)

PDF/s, p50, p95 y CPU por PDF son las medianas de los ensayos. La RAM en reposo se tomó antes del calentamiento. El pico es el mayor RSS del proceso del servidor registrado por Linux (`VmHWM`) entre los tres ensayos. Se muestra p99 cuando cada ensayo tuvo al menos 100 resultados válidos. La latencia REST incluye ida y vuelta por loopback.

Se completaron **33.200 PDF válidos** con alpha.2 y **32.079** con la compilación anterior. Los 72 ensayos registraron **0 conversiones fallidas**.

<div class="table-scroll" role="region" aria-label="Rendimiento REST de alpha.2 por documento y concurrencia" tabindex="0">

| Documento | Clientes | PDF/s | p50 ms | p95 ms | p99 ms | CPU ms/PDF | Reposo MiB | Pico MiB | KiB/PDF | PDF válidos |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Remito · 1 pág. | 1 | 336,79 | 2,7 | 3,9 | 4,8 | 2,8 | 6,7 | 28,5 | 41,4 | 4.178 |
| Remito · 1 pág. | 4 | 841,82 | 4,2 | 7,7 | 9,8 | 3,1 | 6,6 | 56,5 | 41,4 | 10.138 |
| Remito · 1 pág. | 8 | 906,29 | 7,6 | 16,1 | 19,9 | 3,5 | 6,5 | 93,1 | 41,4 | 10.947 |
| Informe · 3 pág. | 1 | 76,32 | 12,4 | 17,9 | 20,8 | 12,8 | 6,6 | 29,7 | 61,7 | 832 |
| Informe · 3 pág. | 4 | 215,88 | 17,9 | 24,2 | 27,7 | 15,7 | 6,6 | 68,1 | 61,7 | 2.494 |
| Informe · 3 pág. | 8 | 212,04 | 36,3 | 56,2 | 65,0 | 17,2 | 6,6 | 94,9 | 61,7 | 2.643 |
| Libro · 8 pág. | 1 | 18,05 | 54,1 | 64,8 | — | 54,9 | 6,6 | 54,3 | 73,4 | 258 |
| Libro · 8 pág. | 4 | 59,93 | 64,6 | 80,1 | 90,5 | 61,1 | 6,5 | 195,7 | 73,4 | 727 |
| Libro · 8 pág. | 8 | 58,71 | 136,0 | 190,6 | 211,2 | 65,1 | 6,6 | 307,2 | 73,4 | 835 |
| Factura larga · 10 pág. | 1 | 0,55 | 1.822,1 | 1.927,2 | — | 1.823,3 | 6,6 | 57,8 | 89,3 | 18 |
| Factura larga · 10 pág. | 4 | 1,75 | 2.156,1 | 2.484,4 | — | 2.151,0 | 6,6 | 189,4 | 89,3 | 68 |
| Factura larga · 10 pág. | 8 | 1,57 | 4.919,7 | 5.475,1 | — | 2.388,9 | 6,6 | 308,7 | 89,3 | 62 |

</div>

## Antes y después con cuatro clientes

<div class="table-scroll" role="region" aria-label="Comparación REST entre el control y alpha.2 con cuatro clientes" tabindex="0">

| Documento | PDF/s antes | PDF/s alpha.2 | CPU ms/PDF antes | CPU ms/PDF alpha.2 | RAM pico antes (MiB) | RAM pico alpha.2 (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Remito | 691,97 | 841,82 | 3,9 | 3,1 | 57,5 | 56,5 |
| Informe | 222,09 | 215,88 | 15,3 | 15,7 | 67,4 | 68,1 |
| Libro | 61,99 | 59,93 | 58,9 | 61,1 | 194,0 | 195,7 |
| Factura larga | 1,71 | 1,75 | 2.219,5 | 2.151,0 | 187,9 | 189,4 |

</div>

Para la factura con cuatro clientes, el binario anterior midió **2.542,7 ms de p95**. Los tres ensayos de alpha.2 midieron 2,45, 1,74 y 1,75 PDF/s. La diferencia entre las medianas de ambos binarios es pequeña frente a la variación observada.

Cuatro clientes dieron el mejor ritmo de los tres niveles probados para esta factura. Con ocho clientes, el ritmo bajó a **1,57 PDF/s**, el p95 subió a **5.475,1 ms** y la RAM pico llegó a **308,7 MiB**.

## NuGet desde .NET 10

La prueba instaló el NuGet exacto descargado de GitHub y llamó a `KrabPdf.RenderAsync` en serie, con el HTML ya cargado en memoria. Usó la imagen Ubuntu 24.04 de .NET 10 de print-center, con cuatro CPU lógicas asignadas y Arial instalada. Cada documento se midió en un proceso nuevo. La primera llamada incluye inicialización del motor y JIT. Los percentiles de régimen usan las conversiones posteriores a tres llamadas de calentamiento. La RAM pico abarca tanto .NET como el motor nativo.

<div class="table-scroll" role="region" aria-label="Rendimiento, latencia y RAM del NuGet de alpha.2 en serie" tabindex="0">

| Documento | Repeticiones | PDF/s | Primera llamada (ms) | p50 ms | p95 ms | CPU ms/PDF | RAM pico (MiB) | KiB/PDF |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Remito | 100 | 279,15 | 87,2 | 3,4 | 5,1 | 4,7 | 70,0 | 41,4 |
| Informe | 60 | 52,47 | 77,2 | 18,9 | 22,3 | 21,6 | 80,4 | 61,7 |
| Libro | 60 | 17,84 | 132,5 | 55,4 | 62,9 | 59,0 | 142,3 | 73,4 |
| Factura larga | 24 | 0,77 | 1.901,9 | 1.095,5 | 1.948,6 | 1.297,6 | 178,0 | 89,3 |

</div>

La factura generada por el NuGet mantuvo **10 páginas**, **10 QR legibles** y **50,25 pt** de separación mínima entre la tabla y el pie. [Verificación de impresión](https://github.com/barrionuevo-agustin/krabpdf/blob/master/docs/guides/factura-linux.md)

## Datos por ensayo

- [REST para remito, informe y libro](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-rest-documentos.json)
- [REST para la factura larga](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-rest-factura.json)
- [NuGet, latencia por conversión y verificación de los PDF](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-nuget.json)
