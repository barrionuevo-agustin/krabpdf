"""Sample server CPU stacks on Linux while driving the public REST benchmark inputs."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import time

import psutil

from cases import load_cases
from load import resident_clients, trial
from run import ROOT, cpu_seconds, host_info


def profile(portable_server, perf, case, clients, seconds, workdir, output):
    html = case.path.read_text(encoding="utf-8")
    name = f"{case.key}-{clients}"
    recorded = workdir / f"{name}.data"
    with resident_clients("krabpdf_rest", portable_server, clients, html, workdir) as (pid, calls):
        # Create the blocking worker threads and warm all connections before attaching.
        with ThreadPoolExecutor(max_workers=clients) as pool:
            for _ in range(3):
                list(pool.map(lambda render: render(), calls))
        process = psutil.Process(pid)
        command = [
            "sudo", "-n", perf, "record", "-e", "cpu-clock", "-F", "99", "--call-graph", "dwarf,8192",
            "-p", str(pid), "-o", str(recorded), "--", "sleep", str(seconds + 1),
        ]
        with subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE) as sampler:
            time.sleep(0.35)
            initial_cpu = cpu_seconds(process)
            measured = trial(pid, calls, case, seconds, 0)
            cpu = cpu_seconds(process) - initial_cpu
            _, diagnostic = sampler.communicate(timeout=10)
            if sampler.returncode:
                raise RuntimeError(f"perf record failed: {diagnostic.decode(errors='replace')}")
        report_args = [
            "sudo", "-n", perf, "report", "--stdio", "--show-nr-samples", "--sort", "dso,symbol",
            "--percent-limit", "0.5", "-i", str(recorded),
        ]
        for label, flags in (("self", ["--no-children"]), ("inclusive", ["--children"])):
            with (output / f"{name}-{label}.txt").open("wb") as stream:
                subprocess.run([*report_args, *flags], check=True, stdout=stream, timeout=30)
    if not measured["valid_pdfs"] or measured["failures"]:
        raise RuntimeError(f"Invalid PDFs in profile {name}: {measured}")
    return {
        **measured,
        "server_cpu_seconds": round(cpu, 3),
        "server_cpu_cores": round(cpu / measured["seconds_with_drain"], 3),
        "server_cpu_ms_per_pdf": round(1000 * cpu / measured["valid_pdfs"], 3),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", required=True, type=lambda path: str(Path(path).resolve()))
    parser.add_argument("--perf", required=True)
    parser.add_argument("--work", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--concurrency", nargs="+", type=int, default=[1, 4, 8])
    parser.add_argument("--seconds", type=float, default=7)
    args = parser.parse_args()
    if args.seconds <= 0 or any(not 1 <= n <= 64 for n in args.concurrency):
        parser.error("Use positive seconds and concurrency between 1 and 64")
    workdir = args.work.resolve()
    workdir.mkdir(parents=True, exist_ok=True)
    args.output.mkdir(parents=True, exist_ok=True)
    results = {}
    for case in load_cases(ROOT, workdir):
        results[case.key] = {}
        for clients in args.concurrency:
            result = profile(args.server, args.perf, case, clients, args.seconds, workdir, args.output)
            results[case.key][str(clients)] = result
            print(f"{case.key}/{clients}: {result['server_cpu_cores']} cores, "
                  f"{result['server_cpu_ms_per_pdf']} CPU ms/PDF, {result['pdfs_per_second']} PDF/s", flush=True)
    (args.output / "profile-summary.json").write_text(json.dumps({
        "environment": host_info(), "engine": "KrabPdf REST", "profile_event": "cpu-clock/99Hz",
        "seconds": args.seconds, "cases": results,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
