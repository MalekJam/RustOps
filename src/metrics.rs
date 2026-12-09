use crate::models::SystemMetrics;

pub fn format_metrics(metrics: &SystemMetrics, uptime: u64) -> String {
    format!(
        concat!(
            "# HELP rustops_cpu_usage_percent Observed CPU usage\n",
            "# TYPE rustops_cpu_usage_percent gauge\n",
            "rustops_cpu_usage_percent {}\n",
            "# HELP rustops_memory_used_bytes Observed used memory\n",
            "# TYPE rustops_memory_used_bytes gauge\n",
            "rustops_memory_used_bytes {}\n",
            "# HELP rustops_memory_total_bytes Observed total memory\n",
            "# TYPE rustops_memory_total_bytes gauge\n",
            "rustops_memory_total_bytes {}\n",
            "# HELP rustops_memory_usage_percent Observed memory usage\n",
            "# TYPE rustops_memory_usage_percent gauge\n",
            "rustops_memory_usage_percent {}\n",
            "# HELP rustops_uptime_seconds Application uptime\n",
            "# TYPE rustops_uptime_seconds gauge\n",
            "rustops_uptime_seconds {}\n"
        ),
        metrics.cpu_usage_percent,
        metrics.memory_used_bytes,
        metrics.memory_total_bytes,
        metrics.memory_usage_percent(),
        uptime,
    )
}
