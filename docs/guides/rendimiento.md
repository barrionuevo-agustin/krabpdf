---
title: Benchmarks del Specimen Book
description: Comparación de latencia, rendimiento y memoria para seis documentos del Specimen Book en Linux.
---

# Benchmarks del Specimen Book

La corrida del 27 de diciembre de 2026 usó los seis documentos de la vista impresa en español. Cada motor recibió los mismos bytes de HTML, CSS y fuentes embebidas. La máquina usó Debian 12 x64 en Docker sobre WSL2, con cuatro CPU lógicas asignadas de un AMD Ryzen AI Max+ 392. [Ver resultados por espécimen](../../#rendimiento) · [Abrir el catálogo](../../#specimens)

## Condiciones

- **Proceso nuevo por PDF.** Los programas leyeron los HTML y escribieron el PDF en `tmpfs`. Se midió cada lanzamiento hasta la salida del proceso. Un ensayo completó 12 conversiones con un trabajador o 16 con cuatro trabajadores.
- **Proceso residente.** Se enviaron los HTML en memoria a KrabPdf por REST y a Chromium por CDP en loopback. Cada trabajador hizo tres conversiones de calentamiento. Las ventanas de dos segundos incluyeron el tiempo necesario para terminar las conversiones iniciadas.
- **Métricas.** PDF/s y p95 son las medianas de tres ensayos por conjunto de motor, espécimen y concurrencia. La RAM reportada es el mayor RSS agregado observado en el árbol de procesos, muestreado cada 5 ms. Al sumar RSS por proceso, las páginas compartidas pueden contarse más de una vez.
- **Salida.** La comprobación exige una página A4, marcadores de texto extraíbles y un código de barras Code 39 legible para la etiqueta. En procesos nuevos se verifica el primer PDF de cada trabajador y la cabecera de cada salida. En procesos residentes se verifica cada PDF distinto de un ensayo. Se completaron 180 ensayos y 32.662 PDF válidos según esos criterios.

La comparación en procesos nuevos ejecutó **KrabPdf 0.1.0-alpha.3**, **Chromium Headless Shell 156.0.8078.159**, **WeasyPrint 57.2** y **wkhtmltopdf 0.12.6**. Los PDF de wkhtmltopdf tuvieron una página y fallaron el control de texto extraíble. Sus resultados de validación figuran en los datos, y las cifras de rendimiento corresponden a salidas que pasaron el control.

El control de texto busca marcadores de contenido. En el certificado, la extracción del título de KrabPdf devolvió `Certifcado` en la ligadura `fi`. El nombre, el folio y el número de página pasaron la comprobación.

## Resultados

Con cuatro trabajos y procesos residentes, la factura editorial alcanzó **542,83 PDF/s** con KrabPdf y **99,50 PDF/s** con Chromium. El p95 fue de **11,43 ms** y **54,04 ms**, respectivamente. El RSS agregado alcanzó **49,68 MiB** para KrabPdf y **1.080,07 MiB** para Chromium.

[Comparación de los seis documentos y archivos HTML](../../#rendimiento) · [Datos por ensayo](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/specimens-linux.json) · [Reproducir la corrida](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#reproducir-el-benchmark-del-specimen-book)
