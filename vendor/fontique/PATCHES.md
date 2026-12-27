# KrabPdf patch to Fontique 0.6.0

Source is the [Fontique 0.6.0 crate](https://crates.io/crates/fontique/0.6.0), with its MIT and Apache 2.0 licenses.

On Linux, retain one Fontconfig system catalog per process and share its system-family records and bounded script/language fallback cache across document font collections. Document fonts, overrides, and query state remain local to the collection. Restart a persistent renderer to discover changes to installed system fonts. Other platforms keep the upstream behavior.
