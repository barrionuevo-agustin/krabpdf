---
title: Línea de comandos
description: Generar PDF a partir de archivos HTML o de la entrada estándar.
---

# Línea de comandos

Descargá y descomprimí el binario de Windows x64 o Linux x64. El binario de Linux de esta publicación requiere glibc 2.39 o posterior. Agregá el directorio a `PATH` para usar `krabpdf` desde cualquier carpeta. [Descargar KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1)

Para el archivo Linux de `0.1.0-alpha.1`, aplicá `chmod +x krabpdf` después de descomprimirlo.

También podés compilar la CLI desde un checkout con Rust 1.101 o posterior.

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
