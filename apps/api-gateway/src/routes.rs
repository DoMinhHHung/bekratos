//! Explicit route table for the API Gateway.

use crate::{
    health::{healthz, readyz, AppState},
    proxy::forwarding::{control_plane_proxy, runtime_proxy},
};
use axum::{
    routing::{any, get},
    Router,
};

/// Build the application router.
///
/// Route contract (see ADR-0014):
/// - GET /healthz
/// - GET /readyz
/// - /control/* → Control Plane (prefix stripped)
/// - /v1/* → Runtime (path preserved)
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        // any() preserves method; path is matched by the handler via the full URI.
        .route("/control", any(control_plane_proxy))
        .route("/control/{*rest}", any(control_plane_proxy))
        .route("/v1", any(runtime_proxy))
        .route("/v1/{*rest}", any(runtime_proxy))
        .with_state(state)
}
