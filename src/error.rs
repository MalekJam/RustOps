use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Configuration error: {0}")]
    Configuration(String),

    #[error("System monitoring error: {0}")]
    Monitoring(#[from] sysinfo::Error),

    #[error("Metrics are currently unavailable")]
    MetricsUnavailable,

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::MetricsUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "Metrics unavailable"),

            Self::Configuration(_) | Self::Monitoring(_) | Self::Io(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
        };

        (
            status,
            Json(json!({
                "error": message
            })),
        )
            .into_response()
    }
}
