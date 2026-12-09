use std::thread;

use sysinfo::{Error, MINIMUM_CPU_UPDATE_INTERVAL, System};

use crate::models::{SystemMetrics, SystemStatus};

pub trait MetricsCollector {
    fn collect(&mut self) -> Result<SystemMetrics, Error>;
}

pub struct SystemMonitor {
    system: System,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, Error> {
        let mut system = System::new()?;

        system.refresh_cpu_usage();
        system.refresh_memory();

        thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);

        Ok(Self { system })
    }
}

impl MetricsCollector for SystemMonitor {
    fn collect(&mut self) -> Result<SystemMetrics, Error> {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        let mut metrics = SystemMetrics {
            hostname: System::host_name().unwrap_or_else(|_| String::from("unknown")),

            cpu_usage_percent: self.system.global_cpu_usage(),

            memory_used_bytes: self.system.used_memory(),

            memory_total_bytes: self.system.total_memory(),

            system_uptime_seconds: System::uptime()?,

            status: SystemStatus::Unknown,
        };

        metrics.status = metrics.calculate_status();

        Ok(metrics)
    }
}
