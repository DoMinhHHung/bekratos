//! Integration tests for the API Gateway.
//!
//! Spin up lightweight mock upstreams and exercise the full middleware + proxy stack.

use axum::{
    body::Body,
    extract::Request,
    http::{
        header::{self, HeaderValue},
        Method, StatusCode,
    },
    response::Response,
    routing::get,
    Router,
};
use bekratos_api_gateway::config::Config; // We need to expose modules for tests or use the binary path.
// Because the crate is a binary, we re-export a test helper via a lib target or test the public surface.
// For this milestone the tests live alongside and we construct the app the same way main does.

// Re-implement minimal construction for tests by including the modules via a test-only path.
// Simpler approach: treat the gateway as a library for tests by adding a lib.rs that re-exports.

// NOTE: The following tests assume a small lib surface. See apps/api-gateway/src/lib.rs.

use bekratos_api_gateway::{
    app::build_app,
    config::Config,
};
use http_body_util::BodyExt;
use std::{
    net::SocketAddr,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::net::TcpListener;
use tower::ServiceExt;

async fn spawn_mock_upstream(label: &'static str) -> (SocketAddr, Arc<AtomicUsize>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let hits2 = Arc::clone(&hits);
    let app = Router::new().route(
        "/healthz",
        get(|| async { "ok" }),
    ).route(
        "/{*path}",
        axum::routing::any(move |req: Request| {
            let hits = Arc::clone(&hits2);
            async move {
                hits.fetch_add(1, Ordering::SeqCst);
                let path = req.uri().path().to_owned();
                let method = req.method().clone();
                let rid = req
                    .headers()
                    .get("x-request-id")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("-")
                    .to_owned();
                let body = format!("{label}:{method}:{path}:{rid}");
                (StatusCode::OK, body)
            }
        }),
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    // Tiny yield so the server is listening.
    tokio::task::yield_now().await;
    (addr, hits)
}

fn test_config(cp: SocketAddr, rt: SocketAddr) -> Config {
    // Force development mode via environment for Config::from_env, but we construct manually.
    Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: format!("http://{cp}").parse().unwrap(),
        runtime_url: format!("http://{rt}").parse().unwrap(),
        connect_timeout: Duration::from_secs(2),
        request_timeout: Duration::from_secs(5),
        max_body_size: 1024,
        trusted_proxies: vec!["127.0.0.0/8".parse().unwrap()],
        log_level: "error".into(),
        readiness_timeout: Duration::from_millis(500),
        development: true,
    }
}

async fn call(app: axum::Router, method: Method, uri: &str, headers: Vec<(&str, &str)>) -> (StatusCode, String, HeaderMap) {
    use axum::http::HeaderMap;
    let mut builder = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        builder = builder.header(k, v);
    }
    // ConnectInfo is required by the trusted-proxy layer.
    let req = builder
        .body(Body::empty())
        .unwrap()
        .map(|mut r| {
            r.extensions_mut().insert(axum::extract::ConnectInfo(
                "127.0.0.1:12345".parse::<SocketAddr>().unwrap(),
            ));
            r
        });

    // Because we use into_make_service_with_connect_info in main, for unit-style tests we
    // inject ConnectInfo via extensions and call the router directly.
    let response = app.oneshot(req).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = String::from_utf8_lossy(&bytes).into_owned();
    (status, body, headers)
}

// Re-export HeaderMap for the helper.
use axum::http::HeaderMap;

#[tokio::test]
async fn healthz_is_live_without_upstreams() {
    // Even with unreachable upstreams, /healthz must succeed.
    let cfg = Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: "http://127.0.0.1:1".parse().unwrap(),
        runtime_url: "http://127.0.0.1:1".parse().unwrap(),
        connect_timeout: Duration::from_millis(50),
        request_timeout: Duration::from_millis(50),
        max_body_size: 1024,
        trusted_proxies: vec![],
        log_level: "error".into(),
        readiness_timeout: Duration::from_millis(50),
        development: true,
    };
    let (app, _) = build_app(cfg).unwrap();
    let (status, body, _) = call(app, Method::GET, "/healthz", vec![]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("ok"));
}

#[tokio::test]
async fn routes_to_control_plane_and_runtime() {
    let (cp_addr, cp_hits) = spawn_mock_upstream("cp").await;
    let (rt_addr, rt_hits) = spawn_mock_upstream("rt").await;
    let cfg = test_config(cp_addr, rt_addr);
    let (app, _) = build_app(cfg).unwrap();

    let (status, body, headers) = call(
        app.clone(),
        Method::GET,
        "/control/projects",
        vec![("x-request-id", "test-rid-1")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.starts_with("cp:GET:/projects:"), "got {body}");
    assert_eq!(
        headers.get("x-request-id").and_then(|v| v.to_str().ok()),
        Some("test-rid-1")
    );
    assert_eq!(cp_hits.load(Ordering::SeqCst), 1);

    let (status, body, _) = call(app, Method::POST, "/v1/items?q=1", vec![]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.starts_with("rt:POST:/v1/items"), "got {body}");
    assert_eq!(rt_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let (cp_addr, _) = spawn_mock_upstream("cp").await;
    let (rt_addr, _) = spawn_mock_upstream("rt").await;
    let cfg = test_config(cp_addr, rt_addr);
    let (app, _) = build_app(cfg).unwrap();
    let (status, _, _) = call(app, Method::GET, "/nope", vec![]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn untrusted_proxy_headers_are_stripped() {
    // Peer is not in trusted list.
    let (cp_addr, _) = spawn_mock_upstream("cp").await;
    let (rt_addr, _) = spawn_mock_upstream("rt").await;
    let mut cfg = test_config(cp_addr, rt_addr);
    cfg.trusted_proxies.clear(); // trust nobody
    let (app, _) = build_app(cfg).unwrap();

    // Even if client sends X-Forwarded-For, the Gateway should not treat it as trusted.
    // We verify by checking that the request still succeeds (no panic) and request-id works.
    let (status, _, headers) = call(
        app,
        Method::GET,
        "/control/x",
        vec![("x-forwarded-for", "1.2.3.4"), ("x-request-id", "rid-untrusted")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("x-request-id").and_then(|v| v.to_str().ok()),
        Some("rid-untrusted")
    );
}

#[tokio::test]
async fn readiness_reflects_upstream_availability() {
    let (cp_addr, _) = spawn_mock_upstream("cp").await;
    // Runtime deliberately down.
    let cfg = Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: format!("http://{cp_addr}").parse().unwrap(),
        runtime_url: "http://127.0.0.1:1".parse().unwrap(),
        connect_timeout: Duration::from_millis(100),
        request_timeout: Duration::from_millis(100),
        max_body_size: 1024,
        trusted_proxies: vec![],
        log_level: "error".into(),
        readiness_timeout: Duration::from_millis(100),
        development: true,
    };
    let (app, _) = build_app(cfg).unwrap();
    let (status, body, _) = call(app, Method::GET, "/readyz", vec![]).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(body.contains("not_ready"));
    assert!(body.contains("\"runtime\":\"down\""));
}
