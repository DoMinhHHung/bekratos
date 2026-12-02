//! Library surface for the API Gateway.
//!
//! The binary entrypoint lives in `main.rs`. This crate root exists so that
//! integration tests can construct the same application stack used in production.

pub mod app;
pub mod config;
pub mod health;
pub mod middleware;
pub mod proxy;
pub mod routes;
