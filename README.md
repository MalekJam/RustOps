# RustOps

A lightweight infrastructure monitoring REST API built with Rust.

## Features

- CPU and memory monitoring
- Asynchronous metrics collection
- Health and readiness endpoints
- Prometheus-compatible metrics
- Structured logging
- Environment-based configuration
- Unit and integration tests

## Technologies

Rust, Axum, Tokio, Serde, sysinfo and Prometheus.

## Run

```bash
cargo run
```

The API runs on `http://localhost:8080`.

## Endpoints

| Endpoint | Description |
|---|---|
| /health | Health check |
| /ready | Readiness check |
| /system | System metrics |
| /metrics | Prometheus metrics |
| /uptime | Application uptime |
| /version | Application version |

## Testing

```bash
cargo test
```

## Status

Under development. Docker and Kubernetes deployment are the next steps.