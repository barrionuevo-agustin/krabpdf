"""Verify that optimization preserves the public fixtures' PDF output."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

import pymupdf

from cases import load_cases
from run import ROOT, grade


def raster_checks(pdf):
    with pymupdf.open(stream=pdf, filetype="pdf") as document:
        return [
            (
                page.get_text(),
                tuple(page.rect),
                hashlib.sha256(page.get_pixmap(dpi=144).samples).digest(),
                [{key: value for key, value in link.items() if key not in {"xref", "id"}}
                 for link in page.get_links()],
            )
            for page in document
        ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--before", required=True, type=lambda path: str(Path(path).resolve()))
    parser.add_argument("--after", required=True, type=lambda path: str(Path(path).resolve()))
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    workdir = args.work.resolve()
    workdir.mkdir(parents=True, exist_ok=True)
    results = {}
    for case in load_cases(ROOT, workdir):
        pdfs = {}
        for label, binary in (("before", args.before), ("after", args.after)):
            output = workdir / f"{case.key}-{label}.pdf"
            subprocess.run([binary, "render", str(case.path), str(output)], check=True, stdout=subprocess.DEVNULL)
            pdfs[label] = output.read_bytes()
            checks = grade(pdfs[label], case)
            if not checks["passes"]:
                raise ValueError(f"{label} {case.key} PDF failed content checks: {checks}")
        same_bytes = pdfs["before"] == pdfs["after"]
        if not same_bytes and raster_checks(pdfs["before"]) != raster_checks(pdfs["after"]):
            raise ValueError(f"PDF text, links, or rendered pixels changed in {case.key}")
        results[case.key] = {
            "identical_bytes": same_bytes,
            "identical_text_links_and_pixels": True,
            **{f"{label}_sha256": hashlib.sha256(pdf).hexdigest() for label, pdf in pdfs.items()},
        }
        print(f"{case.key}: {'identical PDF bytes' if same_bytes else 'identical text, links, and pixels'}")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
