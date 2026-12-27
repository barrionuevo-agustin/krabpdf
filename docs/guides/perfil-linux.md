---
title: Perfilado y optimización en Linux
description: Perfil de CPU de KrabPdf y comparación de rendimiento, latencia y RAM antes y después de optimizar el renderizado.
---

# Perfilado y optimización en Linux

Una corrida posterior midió por separado la reutilización del CSS base y la escritura de un solo PDF por factura. [Factura larga de Mipyme bajo carga](https://barrionuevo-agustin.github.io/krabpdf/docs/factura-linux/)

## Por qué se frenaba la escala

Perfilamos el servidor publicado v0.1.0-alpha.1 en Ubuntu 24.04 x64 sobre un AMD EPYC 9V45 con cuatro vCPU visibles. Usamos `perf record` con el evento `cpu-clock` a 99 Hz y pilas DWARF. El perfil se tomó después de calentar las conexiones y los trabajadores. [Captura original](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52125654072) · [Herramientas perf de Linux](https://docs.kernel.org/admin-guide/perf-security.html)

Para el informe de tres páginas, el proceso pasó de usar **3,45 vCPU** con cuatro solicitudes simultáneas a **3,62 vCPU** con ocho. El trabajo de CPU por PDF subió de **74,2 ms** con una simultánea a **104,8 ms** con cuatro y **106,9 ms** con ocho. El servidor ya se acercaba a la capacidad de la máquina y las solicitudes adicionales competían por tiempo de CPU.

La inicialización de Fontconfig acumuló **28,7 % de las muestras inclusivas** para el remito, **23,6 %** para el informe y **7,6 %** para el libro, con cuatro simultáneas. El informe también ejecutaba un layout desde la etapa de JavaScript antes del layout que usaba para el PDF. En el libro, el perfil concentró más trabajo en texto, tablas y dibujo de páginas. Los porcentajes inclusivos cuentan el costo de las funciones llamadas desde cada función.

## Cambios

- **Fuentes del sistema.** En Linux, Fontique reutiliza un catálogo Fontconfig por proceso y acota la caché de coincidencias de fuentes alternativas. Las fuentes y preferencias de cada documento conservan su propio estado. Reiniciá el servidor para incorporar cambios en las fuentes instaladas. [Dependencia y parche](https://github.com/barrionuevo-agustin/krabpdf/tree/master/vendor/fontique)
- **Layout de JavaScript.** Cuando las reglas de página excluyen las hojas independientes y el script no midió tablas, la etapa del script entrega el HTML al renderizador después de validar el tamaño y la profundidad del DOM. El DOM sigue resolviendo el layout cuando JavaScript pide una medida y cuando hay que preservar hojas o tablas ya paginadas.

## Comparación antes y después

El benchmark descarga la release publicada y compila el servidor optimizado con Rust 1.101. Ambas variantes corren en el mismo runner, intercaladas, para cada documento y nivel de concurrencia. Cada celda usa tres ensayos de seis segundos, con conexiones HTTP persistentes y tres conversiones de calentamiento por cliente. La tabla muestra la mediana de los ensayos para PDF válidos por segundo, latencia p95 y tiempo de CPU por PDF. Para RAM, usa el mayor pico de memoria residente del servidor (`VmHWM`) entre los tres ensayos.

La prueba corrió en Ubuntu 24.04.5 x64, con cuatro vCPU AMD EPYC 9V74 y 15,6 GiB de RAM. Compara la release **v0.1.0-alpha.1** con el commit **`e67f0b4`**. Los documentos son el remito de una página, el informe con JavaScript de tres páginas y el libro de 280 filas y ocho páginas de las pruebas originales. [Ejecución pareada](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52126361393) · [Benchmark original en Linux](https://barrionuevo-agustin.github.io/krabpdf/docs/rendimiento-linux/)

<div class="table-scroll" role="region" aria-label="Rendimiento, latencia, memoria y CPU antes y después" tabindex="0">

| Documento | Simultáneas | PDF/s antes → después | p95 (ms) | RAM pico (MiB) | CPU (ms/PDF) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Remito | 1 | 65,5 → 250,5 | 17,1 → 4,9 | 23,3 → 23,9 | 15,1 → 3,8 |
| Remito | 2 | 119,2 → 449,7 | 21,2 → 5,4 | 27,6 → 28,0 | 16,4 → 4,2 |
| Remito | 4 | 171,4 → 672,5 | 29,2 → 8,6 | 45,7 → 41,9 | 19,7 → 4,4 |
| Remito | 8 | 182,2 → 782,4 | 58,6 → 16,3 | 59,3 → 62,2 | 19,9 → 4,3 |
| Informe | 1 | 13,2 → 63,4 | 86,1 → 17,7 | 28,6 → 28,9 | 75,6 → 15,6 |
| Informe | 2 | 23,7 → 111,9 | 97,1 → 22,0 | 36,7 → 37,4 | 83,1 → 17,5 |
| Informe | 4 | 32,0 → 149,7 | 144,3 → 32,3 | 57,8 → 64,5 | 109,2 → 21,9 |
| Informe | 8 | 33,2 → 155,2 | 282,5 → 66,9 | 86,4 → 93,0 | 110,1 → 22,5 |
| Libro | 1 | 22,4 → 30,5 | 51,7 → 37,9 | 47,2 → 47,6 | 44,3 → 32,6 |
| Libro | 2 | 40,2 → 52,3 | 55,9 → 43,4 | 75,8 → 76,3 | 49,3 → 37,9 |
| Libro | 4 | 50,0 → 63,5 | 101,4 → 80,0 | 151,1 → 147,1 | 70,5 → 55,0 |
| Libro | 8 | 49,2 → 61,9 | 219,1 → 176,7 | 257,9 → 277,8 | 74,5 → 59,0 |

</div>

Con cuatro simultáneas, el informe multiplicó por **4,67** los PDF por segundo y usó **80 % menos CPU por PDF**. Su pico de RAM subió **6,7 MiB**. En el servidor optimizado, de cuatro a ocho simultáneas el informe ganó **3,7 %** de rendimiento, con un p95 que pasó de **32,3 a 66,9 ms**. En ese mismo tramo el remito ganó **16,4 %** y el libro perdió **2,5 %** de rendimiento.

Volvimos a perfilar a cuatro y ocho simultáneas. Después del calentamiento, la inicialización de Fontconfig dejó de aparecer con el umbral de reporte de 0,5 % de las muestras. En el informe a cuatro simultáneas, el análisis de la hoja de estilos base de Blitz representó cerca del **23 % de las muestras inclusivas**. En el libro, el dibujo de páginas, el layout de tablas y el texto siguieron acumulando muestras. Las dos capturas de `perf` se hicieron en runners distintos y la prueba pareada mide el efecto conjunto de los cambios en un solo runner. [Resumen del perfil original](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-profile-before.json) · [Resumen del perfil optimizado](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-profile-after.json)

## Verificación y datos

La corrida completó **66.223 PDF válidos** en **72 ensayos**, con cero errores. Los tres documentos generados de forma aislada en Linux coincidieron byte a byte con la release. Además, el binario optimizado pasó los 15 casos sintéticos de Mipyme en Windows. [Igualdad de PDF y hashes](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-optimization-equivalence.json) · [Resultados por ensayo](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-optimization-x64.json) · [Instrucciones para reproducirlo](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#perfil-y-comparación-pareada)
