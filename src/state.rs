use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::sync::RwLock;

use crate::{error::AppError, models::SystemMetrics};

#[derive(Clone)]
pub struct AppState {
    pub metrics: Arc<RwLock<Option<Snapshot>>>,
    pub started_at: Instant,
    pub refresh_interval: Duration,
}

pub struct Snapshot {
    pub metrics: SystemMetrics,
    pub collected_at: Instant,
}

impl AppState {
    pub fn new(refresh_interval: Duration) -> Self {
        Self {
            metrics: Arc::new(RwLock::new(None)),
            started_at: Instant::now(),
            refresh_interval,
        }
    }

    pub async fn update(&self, metrics: SystemMetrics) {
        let mut snapshot = self.metrics.write().await;

        *snapshot = Some(Snapshot {
            metrics,
            collected_at: Instant::now(),
        });
    }

    pub async fn snapshot(&self) -> Result<SystemMetrics, AppError> {
        let guard = self.metrics.read().await;

        let snapshot = guard.as_ref().ok_or(AppError::MetricsUnavailable)?;

        if snapshot.collected_at.elapsed() > self.refresh_interval.saturating_mul(3) {
            return Err(AppError::MetricsUnavailable);
        }

        Ok(snapshot.metrics.clone())
    }

    pub fn uptime(&self) -> u64 {
        self.started_at.elapsed().as_secs()
    }
}
