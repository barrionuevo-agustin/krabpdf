"""Shared PDF checks and measurement metadata for the specimen suite."""

from contextlib import contextmanager
import os
from pathlib import Path
import platform
import shutil
from tempfile import mkdtemp
import time

from PIL import Image
import psutil
import pymupdf
import zxingcpp


MIB = 1024 ** 2
SEED = 20261227


@contextmanager
def scratch_dir(workdir, prefix):
    scratch = Path(mkdtemp(prefix=prefix, dir=workdir)).resolve()
    if scratch.parent != workdir:
        raise RuntimeError(f"Scratch directory is outside the working directory: {scratch}")
    try:
        yield scratch
    finally:
        # Child processes on Windows may still hold files briefly after Chrome exits.
        for attempt in range(10):
            try:
                shutil.rmtree(scratch)
                break
            except OSError:
                if attempt == 9:
                    raise
                time.sleep(0.1)


def grade(pdf, case):
    with pymupdf.open(stream=pdf, filetype="pdf") as document:
        pages = [" ".join(page.get_text().split()) for page in document]
        text = " ".join(pages).casefold()
        size_matches = all(
            abs(actual - mm * 72 / 25.4) <= 2
            for page in document
            for actual, mm in ((page.rect.width, case.width_mm), (page.rect.height, case.height_mm))
        )
        missing = [marker for marker in case.markers if marker.casefold() not in text]
        barcode_matches = None
        if case.qr:
            barcode_matches = False
            if len(document) == case.pages:
                pixmap = document[-1].get_pixmap(dpi=144)
                image = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
                barcode_matches = any(code.text == case.qr for code in zxingcpp.read_barcodes(image))
        return {
            "pages": len(document), "size_matches": size_matches,
            "missing_markers": missing, "barcode_matches": barcode_matches,
            "passes": len(document) == case.pages and size_matches and not missing and barcode_matches is not False,
        }


def validation(pdf, case):
    if not pdf.startswith(b"%PDF-") or not pdf.rstrip().endswith(b"%%EOF"):
        return {"passes": False, "error": "Output is not a complete PDF"}
    try:
        return grade(pdf, case)
    except (ValueError, RuntimeError) as error:
        return {"passes": False, "error": str(error)}


def cpu_seconds(process):
    times = process.cpu_times()
    return times.user + times.system


def host_info():
    cpu = platform.processor()
    if os.name == "nt":
        import winreg
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") as key:
            cpu = winreg.QueryValueEx(key, "ProcessorNameString")[0].strip()
    info = {
        "os": platform.platform(),
        "windows_edition": platform.win32_edition() if os.name == "nt" else None,
        "architecture": platform.machine(),
        "cpu": cpu,
        "physical_cores": psutil.cpu_count(logical=False),
        "logical_cores": psutil.cpu_count(),
        "ram_gib": round(psutil.virtual_memory().total / 1024 ** 3, 1),
    }
    if platform.system() == "Linux":
        info["distribution"] = platform.freedesktop_os_release().get("PRETTY_NAME")
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                info["cpu"] = line.partition(":")[2].strip()
                break
        info["available_logical_cores"] = len(os.sched_getaffinity(0))
        quota = Path("/sys/fs/cgroup/cpu.max")
        info["cpu_quota"] = quota.read_text().strip() if quota.is_file() else None
    return info
