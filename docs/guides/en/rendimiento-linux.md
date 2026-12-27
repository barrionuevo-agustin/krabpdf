---
title: Linux performance and concurrent load
description: HTML-to-PDF benchmarks on Ubuntu with fresh processes, warm engines, and up to eight concurrent conversions.
---

# Linux performance and concurrent load

We reran the three Windows documents on Ubuntu. At four concurrent conversions, KrabPdf REST produced **130.0 delivery notes per second at 43.1 MiB**, **24.0 reports at 57.6 MiB**, and **36.7 eight-page ledgers at 166.1 MiB**. KrabPdf and Chrome completed 20,261 valid PDFs across 72 load trials with zero errors. [Windows results](../benchmarks/)

This comparison used release v0.1.0-alpha.1. A later paired benchmark measured the change in performance after profiling and optimizing the server. [Linux optimization](../linux-profiling/)

## Test conditions

- **Environment.** Ubuntu 24.04.5 x64 on public GitHub-hosted runners, with 4 vCPUs and 15.6 GiB of visible RAM. The sequential run used a Xeon Platinum 8573C, and the load test used a Xeon Platinum 8370C. Each test compared engines on the same machine. [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
- **Engines.** KrabPdf 0.1.0-alpha.1, Chrome Headless Shell 159.0.8154.112 and 135.0.7049.42, WeasyPrint 70.0, and wkhtmltopdf 0.12.6.1 with patched Qt. We used the published NuGet package. On Ubuntu, the engine resolved Arial using the fonts available on the system. [KrabPdf binaries](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.1) · [Chrome for Testing](https://googlechromelabs.github.io/chrome-for-testing/) · [WeasyPrint](https://github.com/Kozea/WeasyPrint/releases/tag/v70.0) · [wkhtmltopdf](https://github.com/wkhtmltopdf/packaging/releases/tag/0.12.6.1-3)
- **Inputs.** The SHA-256 hashes for all three inputs match the Windows run. The inputs are a static one-page delivery note, a three-page report with JavaScript and a QR code, and a static eight-page ledger with 280 rows.

## Concurrent load

We restarted the engine for each trial and interleaved concurrency levels in a reproducible order. Each case and level ran for three six-second trials, after three warm-up conversions per client. Each client kept its REST connection or browser tab and had at most one conversion in flight. KrabPdf used one worker slot per client. Timing includes conversions started at the end of the window until they finish.

PDF/s is the median of the three trials. The numerator counts valid PDFs, and the denominator includes time until the last responses arrive. We validated each distinct file by content and recorded transport and rendering failures. The table shows the median of the per-trial p95 values.

For KrabPdf, we recorded the highest peak RSS (`VmHWM`) that Linux reported for the server process. For Chrome, we recorded the highest sampled RSS of its process tree. The sum can count shared memory more than once. Figures exclude the load generator. [Linux memory fields in procfs](https://docs.kernel.org/filesystems/proc.html)

<div class="table-scroll" role="region" aria-label="Throughput, latency, and memory by concurrency level" tabindex="0">

| Document | Concurrency | KrabPdf PDF/s | p95 ms | MiB | Chrome 159 PDF/s | p95 ms | MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Delivery note | 1 | 56.9 | 20.3 | 23.5 | 79.4 | 13.8 | 603.2 |
| Delivery note | 2 | 98.9 | 27.8 | 27.7 | 92.0 | 28.8 | 819.3 |
| Delivery note | 4 | 130.0 | 38.6 | 43.1 | 94.5 | 59.2 | 1,080.9 |
| Delivery note | 8 | 135.6 | 76.9 | 57.0 | 93.8 | 122.2 | 1,553.3 |
| Report | 1 | 11.7 | 101.3 | 28.4 | 22.3 | 49.2 | 613.8 |
| Report | 2 | 18.9 | 146.7 | 36.7 | 28.3 | 84.1 | 854.2 |
| Report | 4 | 24.0 | 189.4 | 57.6 | 31.0 | 174.8 | 1,302.8 |
| Report | 8 | 24.8 | 382.5 | 91.7 | 30.6 | 356.3 | 1,981.1 |
| Ledger | 1 | 17.7 | 67.0 | 47.3 | 4.0 | 278.8 | 621.6 |
| Ledger | 2 | 31.5 | 71.7 | 75.8 | 6.2 | 439.0 | 876.9 |
| Ledger | 4 | 36.7 | 136.0 | 166.1 | 5.6 | 905.2 | 1,193.3 |
| Ledger | 8 | 36.9 | 290.2 | 258.6 | 5.5 | 1,906.4 | 1,902.2 |

</div>

Going from four to eight concurrent conversions increased report throughput by 3.4% and peak RAM from 57.6 to 91.7 MiB. p95 rose from 189.4 to 382.5 ms. Four concurrent conversions gave the most balanced result on this machine with these inputs. Chrome 159 sustained higher report throughput. KrabPdf sustained higher ledger throughput at all levels and higher delivery-note throughput at two or more concurrent conversions.

[Per-trial load data](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-load-x64.json)

## One conversion at a time

The sequential comparison follows the Windows procedure. We measured 855 conversions, with 25 repetitions per combination for fresh processes and 40 for warm engines. Each set discards three warm-up runs per combination. The tables show p50 and p95 in milliseconds and the median observed peak RSS.

### Fresh process

<div class="table-scroll" role="region" aria-label="Linux fresh-process results" tabindex="0">

| Engine | Delivery note · 1 page | Report · 3 pages | Ledger · 8 pages |
| --- | ---: | ---: | ---: |
| KrabPdf | **17.2 / 19.4** · 19.1 MiB | **74.3 / 75.5** · 23.7 MiB | **57.1 / 64.5** · 38.5 MiB |
| Chrome 159 | 144.8 / 154.5 · 562.0 MiB | 167.9 / 294.4 · 579.3 MiB | 272.5 / 289.6 · 619.4 MiB |
| Chrome 135 · Mipyme | 136.2 / 150.5 · 532.0 MiB | 180.3 / 493.6 · 553.4 MiB | 302.5 / 348.3 · 591.7 MiB |
| WeasyPrint | 577.6 / 599.1 · 58.4 MiB | Incomplete output | 1,365.7 / 1,420.8 · 86.5 MiB |
| wkhtmltopdf | 27.1 / 28.5 · 34.8 MiB | Incomplete output | 77.8 / 82.2 · 38.2 MiB |

</div>

WeasyPrint and wkhtmltopdf omitted the JavaScript-generated rows and total from the report. The JSON includes timings for those outputs.

### Warm engine

<div class="table-scroll" role="region" aria-label="Linux warm-engine results" tabindex="0">

| Interface | Delivery note · 1 page | Report · 3 pages | Ledger · 8 pages |
| --- | ---: | ---: | ---: |
| KrabPdf NuGet | 14.4 / 15.9 · 110.2 MiB | 79.6 / 84.8 · 110.0 MiB | 46.6 / 53.5 · 114.3 MiB |
| KrabPdf REST | 13.6 / 15.7 · 41.5 MiB | 71.2 / 82.7 · 41.6 MiB | **46.3 / 52.9** · 44.7 MiB |
| Chrome 159 · DevTools | **12.9 / 17.6** · 606.2 MiB | **34.9 / 40.7** · 606.4 MiB | 192.6 / 207.6 · 610.1 MiB |
| Chrome 135 · DevTools | 17.1 / 18.5 · 562.6 MiB | 73.8 / 79.2 · 562.3 MiB | 221.4 / 232.7 · 568.3 MiB |

</div>

On Linux, Chrome 159 with a reused tab had lower median latency for the delivery note and report. KrabPdf had lower median latency for the ledger and lower observed RSS in all three cases. NuGet measurements include the .NET process.

[Reproduce the benchmark](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks) · [Ubuntu run](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52110976160) · [Sequential data](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-x64.json)
