"""Compare known synthetic Mipyme renderings against their Chromium references."""

import argparse
from collections import Counter
from pathlib import Path
import re

from PIL import Image
import pymupdf
import zxingcpp


ROWS = re.compile(r"ART-\d{3}")
QR_TEXT = "https://example.com/krabpdf/test-invoice"
CALIBRATION_MARK = "MARCA DE CALIBRACIÓN"
CASES = ("dispatch-calibrated", "dispatch-transformed", "invoice-consumer", "invoice-long")


def matching_origins(page, label):
    return [span["origin"] for block in page.get_text("dict")["blocks"]
            for line in block.get("lines", []) for span in line["spans"]
            if label in span["text"]]


def decode_codes(page):
    pixmap = page.get_pixmap(dpi=150, alpha=False)
    image = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
    return {barcode.text for barcode in zxingcpp.read_barcodes(image)}


def compare(name, expected, actual):
    errors = []
    if len(actual) != len(expected):
        errors.append(f"page count {len(actual)} != {len(expected)}")
    if any(max(abs(page.rect.width - expected[0].rect.width),
               abs(page.rect.height - expected[0].rect.height)) > 1.0 for page in actual):
        errors.append("page dimensions differ by more than 1 pt")

    if name.startswith("dispatch"):
        if actual and expected:
            positions = [matching_origins(pdf[0], CALIBRATION_MARK) for pdf in (expected, actual)]
            if any(len(points) != 1 for points in positions):
                errors.append("expected one calibration mark in each PDF")
            else:
                delta = [abs(a - b) for a, b in zip(positions[0][0], positions[1][0])]
                if max(delta) > 1.42:
                    errors.append(f"calibration mark deviates by more than 0.5 mm ({delta} pt)")
        return errors

    expected_text = [page.get_text() for page in expected]
    actual_text = [page.get_text() for page in actual]
    if Counter(ROWS.findall("\n".join(expected_text))) != Counter(ROWS.findall("\n".join(actual_text))):
        errors.append("rows are missing or duplicated across the two copies")
    split_differences = []
    label_differences = []
    for index, (reference, printed) in enumerate(zip(expected_text, actual_text), start=1):
        if ROWS.findall(reference) != ROWS.findall(printed):
            split_differences.append(index)
        labels = ("original", "duplicado", "son pesos", "cae")
        if any((label in reference.casefold()) != (label in printed.casefold()) for label in labels):
            label_differences.append(index)
    if split_differences:
        errors.append(f"page row assignments differ on pages {split_differences}")
    if label_differences:
        errors.append(f"copy labels, totals or CAE differ on pages {label_differences}")
    qr_failures = [index for index, page in enumerate(actual, start=1) if QR_TEXT not in decode_codes(page)]
    if qr_failures:
        errors.append(f"QR could not be decoded on pages {qr_failures}")
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--case", action="append", choices=CASES)
    args = parser.parse_args()
    failed = False
    for case in args.case or CASES:
        with pymupdf.open(args.directory / f"{case}.chromium.pdf") as expected, \
                pymupdf.open(args.directory / f"{case}.krabpdf.pdf") as actual:
            errors = compare(case, expected, actual)
        if errors:
            failed = True
            print(f"FAIL {case}")
            for error in errors:
                print(f"  {error}")
        else:
            print(f"PASS {case}")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
