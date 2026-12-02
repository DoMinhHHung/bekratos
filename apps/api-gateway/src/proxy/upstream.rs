//! Upstream selection — configuration only, never request-controlled.

use crate::config::Config;
use axum::http::uri::PathAndQuery;
use reqwest::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpstreamKind {
    ControlPlane,
    Runtime,
}

/// Resolve the configured base URL for a given upstream kind.
pub fn base_url(config: &Config, kind: UpstreamKind) -> &Url {
    match kind {
        UpstreamKind::ControlPlane => &config.control_plane_url,
        UpstreamKind::Runtime => &config.runtime_url,
    }
}

/// Build the full upstream URL for a proxied request.
///
/// - Control Plane: `/control/foo` → `{base}/foo`
/// - Runtime: `/v1/foo` → `{base}/v1/foo`
pub fn build_upstream_url(
    config: &Config,
    kind: UpstreamKind,
    path_and_query: &PathAndQuery,
) -> Result<Url, String> {
    let base = base_url(config, kind);
    let raw = path_and_query.as_str();

    let rewritten = match kind {
        UpstreamKind::ControlPlane => {
            // Strip the `/control` prefix.
            if let Some(rest) = raw.strip_prefix("/control") {
                if rest.is_empty() || rest.starts_with('/') || rest.starts_with('?') {
                    rest
                } else {
                    // Should not happen with correct routing.
                    return Err("invalid control path".into());
                }
            } else {
                return Err("path does not start with /control".into());
            }
        }
        UpstreamKind::Runtime => {
            // Preserve the full `/v1...` path.
            if raw.starts_with("/v1") {
                raw
            } else {
                return Err("path does not start with /v1".into());
            }
        }
    };

    // Ensure leading slash for path component.
    let path = if rewritten.is_empty() {
        "/"
    } else if rewritten.starts_with('/') || rewritten.starts_with('?') {
        rewritten
    } else {
        return Err("rewritten path must start with / or ?".into());
    };

    base.join(path).map_err(|e| e.to_string())
}
