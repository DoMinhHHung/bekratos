//! Liveness and readiness handlers.

use crate::config::Config;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use std::sync::Arc;
use tracing::warn;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http: reqwest::Client,
}

#[derive(Serialize)]
struct HealthBody {
    status: &'static str,
    service: &'static str,
}

/// Process liveness. Does not depend on upstream availability.
pub async fn healthz() -> impl IntoResponse {
    Json(HealthBody {
        status: "ok",
        service: "api-gateway",
    })
}

#[derive(Serialize)]
struct ReadyBody {
    status: &'static str,
    control_plane: &'static str,
    runtime: &'static str,
}

/// Readiness: required upstreams must be reachable within the configured timeout.
pub async fn readyz(State(state): State<AppState>) -> Response {
    let cp = check_upstream(&state.http, &state.config.control_plane_url, state.config.readiness_timeout).await;
    let rt = check_upstream(&state.http, &state.config.runtime_url, state.config.readiness_timeout).await;

    let all_ok = cp && rt;
    let status = if all_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    let body = ReadyBody {
        status: if all_ok { "ready" } else { "not_ready" },
        control_plane: if cp { "up" } else { "down" },
        runtime: if rt { "up" } else { "down" },
    };

    (status, Json(body)).into_response()
}

async fn check_upstream(client: &reqwest::Client, base: &reqwest::Url, timeout: std::time::Duration) -> bool {
    // Probe the conventional healthz path on the upstream.
    let url = match base.join("/healthz") {
        Ok(u) => u,
        Err(_) => return false,
    };
    match client.get(url).timeout(timeout).send().await {
        Ok(resp) if resp.status().is_success() => true,
        Ok(resp) => {
            warn!(status = %resp.status(), upstream = %base, "readiness probe non-success");
            false
        }
        Err(e) => {
            warn!(error = %e, upstream = %base, "readiness probe failed");
            false
        }
    }
}
