"""Compare PDF engines with the exact HTML served by the Specimen Book."""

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
from statistics import median
import subprocess
from threading import Barrier
import time
from urllib.request import urlopen

import websocket

from cases import Case
from load import trial as resident_trial
from measure import (
    Sampling, chrome_browser, chrome_tab, cli_command, gotenberg_payload, http_server, local_port, new_chrome_tab,
    rest_connection, rest_payload, rest_server, stop_process,
)
from run import MIB, SEED, host_info, scratch_dir, validation


DOCUMENTS = {
    "factura": ("Factura editorial", "Editorial invoice", ("Estudio Forma", "TOTAL EUR", "01 / 01")),
    "informe": ("Reporte financiero", "Financial report", ("Informe", "financiero", "01 / 01")),
    "etiqueta": ("Etiqueta logística", "Shipping label", ("Rosario", "01 / 01")),
    "ficha": ("Ficha técnica", "Technical datasheet", ("Placa de", "montaje", "01 / 01")),
    "proyecto": ("Plan de proyecto", "Project plan", ("Edición", "Cronograma", "01 / 01")),
    "certificado": ("Certificado", "Certificate", ("Lucía Montes", "FOLIO EF–2026–024", "01 / 01")),
}
LABELS = {
    "krabpdf": "KrabPdf", "chromium": "Chromium Headless Shell",
    "weasyprint": "WeasyPrint", "sghtmltopdf": "sghtmltopdf",
    "html2pdf": "HTML2PDF", "pdfpecker": "PdfPecker", "gotenberg": "Gotenberg slim",
}
COLD_ENGINES = tuple(key for key in LABELS if key != "gotenberg")
RESIDENT_ENGINES = ("krabpdf", "chromium", "sghtmltopdf", "html2pdf", "gotenberg")
ENGINE_ERRORS = (OSError, RuntimeError, websocket.WebSocketException)


def cold_render(engine, program, case, scratch):
    output = scratch / "output.pdf"
    key = "chrome_current" if engine == "chromium" else engine
    command = cli_command(key, program, case, output, scratch / "profile")
    started = time.perf_counter()
    with subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE) as process:
        try:
            _, stderr = process.communicate(timeout=30)
        except subprocess.TimeoutExpired as error:
            stop_process(process)
            raise RuntimeError("Conversion exceeded 30 seconds") from error
        milliseconds = (time.perf_counter() - started) * 1000
        if process.returncode:
            raise RuntimeError(stderr.decode(errors="replace").strip().splitlines()[-1]
                               if stderr else f"Process exited {process.returncode}")
    return milliseconds, output.read_bytes()


def cold_trial(engine, program, case, workers, work):
    repetitions = 12 if workers == 1 else 4
    start = Barrier(workers + 1)

    def drive():
        start.wait()
        samples, errors = [], Counter()
        for _ in range(repetitions):
            with scratch_dir(work, "cold-") as scratch:
                try:
                    milliseconds, pdf = cold_render(engine, program, case, scratch)
                    if not pdf.startswith(b"%PDF-") or not pdf.rstrip().endswith(b"%%EOF"):
                        raise RuntimeError("Output is not a complete PDF")
                except (OSError, RuntimeError) as error:
                    errors[str(error)[:160]] += 1
                    continue
                samples.append((milliseconds, pdf))
        return samples, errors, time.perf_counter()

    with Sampling(os.getpid(), include_root=False) as rss, ThreadPoolExecutor(workers) as executor:
        jobs = [executor.submit(drive) for _ in range(workers)]
        started = time.perf_counter()
        start.wait()
        batches = [job.result() for job in jobs]
    checks, errors, samples = {}, Counter(), []
    for batch, batch_errors, _ in batches:
        errors.update(batch_errors)
        for milliseconds, pdf in batch:
            digest = hashlib.sha256(pdf).digest()
            if digest not in checks:
                checks[digest] = validation(pdf, case)
            if checks[digest]["passes"]:
                samples.append(milliseconds)
            else:
                errors["PDF failed the content checks"] += 1
    samples.sort()
    elapsed = max(finished for _, _, finished in batches) - started
    return {
        "valid_pdfs": len(samples),
        "failures": workers * repetitions - len(samples),
        "pdfs_per_second": len(samples) / elapsed,
        "p95_ms": samples[math.ceil(0.95 * len(samples)) - 1] if samples else None,
        "peak_tree_rss_mib": rss.peak / MIB,
        "seconds_with_drain": elapsed,
        "latency_ms": samples,
        "unique_pdfs_checked": len(checks),
        "failure_reasons": dict(errors),
        "content_failures": [check for check in checks.values() if not check["passes"]][:5],
    }


def gotenberg_server(program, workers):
    port = local_port()
    return http_server([program, "--api-bind-ip=127.0.0.1", f"--api-port={port}",
                        "--api-disable=chromium,libreoffice", f"--convert-max-concurrency={workers}",
                        "--gotenberg-graceful-shutdown-duration=1s"], port, "/health")


@contextmanager
def resident(engine, program, case, workers, work):
    html = case.path.read_bytes()
    with ExitStack() as stack:
        if engine == "krabpdf":
            pid, port = stack.enter_context(rest_server(program, workers))
            path, content_type, payload = "/v1/render", "application/json", rest_payload(html.decode("utf-8"))
        elif engine == "chromium":
            profile = stack.enter_context(scratch_dir(work, "browser-"))
            pid, port, first = stack.enter_context(chrome_browser(program, profile))
            tabs = [first, *(new_chrome_tab(port) for _ in range(workers - 1))]
            calls = [partial(stack.enter_context(chrome_tab(tab)), html.decode("utf-8"),
                             paper_mm=(case.width_mm, case.height_mm)) for tab in tabs]
            yield pid, calls
            return
        elif engine == "gotenberg":
            pid, port = stack.enter_context(gotenberg_server(program, workers))
            payload, content_type = gotenberg_payload(html)
            path = "/forms/convert/html"
        else:
            port = local_port()
            address = f"127.0.0.1:{port}"
            if engine == "sghtmltopdf":
                command = [program, "server", "--listen", address, "--workers", str(workers)]
                pid, port = stack.enter_context(http_server(command, port, "/version"))
                path = "/pdf"
            else:
                env = {**os.environ, "HTMLTOPDF_WORKERS": str(workers)}
                pid, port = stack.enter_context(http_server([program, address], port, "/health", env=env))
                path = "/render"
            content_type, payload = "text/html; charset=utf-8", html
        calls = [partial(stack.enter_context(rest_connection(port, path, content_type)), payload)
                 for _ in range(workers)]
        yield pid, calls


def aggregate(check, trials):
    complete = bool(trials) and all(t["valid_pdfs"] > 0 and t["failures"] == 0 for t in trials)
    results = {"preflight": check, "trials": trials}
    if check["passes"] and complete:
        results.update(
            pdfs_per_second=round(median(t["pdfs_per_second"] for t in trials), 2),
            p95_ms=round(median(t["p95_ms"] for t in trials), 2),
            peak_rss_mib=round(max(t["peak_tree_rss_mib"] for t in trials), 2),
            valid_pdfs=sum(t["valid_pdfs"] for t in trials),
        )
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in LABELS:
        parser.add_argument(f"--{engine}", type=Path, required=True)
    for flag in ("server", "html2pdf-server", "source", "work", "output"):
        parser.add_argument(f"--{flag}", type=Path, required=True)
    parser.add_argument("--version", required=True, help="Version of the supplied KrabPdf binaries")
    parser.add_argument("--html2pdf-revision", required=True, help="Git revision of both HTML2PDF binaries")
    parser.add_argument("--specimen", choices=DOCUMENTS, help="Benchmark a single specimen")
    parser.add_argument("--preflight", action="store_true", help="Check PDF content and page count only")
    args = parser.parse_args()
    programs = {key: getattr(args, key).resolve() for key in LABELS}
    hot = {key: programs[key] for key in RESIDENT_ENGINES}
    hot.update(krabpdf=args.server.resolve(), html2pdf=args.html2pdf_server.resolve())
    work = args.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    documents = {args.specimen: DOCUMENTS[args.specimen]} if args.specimen else DOCUMENTS
    cases = {}
    for key, (title, _, markers) in documents.items():
        source = args.source / f"{key}.html"
        file = work / source.name
        file.write_bytes(source.read_bytes())
        cases[key] = Case(key, title, file, 1, 210, 297, markers, qr="FM0248" if key == "etiqueta" else "")
    versions = {"krabpdf": args.version, "html2pdf": args.html2pdf_revision}
    for key in ("chromium", "weasyprint", "sghtmltopdf", "pdfpecker"):
        versions[key] = subprocess.check_output([programs[key], "--version"], text=True, timeout=15).strip()
    with gotenberg_server(programs["gotenberg"], 1) as (_, port):
        with urlopen(f"http://127.0.0.1:{port}/version", timeout=5) as response:
            versions["gotenberg"] = response.read().decode("utf-8").strip()
    methods = {"cold": {key: programs[key] for key in COLD_ENGINES}, "resident": hot}
    checks = {}
    start = datetime.now(timezone.utc).isoformat()
    for method, engines in methods.items():
        for engine, program in engines.items():
            for case in cases.values():
                try:
                    if method == "cold":
                        with scratch_dir(work, "check-") as scratch:
                            _, pdf = cold_render(engine, program, case, scratch)
                    else:
                        with resident(engine, program, case, 1, work) as (_, calls):
                            pdf = calls[0]()
                    check = validation(pdf, case)
                except ENGINE_ERRORS as error:
                    check = {"passes": False, "error": str(error)}
                checks[method, engine, case.key] = check
                print("preflight", method, engine, case.key, check, flush=True)

    counts = (1, 4)
    paths = [(method, engine, key, workers)
             for (method, engine, key), check in checks.items() if check["passes"] for workers in counts]
    runs = {path: [] for path in paths}
    rng = random.Random(SEED)
    for iteration in range(0 if args.preflight else 3):
        rng.shuffle(paths)
        for path in paths:
            method, engine, key, workers = path
            program, case = methods[method][engine], cases[key]
            try:
                if method == "cold":
                    result = cold_trial(engine, program, case, workers, work)
                else:
                    with resident(engine, program, case, workers, work) as (pid, calls):
                        result = resident_trial(pid, calls, case, 2.0, 3)
            except ENGINE_ERRORS as error:
                result = {"valid_pdfs": 0, "failures": 1, "error": str(error)}
            runs[path].append(result)
            print(iteration + 1, *path, result["valid_pdfs"], result["failures"], flush=True)
    results = {
        method: {
            engine: {
                key: {str(n): aggregate(checks[method, engine, key], runs.get((method, engine, key, n), []))
                      for n in counts} for key in cases
            } for engine in engines
        } for method, engines in methods.items()
    }
    report = {
        "run_utc": start, "environment": host_info(), "versions": versions, "engines": LABELS,
        "order_seed": SEED, "concurrency": list(counts),
        "documents": {key: {"es": es, "en": en,
                            "sha256": hashlib.sha256(cases[key].path.read_bytes()).hexdigest()}
                      for key, (es, en, _) in documents.items()},
        "results": results,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
