---
title: Performance and benchmarks
description: Reproducible measurements of time, memory, and fidelity for KrabPdf, Chromium, WeasyPrint, and wkhtmltopdf.
---

# Performance and benchmarks

We measured conversion time and resident memory on three synthetic documents. The December 27, 2026 Windows run measured 855 conversions. KrabPdf had the lowest median latency among the fresh processes that completed each case. With a warm engine, the three-page report took 30.5 ms through .NET and 36.3 ms through REST. [Linux results and concurrent load](../linux-benchmarks/)

## Test conditions

- **Hardware.** Windows x64, build 26300, AMD Ryzen AI MAX+ 392, 12 cores, 24 threads, and 59.6 GiB of RAM visible to the system.
- **Versions.** KrabPdf 0.1.0-alpha.1, Chrome Headless Shell 159.0.8154.112 and 135.0.7049.42, WeasyPrint 70.0, and wkhtmltopdf 0.12.6 with patched Qt. Chrome 135 is the Mipyme reference. [KrabPdf](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1) · [Chrome for Testing](https://googlechromelabs.github.io/chrome-for-testing/) · [WeasyPrint](https://github.com/Kozea/WeasyPrint/releases/tag/v70.0) · [wkhtmltopdf](https://github.com/wkhtmltopdf/packaging/releases/tag/0.12.6-1)
- **Inputs.** A static one-page A5 delivery note, a three-page report with inline JavaScript and a QR code, and a static eight-page A4 ledger with 280 rows. All use Arial as their first font choice and embed every resource.
- **Validation.** We checked pages, paper size within 2 pt, and content markers. For the report, we checked the 18 row IDs, the total, page counters, the three incidents, and the decoded QR code. For the ledger, we checked all 280 IDs and 35 rows per page.
- **Statistics.** One conversion at a time, three discarded warm-up conversions per combination, and a fixed pseudorandom order. p50 is the median. p95 uses the nearest-rank method. We timed conversion separately from PDF validation.

## Fresh process

Each conversion starts an executable with the same HTML file and writes a PDF to disk. The 25 repetitions per combination include startup, writing, and process exit. Chromium uses a fresh profile on each run. The operating system's normal cache stays in place. [Chrome Headless CLI](https://developer.chrome.com/docs/automation-and-testing/headless-cli)

Each cell shows **p50 / p95 in ms** and the **median peak RSS in MiB**.

<div class="table-scroll" role="region" aria-label="Fresh-process results" tabindex="0">

| Engine | Delivery note · 1 page | Report · 3 pages | Ledger · 8 pages |
| --- | ---: | ---: | ---: |
| KrabPdf | **52.9 / 63.0** · 16.3 MiB | **77.9 / 87.9** · 25.7 MiB | **91.0 / 98.5** · 33.8 MiB |
| Chrome 159 | 327.9 / 391.1 · 238.7 MiB | 394.2 / 448.6 · 247.7 MiB | 403.6 / 465.8 · 278.1 MiB |
| Chrome 135 · Mipyme | 332.5 / 385.3 · 235.3 MiB | 410.1 / 463.9 · 247.2 MiB | 431.9 / 485.5 · 276.2 MiB |
| WeasyPrint | 683.4 / 705.0 · 90.9 MiB | Incomplete output | 1,114.8 / 1,202.3 · 120.6 MiB |
| wkhtmltopdf | 270.2 / 289.5 · 45.5 MiB | Incomplete output | 319.3 / 330.7 · 49.4 MiB |

</div>

WeasyPrint generated all three report pages but omitted the rows and total calculated in JavaScript. wkhtmltopdf generated two pages and also omitted the rows and total. Latencies for these outputs are in the raw data. For the static delivery note, WeasyPrint produced the smallest PDF at 9.5 KiB, compared with 41.4 KiB for KrabPdf.

## Warm engine

Each combination has 40 repetitions. The NuGet benchmark measures `KrabPdf.RenderAsync` with the HTML already in memory. The REST benchmark starts when the local client prepares the request and ends when it receives the bytes, using a reused connection and one worker. Chrome reuses the browser and tab, reloads the HTML, and waits for fonts and images before requesting the PDF through DevTools. It returns the PDF in memory. We tested WeasyPrint and wkhtmltopdf only through their command-line executables. [Chrome Headless Shell](https://developer.chrome.com/docs/automation-and-testing/headless-chrome-shell)

<div class="table-scroll" role="region" aria-label="Warm-engine results" tabindex="0">

| Interface | Delivery note · 1 page | Report · 3 pages | Ledger · 8 pages |
| --- | ---: | ---: | ---: |
| KrabPdf NuGet | **6.5 / 7.6** · 54.8 MiB | **30.5 / 33.7** · 60.6 MiB | **41.3 / 45.1** · 71.7 MiB |
| KrabPdf REST | 7.2 / 16.9 · 29.2 MiB | 36.3 / 40.8 · 32.7 MiB | 46.2 / 51.3 · 43.5 MiB |
| Chrome 159 · DevTools | 16.3 / 26.3 · 313.8 MiB | 47.9 / 58.2 · 314.2 MiB | 200.7 / 219.0 · 317.5 MiB |
| Chrome 135 · DevTools | 28.7 / 33.2 · 277.3 MiB | 106.2 / 123.8 · 276.7 MiB | 222.8 / 236.2 · 281.5 MiB |

</div>

For the report, REST lowered median time by **24%** compared with warm Chrome 159 and by **66%** compared with the Chrome 135 reference. The sampled peaks were **32.7 MiB** for REST, **314.2 MiB** for Chrome 159, and **276.7 MiB** for Chrome 135. The NuGet package recorded mean CPU times of 6.6 ms for the delivery note, 33.2 ms for the report, and 43.4 ms for the ledger. Each row includes the overhead of its interface.

## Reading the memory figures

Memory is the median of observed peak RSS values. A thread attempts to sample the process and its descendants every 5 ms. The sum may count shared pages more than once, and sampling may miss short-lived peaks. In persistent mode, the figures include .NET, the REST server, or the full browser, depending on the row. The JSON also records RSS before warm-up and mean KrabPdf process CPU time in .NET and REST.

These figures reflect one Windows machine and one conversion at a time. [Reproduce the benchmark](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks) · [Per-sample data](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/windows-x64.json)
