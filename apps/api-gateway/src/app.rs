//! Application construction: middleware stack, limits, state.

use crate::{
    config::Config,
    health::AppState,
    middleware::{
        access_log::access_log_middleware,
        request_id::request_id_middleware,
        trusted_proxy::trusted_proxy_middleware,
    },
    routes,
};
use axum::{
    extract::ConnectInfo,
    middleware::{from_fn, from_fn_with_state},
    Router,
};
use std::{
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};
use tower_http::{
    limit::RequestBodyLimitLayer,
    timeout::TimeoutLayer,
};

/// Build the full Axum application with middleware and limits.
pub fn build_app(config: Config) -> anyhow::Result<(Router, AppState)> {
    let config = Arc::new(config);

    let http = reqwest::Client::builder()
        .connect_timeout(config.connect_timeout)
        .timeout(config.request_timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| anyhow::anyhow!("failed to build HTTP client: {e}"))?;

    let state = AppState {
        config: Arc::clone(&config),
        http,
    };

    let cfg_for_proxy = Arc::clone(&config);

    let app = routes::router(state.clone())
        // Outermost: access log (sees final status).
        .layer(from_fn(access_log_middleware))
        // Request ID early so every subsequent layer sees it.
        .layer(from_fn(request_id_middleware))
        // Trusted-proxy sanitisation needs ConnectInfo.
        .layer(from_fn(move |conn: ConnectInfo<SocketAddr>, req, next| {
            let cfg = Arc::clone(&cfg_for_proxy);
            async move { trusted_proxy_middleware(conn, req, next, cfg).await }
        }))
        // Hard body size limit.
        .layer(RequestBodyLimitLayer::new(config.max_body_size))
        // Overall request timeout (handler + upstream).
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::GATEWAY_TIMEOUT,
            config.request_timeout + Duration::from_secs(1),
        ));

    Ok((app, state))
}
