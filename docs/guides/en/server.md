---
title: REST and gRPC server
description: Run KrabPdf as an HTTP and gRPC service.
---

# REST and gRPC server

The release archive includes `krabpdf-server` for Linux x64 and `krabpdf-server.exe` for Windows x64. Extract the binary and run it on the server. The Linux build is verified on Ubuntu 24.04. [Download KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6)

You can also start the service from the repository with Rust 1.101 or later.

```shell
cargo run --locked -p krabpdf-server
```

Both protocols listen on `127.0.0.1:8080`. Use `KRABPDF_LISTEN` to change the address and port. `KRABPDF_WORKERS` accepts 1–64 simultaneous renders and defaults to `2`. `GET /healthz` returns `204` when the server is accepting connections.

## REST

Send a JSON object with `html` and optional `options`. A successful response has the content type `application/pdf`.

```shell
curl --fail-with-body --header 'Content-Type: application/json' \
  --data-binary '{"html":"<!doctype html><h1>Hello, KrabPdf</h1>"}' \
  --output document.pdf http://127.0.0.1:8080/v1/render
```

## gRPC

The `krabpdf.v1.Renderer/Render` method receives HTML and options in Protobuf. The response's `pdf` field contains the file bytes. The project includes a client that uses HTTP/2 over the local connection.

```shell
cargo run --locked -p krabpdf-server --example render_grpc -- \
  http://127.0.0.1:8080 document.html document.pdf
```

[Protobuf contract for v0.1.0-alpha.6](https://github.com/barrionuevo-agustin/krabpdf/blob/v0.1.0-alpha.6/server/proto/render.proto) · [Current development contract](https://github.com/barrionuevo-agustin/krabpdf/blob/master/server/proto/render.proto)

## Container

```shell
docker build -t krabpdf-server .
docker run --rm -p 127.0.0.1:8080:8080 krabpdf-server
```

For a shared deployment, use a proxy that handles authentication and TLS for REST and gRPC.

## Limits

The default HTML limit is 4 MiB. REST accepts `maxHtmlBytes` for static HTML when JavaScript is disabled, within the 8 MiB request body limit. For gRPC, the HTML limit is 4 MiB and the request limit is 8 MiB. Both protocols cap PDF responses at 32 MiB. When all workers are busy, new conversions receive HTTP `429` or gRPC `RESOURCE_EXHAUSTED`. Health checks remain available.

In development builds, the deadline starts when the server admits the render. If the deadline expires, `timeoutMs` in REST returns HTTP `504` and `timeout_ms` in gRPC returns `DEADLINE_EXCEEDED`. gRPC also accepts the `grpc-timeout` header and uses the shorter limit.

If the client disconnects from REST or cancels the gRPC stream, the server signals the render to stop. After a cancellation or timeout, the worker becomes available when the renderer exits. Some layout phases can keep running until the next cancellation checkpoint.
