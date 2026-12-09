use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemStatus {
    Healthy,
    Warning,
    Critical,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemMetrics {
    pub hostname: String,
    pub cpu_usage_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub system_uptime_seconds: u64,
    pub status: SystemStatus,
}

impl SystemMetrics {
    pub fn memory_usage_percent(&self) -> f64 {
        if self.memory_total_bytes == 0 {
            return 0.0;
        }

        self.memory_used_bytes as f64 / self.memory_total_bytes as f64 * 100.0
    }

    pub fn calculate_status(&self) -> SystemStatus {
        if self.memory_total_bytes == 0 {
            return SystemStatus::Unknown;
        }

        let memory = self.memory_usage_percent();
        let cpu = self.cpu_usage_percent as f64;

        match (cpu, memory) {
            (c, m) if c >= 90.0 || m >= 90.0 => SystemStatus::Critical,
            (c, m) if c >= 75.0 || m >= 75.0 => SystemStatus::Warning,
            _ => SystemStatus::Healthy,
        }
    }
}
