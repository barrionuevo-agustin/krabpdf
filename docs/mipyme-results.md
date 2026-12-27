# Verificación de compatibilidad con Mipyme

Las entradas son HTML generado por Razor desde las plantillas originales con datos sintéticos. Los PDF de referencia reproducen las opciones de print-center con Chrome Headless Shell 135.0.7049.42. KrabPdf se ejecutó en Windows x64 con las fuentes del sistema. [Cómo repetir los casos](../tests/mipyme/README.md)

| Casos | Páginas por caso | Comprobaciones aprobadas |
| --- | --- | --- |
| Factura B de un ítem y factura A de 65 ítems | 2 y 10 | Ítems y orden de las filas, importes, numeración por copia y ubicación por página de las etiquetas de original, duplicado, totales y CAE. El QR se decodificó en todas las páginas. |
| Remito calibrado y calibrado con traslación de 2 × 3 mm y escala de 0,96 | 1 en ambos | Papel de 190 × 150 mm y origen del texto de control dentro de 0,5 mm de la referencia. |
| Remito normal, presupuesto, orden de compra, recibo y recibo anulado | 1 por caso | Cantidad y tamaño de páginas, presencia de los campos de control en la página prevista. |
| Orden de pago ordinaria y orden de 25 aplicaciones | 1 y 2 | Distribución por página de comprobantes, retenciones, pagos, firmas y recibo de conformidad en el caso largo. |
| Documento clínico, clínico con logo PNG, clínico con logo WebP y lote clínico | 1, 1, 1 y 2 | Salto por documento en el lote, referencia, paciente y numeración en el pie inferior. Imágenes visibles con un tamaño dentro de 0,5 pt de la referencia y una posición dentro de 3 pt. |

Las cuatro interfaces produjeron el mismo SHA-256 con la factura A de 65 ítems en Windows x64. La prueba usó los binarios descargados de la release, el NuGet instalado desde un origen local, la CLI con archivos y entrada y salida estándar, y el servidor con REST y gRPC. En .NET, la prueba también comprobó que un error de script llega al llamador y que una cancelación interrumpe un script en ejecución. [Artefactos de v0.1.0-alpha.1](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1)

La comparación verifica las señales de la tabla y tolera diferencias de composición. En algunas celdas, el signo de moneda ocupa una línea separada. El logo de control queda alrededor de 2,65 pt más arriba que en la referencia. La reproducción de operaciones usa datos sintéticos. El resultado depende de las fuentes disponibles.

En una prueba aislada se ejecutaron el handler de print-center y el cliente S3 de Mipyme con un endpoint HTTP local. El NuGet generó el PDF clínico con logo WebP. El destino recibió el mismo PDF con `application/pdf`, el bucket y la clave solicitados. El handler devolvió el evento de finalización. La validación clínica y un error de renderizado impidieron subir los casos fallidos. Queda por probar el cambio en el entorno de despliegue de Mipyme.

La verificación de la release instaló el mismo NuGet en Ubuntu 24.04 x64 y Windows x64. En cada entorno, el PDF del NuGet coincidió con los de la CLI, REST y gRPC para una entrada distribuible. La web de Astro publica estas guías y usa GSAP para las transiciones respetando la preferencia del usuario sobre movimiento. [Pruebas de v0.1.0-alpha.1](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52100800653) · [Web de KrabPdf](https://barrionuevo-agustin.github.io/krabpdf/)

El escritor compartido volvió a pasar estos 15 casos en Windows. La comparación contra el KrabPdf anterior se repitió también en Linux con Arial instalada. En cada entorno, las dos facturas mantuvieron texto, enlaces y píxeles a 144 DPI y los demás PDF quedaron idénticos byte a byte. [Comparación de cada optimización](guides/factura-linux.md)

La corrección de `white-space: nowrap` en Blitz eliminó el solapamiento entre las filas y el pie de la factura larga. La tabla invadía el pie en ocho páginas y llegaba a cruzarlo por 79,5 pt. Después de la corrección, la separación mínima fue de 50,25 pt en Windows y Linux, frente a 71,25 pt en la referencia de Chromium. Las diez páginas conservaron los mismos ítems por página, la numeración de original y duplicado y los diez QR legibles. Las 15 pruebas sintéticas volvieron a pasar en ambos entornos.
