---
title: Benchmarks del Specimen Book
description: Comparación de latencia, rendimiento y memoria para seis documentos del Specimen Book en Linux.
---

# Benchmarks del Specimen Book

La corrida ampliada usó los seis documentos de la vista impresa en español. Cada motor recibió los mismos bytes de HTML, CSS y fuentes embebidas. La máquina usó Debian 13 x64 en Docker sobre WSL2, con cuatro CPU lógicas asignadas de un AMD Ryzen AI Max+ 392. [Ver resultados por espécimen](../../#rendimiento) · [Abrir el catálogo](../../#specimens)

## Condiciones

- **Proceso nuevo por PDF.** Los programas leyeron los HTML y escribieron el PDF en `tmpfs`. Se midió desde el lanzamiento hasta la salida del proceso. En PdfPecker, eso incluye el arranque de .NET 10. Cada ensayo inició 12 conversiones con un trabajador o 16 con cuatro trabajadores.
- **Proceso residente.** KrabPdf recibió los HTML por REST, Chromium usó CDP y Gotenberg 9.17.0 slim usó su convertidor integrado en `/forms/convert/html`. Todas las conexiones usaron loopback. Cada trabajador hizo tres conversiones de calentamiento y luego convirtió durante dos segundos. Se incluyó el tiempo necesario para terminar las conversiones que seguían en curso al finalizar la ventana.
- **Métricas.** PDF/s y p95 son las medianas de tres ensayos por conjunto de motor, espécimen y concurrencia. La RAM reportada es el mayor RSS agregado observado en el árbol de procesos, muestreado cada 5 ms. Al sumar RSS por proceso, las páginas compartidas pueden contarse más de una vez.
- **Salida.** El control verifica que cada PDF esté completo y que tenga una página A4, los marcadores de texto extraíble y, para la etiqueta, un código de barras legible con el valor `FM0248`. Se valida cada PDF distinto de un ensayo en ambas modalidades. Para aparecer en la comparación, un competidor debe aprobar los seis documentos con ambos niveles de concurrencia en su modalidad. Las filas de KrabPdf corresponden a las mediciones que aprobó en cada documento.

## Resultados

Los resultados reúnen 294 ensayos y 50.709 PDF validados. El reporte financiero se volvió a medir con la compilación local de KrabPdf `0.1.0-alpha.3+ligatures`. Los otros cinco documentos corresponden a la versión publicada `0.1.0-alpha.3`. El informe JSON registra las versiones, los SHA-256 de los HTML y las comprobaciones por ensayo.

[Comparación de los seis documentos y archivos HTML](../../#rendimiento) · [Datos por ensayo](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/specimens-linux.json) · [Reproducir la corrida](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#reproducir-el-benchmark-del-specimen-book)
