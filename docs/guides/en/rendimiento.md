---
title: Specimen Book benchmarks
description: Throughput, latency, and memory for six Specimen Book documents on Linux.
---

# Specimen Book benchmarks

The benchmark used the six Spanish-language documents from the Specimen Book. Every engine received the same HTML, CSS, and embedded fonts. The trials ran in Debian 13 x64 in Docker on WSL2, with four logical CPUs assigned from an AMD Ryzen AI Max+ 392. [Compare results by document](https://barrionuevo-agustin.github.io/krabpdf/#rendimiento) · [Open the Specimen Book](https://barrionuevo-agustin.github.io/krabpdf/#specimens)

## Test conditions

- **New process per PDF.** Programs read HTML and wrote PDFs on `tmpfs`. Each measurement includes process startup and exit, including .NET 10 startup for PdfPecker. A trial attempted 12 conversions with one worker or 16 with four workers.
- **Resident process.** KrabPdf received HTML over REST, Chromium used CDP, and Gotenberg 9.17.0 slim used its built-in `/forms/convert/html` route. All connections used loopback. Each worker completed three warm-up conversions and then converted documents for two seconds. Timing includes finishing conversions that were still in progress at the end of the window.
- **Metrics.** Throughput and p95 are medians across three trials per engine, specimen, and concurrency level. RAM is the highest aggregate process-tree RSS observed at five-millisecond sampling intervals. Summing RSS across processes can count shared pages more than once.
- **Output checks.** Each PDF must be complete, contain one A4 page and the expected extractable text, and, for the shipping label, contain a readable barcode with the value `FM0248`. Both modes validate each distinct PDF in a trial. A competitor must pass all six documents at both concurrency levels in its benchmark mode to appear in the table. KrabPdf rows show its passing measurements for each document.

## Results

The 2026-12-28 run recorded 294 trials and 61,580 validated PDFs. KrabPdf was compiled from the local development source with Rust 1.101.0. WeasyPrint, sghtmltopdf, and HTML2PDF had output validation failures. The JSON records engine versions, HTML SHA-256 hashes, and per-trial checks.

[Trial data](https://github.com/barrionuevo-agustin/krabpdf/blob/master/benchmarks/results/specimens-linux.json) · [Reproduce the run](https://github.com/barrionuevo-agustin/krabpdf/tree/master/benchmarks#reproducir-el-benchmark-del-specimen-book)
