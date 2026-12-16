use axum::{extract::State, routing::post, Json, Router};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::AppError,
    state::{
        pb::account::{LoginRequest, RegisterRequest},
        AppState,
    },
};

#[derive(Deserialize)]
pub struct RegisterPayload {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthDto {
    pub token: String,
    pub user_id: String,
    pub email: String,
    pub expires_in: i64,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

async fn issue_session(
    state: &AppState,
    user_id: &str,
    expires_in: i64,
) -> Result<String, AppError> {
    let token = Uuid::new_v4().to_string();
    let session_key = format!("thetokenthatholdtheuserid:{token}");
    let ttl = expires_in.max(60) as u64; // fallback to 60s if Go ever sends 0

    let mut conn = state.redis.clone();
    let _: () = conn.set_ex(&session_key, user_id, ttl).await?;

    Ok(token)
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<AuthDto>, AppError> {
    let mut client = state.account_client.clone();

    let resp = client
        .register(RegisterRequest {
            name: payload.name,
            email: payload.email,
            password: payload.password,
        })
        .await?
        .into_inner();

    let token = issue_session(&state, &resp.user_id, resp.expires_in).await?;

    Ok(Json(AuthDto {
        token,
        user_id: resp.user_id,
        email: resp.email,
        expires_in: resp.expires_in,
    }))
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<AuthDto>, AppError> {
    let mut client = state.account_client.clone();

    let resp = client
        .login(LoginRequest {
            email: payload.email,
            password: payload.password,
        })
        .await?
        .into_inner();

    let token = issue_session(&state, &resp.user_id, resp.expires_in).await?;

    Ok(Json(AuthDto {
        token,
        user_id: resp.user_id,
        email: resp.email,
        expires_in: resp.expires_in,
    }))
}