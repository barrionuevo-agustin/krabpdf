"""Public, deterministic HTML inputs for the benchmark."""

from __future__ import annotations

from dataclasses import dataclass
import json
from pathlib import Path
import re


@dataclass(frozen=True)
class Case:
    key: str
    title: str
    path: Path
    pages: int
    width_mm: int
    height_mm: int
    markers: tuple
    row_pattern: str = ""
    rows: int = 0
    qr: str = ""
    margin_mm: int = 0
    options_path: Path | None = None

    def options(self):
        return json.loads(self.options_path.read_text(encoding="utf-8-sig")) if self.options_path else None

    def expected_ids(self):
        if self.key == "report":
            return {f"AL-{index:03d}" for index in range(1, self.rows + 1)}
        if self.key == "ledger":
            return {f"MOV-{index:04d}" for index in range(1, self.rows + 1)}
        if self.key == "invoice":
            return {f"ART-{index:03d}" for index in range(1, 66)}
        return set()


def ledger():
    sections = []
    for batch in range(8):
        rows = []
        subtotal = 0
        for offset in range(35):
            number = batch * 35 + offset + 1
            units = number * 17 % 97 + 4
            subtotal += units
            center = ("Norte", "Puerto", "Pilar")[offset % 3]
            day = offset % 28 + 1
            rows.append(
                f"<tr><td>MOV-{number:04d}</td><td>{day:02d}/{batch + 1:02d}/2026</td>"
                f"<td>Centro {center}</td><td>Movimiento programado de inventario</td><td>{units}</td></tr>"
            )
        sections.append(f"""
<section><header><p>ATLAS / LOGÍSTICA</p><h1>Libro de movimientos</h1>
<p>Extracto de inventario · Lote {batch + 1} de 8</p></header>
<table><thead><tr><th>Referencia</th><th>Fecha</th><th>Centro</th><th>Concepto</th><th>Unidades</th></tr></thead>
<tbody>{''.join(rows)}</tbody>
<tfoot><tr><td colspan="4">Subtotal del lote</td><td>{subtotal}</td></tr></tfoot></table>
</section>""")
    return """<!doctype html>
<html lang="es"><meta charset="utf-8"><title>Libro de movimientos</title>
<style>
@page { size: A4; margin: 12mm; }
* { box-sizing: border-box; }
body { margin: 0; font: 9pt/1.26 Arial, sans-serif; color: #24201d; }
section + section { page-break-before: always; break-before: page; }
header { border-top: 2pt solid #972b1d; padding-top: 3mm; }
h1 { margin: 2mm 0; font-size: 23pt; }
p { margin: 0 0 2mm; }
table { width: 100%; border-collapse: collapse; table-layout: fixed; }
th, td { padding: 1.18mm 2mm; text-align: left; }
th { color: #fff; background: #972b1d; }
th:first-child { width: 17%; }
th:nth-child(2) { width: 17%; }
th:nth-child(3) { width: 17%; }
th:nth-child(4) { width: 39%; }
tbody td { border-bottom: .35pt solid #d5c9c4; }
tbody tr:nth-child(even) { background: #f3ece7; }
td:last-child, th:last-child { text-align: right; }
tfoot td { font-weight: bold; border-top: 1pt solid #972b1d; }
</style><body>""" + "".join(sections) + "</body></html>"


def load_cases(root, workdir, invoice=None):
    examples = root / "site" / "public" / "example"
    ledger_path = workdir / "ledger.html"
    ledger_path.write_bytes(ledger().encode("utf-8"))
    cases = [
        Case("dispatch", "Remito estático", examples / "remito.html", 1, 148, 210,
             ("Remito R-0008", "REF-024", "REF-012", "REF-004")),
        Case("report", "Informe con JavaScript", examples / "informe.html", 3, 210, 297,
             ("Informe de operaciones", "14.526", "Registro de despachos", "Control de entregas", "3 / 3"),
             r"AL-\d{3}", 18, "https://barrionuevo-agustin.github.io/krabpdf/", 13),
        Case("ledger", "Libro estático de 280 filas", ledger_path, 8, 210, 297,
             ("Libro de movimientos", "Lote 8 de 8", "Subtotal del lote"), r"MOV-\d{4}", 280, margin_mm=12),
    ]
    if invoice is not None:
        cases.append(Case(
            "invoice", "Factura A de Mipyme · 65 ítems · datos sintéticos",
            invoice.resolve(), 10, 210, 297, ("ORIGINAL", "DUPLICADO", "CAE"),
            r"ART-\d{3}", 130, "https://example.com/krabpdf/test-invoice",
            options_path=invoice.resolve().with_suffix(".options.json"),
        ))
    return cases
