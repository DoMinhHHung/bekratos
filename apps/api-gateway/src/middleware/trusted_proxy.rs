//! Trusted-proxy header handling.
//!
//! Only peers whose IP lies inside configured CIDRs may influence
//! X-Forwarded-* values. All other client-supplied forwarding headers
//! are stripped at the boundary.

use crate::config::Config;
use axum::{
    extract::{ConnectInfo, Request},
    http::{HeaderMap, HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use std::{
    net::{IpAddr, SocketAddr},
    sync::Arc,
};

static FORWARDED_HEADERS: &[&str] = &[
    "x-forwarded-for",
    "x-forwarded-proto",
    "x-forwarded-host",
    "x-forwarded-port",
    "x-real-ip",
    "forwarded",
];

/// Middleware that sanitises forwarding headers according to trust policy.
pub async fn trusted_proxy_middleware(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
    config: Arc<Config>,
) -> Response {
    let mut req = req;
    let peer_ip = addr.ip();
    let trusted = config.is_trusted_proxy(peer_ip);

    if !trusted {
        // Strip every forwarding-related header from untrusted peers.
        let headers = req.headers_mut();
        for name in FORWARDED_HEADERS {
            headers.remove(*name);
        }
    }
    // When trusted we keep the headers as supplied by the edge (Nginx).
    // We do not invent values here; the edge is responsible for correct X-Forwarded-*.

    // Record the immediate peer for logging.
    req.extensions_mut().insert(PeerAddr(peer_ip));

    next.run(req).await
}

#[derive(Clone, Copy, Debug)]
pub struct PeerAddr(pub IpAddr);

/// Helper used by the proxy layer to obtain a client IP representation.
pub fn client_ip_from_headers(headers: &HeaderMap, peer: IpAddr, trusted: bool) -> String {
    if trusted {
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            // First hop is the original client.
            if let Some(first) = xff.split(',').next() {
                let trimmed = first.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_owned();
                }
            }
        }
        if let Some(real) = headers.get("x-real-ip").and_then(|v| v.to_str().ok()) {
            let trimmed = real.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
    }
    peer.to_string()
}

/// Build a safe HeaderValue, returning None on invalid input.
pub fn header_value(s: &str) -> Option<HeaderValue> {
    HeaderValue::from_str(s).ok()
}

pub fn header_name(s: &str) -> Option<HeaderName> {
    HeaderName::from_bytes(s.as_bytes()).ok()
}
