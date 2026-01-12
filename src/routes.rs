use axum::{Router, routing::{get, post}};
use tower_http::cors::{CorsLayer, Any};
use crate::{handlers::user_handler, config::config::AppConfig, config::db::Db};

pub fn build_router(cfg: AppConfig, db: Db) -> Router {
    let state = user_handler::AppState { cfg, db };

    let api = Router::new()
        .route("/health", get(user_handler::health))
        .route("/auth/register", post(user_handler::register))
        .route("/auth/login", post(user_handler::login))
        .route("/users/me", get(user_handler::me))
        .with_state(state);

    Router::new()
        .nest("/api/", api)
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
}
