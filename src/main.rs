use rustops::monitor::{MetricsCollector, SystemMonitor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("RustOps v{}", env!("CARGO_PKG_VERSION"));

    let mut monitor = SystemMonitor::new()?;

    let metrics = monitor.collect()?;

    let json = serde_json::to_string_pretty(&metrics)?;

    println!("{json}");

    println!("Memory usage: {:.2}%", metrics.memory_usage_percent());

    Ok(())
}
