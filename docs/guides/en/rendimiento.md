---
title: Specimen Book benchmarks
description: Throughput, latency, and memory for six Specimen Book documents on Linux.
---

# Specimen Book benchmarks

The December 27, 2026 run used the six documents from the Spanish print previews. Every engine received the same HTML, CSS, and embedded font bytes. The trials ran in Debian 12 x64 in Docker on WSL2, with four logical CPUs assigned from an AMD Ryzen AI Max+ 392. [Compare results by specimen](../../#rendimiento) · [Open the Specimen Book](../../#specimens)

## Test conditions

- **New process per PDF.** The programs read HTML and wrote each PDF to `tmpfs`. Latency covered process launch through exit. Each trial converted 12 documents with one worker or 16 with four workers.
- **Resident process.** Workers sent in-memory HTML to KrabPdf over REST and to Chromium over CDP on loopback. Each worker completed three warm-up conversions. The two-second windows included the time to finish conversions already in progress.
- **Metrics.** Throughput and p95 are medians across three trials per engine, specimen, and concurrency level. RAM is the highest aggregate process-tree RSS observed at five-millisecond sampling intervals. Summing RSS across processes can count shared pages more than once.
- **Output checks.** The checks require one A4 page, extractable text markers, and a readable Code 39 barcode for the shipping label. New-process trials check the first PDF from each worker and the header of every output. Resident trials check each distinct PDF. The suite completed 180 trials and 32,662 PDFs that met these criteria.

The new-process suite ran **KrabPdf 0.1.0-alpha.3**, **Chromium Headless Shell 156.0.8078.159**, **WeasyPrint 57.2**, and **wkhtmltopdf 0.12.6**. The wkhtmltopdf PDFs had one page and failed the extractable-text check. The raw data records the validation results, and the performance figures cover outputs that passed.

The text check looks for content markers. Extracting the KrabPdf certificate title returned `Certifcado` at the `fi` ligature. The recipient name, reference number, and page number passed validation.

## Results

At four concurrent jobs with resident processes, the editorial invoice reached **542.83 PDF/s** with KrabPdf and **99.50 PDF/s** with Chromium. Their p95 latencies were **11.43 ms** and **54.04 ms**, and aggregate peak RSS reached **49.68 MiB** and **1,080.07 MiB**, respectively.

[Compare all six documents and open their HTML](../../#rendimiento) · [Trial data](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/specimens-linux.json) · [Reproduce the run](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#reproducir-el-benchmark-del-specimen-book)
