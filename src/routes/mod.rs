use axum::{
    http::{header, HeaderName, HeaderValue, Method},
    middleware,
    routing::get,
    Router,
};
use tower_http::cors::CorsLayer;

use crate::{
    middleware::{auth::require_auth, rate_limit::rate_limit},
    state::AppState,
};

pub mod account;
pub mod auth;
pub mod health;
pub mod ws;

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173".parse::<HeaderValue>().unwrap(),
            "http://127.0.0.1:5173".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            HeaderName::from_static("whotheheckisthisguy"),
        ]);

    let public_v1 = Router::new()
        .nest("/auth", auth::router())
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit));

    let protected_v1 = Router::new()
        .nest("/accounts", account::router())
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/ws", get(ws::ws_proxy_handler))
        .nest("/api/v1", public_v1.merge(protected_v1))
        .layer(cors)
        .with_state(state)
}