//! Structured access logging without sensitive payloads.

use crate::middleware::request_id::RequestId;
use crate::middleware::trusted_proxy::PeerAddr;
use axum::{
    extract::Request,
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tracing::info;

pub async fn access_log_middleware(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_owned();
    let request_id = req
        .extensions()
        .get::<RequestId>()
        .map(|r| r.0.clone())
        .unwrap_or_else(|| "-".into());
    let peer = req
        .extensions()
        .get::<PeerAddr>()
        .map(|p| p.0.to_string())
        .unwrap_or_else(|| "-".into());

    let start = Instant::now();
    let res = next.run(req).await;
    let status = res.status().as_u16();
    let elapsed_ms = start.elapsed().as_millis() as u64;

    // Never log Authorization, Cookie, or query string (may contain tokens).
    info!(
        request_id = %request_id,
        method = %method,
        path = %path,
        status = status,
        elapsed_ms = elapsed_ms,
        peer = %peer,
        "request"
    );

    res
}
