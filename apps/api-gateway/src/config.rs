//! Validated runtime configuration for the API Gateway.
//!
//! Production configuration fails fast on missing or invalid values.
//! Local development defaults are explicit and documented; they are never
//! silently applied in a production profile.

use ipnet::IpNet;
use std::{
    env,
    net::{IpAddr, SocketAddr},
    str::FromStr,
    time::Duration,
};
use thiserror::Error;

/// Configuration errors that prevent the Gateway from starting.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(&'static str),
    #[error("invalid value for {key}: {message}")]
    Invalid { key: &'static str, message: String },
}

/// Fully validated Gateway configuration.
#[derive(Debug, Clone)]
pub struct Config {
    pub listen_addr: SocketAddr,
    pub control_plane_url: reqwest::Url,
    pub runtime_url: reqwest::Url,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
    pub max_body_size: usize,
    pub trusted_proxies: Vec<IpNet>,
    pub log_level: String,
    pub readiness_timeout: Duration,
    /// When true, missing non-critical settings may use local defaults.
    pub development: bool,
}

impl Config {
    /// Load and validate configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        let development = env_truthy("GATEWAY_DEVELOPMENT") || env_truthy("BEKRATOS_DEV");

        let listen_addr = parse_socket_addr(
            "GATEWAY_LISTEN_ADDR",
            if development {
                Some("0.0.0.0:8082")
            } else {
                None
            },
        )?;

        let control_plane_url = parse_url(
            "CONTROL_PLANE_UPSTREAM",
            if development {
                Some("http://127.0.0.1:8080")
            } else {
                None
            },
        )?;

        let runtime_url = parse_url(
            "RUNTIME_UPSTREAM",
            if development {
                Some("http://127.0.0.1:8081")
            } else {
                None
            },
        )?;

        // Only http and https are accepted for upstreams.
        for (key, url) in [
            ("CONTROL_PLANE_UPSTREAM", &control_plane_url),
            ("RUNTIME_UPSTREAM", &runtime_url),
        ] {
            match url.scheme() {
                "http" | "https" => {}
                other => {
                    return Err(ConfigError::Invalid {
                        key,
                        message: format!("unsupported scheme '{other}'; only http/https allowed"),
                    });
                }
            }
        }

        let connect_timeout = parse_duration_secs(
            "GATEWAY_CONNECT_TIMEOUT_SECS",
            Duration::from_secs(3),
        )?;
        let request_timeout = parse_duration_secs(
            "GATEWAY_REQUEST_TIMEOUT_SECS",
            Duration::from_secs(30),
        )?;
        let readiness_timeout = parse_duration_secs(
            "GATEWAY_READINESS_TIMEOUT_SECS",
            Duration::from_secs(2),
        )?;

        let max_body_size = parse_usize(
            "GATEWAY_MAX_BODY_SIZE",
            2 * 1024 * 1024, // 2 MiB default
        )?;

        let trusted_proxies = parse_cidr_list("GATEWAY_TRUSTED_PROXIES", development)?;

        let log_level = env::var("RUST_LOG").unwrap_or_else(|_| {
            if development {
                "info,bekratos_api_gateway=debug".to_owned()
            } else {
                "info".to_owned()
            }
        });

        Ok(Config {
            listen_addr,
            control_plane_url,
            runtime_url,
            connect_timeout,
            request_timeout,
            max_body_size,
            trusted_proxies,
            log_level,
            readiness_timeout,
            development,
        })
    }

    /// Returns true when the given peer address is inside a configured trusted proxy CIDR.
    pub fn is_trusted_proxy(&self, addr: IpAddr) -> bool {
        self.trusted_proxies.iter().any(|net| net.contains(&addr))
    }
}

fn env_truthy(key: &str) -> bool {
    matches(
        env::var(key).as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes") | Ok("YES"),
    )
}

fn parse_socket_addr(
    key: &'static str,
    default: Option<&str>,
) -> Result<SocketAddr, ConfigError> {
    match env::var(key) {
        Ok(v) => v.parse().map_err(|e| ConfigError::Invalid {
            key,
            message: format!("{e}"),
        }),
        Err(_) => match default {
            Some(d) => d.parse().map_err(|e| ConfigError::Invalid {
                key,
                message: format!("default '{d}' invalid: {e}"),
            }),
            None => Err(ConfigError::Missing(key)),
        },
    }
}

fn parse_url(key: &'static str, default: Option<&str>) -> Result<reqwest::Url, ConfigError> {
    let raw = match env::var(key) {
        Ok(v) => v,
        Err(_) => match default {
            Some(d) => d.to_owned(),
            None => return Err(ConfigError::Missing(key)),
        },
    };
    reqwest::Url::parse(&raw).map_err(|e| ConfigError::Invalid {
        key,
        message: format!("{e}"),
    })
}

fn parse_duration_secs(key: &'static str, default: Duration) -> Result<Duration, ConfigError> {
    match env::var(key) {
        Ok(v) => {
            let secs: u64 = v.parse().map_err(|e| ConfigError::Invalid {
                key,
                message: format!("{e}"),
            })?;
            if secs == 0 {
                return Err(ConfigError::Invalid {
                    key,
                    message: "must be greater than zero".into(),
                });
            }
            Ok(Duration::from_secs(secs))
        }
        Err(_) => Ok(default),
    }
}

fn parse_usize(key: &'static str, default: usize) -> Result<usize, ConfigError> {
    match env::var(key) {
        Ok(v) => v.parse().map_err(|e| ConfigError::Invalid {
            key,
            message: format!("{e}"),
        }),
        Err(_) => Ok(default),
    }
}

fn parse_cidr_list(key: &'static str, development: bool) -> Result<Vec<IpNet>, ConfigError> {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => {
            let mut nets = Vec::new();
            for part in v.split(',') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                let net = IpNet::from_str(part).map_err(|e| ConfigError::Invalid {
                    key,
                    message: format!("invalid CIDR '{part}': {e}"),
                })?;
                nets.push(net);
            }
            Ok(nets)
        }
        _ if development => {
            // Local loopback only for development convenience.
            Ok(vec![
                IpNet::from_str("127.0.0.0/8").expect("static"),
                IpNet::from_str("::1/128").expect("static"),
            ])
        }
        _ => Ok(Vec::new()), // Production: trust no proxies unless explicitly configured.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Serialise env mutation across tests.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn clear_gateway_env() {
        for k in [
            "GATEWAY_DEVELOPMENT",
            "BEKRATOS_DEV",
            "GATEWAY_LISTEN_ADDR",
            "CONTROL_PLANE_UPSTREAM",
            "RUNTIME_UPSTREAM",
            "GATEWAY_CONNECT_TIMEOUT_SECS",
            "GATEWAY_REQUEST_TIMEOUT_SECS",
            "GATEWAY_MAX_BODY_SIZE",
            "GATEWAY_TRUSTED_PROXIES",
            "GATEWAY_READINESS_TIMEOUT_SECS",
            "RUST_LOG",
        ] {
            // SAFETY: tests run single-threaded under the lock.
            unsafe { env::remove_var(k) };
        }
    }

    #[test]
    fn development_defaults_are_accepted() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_gateway_env();
        unsafe { env::set_var("GATEWAY_DEVELOPMENT", "1") };
        let cfg = Config::from_env().expect("dev config");
        assert!(cfg.development);
        assert_eq!(cfg.listen_addr.port(), 8082);
        assert_eq!(cfg.control_plane_url.as_str(), "http://127.0.0.1:8080/");
        assert!(!cfg.trusted_proxies.is_empty());
    }

    #[test]
    fn production_requires_listen_and_upstreams() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_gateway_env();
        // No GATEWAY_DEVELOPMENT
        let err = Config::from_env().unwrap_err();
        assert!(matches!(err, ConfigError::Missing(_)));
    }

    #[test]
    fn rejects_non_http_upstream() {
        let _g = ENV_LOCK.lock().unwrap();
        clear_gateway_env();
        unsafe {
            env::set_var("GATEWAY_DEVELOPMENT", "1");
            env::set_var("CONTROL_PLANE_UPSTREAM", "ftp://example.com");
        }
        let err = Config::from_env().unwrap_err();
        assert!(matches!(err, ConfigError::Invalid { .. }));
    }
}
