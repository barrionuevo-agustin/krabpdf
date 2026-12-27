---
title: Línea de comandos
description: Generar PDF a partir de archivos HTML o de la entrada estándar.
---

# Línea de comandos

Desde un checkout de KrabPdf con Rust 1.101 o posterior, compilá la CLI con el archivo de dependencias del repositorio.

```shell
cargo install --locked --path .
```

Pasá el HTML y la ruta del PDF como argumentos. Usá `-` para leer de la entrada estándar o escribir a la salida estándar.

```shell
krabpdf render documento.html documento.pdf
krabpdf render - documento.pdf < documento.html
```

Podés agregar un JSON de opciones. Por ejemplo, `{"readySelector":"#ready-for-print"}` exige que el documento contenga ese selector después de ejecutar sus scripts inline.

```shell
krabpdf render factura.html factura.pdf opciones.json
```

El código de salida es `0` cuando se escribe el PDF, `1` si falla la lectura, el renderizado o la escritura y `2` si los argumentos son inválidos. Los mensajes de error van a la salida de diagnóstico.
