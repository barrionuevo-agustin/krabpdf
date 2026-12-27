---
title: HTML and CSS compatibility
description: Page options and limits in the KrabPdf preview release.
---

# HTML and CSS compatibility

KrabPdf uses Blitz and Fulgur for styling, layout, and PDF output, with an embedded QuickJS runtime for inline scripts. All interfaces share the same options and use fonts installed on the host to resolve CSS font names. In optimized Linux builds, a persistent process discovers changes to installed fonts on restart.

- **Paper and margins.** Set `paperSize` with `widthMm` and `heightMm`, and `margins` with `topMm`, `rightMm`, `bottomMm`, and `leftMm`. If you omit those options and `@page` rules, the engine uses A4 paper and zero page margins.
- **Page footer.** With a bottom margin set, configure `footer` with `text` on the left and `pageNumberFormat` on the right. A format such as `"Page {page} of {pages}"` inserts the current page number and the total page count.
- **Images.** The engine accepts PNG, JPEG, GIF, and WebP files embedded in `img[src]` as `data:` URIs and limits their size. Rendering does not load network or filesystem resources.
- **JavaScript.** The runtime supports classic inline scripts, basic load events, creating and querying elements, classes, styles, mutation, and measuring boxes. It limits execution time, memory, and DOM operations. Set `javaScript: false` to skip scripts or use `readySelector` to require an element before printing.

We verified the preview release with synthetic cases derived from Mipyme Razor templates. The checks include pagination, item placement, invoice labels and QR codes, positions on the calibrated delivery note, and the clinical document footer. Page breaks and layout may vary with the CSS and installed fonts. We verified the long Mipyme invoice on Linux with Arial installed. [Verification results and scope](https://github.com/barrionuevo-agustin/krabpdf/blob/master/docs/mipyme-results.md) · [Linux invoice test](../linux-invoice/)
