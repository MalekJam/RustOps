use axum::{
    Json, Router,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};

use serde_json::{Value, json};

use crate::{error::AppError, metrics::format_metrics, models::SystemMetrics, state::AppState};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/system", get(system))
        .route("/uptime", get(uptime))
        .route("/version", get(version))
        .route("/metrics", get(metrics))
        .with_state(state)
}

async fn index() -> Json<Value> {
    Json(json!({
        "service": "RustOps",
        "description": "Infrastructure monitoring API",
        "endpoints": [
            "/health",
            "/ready",
            "/system",
            "/uptime",
            "/version",
            "/metrics"
        ]
    }))
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "alive"
    }))
}

async fn ready(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    state.snapshot().await?;

    Ok(Json(json!({
        "status": "ready"
    })))
}

async fn system(State(state): State<AppState>) -> Result<Json<SystemMetrics>, AppError> {
    let snapshot = state.snapshot().await?;

    Ok(Json(snapshot))
}

async fn uptime(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "uptime_seconds": state.uptime()
    }))
}

async fn version() -> Json<Value> {
    Json(json!({
        "service": "RustOps",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn metrics(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let snapshot = state.snapshot().await?;

    let body = format_metrics(&snapshot, state.uptime());

    Ok((
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        body,
    ))
}
