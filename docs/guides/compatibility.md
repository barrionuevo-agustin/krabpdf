---
title: Compatibilidad HTML, CSS y JavaScript
description: Cobertura de la beta de KrabPdf y diferencias entre la CLI, Rust, .NET, REST y gRPC.
---

# Compatibilidad HTML, CSS y JavaScript

La beta está orientada a plantillas de impresión que controla tu aplicación, como facturas, informes y etiquetas. Esta guía describe el alcance de la compilación en desarrollo. [Versión publicada v0.1.0-alpha.6](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6)

## HTML y recursos

- Pasá un documento o fragmento HTML en UTF-8. La cobertura incluye encabezados, párrafos, listas, tablas y elementos de estructura como `header`, `main` y `footer`.
- Incluí los estilos con `<style>` o atributos `style`. Usá SVG inline para gráficos y códigos de barras. Para `<img src>`, embebé PNG, JPEG, GIF o WebP con URI `data:`. Los recursos de red y del sistema de archivos quedan fuera del renderizado, incluso cuando la CLI recibe un archivo de entrada.
- Usá fuentes instaladas en el sistema que renderiza. Fijá las mismas familias y versiones en tus entornos si necesitás conservar la paginación. Reiniciá los procesos persistentes después de instalarlas. Las fuentes web con `@font-face` quedan fuera de la cobertura de la beta.

## CSS de impresión

- **Composición.** Bloques y texto en línea, tablas, Flexbox y configuraciones de Grid como las del catálogo. La cobertura incluye tipografía, colores, bordes y ejemplos de posicionamiento absoluto y fijo. Revisá la fragmentación de tablas, Flexbox y Grid cuando el contenido cruza páginas.
- **Paginación.** Definí el tamaño y los márgenes con `@page`. Podés usar saltos con `break-before`, `break-after` y `break-inside`, cajas de margen y contadores de página. Ubicá las reglas de impresión en el nivel principal de `<style>` y `@page`. La composición evalúa los estilos con el medio `screen`, por lo que `@media print` queda fuera de esta cobertura.
- **Papel y márgenes.** Pasá `paperSize` con `widthMm` y `heightMm`, y `margins` con `topMm`, `rightMm`, `bottomMm` y `leftMm`. Sin opciones ni reglas de `@page`, el papel es A4 y el margen de página es cero.
- **Pie de página.** Reservá un margen inferior y configurá `footer` con `text` a la izquierda y `pageNumberFormat` a la derecha. `"Página {page} de {pages}"` inserta el número de página y el total.

El catálogo y las regresiones muestran las combinaciones verificadas, entre ellas facturas de varias páginas y etiquetas con códigos legibles. [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/es/#specimens) · [Pruebas de regresión](https://github.com/barrionuevo-agustin/krabpdf/tree/master/tests/render)

## JavaScript y DOM

QuickJS ejecuta los `<script>` inline clásicos en orden de documento. Procesa los trabajos pendientes de `Promise` antes y después de despachar `DOMContentLoaded` y `load`, incluida la función `window.onload`. Los scripts vienen habilitados. Usá `javaScript: false` para omitirlos.

| Operación | API disponible |
| --- | --- |
| Consultar o crear elementos | `document.getElementById`, `document.querySelector`, `document.createElement`, `document.body`, `document.documentElement` |
| Editar elementos | `textContent`, escritura de `innerHTML`, `id`, `className`, `getAttribute`, `setAttribute`, `classList.add/remove/contains`, asignaciones a `style` y `style.setProperty` |
| Armar el documento | `appendChild`, `removeChild`, `cloneNode` |
| Medir cajas | `offsetWidth` y `offsetHeight` en píxeles CSS |

Con `readySelector`, el motor exige que exista un elemento al terminar los scripts, o en el documento inicial si JavaScript está desactivado. La comprobación ocurre una vez y falla si el selector no encuentra el elemento. La memoria y las operaciones sobre el DOM tienen límites. Los módulos, `<script src>`, temporizadores, `fetch`, almacenamiento del navegador y APIs de interacción quedan fuera de la beta.

## Diferencias entre interfaces

Todas las interfaces usan las mismas opciones de página, JavaScript, comprobación de preparación y plazo de renderizado. El límite predeterminado es de **4 MiB de HTML medidos en bytes UTF-8**, incluso con JavaScript desactivado.

| Interfaz | Entrada, salida y nombres de opciones | HTML estático de más de 4 MiB |
| --- | --- | --- |
| CLI | Archivo o stdin a archivo o stdout. Opciones JSON en `camelCase`, como `readySelector`. | Hasta 16 MiB con `maxHtmlBytes`. |
| Rust | `render(&str, &RenderOptions)` devuelve `Vec<u8>` o `RenderError`. Campos en `snake_case`, como `ready_selector`. | Hasta 16 MiB con `max_html_bytes`. |
| .NET | `RenderAsync` recibe un `string` y devuelve `byte[]`. Propiedades en `PascalCase`, como `ReadySelector`. | Hasta 16 MiB con `MaxHtmlBytes`. |
| REST | `POST /v1/render` recibe JSON con `html` y `options` en `camelCase`. Devuelve `application/pdf`. | `maxHtmlBytes` puede subir el límite, pero todo el cuerpo JSON debe caber en 8 MiB. El JSON agrega bytes al HTML. |
| gRPC | `krabpdf.v1.Renderer/Render` recibe Protobuf y devuelve `RenderResponse.pdf`. Los campos del contrato usan `snake_case`. | El HTML tiene un tope de 4 MiB y la solicitud completa de 8 MiB. El contrato carece de `max_html_bytes`. |

Para superar 4 MiB, desactivá JavaScript y configurá el límite de HTML en la interfaz que lo admita. REST y gRPC limitan la respuesta PDF a **32 MiB**.

El plazo de renderizado admite de 1 a 120.000 ms y vale 30.000 ms por defecto. En el servidor en desarrollo, un vencimiento devuelve HTTP `504` o gRPC `DEADLINE_EXCEEDED`. gRPC puede acortarlo con `grpc-timeout`. En Rust usá `render_cancellable` con un `CancellationToken`, y en .NET pasá el token de cancelación a `RenderAsync`. La CLI comunica los fallos por stderr y el código de salida. [Guía del servidor](https://barrionuevo-agustin.github.io/krabpdf/es/docs/server/#límites) · [Contrato Protobuf](https://github.com/barrionuevo-agustin/krabpdf/blob/master/server/proto/render.proto)

## Calibración de impresión

- **Tamaño físico del PDF.** Usá `mediaBoxSize` con `widthMm` y `heightMm` para igualar el tamaño físico de un PDF de referencia. La composición y los saltos de página siguen `paperSize` y `@page`.
- **Escala de impresión.** `contentScale` escala desde la esquina superior izquierda después de paginar. El valor predeterminado es `1`.
- **Posición del pie.** `topInsetMm` baja el pie dentro del margen inferior. `leftInsetMm` y `rightInsetMm` desplazan el texto hacia adentro desde el borde correspondiente.
- **Ajuste de márgenes al píxel.** `snapCssPageMargins` redondea los márgenes definidos en `@page` al píxel CSS más cercano. Los valores heredados de `margins` mantienen su precisión física.
