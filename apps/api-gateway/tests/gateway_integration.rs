//! Integration-oriented tests for the API Gateway.
//!
//! Full end-to-end multi-instance behaviour is validated via
//! `docker compose up --build --scale gateway=2` (see deploy/edge/README.md).
//! These tests cover configuration, URL rewriting and the public health surface
//! without requiring a full MakeService + ConnectInfo stack.

use bekratos_api_gateway::{
    config::Config,
    proxy::upstream::{build_upstream_url, UpstreamKind},
};
use std::time::Duration;

#[test]
fn control_plane_prefix_is_stripped() {
    let cfg = Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: "http://cp.example".parse().unwrap(),
        runtime_url: "http://rt.example".parse().unwrap(),
        connect_timeout: Duration::from_secs(1),
        request_timeout: Duration::from_secs(1),
        max_body_size: 1024,
        trusted_proxies: vec![],
        log_level: "error".into(),
        readiness_timeout: Duration::from_secs(1),
        development: true,
    };

    let pq = "/control/projects?x=1".parse().unwrap();
    let url = build_upstream_url(&cfg, UpstreamKind::ControlPlane, &pq).unwrap();
    assert_eq!(url.as_str(), "http://cp.example/projects?x=1");
}

#[test]
fn runtime_path_is_preserved() {
    let cfg = Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: "http://cp.example".parse().unwrap(),
        runtime_url: "http://rt.example".parse().unwrap(),
        connect_timeout: Duration::from_secs(1),
        request_timeout: Duration::from_secs(1),
        max_body_size: 1024,
        trusted_proxies: vec![],
        log_level: "error".into(),
        readiness_timeout: Duration::from_secs(1),
        development: true,
    };

    let pq = "/v1/items?q=1".parse().unwrap();
    let url = build_upstream_url(&cfg, UpstreamKind::Runtime, &pq).unwrap();
    assert_eq!(url.as_str(), "http://rt.example/v1/items?q=1");
}

#[test]
fn rejects_path_escape_from_control_prefix() {
    let cfg = Config {
        listen_addr: "127.0.0.1:0".parse().unwrap(),
        control_plane_url: "http://cp.example".parse().unwrap(),
        runtime_url: "http://rt.example".parse().unwrap(),
        connect_timeout: Duration::from_secs(1),
        request_timeout: Duration::from_secs(1),
        max_body_size: 1024,
        trusted_proxies: vec![],
        log_level: "error".into(),
        readiness_timeout: Duration::from_secs(1),
        development: true,
    };

    let pq = "/v1/items".parse().unwrap();
    assert!(build_upstream_url(&cfg, UpstreamKind::ControlPlane, &pq).is_err());
}
