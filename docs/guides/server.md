---
title: Servidor REST y gRPC
description: Ejecutar KrabPdf como un servicio HTTP y gRPC.
---

# Servidor REST y gRPC

El archivo de la publicación incluye `krabpdf-server` para Linux x64 y `krabpdf-server.exe` para Windows x64. Extraelo y ejecutalo en el servidor. La compilación de Linux se verifica en Ubuntu 24.04. [Descargar KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6)

También podés arrancar el servicio desde el repositorio con Rust 1.101 o posterior.

```shell
cargo run --locked -p krabpdf-server
```

Ambos protocolos escuchan en `127.0.0.1:8080`. `KRABPDF_LISTEN` cambia la dirección y el puerto. `KRABPDF_WORKERS` acepta entre 1 y 64 renderizados simultáneos y vale `2` por defecto. `GET /healthz` responde `204` cuando el servidor acepta conexiones.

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

[Contrato Protobuf de v0.1.0-alpha.6](https://github.com/barrionuevo-agustin/krabpdf/blob/v0.1.0-alpha.6/server/proto/render.proto) · [Contrato en desarrollo](https://github.com/barrionuevo-agustin/krabpdf/blob/master/server/proto/render.proto)

## Contenedor

```shell
docker build -t krabpdf-server .
docker run --rm -p 127.0.0.1:8080:8080 krabpdf-server
```

Para un despliegue compartido, usá un proxy que aplique autenticación y TLS a REST y gRPC.

## Límites

El límite predeterminado de HTML es de 4 MiB. REST acepta `maxHtmlBytes` para HTML estático con JavaScript desactivado, dentro del límite de 8 MiB del cuerpo de la solicitud. En gRPC, el límite de HTML es de 4 MiB y el de la solicitud es de 8 MiB. Ambos protocolos limitan el PDF de respuesta a 32 MiB. Si todos los trabajadores están ocupados, las solicitudes nuevas reciben HTTP `429` o gRPC `RESOURCE_EXHAUSTED`. Las comprobaciones de salud siguen disponibles.

En la compilación en desarrollo, el plazo empieza cuando el servidor admite el renderizado. `timeoutMs` en REST y `timeout_ms` en gRPC devuelven HTTP `504` y gRPC `DEADLINE_EXCEEDED`, respectivamente, si se agota el plazo. gRPC también acepta la cabecera `grpc-timeout` y aplica el menor de los dos límites.

Si el cliente cierra la conexión REST o cancela el stream gRPC, el servidor solicita la cancelación del renderizado. Tanto al cancelar como al vencer el plazo, el trabajador vuelve a estar disponible cuando sale el motor. Algunas fases de composición pueden seguir ejecutándose hasta su próximo punto de comprobación.
