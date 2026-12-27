"""Compare known synthetic Mipyme renderings against their Chromium references."""

import argparse
from collections import Counter
from pathlib import Path
import re

from PIL import Image
import pymupdf
import zxingcpp


ROWS = re.compile(r"ART-\d{3}")
AMOUNTS = re.compile(r"\$\s*\d+(?:\.\d{3})*,\d\d")
COPY_PAGE = re.compile(r"Pág\.\s*(\d+)\s*/\s*(\d+)")
QR_TEXT = "https://example.com/krabpdf/test-invoice"
CALIBRATION_MARK = "MARCA DE CALIBRACIÓN"
CALIBRATED = ("dispatch-calibrated", "dispatch-transformed")
INVOICES = ("invoice-consumer", "invoice-long")
STATIC_MARKERS = {
    "quote": ("PRESUPUESTO-0001", "ART-001", "Notas del presupuesto"),
    "purchase-order": ("COMPRA-0001", "ART-001", "Notas de compra"),
    "dispatch-normal": ("15/1/2026", "DESTINO DE PRUEBA", "ART-001", "Observación del remito"),
    "payment-receipt": ("RECIBO-0001", "COMP-001", "RET-001", "PAGO-001"),
    "void-payment-receipt": ("RECIBO-0001", "COMP-001", "RECIBO ANULADO", "MOTIVO DE ANULACIÓN SINTÉTICO"),
    "payment-order": ("PAGO-0001", "COMP-001", "COMP-008", "RET-001", "CHEQUE-001", "Firma Autorizada"),
    "payment-order-long": ("PAGO-0001", "RET-001", "CHEQUE-001", "Confeccionó", "a mi entera satisfacción",
                           "Firma Autorizada", *(f"COMP-{index:03d}" for index in range(1, 26))),
    "clinical": ("CLINICA-001", "INDICACIÓN SINTÉTICA A", "Firma y sello del profesional"),
    "clinical-logo": ("CLINICA-001", "INDICACIÓN SINTÉTICA A", "Firma y sello del profesional"),
    "clinical-logo-webp": ("CLINICA-001", "INDICACIÓN SINTÉTICA A", "Firma y sello del profesional"),
    "clinical-bundle": ("CLINICA-001", "CLINICA-002", "INDICACIÓN SINTÉTICA A", "INDICACIÓN SINTÉTICA B"),
}
CASES = CALIBRATED + INVOICES + tuple(STATIC_MARKERS)


def matching_origins(page, label):
    return [span["origin"] for block in page.get_text("dict")["blocks"]
            for line in block.get("lines", []) for span in line["spans"]
            if label in span["text"]]


def decode_codes(page):
    pixmap = page.get_pixmap(dpi=150, alpha=False)
    image = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
    return {barcode.text for barcode in zxingcpp.read_barcodes(image)}


def printed_amounts(text):
    return Counter(re.sub(r"\s+", "", amount) for amount in AMOUNTS.findall(text))


def invoice_footer_clearance(page):
    """Measure from the last item cell's bottom edge to the footer divider."""
    last_item = max((word for word in page.get_text("words") if ROWS.fullmatch(word[4])),
                    key=lambda word: word[3], default=None)
    if last_item is None:
        return None

    left, top, _, bottom = last_item[:4]
    dividers, cell_edges = [], []
    for path in page.get_drawings():
        rect = path["rect"]
        half_stroke = (path["width"] or 0) / 2
        if (rect.width >= page.rect.width * .9 and rect.height < 3
                and page.rect.height * .75 < rect.y0 < page.rect.height * .95):
            dividers.append(rect.y0 - half_stroke)
        # Chromium draws each border separately. KrabPdf draws a rectangle around the cell.
        if (rect.x0 <= left <= rect.x1 + 12 and rect.y0 <= top <= bottom <= rect.y1
                and 0 < rect.height < page.rect.height / 2):
            cell_edges.append(rect.y1 + half_stroke)
    if not dividers or not cell_edges:
        return None
    return max(dividers) - max(cell_edges)


def compare_static(name, expected, actual):
    errors = []
    page_text = [[" ".join(page.get_text().split()).casefold() for page in document]
                 for document in (expected, actual)]
    for marker in STATIC_MARKERS[name]:
        reference, result = [[index for index, text in enumerate(pages, start=1) if marker.casefold() in text]
                             for pages in page_text]
        if not reference:
            errors.append(f"reference lacks expected marker {marker!r}")
        elif reference != result:
            errors.append(f"{marker!r} belongs on pages {reference}, found on {result}")

    if name.startswith("clinical"):
        reference = "LOTE-001" if name == "clinical-bundle" else "CLINICA-001"
        for index, page in enumerate(actual, start=1):
            footer = pymupdf.Rect(0, page.rect.height - 51, page.rect.width, page.rect.height)
            text = " ".join(page.get_text(clip=footer).split())
            if f"Ref. {reference} · Paciente de prueba" not in text or f"Página {index} de {len(expected)}" not in text:
                errors.append(f"incorrect reference or page counter in footer on page {index}")
    if name.startswith("clinical-logo") and len(expected) == len(actual) == 1:
        logos = [[image["bbox"] for image in pdf[0].get_image_info() if (image["width"], image["height"]) == (32, 12)]
                 for pdf in (expected, actual)]
        if any(len(boxes) != 1 for boxes in logos):
            errors.append("expected one visible 32×12 logo in each PDF")
        else:
            reference, printed = [pymupdf.Rect(boxes[0]) for boxes in logos]
            if max(abs(reference.width - printed.width), abs(reference.height - printed.height)) > 0.5:
                errors.append("logo size deviates from reference by more than 0.5 pt")
            if max(abs(reference.x0 - printed.x0), abs(reference.y0 - printed.y0)) > 3:
                errors.append("logo position deviates from reference by more than 3 pt")
    return errors


def compare(name, expected, actual):
    errors = []
    if len(actual) != len(expected):
        errors.append(f"page count {len(actual)} != {len(expected)}")
    if any(max(abs(page.rect.width - expected[0].rect.width),
               abs(page.rect.height - expected[0].rect.height)) > 1.0 for page in actual):
        errors.append("page dimensions differ by more than 1 pt")

    if name in CALIBRATED:
        if actual and expected:
            positions = [matching_origins(pdf[0], CALIBRATION_MARK) for pdf in (expected, actual)]
            if any(len(points) != 1 for points in positions):
                errors.append("expected one calibration mark in each PDF")
            else:
                delta = [abs(a - b) for a, b in zip(positions[0][0], positions[1][0])]
                if max(delta) > 1.42:
                    errors.append(f"calibration mark deviates by more than 0.5 mm ({delta} pt)")
        return errors

    if name in STATIC_MARKERS:
        errors += compare_static(name, expected, actual)
        if name.startswith(("payment-", "void-payment-")):
            for index, (reference, printed) in enumerate(zip(expected, actual), start=1):
                if printed_amounts(reference.get_text()) != printed_amounts(printed.get_text()):
                    errors.append(f"displayed amounts differ on page {index}")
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
        if printed_amounts(reference) != printed_amounts(printed):
            errors.append(f"displayed amounts differ on page {index}")
        if COPY_PAGE.findall(reference) != COPY_PAGE.findall(printed):
            errors.append(f"copy page numbering differs on page {index}")
    if split_differences:
        errors.append(f"page row assignments differ on pages {split_differences}")
    if label_differences:
        errors.append(f"copy labels, totals or CAE differ on pages {label_differences}")

    for index, (reference, printed) in enumerate(zip(expected, actual), start=1):
        reference_clearance = invoice_footer_clearance(reference)
        clearance = invoice_footer_clearance(printed)
        if reference_clearance is None or clearance is None:
            errors.append(f"could not measure the last item and footer on page {index}")
        elif reference_clearance < 0:
            errors.append(f"reference table overlaps the footer on page {index}")
        elif clearance < 0:
            errors.append(f"table crosses the footer by {-clearance:.1f} pt on page {index}")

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
