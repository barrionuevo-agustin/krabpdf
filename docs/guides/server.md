---
title: Servidor REST y gRPC
description: Ejecutar KrabPdf como un servicio HTTP y gRPC.
---

# Servidor REST y gRPC

El archivo de la publicación incluye `krabpdf-server` para Linux x64 con glibc 2.35 o posterior y `krabpdf-server.exe` para Windows x64. Extraelo y ejecutalo en el servidor. [Descargar KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1)

Para el archivo Linux de `0.1.0-alpha.1`, aplicá `chmod +x krabpdf-server` después de descomprimirlo.

También podés arrancar el servicio desde el repositorio con Rust 1.101 o posterior.

```shell
cargo run --locked -p krabpdf-server
```

Ambos protocolos escuchan en `127.0.0.1:8080`. `KRABPDF_LISTEN` cambia la dirección y el puerto. `KRABPDF_WORKERS` controla la cantidad máxima de renderizados simultáneos y tiene un valor inicial de `2`. `GET /healthz` responde `204` cuando el servidor acepta conexiones.

## REST

Enviá un JSON con `html` y, si las necesitás, las `options`. La respuesta exitosa tiene tipo `application/pdf`.

```shell
curl --fail-with-body --header 'Content-Type: application/json' \
  --data-binary '{"html":"<!doctype html><h1>Hola, KrabPdf</h1>"}' \
  --output documento.pdf http://127.0.0.1:8080/v1/render
```

## gRPC

El método `krabpdf.v1.Renderer/Render` recibe el HTML y las opciones en Protobuf. El campo `pdf` de la respuesta contiene los bytes del archivo. El proyecto incluye un cliente que usa HTTP/2 sobre la conexión local.

```shell
cargo run --locked -p krabpdf-server --example render_grpc -- \
  http://127.0.0.1:8080 documento.html documento.pdf
```

[Contrato Protobuf](https://github.com/barrionuevo-agustin/krabpdf/blob/master/server/proto/render.proto)

## Contenedor

```shell
docker build -t krabpdf-server .
docker run --rm -p 127.0.0.1:8080:8080 krabpdf-server
```

Para un despliegue compartido, colocá el servicio detrás de un proxy que aplique autenticación y TLS a REST y gRPC. Cada HTML admite hasta 4 MiB. El servidor rechaza solicitudes nuevas cuando se ocupan todos los trabajadores y deja las conexiones de salud disponibles.
