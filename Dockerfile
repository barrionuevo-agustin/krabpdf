FROM rust:1.101-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --locked --release -p krabpdf-server

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends fonts-liberation \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/krabpdf-server /usr/local/bin/krabpdf-server
USER 10001:10001
ENV KRABPDF_LISTEN=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["krabpdf-server"]
