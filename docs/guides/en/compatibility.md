---
title: HTML and CSS compatibility
description: Page options and limits in the KrabPdf preview release.
---

# HTML and CSS compatibility

KrabPdf uses Blitz and Fulgur for styling, layout, and PDF output, with an embedded QuickJS runtime for inline scripts. It implements a subset of browser layout and scripting. Check page breaks, fonts, and output against your own templates before migrating them.

## In v0.1.0-alpha.3

- **Paper and margins.** Set `paperSize` with `widthMm` and `heightMm`, and `margins` with `topMm`, `rightMm`, `bottomMm`, and `leftMm`. If you omit those options and `@page` rules, the engine uses A4 paper and zero page margins.
- **Page footer.** With a bottom margin set, configure `footer` with `text` on the left and `pageNumberFormat` on the right. A format such as `"Page {page} of {pages}"` inserts the current page number and the total number of pages.
- **Assets and fonts.** Include CSS in the HTML and embed PNG, JPEG, GIF, or WebP images in `img[src]` as `data:` URIs. Files and network resources are unavailable during rendering. CSS font names resolve against the fonts available on the host. Restart persistent processes after installing fonts.
- **JavaScript.** Classic inline scripts can query and create elements, change classes and styles, and measure boxes. Runtime, memory, and DOM operations have limits. Scripts are enabled by default. Set `javaScript: false` to skip them. Set `readySelector` to require a matching element when the renderer checks readiness.
- **Timeout and input.** `timeoutMs` defaults to 30,000 and accepts 1–120,000. The HTML limit is 4 MiB.

CLI and REST options use camelCase JSON. For .NET, use the PascalCase properties on `RenderOptions`. For gRPC, use the [release’s Protobuf contract](https://github.com/barrionuevo-agustin/krabpdf/blob/v0.1.0-alpha.3/server/proto/render.proto).

See tables, SVG, barcodes, and print layouts in the [Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens).
