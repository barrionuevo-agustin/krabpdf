---
title: Compatibilidad HTML y CSS
description: Opciones de página y límites de la versión preliminar de KrabPdf.
---

# Compatibilidad HTML y CSS

KrabPdf usa Blitz y Fulgur para aplicar estilos, componer páginas y generar el PDF. Usa QuickJS para ejecutar scripts inline. Implementa un subconjunto del CSS y de las API de un navegador. Antes de migrar una plantilla, comprobá sus saltos de página, fuentes y resultado final.

## En v0.1.0-alpha.6

El motor comparte los bytes de las fuentes entre la composición y el escritor de PDF, reduce las copias de CSS y reutiliza el mismo búfer de HTML al renderizar hojas producidas por JavaScript. Para las referencias `target-*`, la primera pasada recoge los destinos y la segunda genera el PDF. Las opciones de render y las interfaces públicas son compatibles con alpha.5.

## En v0.1.0-alpha.5

El binario nativo de Linux musl usa mimalloc para reducir la contención durante la generación simultánea de PDF. Las opciones de render y la API de .NET se mantienen.

## En v0.1.0-alpha.4

- **Papel y márgenes.** La configuración acepta `paperSize` con `widthMm` y `heightMm`, y `margins` con `topMm`, `rightMm`, `bottomMm` y `leftMm`. Cuando omitís esas opciones y las reglas de `@page`, el papel es A4 y el margen de página es cero.
- **Pie de página.** Con un margen inferior, configurá `footer` con `text` a la izquierda y `pageNumberFormat` a la derecha. Un formato como `"Página {page} de {pages}"` inserta el número de página y el total.
- **Recursos y fuentes.** Incluí el CSS en el HTML y embebé las imágenes PNG, JPEG, GIF o WebP en `img[src]` con URI `data:`. El motor renderiza sin acceso a la red ni al sistema de archivos. Los nombres de fuentes CSS se resuelven con las fuentes disponibles en el sistema. Reiniciá los procesos persistentes después de instalar fuentes.
- **JavaScript.** Los scripts inline clásicos pueden consultar y crear elementos, modificar clases y estilos y medir cajas. El tiempo, la memoria y las operaciones del DOM tienen límites. Los scripts se ejecutan por defecto. Usá `javaScript: false` para omitirlos y `readySelector` para exigir un elemento cuando el motor comprueba que el documento está listo.
- **Tiempo y tamaño de entrada.** `timeoutMs` vale 30.000 por defecto y admite entre 1 y 120.000. El límite predeterminado de HTML es de 4 MiB. En la CLI, Rust y .NET, usá `maxHtmlBytes` para admitir hasta 16 MiB con JavaScript desactivado. Consultá la [guía del servidor](https://barrionuevo-agustin.github.io/krabpdf/es/docs/server/#límites) para conocer los límites de REST y gRPC.

La CLI y REST reciben opciones en JSON con nombres en camelCase. En .NET usá las propiedades en PascalCase de `RenderOptions`. Para gRPC, consultá el [contrato Protobuf de la versión](https://github.com/barrionuevo-agustin/krabpdf/blob/v0.1.0-alpha.6/server/proto/render.proto).

## Calibración de impresión

- **Tamaño físico del PDF.** Usá `mediaBoxSize` con `widthMm` y `heightMm` para igualar el tamaño físico de un PDF de referencia. La composición y los saltos de página siguen `paperSize` y `@page`.
- **Escala de impresión.** `contentScale` escala desde la esquina superior izquierda después de paginar. El valor predeterminado es `1`.
- **Posición del pie.** `topInsetMm` baja el pie dentro del margen inferior. `leftInsetMm` y `rightInsetMm` desplazan el texto hacia adentro desde el borde correspondiente.
- **Ajuste de márgenes al píxel.** `snapCssPageMargins` redondea los márgenes definidos en `@page` al píxel CSS más cercano. Los valores heredados de `margins` mantienen su precisión física.

Encontrá ejemplos de tablas, SVG, códigos de barras y diseños de impresión en el [catálogo de ejemplos](https://barrionuevo-agustin.github.io/krabpdf/es/#specimens).
