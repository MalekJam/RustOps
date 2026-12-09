FROM rust:1.95-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked


FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd --gid 10001 rustops \
    && useradd --uid 10001 \
        --gid rustops \
        --no-create-home \
        --shell /usr/sbin/nologin \
        rustops

WORKDIR /app

COPY --from=builder \
    /app/target/release/rustops \
    /usr/local/bin/rustops

ENV RUSTOPS_ADDRESS=0.0.0.0:8080
ENV RUSTOPS_INTERVAL=5
ENV RUST_LOG=info

USER rustops

EXPOSE 8080

HEALTHCHECK --interval=30s \
    --timeout=3s \
    --start-period=15s \
    --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

ENTRYPOINT ["/usr/local/bin/rustops"]
