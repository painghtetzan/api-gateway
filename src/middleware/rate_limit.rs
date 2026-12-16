use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use redis::AsyncCommands;

use crate::{error::AppError, middleware::auth::AuthenticatedUser, state::AppState};

pub async fn rate_limit(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let identity = req
        .extensions()
        .get::<AuthenticatedUser>()
        .map(|u| format!("acct:{}", u.user_id))
        .unwrap_or_else(|| {
            req.headers()
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.split(',').next())
                .map(|ip| format!("ip:{}", ip.trim()))
                .unwrap_or_else(|| "ip:unknown".into())
        });

    let key = format!("ratelimit:{identity}");
    let mut conn = state.redis.clone();

    let count: usize = conn.incr(&key, 1).await?;
    if count == 1 {
        let _: bool = conn
            .expire(&key, state.config.rate_limit_window_secs as i64)
            .await?;
    }

    if count > state.config.rate_limit_max_requests {
        return Err(AppError::RateLimited);
    }

    Ok(next.run(req).await)
}