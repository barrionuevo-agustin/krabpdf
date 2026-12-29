---
title: HTML, CSS, and JavaScript compatibility
description: KrabPdf beta coverage and differences between the CLI, Rust, .NET, REST, and gRPC.
---

# HTML, CSS, and JavaScript compatibility

The beta covers print templates that your application controls, such as invoices, reports, and labels. This guide describes the development build. [Published v0.1.0-alpha.6 release](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.6)

## HTML and resources

- Pass a UTF-8 HTML document or fragment. Coverage includes headings, paragraphs, lists, tables, and structural elements such as `header`, `main`, and `footer`.
- Include CSS in `<style>` or `style` attributes. Use inline SVG for diagrams and barcodes. For `<img src>`, embed PNG, JPEG, GIF, or WebP as `data:` URIs. The renderer leaves network and filesystem resources unloaded, including when the CLI reads the input from a file.
- Use fonts installed on the rendering host. Match font families and versions across environments if you need consistent pagination. Restart persistent processes after installing fonts. Web fonts loaded through `@font-face` are outside the beta's coverage.

## Print CSS

- **Layout.** Blocks and inline text, tables, Flexbox, and Grid layouts such as those in the Specimen Book. Coverage includes typography, colors, borders, and examples with absolute and fixed positioning. Review fragmentation when tables, Flexbox, or Grid cross page boundaries.
- **Pagination.** Set page size and margins with `@page`. Use `break-before`, `break-after`, and `break-inside` for breaks, along with margin boxes and page counters. Put print styles in top-level `<style>` and `@page` rules. Layout evaluates styles with the `screen` media type, so `@media print` is outside this coverage.
- **Paper and margins.** Set `paperSize` with `widthMm` and `heightMm`, and `margins` with `topMm`, `rightMm`, `bottomMm`, and `leftMm`. Without these options or `@page` rules, the engine uses A4 and zero page margins.
- **Page footer.** Reserve a bottom margin and set `footer` with `text` on the left and `pageNumberFormat` on the right. `"Page {page} of {pages}"` inserts the current page number and total pages.

The examples and regression suite show the combinations we verify, including multipage invoices and labels with readable barcodes. [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens) · [Regression tests](https://github.com/barrionuevo-agustin/krabpdf/tree/master/tests/render)

## JavaScript and DOM

QuickJS runs classic inline `<script>` elements in document order. It drains pending `Promise` jobs before and after dispatching `DOMContentLoaded` and `load`, including the `window.onload` function. Scripts are enabled by default. Set `javaScript: false` to skip them.

| Operation | Available API |
| --- | --- |
| Find or create elements | `document.getElementById`, `document.querySelector`, `document.createElement`, `document.body`, `document.documentElement` |
| Edit elements | `textContent`, assignment to `innerHTML`, `id`, `className`, `getAttribute`, `setAttribute`, `classList.add/remove/contains`, assignments to `style`, and `style.setProperty` |
| Build the document | `appendChild`, `removeChild`, `cloneNode` |
| Measure boxes | `offsetWidth` and `offsetHeight` in CSS pixels |

Set `readySelector` to require a matching element after scripts finish, or in the initial document when JavaScript is disabled. The renderer checks once and fails if the selector finds no element. Memory and DOM operations have limits. Modules, `<script src>`, timers, `fetch`, browser storage, and interaction APIs are outside the beta's scope.

## Interface differences

Every interface provides the same page, JavaScript, readiness, and render timeout options. The default limit is **4 MiB of HTML measured in UTF-8 bytes**, even when JavaScript is disabled.

| Interface | Input, output, and option naming | Static HTML over 4 MiB |
| --- | --- | --- |
| CLI | File or stdin to file or stdout. JSON options use `camelCase`, such as `readySelector`. | Up to 16 MiB with `maxHtmlBytes`. |
| Rust | `render(&str, &RenderOptions)` returns `Vec<u8>` or `RenderError`. Fields use `snake_case`, such as `ready_selector`. | Up to 16 MiB with `max_html_bytes`. |
| .NET | `RenderAsync` takes a `string` and returns `byte[]`. Properties use `PascalCase`, such as `ReadySelector`. | Up to 16 MiB with `MaxHtmlBytes`. |
| REST | `POST /v1/render` takes JSON with `html` and `options` in `camelCase`. Returns `application/pdf`. | `maxHtmlBytes` can raise the limit, but the entire JSON body must fit in 8 MiB. JSON adds bytes to the HTML. |
| gRPC | `krabpdf.v1.Renderer/Render` takes Protobuf and returns `RenderResponse.pdf`. Schema fields use `snake_case`. | HTML is capped at 4 MiB and the whole request at 8 MiB. The schema has no `max_html_bytes` field. |

To exceed 4 MiB, disable JavaScript and set the HTML limit through an interface that supports it. REST and gRPC cap PDF responses at **32 MiB**.

The render timeout accepts 1–120,000 ms and defaults to 30,000 ms. In the development server, a timeout returns HTTP `504` or gRPC `DEADLINE_EXCEEDED`. gRPC can shorten the deadline with `grpc-timeout`. In Rust, use `render_cancellable` with a `CancellationToken`, and in .NET pass the cancellation token to `RenderAsync`. The CLI reports errors through stderr and its exit code. [Server guide](https://barrionuevo-agustin.github.io/krabpdf/docs/server/#limits) · [Protobuf schema](https://github.com/barrionuevo-agustin/krabpdf/blob/master/server/proto/render.proto)

## Print calibration

- **Physical PDF size.** Set `mediaBoxSize` with `widthMm` and `heightMm` to match a reference PDF’s physical page size. Layout and pagination still follow `paperSize` and `@page`.
- **Print scale.** `contentScale` scales printed content from the top-left corner after pagination. The default is `1`.
- **Footer insets.** Use `topInsetMm` to move the footer down within the bottom margin. Use `leftInsetMm` and `rightInsetMm` to move text inward from the corresponding edge.
- **CSS page margin snapping.** Enable `snapCssPageMargins` to round margins set in `@page` to the nearest CSS pixel. Inherited `margins` values keep their physical precision.
