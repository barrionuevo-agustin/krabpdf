---
title: Compatibilidad HTML y CSS
description: Opciones de página y límites de la versión preliminar de KrabPdf.
---

# Compatibilidad HTML y CSS

KrabPdf usa Blitz y Fulgur para estilo, layout y PDF, con un runtime QuickJS embebido para scripts inline. Las interfaces usan las mismas opciones y dependen de las fuentes disponibles en el host para resolver los nombres CSS.

- **Papel y márgenes.** La configuración acepta `paperSize` con `widthMm` y `heightMm`, y `margins` con `topMm`, `rightMm`, `bottomMm` y `leftMm`. El motor lee tamaño y márgenes de `@page` cuando los omitís.
- **Imágenes.** El motor admite imágenes rasterizadas embebidas en `img[src]` mediante URI `data:` y aplica un límite de píxeles por imagen. Los recursos de red y archivos quedan fuera del renderizado.
- **JavaScript.** Se admiten scripts inline clásicos, eventos básicos de carga, creación y consulta de elementos, clases, estilos, mutación y medición de cajas. El tiempo, memoria y operaciones del DOM tienen límites. Podés usar `javaScript: false` para omitir scripts y `readySelector` para exigir que aparezca un elemento antes de imprimir.

La edición preliminar todavía presenta diferencias frente a Chromium en los cortes de página, el ancho de las columnas y algunas etiquetas de las facturas Mipyme. La validación compara datos, páginas, medidas y QR de modelos sintéticos. Los remitos calibrados y las facturas se siguen validando por separado.
