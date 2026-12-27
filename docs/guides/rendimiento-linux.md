---
title: Rendimiento en Linux y carga concurrente
description: Comparación de HTML a PDF en Ubuntu con procesos nuevos, motores residentes y hasta ocho conversiones simultáneas.
---

# Rendimiento en Linux y carga concurrente

Repetimos en Ubuntu los tres documentos de la prueba de Windows. Con cuatro conversiones simultáneas, KrabPdf por REST produjo **130,0 remitos por segundo con 43,1 MiB**, **24,0 informes con 57,6 MiB** y **36,7 libros de ocho páginas con 166,1 MiB**. La carga completó 20.261 PDF válidos entre KrabPdf y Chrome en 72 ensayos, con cero errores. [Resultados en Windows](https://barrionuevo-agustin.github.io/krabpdf/docs/rendimiento/)

Esta fue la corrida comparativa de la release v0.1.0-alpha.1. La prueba pareada posterior mide cuánto cambió el rendimiento tras perfilar y optimizar el servidor. [Optimización en Linux](https://barrionuevo-agustin.github.io/krabpdf/docs/perfil-linux/)

## Condiciones

- **Entorno.** Ubuntu 24.04.5 x64 en runners públicos alojados por GitHub, con 4 vCPU y 15,6 GiB de RAM visibles. La corrida secuencial usó un Xeon Platinum 8573C y la prueba de carga un Xeon Platinum 8370C. Cada prueba compara los motores en su propia máquina. [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
- **Motores.** KrabPdf 0.1.0-alpha.1, Chrome Headless Shell 159.0.8154.112 y 135.0.7049.42, WeasyPrint 70.0 y wkhtmltopdf 0.12.6.1 con Qt parcheado. El NuGet es el de la release publicada. En Ubuntu, Arial se resolvió con las fuentes disponibles del sistema. [Binarios de KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1) · [Chrome for Testing](https://googlechromelabs.github.io/chrome-for-testing/) · [WeasyPrint](https://github.com/Kozea/WeasyPrint/releases/tag/v70.0) · [wkhtmltopdf](https://github.com/wkhtmltopdf/packaging/releases/tag/0.12.6.1-3)
- **Entradas.** Los SHA-256 de las tres entradas coinciden con la corrida de Windows. Son un remito estático de una página, un informe de tres páginas con JavaScript y QR, y un libro estático de ocho páginas con 280 filas.

## Carga concurrente

Reiniciamos el motor en cada ensayo e intercalamos los niveles de concurrencia en un orden reproducible. Ejecutamos tres ensayos de seis segundos por caso y nivel, tras tres calentamientos por cliente. Cada cliente conserva su conexión REST o su pestaña y mantiene como máximo una conversión pendiente. En KrabPdf, el límite de trabajadores coincide con el número de clientes. El cronómetro incluye el tiempo necesario para terminar las conversiones iniciadas al final de la ventana.

Los PDF/s son la mediana de los tres ensayos. El numerador cuenta los PDF válidos y el denominador incluye el tiempo hasta recibir las últimas respuestas. Validamos cada archivo distinto por contenido y registramos los fallos de transporte y renderizado. El p95 de la tabla es la mediana de los p95 por ensayo.

Para KrabPdf registramos el mayor máximo de RSS (`VmHWM`) informado por Linux para el proceso servidor. Para Chrome, registramos el mayor pico muestreado de RSS del árbol de procesos. Esa suma puede contar memoria compartida varias veces. Las cifras excluyen al generador de carga. [Campos de memoria de Linux en procfs](https://docs.kernel.org/filesystems/proc.html)

<div class="table-scroll" role="region" aria-label="Rendimiento, latencia y memoria por nivel de concurrencia" tabindex="0">

| Documento | Simultáneas | KrabPdf PDF/s | p95 ms | MiB | Chrome 159 PDF/s | p95 ms | MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Remito | 1 | 56,9 | 20,3 | 23,5 | 79,4 | 13,8 | 603,2 |
| Remito | 2 | 98,9 | 27,8 | 27,7 | 92,0 | 28,8 | 819,3 |
| Remito | 4 | 130,0 | 38,6 | 43,1 | 94,5 | 59,2 | 1.080,9 |
| Remito | 8 | 135,6 | 76,9 | 57,0 | 93,8 | 122,2 | 1.553,3 |
| Informe | 1 | 11,7 | 101,3 | 28,4 | 22,3 | 49,2 | 613,8 |
| Informe | 2 | 18,9 | 146,7 | 36,7 | 28,3 | 84,1 | 854,2 |
| Informe | 4 | 24,0 | 189,4 | 57,6 | 31,0 | 174,8 | 1.302,8 |
| Informe | 8 | 24,8 | 382,5 | 91,7 | 30,6 | 356,3 | 1.981,1 |
| Libro | 1 | 17,7 | 67,0 | 47,3 | 4,0 | 278,8 | 621,6 |
| Libro | 2 | 31,5 | 71,7 | 75,8 | 6,2 | 439,0 | 876,9 |
| Libro | 4 | 36,7 | 136,0 | 166,1 | 5,6 | 905,2 | 1.193,3 |
| Libro | 8 | 36,9 | 290,2 | 258,6 | 5,5 | 1.906,4 | 1.902,2 |

</div>

Subir de cuatro a ocho conversiones simultáneas aumentó la tasa del informe un 3,4 % y el pico de RAM pasó de 57,6 a 91,7 MiB. El p95 pasó de 189,4 a 382,5 ms. Cuatro fue el punto más equilibrado para este equipo y estas entradas. Chrome 159 mantuvo mayor tasa en el informe. KrabPdf mantuvo mayor tasa en el libro en todos los niveles y en el remito desde dos conversiones simultáneas.

[Datos por ensayo de carga](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-load-x64.json)

## Una conversión a la vez

La comparación secuencial repite el procedimiento de Windows. Hicimos 855 conversiones medidas, con 25 repeticiones por combinación con un proceso nuevo y 40 con el motor cargado. Cada conjunto usa tres calentamientos descartados por combinación. Las tablas indican p50 y p95 en milisegundos y la mediana del pico de RSS observado.

### Proceso nuevo

<div class="table-scroll" role="region" aria-label="Linux con proceso nuevo" tabindex="0">

| Motor | Remito · 1 pág. | Informe · 3 págs. | Libro · 8 págs. |
| --- | ---: | ---: | ---: |
| KrabPdf | **17,2 / 19,4** · 19,1 MiB | **74,3 / 75,5** · 23,7 MiB | **57,1 / 64,5** · 38,5 MiB |
| Chrome 159 | 144,8 / 154,5 · 562,0 MiB | 167,9 / 294,4 · 579,3 MiB | 272,5 / 289,6 · 619,4 MiB |
| Chrome 135 · Mipyme | 136,2 / 150,5 · 532,0 MiB | 180,3 / 493,6 · 553,4 MiB | 302,5 / 348,3 · 591,7 MiB |
| WeasyPrint | 577,6 / 599,1 · 58,4 MiB | Salida incompleta | 1.365,7 / 1.420,8 · 86,5 MiB |
| wkhtmltopdf | 27,1 / 28,5 · 34,8 MiB | Salida incompleta | 77,8 / 82,2 · 38,2 MiB |

</div>

WeasyPrint y wkhtmltopdf omitieron las filas y el total generados por JavaScript del informe. Sus tiempos para esas salidas figuran en el JSON.

### Motor cargado

<div class="table-scroll" role="region" aria-label="Linux con motor cargado" tabindex="0">

| Interfaz | Remito · 1 pág. | Informe · 3 págs. | Libro · 8 págs. |
| --- | ---: | ---: | ---: |
| KrabPdf NuGet | 14,4 / 15,9 · 110,2 MiB | 79,6 / 84,8 · 110,0 MiB | 46,6 / 53,5 · 114,3 MiB |
| KrabPdf REST | 13,6 / 15,7 · 41,5 MiB | 71,2 / 82,7 · 41,6 MiB | **46,3 / 52,9** · 44,7 MiB |
| Chrome 159 · DevTools | **12,9 / 17,6** · 606,2 MiB | **34,9 / 40,7** · 606,4 MiB | 192,6 / 207,6 · 610,1 MiB |
| Chrome 135 · DevTools | 17,1 / 18,5 · 562,6 MiB | 73,8 / 79,2 · 562,3 MiB | 221,4 / 232,7 · 568,3 MiB |

</div>

En Linux, Chrome 159 con la pestaña reutilizada tuvo menor latencia mediana para el remito y el informe. KrabPdf tuvo menor latencia mediana para el libro y menor RSS observado en los tres casos. Las mediciones por NuGet incluyen el proceso .NET.

[Reproducir la prueba](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks) · [Ejecución de Ubuntu](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52110976160) · [Datos secuenciales](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-x64.json)
