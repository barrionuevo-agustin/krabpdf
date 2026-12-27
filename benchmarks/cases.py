"""The output contract for a Specimen Book document."""

from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Case:
    key: str
    title: str
    path: Path
    pages: int
    width_mm: int
    height_mm: int
    markers: tuple[str, ...]
    qr: str = ""
