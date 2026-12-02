//! Bekratos API Gateway — network entry layer for Control Plane and Runtime.
//!
//! See ADR-0014 and apps/api-gateway/README.md.

mod app;
mod config;
mod health;
mod middleware;
mod proxy;
mod routes;

use config::Config;
use std::net::SocketAddr;
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    // Load config first so log level is available.
    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("configuration error: {e}");
            std::process::exit(1);
        }
    };

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(&cfg.log_level))
        .with_target(true)
        .init();

    // Startup summary without secrets.
    info!(
        listen = %cfg.listen_addr,
        control_plane = %cfg.control_plane_url,
        runtime = %cfg.runtime_url,
        max_body_size = cfg.max_body_size,
        connect_timeout_ms = cfg.connect_timeout.as_millis() as u64,
        request_timeout_ms = cfg.request_timeout.as_millis() as u64,
        trusted_proxy_count = cfg.trusted_proxies.len(),
        development = cfg.development,
        service = "api-gateway",
        "configuration loaded"
    );

    let (router, _state) = match app::build_app(cfg.clone()) {
        Ok(v) => v,
        Err(e) => {
            error!(error = %e, "failed to build application");
            std::process::exit(1);
        }
    };

    // Require ConnectInfo for trusted-proxy middleware.
    let app = router.into_make_service_with_connect_info::<SocketAddr>();

    let listener = match tokio::net::TcpListener::bind(cfg.listen_addr).await {
        Ok(l) => l,
        Err(e) => {
            error!(error = %e, addr = %cfg.listen_addr, "bind failed");
            std::process::exit(1);
        }
    };

    info!(%cfg.listen_addr, service = "api-gateway", "listening");

    let server = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal());

    if let Err(e) = server.await {
        error!(error = %e, "server error");
        std::process::exit(1);
    }

    info!(service = "api-gateway", "shutdown complete");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!(service = "api-gateway", "shutdown signal received, draining");
}
