"""Time valid PDF results from resident workers running a closed loop."""

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import math
from pathlib import Path
import statistics
from threading import Barrier
import time

import psutil
import websocket

from measure import Sampling, memory_tree
from run import MIB, cpu_seconds, validation


def linux_high_water(pid):
    status = Path(f"/proc/{pid}/status")
    if status.is_file():
        for line in status.read_text().splitlines():
            if line.startswith("VmHWM:"):
                return round(int(line.split()[1]) / 1024, 2)
    return None


def percentile(sorted_samples, p):
    return sorted_samples[math.ceil(p * len(sorted_samples)) - 1]


def trial(pid, calls, case, seconds, warmups, single_process=False):
    timings = {}
    process = psutil.Process(pid) if single_process else None

    def start_window():
        if process:
            timings["cpu_start"] = cpu_seconds(process)
        timings["start"] = time.perf_counter()
        timings["deadline"] = timings["start"] + seconds

    starting = Barrier(len(calls), action=start_window, timeout=90)

    def drive(render):
        samples = []
        unique = {}
        errors = Counter()
        try:
            for _ in range(warmups):
                render()
            starting.wait()
        except Exception:
            starting.abort()
            raise

        while (started := time.perf_counter()) < timings["deadline"]:
            try:
                pdf = render()
            except (OSError, RuntimeError, websocket.WebSocketException) as error:
                errors[f"{type(error).__name__}: {error}"[:160]] += 1
                continue
            duration = (time.perf_counter() - started) * 1000
            if not pdf.startswith(b"%PDF-") or not pdf.rstrip().endswith(b"%%EOF"):
                errors["response is not a complete PDF"] += 1
                continue
            digest = hashlib.sha256(pdf).hexdigest()
            unique.setdefault(digest, pdf)
            samples.append((duration, digest))
        return samples, unique, errors, time.perf_counter()

    idle_rss = memory_tree(pid)
    with Sampling(pid) as sampler, ThreadPoolExecutor(max_workers=len(calls)) as pool:
        clients = list(pool.map(drive, calls))
    cpu = cpu_seconds(process) - timings["cpu_start"] if process else None
    high_water = linux_high_water(pid)
    window = max(finished for _, _, _, finished in clients) - timings["start"]
    documents = {}
    errors = Counter()
    for _, unique, client_errors, _ in clients:
        documents.update(unique)
        errors.update(client_errors)

    checks = {digest: validation(pdf, case) for digest, pdf in documents.items()}
    valid = []
    for samples, _, _, _ in clients:
        for duration, digest in samples:
            if checks[digest]["passes"]:
                valid.append(duration)
            else:
                errors["PDF failed the content checks"] += 1
    valid.sort()
    bad_checks = [check for check in checks.values() if not check["passes"]]
    return {
        "seconds_with_drain": round(window, 4),
        "valid_pdfs": len(valid),
        "failures": sum(errors.values()),
        "failure_reasons": dict(errors),
        "content_failures": bad_checks[:5],
        "unique_pdfs_checked": len(checks),
        "median_pdf_bytes": statistics.median(
            [len(documents[digest]) for samples, _, _, _ in clients for _, digest in samples if checks[digest]["passes"]]
        ) if valid else None,
        "pdfs_per_second": round(len(valid) / window, 2),
        "p50_ms": round(statistics.median(valid), 2) if valid else None,
        "p95_ms": round(percentile(valid, 0.95), 2) if valid else None,
        "idle_tree_rss_mib": round(idle_rss / MIB, 2),
        "peak_tree_rss_mib": round(sampler.peak / MIB, 2),
        "root_vmhwm_mib": high_water,
        "server_cpu_seconds": round(cpu, 3) if cpu is not None else None,
        "server_cpu_cores": round(cpu / window, 3) if cpu is not None else None,
        "server_cpu_ms_per_pdf": round(1000 * cpu / len(valid), 3) if cpu is not None and valid else None,
    }
