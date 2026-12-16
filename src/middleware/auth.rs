use axum::{
    extract::{Request, State},
    
    middleware::Next,
    response::Response,
};
use redis::AsyncCommands;

use crate::{error::AppError, state::AppState};

#[derive(Clone, Debug)]
pub struct AuthenticatedUser {
    pub user_id: String,
}

pub async fn require_auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {

    let token = req
    .headers()
    .get("whotheheckisthisguy")
    .and_then(|v| v.to_str().ok())
    .map(str::trim)
    .filter(|t| !t.is_empty())
    .ok_or_else(|| AppError::Unauthorized("Missing or empty token".into()))?;

    let mut conn = state.redis.clone();
    let session_key = format!("thetokenthatholdtheuserid:{token}");
    let user_id_from_redis: Option<String> = conn.get(&session_key).await?;

    let user_id = user_id_from_redis
        .ok_or_else(|| AppError::Unauthorized("Invalid or expired session token".into()))?;

    req.extensions_mut().insert(AuthenticatedUser { user_id });

    Ok(next.run(req).await)
}