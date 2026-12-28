---
title: HTML and CSS compatibility
description: Page options and limits in the KrabPdf preview release.
---

# HTML and CSS compatibility

KrabPdf uses Blitz and Fulgur for styling, layout, and PDF output, with an embedded QuickJS runtime for inline scripts. It implements a subset of browser layout and scripting. Check page breaks, fonts, and output against your own templates before migrating them.

## In v0.1.0-alpha.6

The engine shares font bytes between layout and the PDF writer, reduces CSS copies, and reuses the same HTML buffer when rendering sheets produced by JavaScript. For `target-*` references, the first pass collects the targets and the second pass writes the PDF. Rendering options and public interfaces are compatible with alpha.5.

## In v0.1.0-alpha.5

The Linux musl native library uses mimalloc to reduce contention during concurrent PDF rendering. The rendering options and .NET API are unchanged.

## In v0.1.0-alpha.4

- **Paper and margins.** Set `paperSize` with `widthMm` and `heightMm`, and `margins` with `topMm`, `rightMm`, `bottomMm`, and `leftMm`. If you omit those options and `@page` rules, the engine uses A4 paper and zero page margins.
- **Page footer.** With a bottom margin set, configure `footer` with `text` on the left and `pageNumberFormat` on the right. A format such as `"Page {page} of {pages}"` inserts the current page number and the total number of pages.
- **Assets and fonts.** Include CSS in the HTML and embed PNG, JPEG, GIF, or WebP images in `img[src]` as `data:` URIs. Files and network resources are unavailable during rendering. CSS font names resolve against the fonts available on the host. Restart persistent processes after installing fonts.
- **JavaScript.** Classic inline scripts can query and create elements, change classes and styles, and measure boxes. Runtime, memory, and DOM operations have limits. Scripts are enabled by default. Set `javaScript: false` to skip them. Set `readySelector` to require a matching element when the renderer checks readiness.
- **Timeout and input.** `timeoutMs` defaults to 30,000 and accepts 1–120,000. The default HTML limit is 4 MiB. In the CLI, Rust, and .NET, set `maxHtmlBytes` to allow up to 16 MiB when JavaScript is disabled. See the [server guide](https://barrionuevo-agustin.github.io/krabpdf/docs/server/#limits) for REST and gRPC limits.

CLI and REST options use camelCase JSON. For .NET, use the PascalCase properties on `RenderOptions`. For gRPC, use the [release’s Protobuf contract](https://github.com/barrionuevo-agustin/krabpdf/blob/v0.1.0-alpha.6/server/proto/render.proto).

## Print calibration

- **Physical PDF size.** Set `mediaBoxSize` with `widthMm` and `heightMm` to match a reference PDF’s physical page size. Layout and pagination still follow `paperSize` and `@page`.
- **Print scale.** `contentScale` scales printed content from the top-left corner after pagination. The default is `1`.
- **Footer insets.** Use `topInsetMm` to move the footer down within the bottom margin. Use `leftInsetMm` and `rightInsetMm` to move text inward from the corresponding edge.
- **CSS page margin snapping.** Enable `snapCssPageMargins` to round margins set in `@page` to the nearest CSS pixel. Inherited `margins` values keep their physical precision.

See tables, SVG, barcodes, and print layouts in the [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens).
