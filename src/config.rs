use std::{env, net::SocketAddr, time::Duration};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct Config {
    pub address: SocketAddr,
    pub refresh_interval: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self, AppError> {
        let address = env::var("RUSTOPS_ADDRESS")
            .unwrap_or_else(|_| String::from("127.0.0.1:8080"))
            .parse::<SocketAddr>()
            .map_err(|e| AppError::Configuration(e.to_string()))?;

        let interval = env::var("RUSTOPS_INTERVAL")
            .unwrap_or_else(|_| String::from("5"))
            .parse::<u64>()
            .map_err(|e| AppError::Configuration(e.to_string()))?;

        if !(1..=3600).contains(&interval) {
            return Err(AppError::Configuration(String::from(
                "Refresh interval must be 1-3600 seconds",
            )));
        }

        Ok(Self {
            address,
            refresh_interval: Duration::from_secs(interval),
        })
    }
}
