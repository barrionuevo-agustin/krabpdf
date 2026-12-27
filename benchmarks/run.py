"""Repeat the serial HTML-to-PDF benchmark and write JSON measurements."""

import argparse
from collections import Counter
from contextlib import contextmanager
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import re
import shutil
import statistics
import subprocess
from tempfile import mkdtemp
import time

from PIL import Image
import psutil
import pymupdf
import zxingcpp

from cases import load_cases
from measure import (
    PROCESS_OPTIONS, Sampling, chrome_session, cli_command, dotnet_session,
    elapsed_ms, memory_tree, run_cli, server_session,
)


ROOT = Path(__file__).resolve().parents[1]
MIB = 1024 ** 2
SEED = 20261227
ENGINES = {
    "krabpdf": "KrabPdf",
    "chrome_current": "Chrome Headless Shell",
    "chrome_mipyme": "Chrome Headless Shell (Mipyme)",
    "weasyprint": "WeasyPrint",
    "wkhtmltopdf": "wkhtmltopdf",
}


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
        text = " ".join(pages)
        sizes_match = all(
            abs(actual - mm * 72 / 25.4) <= 2
            for page in document
            for actual, mm in ((page.rect.width, case.width_mm), (page.rect.height, case.height_mm))
        )
        missing = [marker for marker in case.markers if marker.casefold() not in text.casefold()]
        row_text = pages[1] if case.key == "report" and len(pages) > 1 else text
        ids = re.findall(case.row_pattern, row_text) if case.row_pattern else []
        rows_match = len(ids) == case.rows and set(ids) == case.expected_ids()
        if case.key == "ledger":
            rows_match &= all(len(re.findall(case.row_pattern, page)) == 35 for page in pages)
        if case.key == "invoice":
            midpoint = case.pages // 2
            expected = sorted(case.expected_ids())
            for start, label in ((0, "ORIGINAL"), (midpoint, "DUPLICADO")):
                copy = pages[start:start + midpoint]
                rows_match &= sorted(re.findall(case.row_pattern, " ".join(copy))) == expected
                missing.extend(f"{label} page {number}" for number, page in enumerate(copy, 1)
                               if label.casefold() not in page.casefold()
                               or not re.search(rf"Pág\.\s*{number}\s*/\s*{midpoint}\b", page))
        if case.key == "report":
            missing.extend(f"page counter {index} / 3" for index, page in enumerate(pages, 1)
                           if f"{index} / 3" not in page)
            if len(pages) == 3 and not all(item in pages[2] for item in ("AL-005", "AL-012", "AL-017")):
                missing.append("the three delayed dispatches")
        qr_match = None
        if case.qr:
            qr_match = False
            if len(document) == case.pages:
                pages_to_check = document if case.key == "invoice" else (document[-1],)
                qr_match = True
                for page in pages_to_check:
                    pixmap = page.get_pixmap(dpi=150 if case.key == "invoice" else 144)
                    image = Image.frombytes("RGB", (pixmap.width, pixmap.height), pixmap.samples)
                    qr_match &= any(code.text == case.qr for code in zxingcpp.read_barcodes(image))
        return {
            "pages": len(document), "size_matches": sizes_match, "matching_rows": len(set(ids) & case.expected_ids()),
            "missing_markers": missing, "qr_matches": qr_match,
            "passes": len(document) == case.pages and sizes_match and not missing and rows_match and qr_match is not False,
        }


def sample(duration, rss, pdf, case, cpu_ms=None):
    return {
        "ms": round(duration, 3),
        "peak_rss_mib": round(rss / MIB, 2) if rss else None,
        "pdf_bytes": len(pdf),
        "cpu_ms": round(cpu_ms, 3) if cpu_ms is not None else None,
        "checks": grade(pdf, case),
    }


def summarize(samples):
    latencies = sorted(item["ms"] for item in samples)
    rss = [item["peak_rss_mib"] for item in samples if item["peak_rss_mib"] is not None]
    cpu = [item["cpu_ms"] for item in samples if item["cpu_ms"] is not None]
    return {
        "p50_ms": round(statistics.median(latencies), 2),
        "p95_ms": round(latencies[math.ceil(0.95 * len(latencies)) - 1], 2),
        "median_peak_rss_mib": round(statistics.median(rss), 2) if rss else None,
        "rss_samples": len(rss),
        "mean_cpu_ms": round(statistics.mean(cpu), 2) if cpu else None,
        "median_pdf_kib": round(statistics.median(item["pdf_bytes"] for item in samples) / 1024, 2),
        "passed": sum(item["checks"]["passes"] for item in samples),
        "pages": dict(sorted(Counter(item["checks"]["pages"] for item in samples).items())),
        "first_checks": samples[0]["checks"],
        "samples": samples,
    }


def cold_runs(programs, cases, count, warmups, workdir):
    queues = {(key, case.key): [] for key in programs for case in cases}
    order = [(key, case) for key in programs for case in cases]
    rng = random.Random(SEED)
    for iteration in range(warmups + count):
        rng.shuffle(order)
        for key, case in order:
            trial = queues[(key, case.key)]
            with scratch_dir(workdir, "cold-") as scratch:
                output = scratch / "output.pdf"
                args = cli_command(key, programs[key], case, output, scratch / "profile")
                duration, rss, pdf = run_cli(args, output)
            if iteration >= warmups:
                trial.append(sample(duration, rss, pdf, case))
        print(f"cold {iteration + 1}/{warmups + count}", flush=True)
    return {key: {case.key: summarize(queues[key, case.key]) for case in cases} for key in programs}


def cpu_seconds(process):
    times = process.cpu_times()
    return times.user + times.system


def warm_runs(key, pid, render, cases, count, warmups, managed=False, single_process=False):
    process = psutil.Process(pid)
    data = [case.path.read_text(encoding="utf-8") for case in cases]
    order = list(range(len(cases)))
    queues = {case.key: [] for case in cases}
    rng = random.Random(SEED)
    time.sleep(0.1)
    idle = memory_tree(pid)
    for iteration in range(warmups + count):
        rng.shuffle(order)
        for index in order:
            trial = queues[cases[index].key]
            with Sampling(pid) as sampling:
                before_cpu = cpu_seconds(process) if single_process else None
                started = time.perf_counter()
                value = render(index if managed else data[index])
                duration = elapsed_ms(started)
                cpu = (cpu_seconds(process) - before_cpu) * 1000 if before_cpu is not None else None
            if managed:
                duration, pdf = value
            else:
                pdf = value
            if iteration >= warmups:
                trial.append(sample(duration, sampling.peak, pdf, cases[index], cpu))
    print(f"warm {key}: {count} measurements per case", flush=True)
    return {
        "idle_rss_mib": round(idle / MIB, 2),
        "cases": {case.key: summarize(queues[case.key]) for case in cases},
    }


def identify(programs, krab_version):
    info = {}
    for key, program in programs.items():
        version = krab_version if key == "krabpdf" else subprocess.check_output(
            [program, "--version"], text=True, timeout=15, **PROCESS_OPTIONS,
        ).strip()
        info[key] = {"name": ENGINES[key], "version": version,
                     "executable_sha256": hashlib.sha256(Path(program).read_bytes()).hexdigest()}
    return info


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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("krabpdf", "server", "chrome-current", "chrome-mipyme", "weasyprint", "wkhtmltopdf", "dotnet-worker"):
        parser.add_argument(f"--{flag}", type=lambda path: str(Path(path).resolve()), required=True)
    parser.add_argument("--dotnet-host", default="dotnet")
    parser.add_argument("--krab-version", default="0.1.0-alpha.1", help="Version of the supplied KrabPdf release")
    parser.add_argument("--cold-samples", type=int, default=25)
    parser.add_argument("--warm-samples", type=int, default=40)
    parser.add_argument("--warmups", type=int, default=3)
    parser.add_argument("--work", type=Path, required=True, help="Local scratch directory")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if min(args.cold_samples, args.warm_samples) < 1 or args.warmups < 0:
        parser.error("Sample counts must be positive and warmups cannot be negative")
    workdir = args.work.resolve()
    workdir.mkdir(parents=True, exist_ok=True)
    cases = load_cases(ROOT, workdir)
    programs = {key: getattr(args, key) for key in ENGINES}
    report = {
        "schema": 1,
        "run_utc": datetime.now(timezone.utc).isoformat(),
        "github_actions_run_id": os.environ.get("GITHUB_RUN_ID"),
        "environment": host_info(),
        "engine_versions": identify(programs, args.krab_version),
        "dotnet_sdk_on_path": subprocess.check_output([args.dotnet_host, "--version"], text=True, **PROCESS_OPTIONS).strip(),
        "warmups_per_cell": args.warmups,
        "cold_samples_per_cell": args.cold_samples,
        "warm_samples_per_cell": args.warm_samples,
        "order_seed": SEED,
        "cases": {case.key: {"title": case.title, "expected_pages": case.pages, "expected_rows": case.rows,
                             "paper_mm": [case.width_mm, case.height_mm],
                             "source_sha256": hashlib.sha256(case.path.read_bytes()).hexdigest()} for case in cases},
    }
    report["cold"] = cold_runs(programs, cases, args.cold_samples, args.warmups, workdir)
    sessions = {}
    with dotnet_session(args.dotnet_host, args.dotnet_worker, cases) as (pid, render):
        sessions["krabpdf_dotnet"] = warm_runs("krabpdf_dotnet", pid, render, cases, args.warm_samples,
                                             args.warmups, managed=True, single_process=True)
    with server_session(args.server) as (pid, render):
        sessions["krabpdf_rest"] = warm_runs("krabpdf_rest", pid, render, cases, args.warm_samples,
                                           args.warmups, single_process=True)
    for key in ("chrome_current", "chrome_mipyme"):
        with scratch_dir(workdir, "warm-") as profile:
            with chrome_session(programs[key], profile) as (pid, render):
                sessions[key] = warm_runs(key, pid, render, cases, args.warm_samples, args.warmups)
    report["warm"] = sessions
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
