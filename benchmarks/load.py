"""Measure closed-loop throughput with persistent REST connections and Chromium tabs."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, contextmanager
from datetime import datetime, timezone
from functools import partial
import hashlib
import json
import math
import os
from pathlib import Path
import random
import re
import statistics
import subprocess
from threading import Barrier
import time

import psutil
import websocket

from cases import load_cases
from measure import (
    Sampling, chrome_browser, chrome_tab, memory_tree, new_chrome_tab,
    rest_connection, rest_payload, rest_server,
)
from run import MIB, ROOT, SEED, cpu_seconds, grade, host_info, scratch_dir


@contextmanager
def resident_clients(engine, program, count, html, workdir, options=None):
    with ExitStack() as stack:
        if engine.startswith("krabpdf_"):
            pid, port = stack.enter_context(rest_server(program, count))
            payload = rest_payload(html, options)
            calls = [partial(stack.enter_context(rest_connection(port)), payload) for _ in range(count)]
        else:
            profile = stack.enter_context(scratch_dir(workdir, "load-chrome-"))
            pid, port, first = stack.enter_context(chrome_browser(program, profile))
            pages = [first, *(new_chrome_tab(port) for _ in range(count - 1))]
            calls = [partial(stack.enter_context(chrome_tab(page)), html) for page in pages]
        yield pid, calls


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

    checks = {digest: grade(pdf, case) for digest, pdf in documents.items()}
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


def summarize(trials):
    def median(key):
        values = [item[key] for item in trials if item[key] is not None]
        return round(statistics.median(values), 2) if values else None

    return {
        "pdfs_per_second": median("pdfs_per_second"),
        "p50_ms": median("p50_ms"),
        "p95_ms": median("p95_ms"),
        "median_pdf_bytes": median("median_pdf_bytes"),
        "server_cpu_cores": median("server_cpu_cores"),
        "server_cpu_ms_per_pdf": median("server_cpu_ms_per_pdf"),
        "peak_tree_rss_mib": max(item["peak_tree_rss_mib"] for item in trials),
        "root_vmhwm_mib": max((item["root_vmhwm_mib"] for item in trials if item["root_vmhwm_mib"] is not None), default=None),
        "valid_pdfs": sum(item["valid_pdfs"] for item in trials),
        "failures": sum(item["failures"] for item in trials),
        "trials": trials,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", type=lambda path: str(Path(path).resolve()), required=True)
    parser.add_argument("--baseline-server", type=lambda path: str(Path(path).resolve()))
    parser.add_argument("--baseline-version", default="0.1.0-alpha.1")
    parser.add_argument("--variant", nargs=2, metavar=("LABEL", "SERVER"), action="append", default=[])
    parser.add_argument("--invoice", type=Path, help="Local synthetic invoice-long.html generated by the Mipyme Razor fixture")
    parser.add_argument("--cases", nargs="+", choices=("dispatch", "report", "ledger", "invoice"))
    parser.add_argument("--chrome", type=lambda path: str(Path(path).resolve()))
    parser.add_argument("--krab-version", default="0.1.0-alpha.1")
    parser.add_argument("--concurrency", nargs="+", type=int, default=[1, 2, 4, 8])
    parser.add_argument("--seconds", type=float, default=6)
    parser.add_argument("--trials", type=int, default=3)
    parser.add_argument("--warmups", type=int, default=3)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if (args.seconds <= 0 or args.trials < 1 or args.warmups < 0
            or any(not 1 <= count <= 64 for count in args.concurrency)
            or len(set(args.concurrency)) != len(args.concurrency)):
        parser.error("Use positive seconds and trials, unique concurrency between 1 and 64, and nonnegative warmups")

    workdir = args.work.resolve()
    workdir.mkdir(parents=True, exist_ok=True)
    if args.invoice and args.chrome:
        parser.error("--invoice benchmarks the KrabPdf servers with the fixture's render options")
    if args.cases and "invoice" in args.cases and not args.invoice:
        parser.error("--cases invoice requires --invoice")
    cases = load_cases(ROOT, workdir, args.invoice)
    if args.cases:
        cases = [case for case in cases if case.key in args.cases]
    content = {case.key: case.path.read_text(encoding="utf-8") for case in cases}
    options = {case.key: case.options() for case in cases}
    programs = {"krabpdf_rest": args.server}
    versions = {"krabpdf_rest": args.krab_version}
    if args.baseline_server:
        programs["krabpdf_before"] = args.baseline_server
        versions["krabpdf_before"] = args.baseline_version
    for label, executable in args.variant:
        key = f"krabpdf_{label}"
        if not re.fullmatch(r"[a-z][a-z0-9_]*", label) or key in programs:
            parser.error(f"Invalid or duplicate server variant: {label}")
        programs[key] = str(Path(executable).resolve())
        versions[key] = f"{args.krab_version}:{label}"
    if args.chrome:
        programs["chrome_current"] = args.chrome
        versions["chrome_current"] = subprocess.check_output([args.chrome, "--version"], text=True, timeout=15).strip()
    started = datetime.now(timezone.utc).isoformat()
    measurements = {(engine, case.key, count): [] for engine in programs for case in cases for count in args.concurrency}
    order = [(engine, case, count) for engine in programs for case in cases for count in args.concurrency]
    rng = random.Random(SEED)
    for turn in range(args.trials):
        rng.shuffle(order)
        for engine, case, count in order:
            with resident_clients(engine, programs[engine], count, content[case.key], workdir, options[case.key]) as (pid, clients):
                result = trial(pid, clients, case, args.seconds, args.warmups, single_process=engine.startswith("krabpdf_"))
            measurements[engine, case.key, count].append(result)
            print(f"{turn + 1}/{args.trials} {engine}/{case.key}/{count}: "
                  f"{result['pdfs_per_second']} PDF/s, {result['peak_tree_rss_mib']} MiB, "
                  f"{result['failures']} failed", flush=True)

    report = {
        "schema": 1,
        "github_actions_run_id": os.environ.get("GITHUB_RUN_ID"),
        "github_actions_head_sha": os.environ.get("GITHUB_SHA"),
        "run_utc": started,
        "environment": host_info(),
        "seconds_per_trial": args.seconds,
        "trials_per_cell": args.trials,
        "warmups_per_client": args.warmups,
        "order_seed": SEED,
        "concurrency": args.concurrency,
        "engine_versions": {key: {"version": versions[key],
                                  "executable_sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest()}
                            for key, path in programs.items()},
        "cases": {case.key: {"title": case.title, "expected_pages": case.pages,
                                  "source_sha256": hashlib.sha256(case.path.read_bytes()).hexdigest(),
                                  **({"options_sha256": hashlib.sha256(case.options_path.read_bytes()).hexdigest()}
                                     if case.options_path else {})} for case in cases},
        "engines": {engine: {case.key: {str(count): summarize(measurements[engine, case.key, count])
                                        for count in args.concurrency} for case in cases} for engine in programs},
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
