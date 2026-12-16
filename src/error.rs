use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;
use tonic::Code;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Rate limit exceeded")]
    RateLimited,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Upstream gRPC error: {0}")]
    Grpc(#[from] tonic::Status),
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    #[error("Internal server error: {0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    code: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED", msg),
            AppError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "RATE_LIMITED",
                "Too many requests".into(),
            ),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "BAD_REQUEST", msg),
            AppError::Grpc(status) => match status.code() {
                Code::InvalidArgument => (
                    StatusCode::BAD_REQUEST,
                    "INVALID_ARGUMENT",
                    status.message().to_string(),
                ),
                Code::NotFound => (
                    StatusCode::NOT_FOUND,
                    "NOT_FOUND",
                    status.message().to_string(),
                ),
                Code::AlreadyExists => (
                    StatusCode::CONFLICT,
                    "ALREADY_EXISTS",
                    status.message().to_string(),
                ),
                Code::Unauthenticated => (
                    StatusCode::UNAUTHORIZED,
                    "UNAUTHENTICATED",
                    status.message().to_string(),
                ),
                Code::PermissionDenied => (
                    StatusCode::FORBIDDEN,
                    "PERMISSION_DENIED",
                    status.message().to_string(),
                ),
                Code::DeadlineExceeded => (
                    StatusCode::GATEWAY_TIMEOUT,
                    "UPSTREAM_TIMEOUT",
                    "Upstream service timed out".into(),
                ),
                Code::Unavailable => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "SERVICE_UNAVAILABLE",
                    "Upstream service unavailable".into(),
                ),
                _ => (
                    StatusCode::BAD_GATEWAY,
                    "UPSTREAM_ERROR",
                    status.message().to_string(),
                ),
            },
            AppError::Redis(err) => {
                tracing::error!(?err, "Redis failure in gateway");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "CACHE_UNAVAILABLE",
                    "Session/rate-limit store unavailable".into(),
                )
            }
            AppError::Internal(msg) => {
                tracing::error!(%msg, "Internal gateway error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    "Internal server error".into(),
                )
            }
        };

        (status, Json(ErrorBody { error: message, code })).into_response()
    }
}