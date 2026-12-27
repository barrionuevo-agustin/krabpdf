---
title: Rendimiento y comparativas
description: Mediciones reproducibles de tiempo, memoria y fidelidad de KrabPdf frente a Chromium, WeasyPrint y wkhtmltopdf.
---

# Rendimiento y comparativas

Medimos el tiempo de conversión y la memoria residente con tres documentos sintéticos. La corrida en Windows del 27 de diciembre de 2026 incluyó 855 conversiones medidas. KrabPdf obtuvo la menor latencia mediana entre los procesos nuevos que completaron cada caso. Con el motor cargado, el informe de tres páginas tardó 30,5 ms desde .NET y 36,3 ms por REST. [Resultados en Linux y bajo carga concurrente](https://barrionuevo-agustin.github.io/krabpdf/docs/rendimiento-linux/)

## Condiciones

- **Equipo.** Windows x64, compilación 26300, AMD Ryzen AI MAX+ 392, 12 núcleos, 24 hilos y 59,6 GiB de RAM visibles para el sistema.
- **Versiones.** KrabPdf 0.1.0-alpha.1, Chrome Headless Shell 159.0.8154.112 y 135.0.7049.42, WeasyPrint 70.0 y wkhtmltopdf 0.12.6 con Qt parcheado. La rama 135 es la referencia de Mipyme. [KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1) · [Chrome for Testing](https://googlechromelabs.github.io/chrome-for-testing/) · [WeasyPrint](https://github.com/Kozea/WeasyPrint/releases/tag/v70.0) · [wkhtmltopdf](https://github.com/wkhtmltopdf/packaging/releases/tag/0.12.6-1)
- **Entradas.** Remito estático A5 de una página, informe de tres páginas con JavaScript inline y QR, y libro estático A4 de ocho páginas con 280 filas. Todos usan Arial como primera opción y todos sus recursos están embebidos.
- **Verificación.** Comprobamos páginas, tamaño de papel con tolerancia de 2 pt y marcadores de contenido. En el informe verificamos los identificadores de las 18 filas, el total, los contadores de página, las tres incidencias y el QR decodificado. En el libro verificamos los 280 identificadores y las 35 filas por página.
- **Estadística.** Una conversión a la vez, tres calentamientos descartados por combinación y un orden pseudoaleatorio fijo. p50 es la mediana. p95 se toma por rango más próximo. Los tiempos se midieron fuera de la comprobación del PDF.

## Proceso nuevo

Cada conversión arranca un ejecutable con el mismo archivo HTML y termina con un PDF en disco. Las 25 repeticiones por combinación incluyen el arranque, la escritura y la salida del proceso. Chromium usa un perfil nuevo en cada ejecución. El equipo conserva la caché normal del sistema operativo. [CLI de Chrome Headless](https://developer.chrome.com/docs/automation-and-testing/headless-cli)

Cada celda indica **p50 / p95 en ms** y la **mediana del pico de RSS en MiB**.

<div class="table-scroll" role="region" aria-label="Resultados con proceso nuevo" tabindex="0">

| Motor | Remito · 1 pág. | Informe · 3 págs. | Libro · 8 págs. |
| --- | ---: | ---: | ---: |
| KrabPdf | **52,9 / 63,0** · 16,3 MiB | **77,9 / 87,9** · 25,7 MiB | **91,0 / 98,5** · 33,8 MiB |
| Chrome 159 | 327,9 / 391,1 · 238,7 MiB | 394,2 / 448,6 · 247,7 MiB | 403,6 / 465,8 · 278,1 MiB |
| Chrome 135 · Mipyme | 332,5 / 385,3 · 235,3 MiB | 410,1 / 463,9 · 247,2 MiB | 431,9 / 485,5 · 276,2 MiB |
| WeasyPrint | 683,4 / 705,0 · 90,9 MiB | Salida incompleta | 1.114,8 / 1.202,3 · 120,6 MiB |
| wkhtmltopdf | 270,2 / 289,5 · 45,5 MiB | Salida incompleta | 319,3 / 330,7 · 49,4 MiB |

</div>

WeasyPrint generó las tres páginas del informe sin las filas ni el total calculados por JavaScript. wkhtmltopdf generó dos páginas y también omitió las filas y el total. La latencia de esas salidas está en los datos brutos. Para el remito estático, WeasyPrint produjo el PDF más pequeño de la corrida, con 9,5 KiB frente a 41,4 KiB de KrabPdf.

## Motor cargado

Cada combinación tiene 40 repeticiones. El NuGet mide la llamada a `KrabPdf.RenderAsync` con el HTML ya en memoria. REST mide desde que el cliente local prepara la solicitud hasta recibir los bytes, con la conexión reutilizada y un trabajador. Chrome reutiliza navegador y pestaña, vuelve a cargar el HTML y espera las fuentes e imágenes antes de pedir el PDF por DevTools. El navegador devuelve el PDF en memoria. La prueba de WeasyPrint y wkhtmltopdf se limitó a sus ejecutables de línea de comandos. [Chrome Headless Shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell)

<div class="table-scroll" role="region" aria-label="Resultados con el motor cargado" tabindex="0">

| Interfaz | Remito · 1 pág. | Informe · 3 págs. | Libro · 8 págs. |
| --- | ---: | ---: | ---: |
| KrabPdf NuGet | **6,5 / 7,6** · 54,8 MiB | **30,5 / 33,7** · 60,6 MiB | **41,3 / 45,1** · 71,7 MiB |
| KrabPdf REST | 7,2 / 16,9 · 29,2 MiB | 36,3 / 40,8 · 32,7 MiB | 46,2 / 51,3 · 43,5 MiB |
| Chrome 159 · DevTools | 16,3 / 26,3 · 313,8 MiB | 47,9 / 58,2 · 314,2 MiB | 200,7 / 219,0 · 317,5 MiB |
| Chrome 135 · DevTools | 28,7 / 33,2 · 277,3 MiB | 106,2 / 123,8 · 276,7 MiB | 222,8 / 236,2 · 281,5 MiB |

</div>

En el informe, REST redujo la mediana de tiempo un **24 %** frente a Chrome 159 reutilizado y un **66 %** frente al Chrome 135 de referencia. Los picos muestreados fueron **32,7 MiB** para REST, **314,2 MiB** para Chrome 159 y **276,7 MiB** para Chrome 135. El NuGet registró una media de tiempo de CPU de 6,6 ms en el remito, 33,2 ms en el informe y 43,4 ms en el libro. Cada fila incluye el costo propio de su interfaz.

## Lectura de la memoria

La memoria es la mediana de los picos de RSS observados. Un hilo intenta muestrear el proceso y sus descendientes cada 5 ms. La suma puede contar páginas compartidas varias veces y puede perder picos breves. En el modo persistente, el valor incluye .NET, el servidor REST o el navegador completo según la fila. El JSON también guarda el RSS antes de los calentamientos y la media de tiempo de CPU del proceso de KrabPdf en .NET y REST.

Estas cifras corresponden a una máquina Windows y una conversión simultánea. [Reproducir la prueba](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks) · [Datos por muestra](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/windows-x64.json)
