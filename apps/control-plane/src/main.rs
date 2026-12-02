use axum::{Router, routing::get};
use std::{env, net::SocketAddr};
use tracing_subscriber::EnvFilter;

async fn healthz() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let address: SocketAddr = env::var("CONTROL_PLANE_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
        .parse()?;
    let app = Router::new().route("/healthz", get(healthz));
    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!(%address, service = "control-plane", "service started");
    axum::serve(listener, app).await?;
    Ok(())
}
