# KrabPdf patch to Blitz DOM 0.2.4

Source is the [Blitz DOM 0.2.4 crate](https://crates.io/crates/blitz-dom/0.2.4), with its MIT and Apache 2.0 licenses. The upstream default stylesheet retains its Mozilla Public License header.

The optional `cached-default-stylesheet` feature retains the parsed built-in stylesheet on each rendering thread. Stylo's shared lock travels with that stylesheet. Each document keeps its own Stylist, DOM and author rules. Explicit user-agent stylesheets take the original per-document path.

Inline layout uses the computed CSS wrap mode for intrinsic width, height measurement and final line breaking. A block with `white-space: nowrap` still honors explicit line breaks.
