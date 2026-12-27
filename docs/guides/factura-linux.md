---
title: Factura larga bajo carga en Linux
description: Comparación por separado del CSS base reutilizado y el escritor PDF compartido, con la factura sintética de Mipyme generada por Razor.
---

# Factura larga bajo carga en Linux

Con cuatro solicitudes simultáneas, el escritor compartido elevó el rendimiento de la factura de **1,69 a 2,67 PDF/s** y redujo el tamaño de **527.178 a 92.311 bytes**. Con ambos cambios activos, la factura alcanzó **2,59 PDF/s** y usó **29,3 % menos CPU por PDF** que el control.

<link rel="stylesheet" href="/krabpdf/example/factura-pie.css">
<h2 id="correccion-del-pie-de-factura">Corrección del pie de factura</h2>

En la factura sintética de Mipyme, los importes que debían ir en una sola línea se partían al imprimir. La tabla invadía el pie en **8 de 10 páginas**. Con la corrección de `white-space: nowrap`, las diez páginas quedaron libres de solapamiento.

<div class="invoice-print-comparison">
  <figure>
    <figcaption>Antes · invasión de hasta 79,5 pt</figcaption>
    <img src="/krabpdf/example/factura-pie-antes.webp" width="1012" height="521" alt="La tabla de la primera página atraviesa la línea del pie y se superpone con el QR." decoding="async">
    <a href="/krabpdf/example/factura-larga-antes.pdf" download>Descargar PDF anterior</a>
  </figure>
  <figure>
    <figcaption>Después · separación mínima de 50,25 pt</figcaption>
    <img src="/krabpdf/example/factura-pie-despues.webp" width="1012" height="521" alt="Las últimas filas terminan sobre la línea del pie y el QR queda separado de la tabla." decoding="async">
    <a href="/krabpdf/example/factura-larga-despues.pdf" download>Descargar PDF corregido</a>
  </figure>
</div>

Los recortes muestran la primera página a la misma escala. La corrección conservó las diez páginas, los 65 ítems en cada copia y diez QR legibles. La referencia de Mipyme tiene una separación mínima de 71,25 pt. Los PDF se generaron con el mismo HTML de Razor y datos sintéticos.

## Cambios medidos

- **CSS base reutilizado.** Cada hilo conserva la hoja de estilos base de Blitz ya analizada. El HTML, el JavaScript, las reglas de autor y el estado del documento siguen siendo propios de cada conversión.
- **Un solo escritor PDF para las hojas.** La factura conserva el layout por hoja que fija las coordenadas del contenido. Krilla genera un único PDF y puede reutilizar fuentes e imágenes entre páginas. Si una hoja desborda, se vuelve al paginador general.

## Método

La entrada es la factura A de 65 ítems, con original y duplicado, generada con los datos sintéticos del proyecto de pruebas y las plantillas Razor de Mipyme. Se pasa el HTML tal como lo devuelve Razor y la opción `readySelector` que acompaña al caso. El benchmark también mide el remito, el informe y el libro de la comparación anterior. [Cómo generar localmente las entradas](https://github.com/barrionuevo-agustin/krabpdf/tree/master/tests/mipyme)

Las cuatro variantes se ejecutaron con Rust 1.101 en el mismo contenedor Debian 12 x64 sobre WSL2, con cuatro CPU lógicas asignadas de un AMD Ryzen AI Max+ 392. El control es el commit `65ecf14`. En el commit `50db86c` se compilaron el CSS reutilizado, el escritor único y ambos juntos. Se intercalaron las variantes, documentos y niveles de 1, 4 y 8 solicitudes. Cada celda tiene tres ensayos de cuatro segundos, con tres conversiones de calentamiento por cliente y conexiones REST persistentes.

El rendimiento, el p95 y el tiempo de CPU por PDF son las medianas de los ensayos. La RAM es el mayor pico de memoria residente del servidor registrado por Linux (`VmHWM`). El tamaño corresponde al PDF de salida. Los resultados son comparables dentro de esta corrida. [Método de la medición anterior](https://barrionuevo-agustin.github.io/krabpdf/docs/perfil-linux/)

## Resultados

<div class="table-scroll" role="region" aria-label="Factura, recursos y latencia por variante y concurrencia" tabindex="0">

| Simultáneas | Variante | PDF/s | p95 (s) | CPU (ms/PDF) | RAM pico (MiB) |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Control | 0,58 | 1,80 | 1.723 | 63,4 |
| 1 | CSS reutilizado | 0,61 | 1,79 | 1.643 | 59,5 |
| 1 | Escritor único | 0,90 | 1,16 | 1.108 | 60,0 |
| 1 | Ambos | 0,52 | 1,95 | 1.917 | 61,4 |
| 4 | Control | 1,69 | 2,39 | 2.095 | 188,1 |
| 4 | CSS reutilizado | 2,06 | 2,21 | 1.755 | 160,6 |
| 4 | Escritor único | 2,67 | 1,58 | 1.393 | 200,8 |
| 4 | Ambos | 2,59 | 1,73 | 1.482 | 193,1 |
| 8 | Control | 1,89 | 4,81 | 1.901 | 323,7 |
| 8 | CSS reutilizado | 1,53 | 5,22 | 2.475 | 315,3 |
| 8 | Escritor único | 1,58 | 5,54 | 2.421 | 322,0 |
| 8 | Ambos | 1,56 | 5,54 | 2.471 | 326,7 |

</div>

Con cuatro simultáneas, el escritor único produjo **58,0 % más facturas por segundo** y usó **33,5 % menos CPU por factura**. El CSS reutilizado por sí solo produjo **21,9 % más facturas por segundo**. Con ocho simultáneas, ambos cambios juntos bajaron a **1,56 PDF/s** y el pico de RAM llegó a **326,7 MiB**. En este equipo la factura optimizada tuvo su mejor rendimiento con cuatro simultáneas entre los niveles probados.

<div class="table-scroll" role="region" aria-label="PDF por segundo con cuatro conversiones simultáneas" tabindex="0">

| Documento | Control | CSS reutilizado | Escritor único | Ambos |
| --- | ---: | ---: | ---: | ---: |
| Remito | 590,19 | 721,58 | 574,44 | 745,69 |
| Informe | 121,72 | 169,91 | 131,23 | 209,78 |
| Libro | 58,42 | 60,24 | 58,72 | 79,04 |
| Factura | 1,69 | 2,06 | 2,67 | 2,59 |

</div>

El CSS reutilizado elevó **39,6 %** los PDF/s del informe a cuatro simultáneas. El remito, el informe y el libro usan el paginador general. El escritor compartido para hojas independientes interviene en la factura. Las diferencias medidas en los otros documentos con el escritor aislado dan una referencia de la variación de la corrida.

Los **144 ensayos** completaron **110.361 PDF válidos**, con cero errores. [Datos por ensayo](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-sheet-prototypes-x64.json) · [Cómo reproducirlo](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#factura-larga-y-comparación-de-cada-cambio)

### Factura con un solo cliente

Las ventanas de cuatro segundos daban pocas facturas a un solo cliente. Repetimos ese punto con tres ventanas de **16 segundos por variante**. Completamos **130 facturas válidas** sin errores. Las medianas de rendimiento fueron **0,53 PDF/s** para el control, **0,72** para el CSS reutilizado, **0,53** para el escritor único y **0,80** con ambos. En esta repetición, la mejora del escritor único se vio en el tamaño del archivo. [Repetición con un cliente](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-sheet-prototypes-invoice-sequential.json)

## Verificación de impresión

El control y las tres variantes de Linux pasaron los chequeos de páginas, medida de papel, contenido, ítems por copia, numeración y QR en las diez páginas de factura. Después se compararon los textos, los enlaces, las cajas de página, la rotación y cada píxel a 144 DPI cuando los bytes del archivo cambiaron. El remito, el informe y el libro coincidieron byte a byte. El escritor compartido cambió la estructura del PDF de factura y conservó su impresión.

El CSS reutilizado generó los mismos **527.178 bytes** que el control. Con el escritor compartido, la factura quedó en **92.311 bytes**, una reducción de **82,5 %**, tanto con ese cambio aislado como con ambos cambios juntos. También comprobamos las diez páginas de la variante combinada a **300 DPI**, con igualdad de píxeles en Linux y Windows. [Comparación de páginas y hashes por variante](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-sheet-prototypes-equivalence.json)

Los 15 casos sintéticos de las plantillas Razor se ejecutaron en Windows y Linux con ambos cambios. En cada entorno, frente al KrabPdf anterior, trece PDF quedaron idénticos byte a byte y las dos facturas conservaron texto, enlaces y píxeles. En Windows pasaron además los chequeos de las referencias de impresión de Mipyme para facturas, recibos, remitos calibrados, presupuestos, órdenes de compra y pago y documentos clínicos. La CI validó las interfaces y el NuGet instalado en Windows y Ubuntu. [Cobertura sintética](https://github.com/barrionuevo-agustin/krabpdf/blob/master/docs/mipyme-results.md) · [Verificación de CI](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52131751377)

La igualdad de píxeles compara las variantes de KrabPdf de esta corrida. En la referencia de Chromium, la fila 14 de la factura sintética en la primera página empieza unos 129 pt más arriba que en las variantes medidas. Las últimas filas alcanzaban la franja del pie en esa corrida. La corrección posterior de `white-space: nowrap` separó la tabla del pie y conservó la paginación y los QR. [Verificación de la corrección](https://github.com/barrionuevo-agustin/krabpdf/blob/master/docs/mipyme-results.md)

La factura usa Arial. Con el catálogo inicial del contenedor, el motor eligió DejaVu Sans y la factura de control ocupó doce páginas. Con Arial instalada, el mismo HTML volvió a ocupar diez. El entorno de despliegue necesita las fuentes de impresión para reproducir los cortes de página. El HTML privado y las fuentes de ese contenedor quedaron en el equipo de prueba.
