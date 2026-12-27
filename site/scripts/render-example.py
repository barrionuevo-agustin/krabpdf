"""Rebuild the landing-page PDF and its page previews with the KrabPdf CLI."""

import argparse
from pathlib import Path
import re
import subprocess

from PIL import Image
import pymupdf


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("krabpdf", help="Path to the KrabPdf executable")
    args = parser.parse_args()
    directory = Path(__file__).resolve().parents[1] / "public" / "example"
    source = directory / "informe.html"
    pdf = directory / "informe.pdf"
    subprocess.run([args.krabpdf, "render", str(source), str(pdf)], check=True)

    with pymupdf.open(pdf) as document:
        headings = ("Informe de operaciones", "Registro de despachos", "Control de entregas")
        if len(document) != len(headings):
            raise ValueError(f"Expected {len(headings)} pages, got {len(document)}")
        for index, (page, heading) in enumerate(zip(document, headings), start=1):
            extracted = " ".join(page.get_text().split())
            if heading not in extracted or f"{index} / {len(document)}" not in extracted:
                raise ValueError(f"Missing heading or page counter on page {index}")
            if index == 2 and len(re.findall(r"AL-\d{3}", extracted)) != 18:
                raise ValueError("The dispatch table must include all 18 rows")
            image = page.get_pixmap(matrix=pymupdf.Matrix(1.6, 1.6), alpha=False)
            preview = Image.frombytes("RGB", (image.width, image.height), image.samples)
            preview.save(directory / f"informe-{index}.webp", quality=91, method=6)


if __name__ == "__main__":
    main()
