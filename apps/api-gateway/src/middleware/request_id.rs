//! Request-ID generation and propagation.

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

pub static REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Ensure every request carries a request ID.
///
/// - If the client (or trusted proxy) supplies a non-empty `X-Request-Id`, it is kept
///   after basic sanitisation (printable ASCII, max 128 chars).
/// - Otherwise a new UUID v4 is generated.
/// The ID is inserted into request extensions and the response headers.
pub async fn request_id_middleware(mut req: Request, next: Next) -> Response {
    let id = req
        .headers()
        .get(&REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 128 && s.bytes().all(|b| (0x20..=0x7e).contains(&b)))
        .map(|s| s.to_owned())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    // Store for handlers / logging.
    req.extensions_mut().insert(RequestId(id.clone()));

    // Propagate inbound (overwrite any previous).
    if let Ok(hv) = HeaderValue::from_str(&id) {
        req.headers_mut().insert(REQUEST_ID_HEADER.clone(), hv);
    }

    let mut res = next.run(req).await;
    if let Ok(hv) = HeaderValue::from_str(&id) {
        res.headers_mut().insert(REQUEST_ID_HEADER.clone(), hv);
    }
    res
}

#[derive(Clone, Debug)]
pub struct RequestId(pub String);

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
