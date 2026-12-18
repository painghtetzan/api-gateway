use std::{env, time::Duration};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub redis_url: String,
    pub account_grpc_url: String,
    pub upstream_timeout: Duration,
    pub rate_limit_max_requests: usize,
    pub rate_limit_window_secs: u64,
    pub lb_price_url: String
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: env::var("GATEWAY_HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("GATEWAY_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            redis_url: env::var("REDIS_URL")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .expect("REDIS_URL must be set and non-empty"),
            account_grpc_url: env::var("ACCOUNT_GRPC_URL")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .expect("ACCOUNT_GRPC_URL must be set and non-empty"),
            upstream_timeout: Duration::from_secs(
                env::var("UPSTREAM_TIMEOUT_SECS")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(5),
            ),
            rate_limit_max_requests: env::var("RATE_LIMIT_MAX_REQUESTS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            rate_limit_window_secs: env::var("RATE_LIMIT_WINDOW_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            lb_price_url: env::var("LB_URL")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .expect("LB_URL must be set and non-empty")
        }
    }
}