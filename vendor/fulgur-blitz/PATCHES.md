# KrabPdf patch to Fulgur Blitz 0.45.0

Source is the [Fulgur Blitz 0.45.0 crate](https://crates.io/crates/fulgur-blitz/0.45.0), with its MIT and Apache 2.0 licenses.

`Engine::sheet_pdf_writer` appends independent one-page layouts to one Krilla document, then serializes it once. It reports overflow before appending that sheet so the caller can use ordinary pagination. It is available for untagged documents without bookmarks. Ordinary rendering still uses the same layout passes and page drawing functions.
