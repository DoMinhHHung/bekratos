//! Reverse-proxy forwarding logic.

use crate::{
    config::Config,
    health::AppState,
    middleware::request_id::{RequestId, REQUEST_ID_HEADER},
    middleware::trusted_proxy::{client_ip_from_headers, PeerAddr},
    proxy::upstream::{build_upstream_url, UpstreamKind},
};
use axum::{
    body::Body,
    extract::{Request, State},
    http::{
        header::{self, HeaderMap, HeaderName, HeaderValue},
        StatusCode,
    },
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use std::sync::Arc;
use tracing::{error, warn};

/// Headers that must never be forwarded (hop-by-hop + connection-specific).
fn is_hop_by_hop(name: &HeaderName) -> bool {
    matches!(
        name.as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "host" // Host is set explicitly for the upstream
    )
}

/// Forward a request to the selected upstream.
pub async fn proxy_request(
    State(state): State<AppState>,
    kind: UpstreamKind,
    req: Request,
) -> Response {
    let config = &state.config;
    let path_and_query = match req.uri().path_and_query() {
        Some(pq) => pq.clone(),
        None => {
            return error_response(StatusCode::BAD_REQUEST, "missing path");
        }
    };

    let upstream_url = match build_upstream_url(config, kind, &path_and_query) {
        Ok(u) => u,
        Err(e) => {
            warn!(error = %e, "upstream URL construction failed");
            return error_response(StatusCode::BAD_REQUEST, "invalid path");
        }
    };

    // Body size is already limited by tower-http RequestBodyLimitLayer.
    let method = req.method().clone();
    let headers = req.headers().clone();
    let request_id = req
        .extensions()
        .get::<RequestId>()
        .map(|r| r.0.clone())
        .unwrap_or_default();
    let peer = req
        .extensions()
        .get::<PeerAddr>()
        .map(|p| p.0)
        .unwrap_or_else(|| "0.0.0.0".parse().unwrap());
    let trusted = config.is_trusted_proxy(peer);

    let body = req.into_body();

    let mut builder = state
        .http
        .request(method, upstream_url.clone())
        .timeout(config.request_timeout);

    // Copy safe headers.
    for (name, value) in headers.iter() {
        if is_hop_by_hop(name) {
            continue;
        }
        // Never forward Authorization/Cookie to logs; still forward them to upstream
        // because the Gateway is a pure transport in this milestone.
        builder = builder.header(name, value);
    }

    // Ensure request ID is present for correlation.
    if !request_id.is_empty() {
        if let Ok(hv) = HeaderValue::from_str(&request_id) {
            builder = builder.header(REQUEST_ID_HEADER.clone(), hv);
        }
    }

    // Inject a single X-Forwarded-For when we have a trusted view of the client.
    let client_ip = client_ip_from_headers(&headers, peer, trusted);
    if let Ok(hv) = HeaderValue::from_str(&client_ip) {
        builder = builder.header("x-forwarded-for", hv);
    }

    // Stream the body.
    let body_stream = body.into_data_stream().map(|res| {
        res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    });
    let reqwest_body = reqwest::Body::wrap_stream(body_stream);

    let upstream_resp = match builder.body(reqwest_body).send().await {
        Ok(r) => r,
        Err(e) => {
            if e.is_timeout() {
                warn!(request_id = %request_id, "upstream timeout");
                return error_response(StatusCode::GATEWAY_TIMEOUT, "upstream timeout");
            }
            if e.is_connect() {
                error!(request_id = %request_id, error = %e, "upstream connect failed");
                return error_response(StatusCode::BAD_GATEWAY, "upstream unavailable");
            }
            error!(request_id = %request_id, error = %e, "upstream request failed");
            return error_response(StatusCode::BAD_GATEWAY, "upstream error");
        }
    };

    let status = upstream_resp.status();
    let mut response_headers = HeaderMap::new();
    for (name, value) in upstream_resp.headers().iter() {
        if is_hop_by_hop(name) {
            continue;
        }
        response_headers.insert(name.clone(), value.clone());
    }

    // Propagate request ID on the way back if not already set.
    if !response_headers.contains_key(&REQUEST_ID_HEADER) {
        if let Ok(hv) = HeaderValue::from_str(&request_id) {
            response_headers.insert(REQUEST_ID_HEADER.clone(), hv);
        }
    }

    let stream = upstream_resp.bytes_stream().map(|res| {
        res.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    });
    let body = Body::from_stream(stream);

    let mut res = Response::new(body);
    *res.status_mut() = status;
    *res.headers_mut() = response_headers;
    res
}

fn error_response(status: StatusCode, msg: &'static str) -> Response {
    // Safe, non-leaking error body.
    let body = format!(r#"{{"error":"{msg}"}}"#);
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// Axum handler wrappers.
pub async fn control_plane_proxy(state: State<AppState>, req: Request) -> Response {
    proxy_request(state, UpstreamKind::ControlPlane, req).await
}

pub async fn runtime_proxy(state: State<AppState>, req: Request) -> Response {
    proxy_request(state, UpstreamKind::Runtime, req).await
}
