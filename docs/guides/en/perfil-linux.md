---
title: Linux profiling and optimization
description: KrabPdf CPU profiling and a before-and-after comparison of throughput, latency, and RAM.
---

# Linux profiling and optimization

A later run measured base CSS reuse and single-writer PDF output separately. [Long Mipyme invoice under load](../linux-invoice/)

## What limited scaling

We profiled the published v0.1.0-alpha.1 server on Ubuntu 24.04 x64 with an AMD EPYC 9V45 and four visible vCPUs. We recorded DWARF stacks with `perf record` using the `cpu-clock` event at 99 Hz. Profiling began after the connections and workers warmed up. [Original profile](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52125654072) · [Linux perf tools](https://docs.kernel.org/admin-guide/perf-security.html)

For the three-page report, CPU usage rose from **3.45 vCPUs** at four concurrent requests to **3.62 vCPUs** at eight. CPU time per PDF rose from **74.2 ms** with one request at a time to **104.8 ms** at four and **106.9 ms** at eight. The server was already close to the machine's capacity and additional requests competed for CPU time.

At four concurrent requests, Fontconfig initialization accounted for **28.7% of inclusive samples** for the delivery note, **23.6%** for the report, and **7.6%** for the ledger. The report also ran layout in the JavaScript stage before laying out the PDF. For the ledger, the profile showed more work in text, tables, and page drawing. Inclusive percentages count the cost of functions called by each function.

## Changes

- **System fonts.** On Linux, Fontique reuses a Fontconfig catalog per process and bounds the fallback font match cache. Fonts and preferences remain local to each document. Restart the server to pick up changes to installed fonts. [Dependency and patch](https://github.com/barrionuevo-agustin/krabpdf/tree/master/vendor/fontique)
- **JavaScript layout.** When page rules rule out independent sheets and the script did not measure tables, the script stage hands HTML to the renderer after validating DOM size and depth. The DOM still performs layout when JavaScript requests a measurement or when independently laid-out sheets or paginated tables must be preserved.

## Before-and-after comparison

The benchmark downloads the published release and builds the optimized server with Rust 1.101. Both variants run interleaved on the same runner for each document and concurrency level. Each cell represents three six-second trials with persistent HTTP connections and three warm-up conversions per client. The table shows median valid PDFs per second, p95 latency, and CPU time per PDF. RAM is the highest peak server RSS (`VmHWM`) across the three trials.

The test ran on Ubuntu 24.04.5 x64 with four AMD EPYC 9V74 vCPUs and 15.6 GiB of RAM. It compares release **v0.1.0-alpha.1** with commit **`e67f0b4`**. The inputs are the one-page delivery note, the three-page report with JavaScript, and the eight-page, 280-row ledger from the original tests. [Paired benchmark run](https://github.com/barrionuevo-agustin/krabpdf/actions/runs/52126361393) · [Original Linux benchmark](../linux-benchmarks/)

<div class="table-scroll" role="region" aria-label="Throughput, latency, memory, and CPU before and after the changes" tabindex="0">

| Document | Concurrency | PDF/s before → after | p95 (ms) | Peak RAM (MiB) | CPU (ms/PDF) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Delivery note | 1 | 65.5 → 250.5 | 17.1 → 4.9 | 23.3 → 23.9 | 15.1 → 3.8 |
| Delivery note | 2 | 119.2 → 449.7 | 21.2 → 5.4 | 27.6 → 28.0 | 16.4 → 4.2 |
| Delivery note | 4 | 171.4 → 672.5 | 29.2 → 8.6 | 45.7 → 41.9 | 19.7 → 4.4 |
| Delivery note | 8 | 182.2 → 782.4 | 58.6 → 16.3 | 59.3 → 62.2 | 19.9 → 4.3 |
| Report | 1 | 13.2 → 63.4 | 86.1 → 17.7 | 28.6 → 28.9 | 75.6 → 15.6 |
| Report | 2 | 23.7 → 111.9 | 97.1 → 22.0 | 36.7 → 37.4 | 83.1 → 17.5 |
| Report | 4 | 32.0 → 149.7 | 144.3 → 32.3 | 57.8 → 64.5 | 109.2 → 21.9 |
| Report | 8 | 33.2 → 155.2 | 282.5 → 66.9 | 86.4 → 93.0 | 110.1 → 22.5 |
| Ledger | 1 | 22.4 → 30.5 | 51.7 → 37.9 | 47.2 → 47.6 | 44.3 → 32.6 |
| Ledger | 2 | 40.2 → 52.3 | 55.9 → 43.4 | 75.8 → 76.3 | 49.3 → 37.9 |
| Ledger | 4 | 50.0 → 63.5 | 101.4 → 80.0 | 151.1 → 147.1 | 70.5 → 55.0 |
| Ledger | 8 | 49.2 → 61.9 | 219.1 → 176.7 | 257.9 → 277.8 | 74.5 → 59.0 |

</div>

At four concurrent conversions, report throughput grew by **4.67×** and CPU time per PDF fell by **80%**. Peak RAM rose by **6.7 MiB**. On the optimized server, going from four to eight concurrent conversions raised report throughput by **3.7%**, while p95 rose from **32.3 to 66.9 ms**. In the same range, delivery-note throughput increased by **16.4%** and ledger throughput fell by **2.5%**.

We profiled again at four and eight concurrent conversions. After warm-up, Fontconfig initialization fell below the reporting threshold of 0.5% of samples. For the report at four concurrent conversions, parsing Blitz's base stylesheet accounted for about **23% of inclusive samples**. Page drawing, table layout, and text still consumed samples for the ledger. The two `perf` captures ran on different runners. The paired benchmark measures the combined effect of the changes on a single runner. [Original profile summary](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-profile-before.json) · [Optimized profile summary](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-profile-after.json)

## Validation and data

The run completed **66,223 valid PDFs** across **72 trials** with zero errors. All three documents rendered in isolation on Linux matched the published release byte for byte. The optimized binary also passed the 15 synthetic Mipyme cases on Windows. [PDF equivalence and hashes](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-optimization-equivalence.json) · [Per-trial results](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/linux-optimization-x64.json) · [Reproduction instructions](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#perfil-y-comparación-pareada)
