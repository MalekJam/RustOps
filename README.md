# RustOps

A lightweight infrastructure monitoring service built with Rust, Docker and Prometheus.

## Features

- CPU and memory monitoring
- Asynchronous REST API
- Health and readiness checks
- Prometheus metrics
- Environment-based configuration
- Docker and Docker Compose
- Unit and integration tests

## Technologies

Rust, Axum, Tokio, Serde, sysinfo, Docker and Prometheus.

## Run locally

```bash
cargo run
```

## Run with Docker

```bash
docker compose up -d --build
```

## Services

- RustOps: http://localhost:8080
- Prometheus: http://localhost:9090

## Testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## Status

Under development. Kubernetes deployment and CI/CD are the next steps.

System metrics represent resources visible to the operating system and are not necessarily container-specific.