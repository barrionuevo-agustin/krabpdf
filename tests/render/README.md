# Render regressions

The suite renders all 12 Specimen Book exports directly from Astro and 13 Print Center fixtures captured after Razor expansion with synthetic data. The Print Center fixtures preserve the pagination script, print calibration, and document structure. Invoice QR codes use `example.test`, and the embedded clinical logo is a synthetic WebP. The shared stylesheet comes from PrimeFlex 4.0.0 under the [MIT license](print-center/primeflex.LICENSE.md).

The checks cover the PDF page count and dimensions, text outside the page, expected text and embedded images, invoice row ranges and footer separation, every line in the long clinical document, page folios and decoded barcodes. Selected pages also have RGB reference images at 72 DPI. The raster check allows small antialiasing differences and measures the difference against the reference page's ink. CI uses Windows x64 for these checks so the references and runner use the same platform font families. A failed job uploads the rendered PDFs and the pages selected for visual comparison.

Run the same suite from the repository root in PowerShell with Rust 1.101, Node 24 and Python 3.12.

```powershell
cargo +1.101.0 build --locked --release -p krabpdf
npm --prefix site ci
npm --prefix site run build
python -m pip install -r benchmarks/requirements.txt
python -X utf8 tests/render/check.py --cli target/release/krabpdf.exe
```

The manifest in [cases.json](cases.json) records the expected output. When a change intentionally alters pagination or layout, review the PDFs and actual PNGs in `artifacts/render-regression`. Update the affected expectations and rerun with `--update-visuals` on Windows to regenerate the reference images. Review the image changes alongside the fixture or renderer change.

To refresh a Print Center fixture, export the HTML after Razor expansion with a synthetic model and synthetic embedded assets. Keep the print script and CSS in their original order. Use the `/* primeflex.min.css */` marker inside the shared style block so the checker inserts the pinned stylesheet during rendering. Update the render profile in [check.py](check.py) if the corresponding Print Center options change.
