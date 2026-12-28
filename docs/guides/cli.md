---
title: Línea de comandos
description: Generar PDF a partir de archivos HTML o de la entrada estándar.
---

# Línea de comandos

Descargá y descomprimí la [versión para Windows x64 o Linux x64](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6). El binario de Linux se verifica en Ubuntu 24.04. Los comandos de esta guía suponen que el binario está en `PATH`. Para ejecutarlo desde la carpeta descomprimida, usá `./krabpdf` en Linux o `.\krabpdf.exe` en PowerShell.

También podés compilar la CLI desde un checkout con Rust 1.101 o posterior.

```shell
cargo install --locked --path .
```

## Generá un PDF

Pasá el archivo HTML en UTF-8 y la ruta de destino del PDF como argumentos.

```sh
krabpdf render documento.html documento.pdf
```

Usá `-` para leer de la entrada estándar o escribir a la salida estándar. En Bash podés usar estos comandos.

```sh
krabpdf render - documento.pdf < documento.html
krabpdf render documento.html - > documento.pdf
```

## Pasá opciones de renderizado

Guardá las opciones en un archivo JSON y pasalo como último argumento. Por ejemplo, `{"readySelector":"#ready-for-print"}` exige un elemento que coincida con el selector cuando el motor comprueba que el documento está listo.

```shell
krabpdf render factura.html factura.pdf opciones.json
```

Consultá la [compatibilidad HTML y CSS](https://barrionuevo-agustin.github.io/krabpdf/es/docs/compatibility/) para conocer las opciones de página y los límites de JavaScript.

El código de salida es `0` cuando se escribe el PDF, `1` si falla la lectura, el renderizado o la escritura y `2` si los argumentos son inválidos. Los mensajes de error van a la salida de error estándar.
