"""Render the Specimen Book and synthetic Print Center fixtures with the CLI."""

import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

from PIL import Image, ImageChops, ImageFilter, ImageStat
import pymupdf
import zxingcpp


ROOT = Path(__file__).resolve().parent
BASELINES = ROOT / "visual"
A4 = (210 * 72 / 25.4, 297 * 72 / 25.4)
PAGE_TOLERANCE_PT = 0.25
VISUAL_TOLERANCE = 0.04
ROW = re.compile(r"\bÍtem (\d+)\b")
CLINICAL_LINE = re.compile(r"\bIndicación sintética (\d+\.\d+)\. ")


def paper_size(width_pt, height_pt):
    return {"widthMm": width_pt * 25.4 / 72, "heightMm": height_pt * 25.4 / 72}


def render_settings(group, case):
    if group == "specimen":
        return {}, A4

    # These are the options used for the corresponding Print Center templates.
    profile = case.get("profile", "standard")
    media_box = (595.92, 841.92)
    options = {"contentScale": 0.99999994, "mediaBoxSize": paper_size(*media_box)}
    if profile == "clinical":
        reference = case.get("reference", "QA-DOCUMENTO-001")
        media_box = (594.96, 841.92)
        options.update(
            javaScript=False, maxHtmlBytes=16 * 1024 * 1024, snapCssPageMargins=True,
            paperSize=paper_size(595.5, 842.25), mediaBoxSize=paper_size(*media_box),
            footer={
                "text": f"Ref. {reference} · PACIENTE SINTÉTICO DE PRUEBA",
                "pageNumberFormat": "Página {page} de {pages}", "topInsetMm": 10.1,
                "leftInsetMm": 0.25 * 25.4 / 96, "rightInsetMm": 0.5625 * 25.4 / 96,
            },
        )
    elif profile == "invoice":
        options.update(readySelector="#ready-for-print", paperSize=paper_size(596.25, 841.50))
    elif profile == "calibrated":
        media_box = (203 * 72 / 25.4, 140 * 72 / 25.4)
        del options["mediaBoxSize"]
        options.update(paperSize={"widthMm": 203, "heightMm": 140},
                       margins={"topMm": 0, "rightMm": 0, "bottomMm": 0, "leftMm": 0})
    elif profile == "standard":
        options["paperSize"] = paper_size(596.25, 842.25)
    elif profile != "dispatch":
        raise ValueError(f"Unknown Print Center render profile {profile}")
    return options, media_box


def raster(page, dpi):
    bitmap = page.get_pixmap(dpi=dpi, colorspace=pymupdf.csRGB, alpha=False)
    return Image.frombytes("RGB", (bitmap.width, bitmap.height), bitmap.samples)


def visual_difference(actual, reference):
    # Smooth small antialiasing variations and scale the error by the ink on the page.
    blurred = actual.filter(ImageFilter.GaussianBlur(0.6))
    expected = reference.filter(ImageFilter.GaussianBlur(0.6))
    difference = sum(ImageStat.Stat(ImageChops.difference(blurred, expected)).sum)
    ink = sum(ImageStat.Stat(ImageChops.invert(expected)).sum)
    return difference / max(1, ink)


def check_pdf(file, group, name, case, options, size, update_visuals):
    errors = []
    screenshots = []
    data = file.read_bytes()
    if not data.startswith(b"%PDF-") or not data.rstrip().endswith(b"%%EOF"):
        return ["output is not a complete PDF"], screenshots

    with pymupdf.open(stream=data, filetype="pdf") as pdf:
        expected_pages = case.get("pages", 1)
        if pdf.is_repaired:
            errors.append("PDF needed repair to open")
        if len(pdf) != expected_pages:
            errors.append(f"expected {expected_pages} pages, got {len(pdf)}")
        all_text = []
        image_pages = []
        for number, page in enumerate(pdf, 1):
            width, height = page.rect.width, page.rect.height
            if abs(width - size[0]) > PAGE_TOLERANCE_PT or abs(height - size[1]) > PAGE_TOLERANCE_PT:
                errors.append(f"page {number}: expected {size[0]:.2f} × {size[1]:.2f} pt, got {width:.2f} × {height:.2f} pt")
            text = " ".join(page.get_text().split())
            all_text.append(text)
            words = page.get_text("words", clip=pymupdf.INFINITE_RECT())
            overflowing = [word[4] for word in words if
                           word[0] < -1 or word[1] < -1 or word[2] > width + 1 or word[3] > height + 1]
            if overflowing:
                errors.append(f"page {number}: text outside the page {overflowing[:5]}")

            markers = list(case.get("pageText", {}).get(str(number), []))
            if "footer" in options:
                markers.extend([options["footer"]["text"], f"Página {number} de {expected_pages}"])
            for marker in markers:
                if marker not in text:
                    errors.append(f"page {number}: missing text {marker!r}")

            images = page.get_image_info()
            if images:
                image_pages.append(number)
            if ranges := case.get("invoiceRows"):
                first, last = ranges[(number - 1) % len(ranges)]
                rows = [int(row) for row in ROW.findall(text)]
                if rows != list(range(first, last + 1)):
                    errors.append(f"page {number}: expected ordered invoice rows {first}–{last}, got {rows}")
                end = page.search_for(f"Ítem {last:02d}")
                if end and images and end[-1].y1 >= images[0]["bbox"][1]:
                    errors.append(f"page {number}: the last invoice row overlaps the footer QR")

            if barcode := case.get("barcode"):
                codes = {code.text for code in zxingcpp.read_barcodes(raster(page, dpi=144))}
                if barcode not in codes:
                    errors.append(f"page {number}: expected barcode {barcode!r}, decoded {sorted(codes)}")

            if number in case.get("visual", []):
                actual = raster(page, dpi=72)
                screenshot = file.with_name(f"page-{number}.png")
                actual.save(screenshot)
                reference = BASELINES / group / f"{name}-{number}.png"
                screenshots.append((screenshot, reference))
                if not update_visuals:
                    if not reference.is_file():
                        errors.append(f"page {number}: missing visual baseline {reference.relative_to(ROOT)}")
                        continue
                    with Image.open(reference) as expected:
                        if actual.size != expected.size:
                            errors.append(f"page {number}: raster dimensions changed from {expected.size} to {actual.size}")
                            continue
                        difference = visual_difference(actual, expected)
                        if difference > VISUAL_TOLERANCE:
                            errors.append(f"page {number}: visual difference {difference:.1%} exceeds {VISUAL_TOLERANCE:.1%}")

        text = " ".join(all_text)
        for marker in case.get("text", []):
            if marker not in text:
                errors.append(f"missing text {marker!r}")
        for marker in case.get("absent", []):
            if marker in text:
                errors.append(f"unexpected text {marker!r}")
        if "imagePages" in case and image_pages != case["imagePages"]:
            errors.append(f"expected images on pages {case['imagePages']}, got {image_pages}")
        if "clinicalLines" in case:
            sections, lines = case["clinicalLines"]
            expected = [f"{section}.{line}" for section in range(1, sections + 1) for line in range(1, lines + 1)]
            if CLINICAL_LINE.findall(text) != expected:
                errors.append("clinical lines were omitted, duplicated or reordered")
    return errors, screenshots


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--specimen-source", type=Path, default=Path("site/dist/specimen-source"))
    parser.add_argument("--output", type=Path, default=Path("artifacts/render-regression"))
    parser.add_argument("--update-visuals", action="store_true", help="Replace the reference PNGs after the content checks pass")
    args = parser.parse_args()
    binary = args.cli.resolve(strict=True)
    case_groups = json.loads((ROOT / "cases.json").read_text(encoding="utf-8"))
    sources = {"specimen": args.specimen_source, "print-center": ROOT / "print-center"}
    primeflex = (sources["print-center"] / "primeflex.min.css").read_text(encoding="utf-8").rstrip()
    failures = 0
    baselines = []
    for group, cases in case_groups.items():
        source = sources[group]
        files = {path.relative_to(source).with_suffix("").as_posix() for path in source.rglob("*.html") if path.is_file()}
        if files != cases.keys():
            print(f"{group}: missing fixtures {sorted(cases.keys() - files)}; missing expectations {sorted(files - cases.keys())}", file=sys.stderr)
            failures += 1
        for name, case in cases.items():
            label = f"{group}/{name}"
            output = args.output / label
            output.mkdir(parents=True, exist_ok=True)
            try:
                html = (source / f"{name}.html").read_text(encoding="utf-8")
                options, size = render_settings(group, case)
                input_file = output / "input.html"
                options_file = output / "options.json"
                pdf_file = output / "render.pdf"
                input_file.write_text(html.replace("/* primeflex.min.css */", primeflex), encoding="utf-8")
                options_file.write_text(json.dumps(options), encoding="utf-8")
                pdf_file.unlink(missing_ok=True)
                result = subprocess.run([binary, "render", input_file, pdf_file, options_file],
                                        capture_output=True, encoding="utf-8", errors="replace", timeout=60)
                if result.returncode:
                    raise ValueError(f"CLI exited with {result.returncode}: {result.stderr.strip() or result.stdout.strip()}")
                errors, screenshots = check_pdf(pdf_file, group, name, case, options, size, args.update_visuals)
                baselines.extend(screenshots)
            except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
                errors = [str(error)]
            if errors:
                failures += 1
                for error in errors:
                    print(f"FAIL {label}: {error}", file=sys.stderr)
            else:
                print(f"PASS {label}")

    if failures:
        return 1
    if args.update_visuals:
        for screenshot, reference in baselines:
            reference.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(screenshot, reference)
    print(f"Checked {sum(map(len, case_groups.values()))} documents and {len(baselines)} visual pages")
    return 0


if __name__ == "__main__":
    sys.exit(main())
