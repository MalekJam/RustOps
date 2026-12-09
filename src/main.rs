use rustops::{
    config::Config,
    handlers::create_router,
    monitor::{MetricsCollector, SystemMonitor},
    state::AppState,
};

use tokio::{
    net::TcpListener,
    time::{MissedTickBehavior, interval},
};

use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;

    info!(
        version = env!("CARGO_PKG_VERSION"),
        address = %config.address,
        "Starting RustOps"
    );

    let state = AppState::new(config.refresh_interval);

    let listener = TcpListener::bind(config.address).await?;

    let monitor = tokio::task::spawn_blocking(SystemMonitor::new).await??;

    let worker_state = state.clone();

    let worker = tokio::spawn(async move {
        let mut monitor = monitor;

        let mut timer = interval(worker_state.refresh_interval);

        timer.set_missed_tick_behavior(MissedTickBehavior::Delay);

        loop {
            timer.tick().await;

            let result = tokio::task::spawn_blocking(move || {
                let result = monitor.collect();
                (monitor, result)
            })
            .await;

            match result {
                Ok((returned_monitor, Ok(metrics))) => {
                    monitor = returned_monitor;

                    worker_state.update(metrics).await;
                }

                Ok((returned_monitor, Err(err))) => {
                    monitor = returned_monitor;

                    warn!(
                        error = %err,
                        "Metrics collection failed"
                    );
                }

                Err(err) => {
                    error!(
                        error = %err,
                        "Monitoring worker failed"
                    );

                    break;
                }
            }
        }
    });

    let app = create_router(state);

    info!(
        address = %config.address,
        "HTTP server listening"
    );

    let result = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await;

    worker.abort();
    let _ = worker.await;

    result?;

    info!("RustOps stopped");

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(err) = tokio::signal::ctrl_c().await {
            error!(error = %err, "Signal handler failed");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(err) => {
                error!(
                    error = %err,
                    "SIGTERM handler failed"
                );
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Shutdown requested");
}
