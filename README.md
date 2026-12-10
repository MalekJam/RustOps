# RustOps

A lightweight infrastructure monitoring service built with Rust, Docker, Kubernetes and Prometheus.

## Features

- Asynchronous REST API
- CPU and memory monitoring
- Health and readiness checks
- Prometheus metrics
- Docker and Docker Compose
- Kubernetes deployment and scaling
- Persistent monitoring storage
- Unit and integration tests

## Technologies

Rust, Axum, Tokio, Serde, sysinfo, Docker, Kubernetes and Prometheus.

## Run locally

```bash
cargo run
```

## Docker Compose

```bash
docker compose up -d --build
```

## Kubernetes

Build the image and make it available to the local Kubernetes cluster:

```bash
docker build -t rustops:0.2.0 .
kubectl apply -f k8s/namespace.yaml
kubectl apply -f k8s/
```

Access RustOps:

```bash
kubectl port-forward service/rustops 8080:8080 -n rustops
```

Access Prometheus:

```bash
kubectl port-forward service/prometheus 9090:9090 -n rustops
```

## Testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## Notes

This project focuses on Rust development, containerization, Kubernetes orchestration and infrastructure monitoring. System metrics represent OS-visible resources and are not necessarily container-specific.