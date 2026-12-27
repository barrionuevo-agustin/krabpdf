# Plan de compatibilidad con Mipyme

KrabPdf recibe el HTML que ya produce Razor y devuelve un PDF. NuGet carga la biblioteca Rust en el proceso de .NET. La CLI y el servidor REST/gRPC llaman al mismo núcleo. Las plantillas se conservan y print-center cambia su llamada al renderizador. La validación de los documentos, la subida a S3 y la publicación del resultado siguen a cargo de print-center.

La factura debe funcionar con el HTML completo que genera `Invoice.cshtml`, incluido su script inline. Con el mismo HTML, opciones y fuentes, las tres interfaces deben devolver el mismo contenido y la misma distribución en páginas. La compatibilidad con Chromium se evalúa sobre el documento impreso y sus datos.

La primera publicación de KrabPdf incluirá guías de uso en GitHub y un sitio estático en Astro que publique esas mismas guías.

## Referencias observadas

Los tres PDF aportados se generaron con Chromium y Skia/PDF m135. Sus páginas están en formato A4 con `MediaBox` de 595,92 × 841,92 puntos. Los PDF se usan como referencia visual local. Las pruebas publicables se preparan con datos sintéticos.

| Documento | Páginas | Comportamiento que debe conservarse en un caso equivalente |
| --- | ---: | --- |
| Orden de pago | 2 | La primera contiene comprobantes, retenciones, pagos, totales y firmas. El recibo de conformidad empieza en la segunda con su importe y firma. |
| Recibo de pago | 1 | Comprobantes, retenciones, pagos, notas y total caben en una página, con sus columnas alineadas. |
| Factura A | 2 | Original y duplicado en hojas distintas, con columnas de impuesto y subtotal, bloque de totales, CAE y QR en cada copia. |

Los PDF muestran el resultado final. Para una comparación automatizada de cada uno contra KrabPdf se necesita el HTML correspondiente y su configuración de impresión. El primer conjunto reproducible debe generar HTML y PDF de referencia a partir del mismo modelo sintético.

## Etapas y criterios de salida

### 1. Crear las referencias reproducibles

Usar las plantillas existentes con un programa de prueba que invoque Razor y capture el HTML antes del renderizado. Generar el PDF de referencia con la configuración de impresión actual. Las comparaciones deben cubrir dimensiones, cantidad de páginas, presencia y orden del texto, posición de bloques y decodificación del QR. Registrar las fuentes y opciones junto al caso de prueba. Definir la tolerancia de coordenadas con mediciones de los documentos, en particular para papel preimpreso.

Añadir una factura con descripciones largas y más de una página por copia, una sin columnas de impuesto, un recibo anulado y una orden de pago con tablas extensas. Incluir presupuesto, orden de compra, remito normal, remito calibrado, documento clínico y lote clínico. En el lote, comprobar el salto por documento y el pie de página con referencia, paciente y numeración. En el remito calibrado, medir los campos con y sin desplazamiento y escala.

### 2. Probar los componentes Rust con la factura

Elegir el motor de layout y el escritor de PDF con dos pruebas iniciales. La primera debe generar original y duplicado a partir del HTML de la factura, sin pasos específicos del documento en print-center. La segunda debe conservar las coordenadas físicas de un remito calibrado con dimensiones personalizadas.

Integrar un runtime JavaScript embebido al núcleo. La factura necesita que `window.onload` corra tras cargar el documento y sus recursos disponibles. El runtime necesita creación, consulta y mutación de nodos, `innerHTML`, `textContent`, `classList`, estilos inline y clonación. Al leer `offsetHeight` tras una mutación, el motor debe actualizar el layout y devolver la medida de la misma geometría que se imprimirá. Usar `#ready-for-print` como condición de finalización configurable para comprobar que la factura terminó de armarse.

Probar presupuestos de ejecución, memoria y nodos, además de cancelación cuando el runtime y el layout puedan interrumpirse. Admitir recursos embebidos y bloquear el acceso a red y archivos por defecto. El renderizado debe devolver un error si falla el script o no aparece el selector solicitado, para evitar que print-center suba un PDF de factura incompleto. Mantener una opción para deshabilitar JavaScript en documentos clínicos.

### 3. Entregar los puntos de entrada

Publicar una biblioteca Rust con opciones de renderizado compartidas y una CLI que acepte HTML desde archivo o entrada estándar. Empaquetar el NuGet con binarios nativos para Linux x64 y Windows x64 y la llamada `KrabPdf.RenderAsync(html, options, cancellationToken)`. Exponer el mismo contrato en REST y gRPC. Verificar instalación y renderizado de la factura desde las tres interfaces antes de declarar alcanzada la compatibilidad inicial.

### 4. Documentar el uso y publicar la web

El `README.md` será la entrada desde GitHub, con el estado del proyecto, el inicio rápido y enlaces a las guías. El contenido de uso vivirá en `docs/guides/` como Markdown legible desde GitHub. Se escribirá junto con cada interfaz para que refleje los nombres, opciones y errores que entregue esa versión.

| Guía | Contenido mínimo |
| --- | --- |
| NuGet y .NET | Instalación, sistemas y arquitecturas compatibles, `KrabPdf.RenderAsync`, opciones, cancelación y un ejemplo con HTML generado por Razor. |
| CLI | Instalación, renderizado desde archivo y entrada estándar, salida a archivo y códigos de error. |
| Servidor | Cómo arrancarlo y desplegarlo, una llamada REST que guarde un PDF, un cliente gRPC de ejemplo y enlaces al contrato de cada protocolo. |
| Compatibilidad | Papel y márgenes, CSS de impresión, fuentes, imágenes, JavaScript, límites de renderizado y problemas frecuentes. |

El código de Astro vivirá en `site/`. La portada presentará el motor y dará acceso directo a NuGet, CLI y servidor. La sección de documentación generará sus páginas desde `docs/guides/` con una colección de contenido. Los ejemplos de documentos usarán datos sintéticos. El sitio se construirá como web estática y se publicará en GitHub Pages mediante GitHub Actions, con `/krabpdf/` como ruta base. [Colecciones de Astro](https://docs.astro.build/en/guides/content-collections/) · [Astro en GitHub Pages](https://docs.astro.build/en/guides/deploy/github/)

Antes de cada release se debe comprobar que los ejemplos de inicio rápido generen un PDF con los artefactos de esa versión y que la web compile sin enlaces internos rotos, incluida la navegación desde `/krabpdf/`.

### 5. Validar en print-center

Probar el cambio de renderizador con datos sintéticos en el entorno de print-center. Confirmar que el documento devuelto se puede subir con el flujo de almacenamiento actual y que los errores de renderizado llegan al manejo de errores del servicio. Habilitar cada tipo de documento cuando pase su comparación con el PDF de referencia.
