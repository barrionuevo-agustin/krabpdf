---
title: Alpha.2 benchmarks on Linux
description: Throughput, latency, memory, and CPU for KrabPdf alpha.2 over concurrent REST and NuGet, including the long Mipyme invoice.
---

# KrabPdf alpha.2 on Linux

At four concurrent requests, KrabPdf **0.1.0-alpha.2** generated **841.82 one-page delivery notes per second** and **1.75 ten-page Mipyme invoices per second**. Invoice latency reached **2,484.4 ms at p95** and server memory peaked at **189.4 MiB**.

## REST with one, four, and eight clients

The December 27, 2026 run used Debian 12 x64 in Docker on WSL2, with four logical CPUs assigned from an AMD Ryzen AI Max+ 392. The 65-item Type A invoice was generated with Razor, the Mipyme templates, and synthetic data. We passed Razor's HTML directly to KrabPdf and used Arial to reproduce the ten-page layout. [Generate the invoice locally](https://github.com/barrionuevo-agustin/krabpdf/tree/master/tests/mipyme)

We ran the published alpha.2 binary and an optimized build from commit `50db86c`, which predates the footer fix. Both ran in the same container with persistent connections and one worker per client. We interleaved the variants, documents, and concurrency levels. Each cell represents three trials. The delivery note, report, and ledger used four-second windows and three warm-up conversions per client. The invoice used ten-second windows and one warm-up conversion per client. [Release v0.1.0-alpha.2](https://github.com/barrionuevo-agustin/krabpdf/releases/tag/v0.1.0-alpha.2) · [Control source](https://github.com/barrionuevo-agustin/krabpdf/commit/50db86c31dc9742ce0ffc3bc1c6198798d0c90ac)

PDF/s, p50, p95, and CPU time per PDF are medians across trials. Idle memory was measured before warm-up. Peak memory is the highest server process RSS reported by Linux (`VmHWM`) across the three trials. The table shows p99 when each trial produced at least 100 valid results. REST latency includes the loopback round trip.

Alpha.2 completed **33,200 valid PDFs** and the earlier build completed **32,079**. Across all 72 trials there were **0 failed conversions**.

<div class="table-scroll" role="region" aria-label="Alpha.2 REST performance by document and concurrency" tabindex="0">

| Document | Clients | PDF/s | p50 ms | p95 ms | p99 ms | CPU ms/PDF | Idle MiB | Peak MiB | KiB/PDF | Valid PDFs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Delivery note · 1 page | 1 | 336.79 | 2.7 | 3.9 | 4.8 | 2.8 | 6.7 | 28.5 | 41.4 | 4,178 |
| Delivery note · 1 page | 4 | 841.82 | 4.2 | 7.7 | 9.8 | 3.1 | 6.6 | 56.5 | 41.4 | 10,138 |
| Delivery note · 1 page | 8 | 906.29 | 7.6 | 16.1 | 19.9 | 3.5 | 6.5 | 93.1 | 41.4 | 10,947 |
| Report · 3 pages | 1 | 76.32 | 12.4 | 17.9 | 20.8 | 12.8 | 6.6 | 29.7 | 61.7 | 832 |
| Report · 3 pages | 4 | 215.88 | 17.9 | 24.2 | 27.7 | 15.7 | 6.6 | 68.1 | 61.7 | 2,494 |
| Report · 3 pages | 8 | 212.04 | 36.3 | 56.2 | 65.0 | 17.2 | 6.6 | 94.9 | 61.7 | 2,643 |
| Ledger · 8 pages | 1 | 18.05 | 54.1 | 64.8 | — | 54.9 | 6.6 | 54.3 | 73.4 | 258 |
| Ledger · 8 pages | 4 | 59.93 | 64.6 | 80.1 | 90.5 | 61.1 | 6.5 | 195.7 | 73.4 | 727 |
| Ledger · 8 pages | 8 | 58.71 | 136.0 | 190.6 | 211.2 | 65.1 | 6.6 | 307.2 | 73.4 | 835 |
| Long invoice · 10 pages | 1 | 0.55 | 1,822.1 | 1,927.2 | — | 1,823.3 | 6.6 | 57.8 | 89.3 | 18 |
| Long invoice · 10 pages | 4 | 1.75 | 2,156.1 | 2,484.4 | — | 2,151.0 | 6.6 | 189.4 | 89.3 | 68 |
| Long invoice · 10 pages | 8 | 1.57 | 4,919.7 | 5,475.1 | — | 2,388.9 | 6.6 | 308.7 | 89.3 | 62 |

</div>

## Before and after with four clients

<div class="table-scroll" role="region" aria-label="REST comparison of the control and alpha.2 with four clients" tabindex="0">

| Document | PDF/s before | PDF/s alpha.2 | CPU ms/PDF before | CPU ms/PDF alpha.2 | Peak MiB before | Peak MiB alpha.2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Delivery note | 691.97 | 841.82 | 3.9 | 3.1 | 57.5 | 56.5 |
| Report | 222.09 | 215.88 | 15.3 | 15.7 | 67.4 | 68.1 |
| Ledger | 61.99 | 59.93 | 58.9 | 61.1 | 194.0 | 195.7 |
| Long invoice | 1.71 | 1.75 | 2,219.5 | 2,151.0 | 187.9 | 189.4 |

</div>

For the invoice at four clients, the earlier build measured **2,542.7 ms at p95**. The three alpha.2 trials measured 2.45, 1.74, and 1.75 PDF/s. The difference between the two builds' medians is small relative to the spread of these trials.

Four clients gave the highest invoice throughput of the three tested levels. At eight clients, it fell to **1.57 PDF/s**, p95 rose to **5,475.1 ms**, and peak RAM reached **308.7 MiB**.

## NuGet on .NET 10

The benchmark installed the published NuGet package from GitHub and called `KrabPdf.RenderAsync` serially with the HTML already in memory. It used the Ubuntu 24.04 .NET 10 base image from print-center, with four logical CPUs assigned and Arial installed. Each document ran in a fresh process. The first call includes engine initialization and JIT. Steady-state percentiles use conversions after three warm-up calls. Peak RAM includes both .NET and the native engine.

<div class="table-scroll" role="region" aria-label="Alpha.2 NuGet throughput, latency, and RAM in serial execution" tabindex="0">

| Document | Repetitions | PDF/s | First call (ms) | p50 ms | p95 ms | CPU ms/PDF | Peak MiB | KiB/PDF |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Delivery note | 100 | 279.15 | 87.2 | 3.4 | 5.1 | 4.7 | 70.0 | 41.4 |
| Report | 60 | 52.47 | 77.2 | 18.9 | 22.3 | 21.6 | 80.4 | 61.7 |
| Ledger | 60 | 17.84 | 132.5 | 55.4 | 62.9 | 59.0 | 142.3 | 73.4 |
| Long invoice | 24 | 0.77 | 1,901.9 | 1,095.5 | 1,948.6 | 1,297.6 | 178.0 | 89.3 |

</div>

The invoice generated by NuGet retained **10 pages**, **10 readable QR codes**, and a minimum **50.25 pt** clearance between the table and footer. [Print verification](https://github.com/barrionuevo-agustin/krabpdf/blob/master/docs/guides/en/factura-linux.md)

## Trial data

- [REST for the delivery note, report, and ledger](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-rest-documentos.json)
- [REST for the long invoice](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-rest-factura.json)
- [NuGet per-conversion latency and PDF verification](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/alpha2/linux-nuget.json)
