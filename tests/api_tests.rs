use std::time::Duration;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};

use rustops::{
    handlers::create_router,
    models::{SystemMetrics, SystemStatus},
    state::AppState,
};

use tower::ServiceExt;

fn sample_metrics() -> SystemMetrics {
    SystemMetrics {
        hostname: String::from("test"),
        cpu_usage_percent: 25.0,
        memory_used_bytes: 500,
        memory_total_bytes: 1000,
        system_uptime_seconds: 100,
        status: SystemStatus::Healthy,
    }
}

#[tokio::test]
async fn health_returns_ok() {
    let state = AppState::new(Duration::from_secs(5));

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn readiness_without_metrics() {
    let state = AppState::new(Duration::from_secs(5));

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn readiness_with_metrics() {
    let state = AppState::new(Duration::from_secs(5));

    state.update(sample_metrics()).await;

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn system_returns_json() {
    let state = AppState::new(Duration::from_secs(5));

    state.update(sample_metrics()).await;

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/system")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();

    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["hostname"], "test");
    assert_eq!(json["cpu_usage_percent"], 25.0);
}

#[tokio::test]
async fn prometheus_returns_metrics() {
    let state = AppState::new(Duration::from_secs(5));

    state.update(sample_metrics()).await;

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();

    let text = String::from_utf8(body.to_vec()).unwrap();

    assert!(text.contains("rustops_cpu_usage_percent 25"));

    assert!(text.contains("rustops_memory_usage_percent 50"));
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let state = AppState::new(Duration::from_secs(5));

    let app = create_router(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/unknown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
