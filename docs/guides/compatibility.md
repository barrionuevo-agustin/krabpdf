---
title: Compatibilidad HTML y CSS
description: Opciones de página y límites de la versión preliminar de KrabPdf.
---

# Compatibilidad HTML y CSS

KrabPdf usa Blitz y Fulgur para estilo, layout y PDF, con un runtime QuickJS embebido para scripts inline. Las interfaces usan las mismas opciones y dependen de las fuentes disponibles en el host para resolver los nombres CSS. En las compilaciones optimizadas de Linux, un proceso persistente vuelve a descubrir fuentes instaladas al reiniciarse.

- **Papel y márgenes.** La configuración acepta `paperSize` con `widthMm` y `heightMm`, y `margins` con `topMm`, `rightMm`, `bottomMm` y `leftMm`. Cuando omitís esas opciones y las reglas de `@page`, el papel es A4 y el margen de página es cero.
- **Pie de página.** Si configurás un margen inferior, podés usar `footer` con `text` a la izquierda y `pageNumberFormat` a la derecha. Un formato como `"Página {page} de {pages}"` inserta el número de la página y el total.
- **Imágenes.** El motor admite PNG, JPEG, GIF y WebP embebidos en `img[src]` mediante URI `data:` y limita el tamaño de las imágenes. Los recursos de red y archivos quedan fuera del renderizado.
- **JavaScript.** Se admiten scripts inline clásicos, eventos básicos de carga, creación y consulta de elementos, clases, estilos, mutación y medición de cajas. El tiempo, memoria y operaciones del DOM tienen límites. Podés usar `javaScript: false` para omitir scripts y `readySelector` para exigir que aparezca un elemento antes de imprimir.

Los cortes de página y la composición dependen del CSS y de las fuentes disponibles. El Specimen Book reúne ejemplos de tablas, SVG, código de barras y diseño de página. [Documentos medidos y metodología](../rendimiento/)
