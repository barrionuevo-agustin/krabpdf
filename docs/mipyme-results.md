# Verificación de compatibilidad con Mipyme

La referencia se generó con Chrome Headless Shell 135.0.7049.42 y las opciones de print-center. Las entradas son HTML generado por Razor desde las plantillas originales con datos sintéticos. KrabPdf se ejecutó en Windows x64 con las fuentes del sistema.

| Caso | Referencia | KrabPdf | Resultado |
| --- | ---: | ---: | --- |
| Remito calibrado de 190 × 150 mm | 1 página | 1 página | Aprobó la comparación de tamaño y posición del texto de control. |
| Remito con traslación de 2 × 3 mm y escala de 0,96 | 1 página | 1 página | Aprobó la misma comparación con la transformación aplicada. |
| Factura B de un ítem | 2 páginas | 2 páginas | Conserva los ítems, totales y QR decodificables. Falta la etiqueta «Duplicado» en la segunda página. |
| Factura A de 65 ítems | 10 páginas | 12 páginas | Conserva los ítems de ambas copias. Difieren los cortes y las etiquetas. El QR se decodificó en siete de las doce páginas. |

La diferencia de factura larga aparece antes de escribir el PDF. Blitz representa una fila de tabla mediante las cajas de sus celdas, que KrabPdf utiliza para implementar `offsetHeight`. Los textos largos ocupan tres líneas en el layout de KrabPdf y dos en la referencia en el caso observado. A eso se suma una diferencia de fragmentación que afecta a las etiquetas con posición absoluta.

En Windows x64, la CLI, un proyecto .NET con el NuGet instalado desde un origen local, REST y gRPC produjeron exactamente los mismos bytes al renderizar la factura B. El NuGet también devolvió al llamador el error de un script y canceló un script en ejecución. La web estática se compiló localmente con las cuatro guías.

La suite [de pruebas de Mipyme](../tests/mipyme/README.md) permite repetir los casos y falla si cambia la paginación, los ítems por página, las etiquetas, los QR o las coordenadas del caso calibrado. Quedan por validar el resto de las plantillas, el NuGet en Linux x64, la integración con print-center y la publicación de la web.
