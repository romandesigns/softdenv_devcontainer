FROM rust:1.96 AS builder

RUN apt-get update && apt-get install -y cmake pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY rust/ rust/

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

ARG SERVICE
COPY --from=builder /app/target/release/${SERVICE} /usr/local/bin/service

ENV RUST_LOG=info
ENTRYPOINT ["/usr/local/bin/service"]
