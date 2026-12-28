FROM rust:1.100.1-bookworm AS sghtmltopdf
RUN cargo install --locked --version 0.8.1 --root /engines sghtmltopdf

FROM rust:1.100.1-bookworm AS html2pdf
RUN git init /html2pdf \
    && git -C /html2pdf fetch --depth 1 https://github.com/SanzarRehman/HTML2PDF.git e7606564d9a0a24e4f55e07cf0ab642bd62c04a5 \
    && git -C /html2pdf checkout --detach FETCH_HEAD
WORKDIR /html2pdf
RUN cargo build --locked --release -p htmltopdf-cli -p htmltopdf-server

FROM mcr.microsoft.com/dotnet/aspnet:10.0 AS dotnet

FROM rust:1.100.1-bookworm AS krabpdf
RUN rustup toolchain install 1.101.0 --profile minimal
WORKDIR /workspace
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY native/ native/
COPY server/ server/
COPY vendor/ vendor/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/workspace/target \
    cargo +1.101.0 build --release --locked -p krabpdf -p krabpdf-server \
    && install -D target/release/krabpdf /out/krabpdf \
    && install -D target/release/krabpdf-server /out/krabpdf-server

FROM gotenberg/gotenberg:9.17.0-slim
USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends chromium-headless-shell python3-venv unzip weasyprint \
    && rm -rf /var/lib/apt/lists/*
COPY benchmarks/requirements.txt /tmp/benchmark-requirements.txt
RUN python3 -m venv /opt/benchmark-python \
    && /opt/benchmark-python/bin/pip install --no-cache-dir -r /tmp/benchmark-requirements.txt
# PdfPecker's native glibc build requires glibc 2.43. Use the official .NET tool on Debian 13.
COPY --from=dotnet /usr/share/dotnet /usr/share/dotnet
RUN curl --fail --silent --show-error --location \
        https://api.nuget.org/v3-flatcontainer/pdfpecker.cli.any/1.26.1/pdfpecker.cli.any.1.26.1.nupkg \
        --output /tmp/pdfpecker.nupkg \
    && unzip -j /tmp/pdfpecker.nupkg 'tools/net10.0/any/*' -d /opt/pdfpecker \
    && printf '%s\n' '#!/bin/sh' 'exec /usr/share/dotnet/dotnet /opt/pdfpecker/PdfPecker.Cli.dll "$@"' > /usr/local/bin/pdfpecker \
    && chmod +x /usr/local/bin/pdfpecker \
    && rm /tmp/pdfpecker.nupkg \
    && pdfpecker --version
COPY --from=sghtmltopdf /engines/bin/sghtmltopdf /usr/local/bin/
COPY --from=html2pdf /html2pdf/target/release/htmltopdf /html2pdf/target/release/htmltopdf-server /usr/local/bin/
COPY --from=krabpdf /out/krabpdf /out/krabpdf-server /usr/local/bin/
ENTRYPOINT ["/opt/benchmark-python/bin/python", "/repo/benchmarks/specimens.py"]
