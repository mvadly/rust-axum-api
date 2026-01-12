use axum::{extract::State, Json};
use serde_json::json;
use uuid::Uuid;

use crate::{config::db::Db, utils::errors::{AppError, AppResult}, models::user::{RegisterRequest, LoginRequest, AuthResponse}, services::user_service::UserService};
use crate::config::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub cfg: AppConfig,
    pub db: Db,
}

pub async fn health() -> Json<serde_json::Value> {
    Json(json!({"status": "ok"}))
}

pub async fn register(State(state): State<AppState>, Json(req): Json<RegisterRequest>) -> AppResult<Json<serde_json::Value>> {
    let user = UserService::register(&state.db, req).await?;
    Ok(Json(json!({
        "id": user.id,
        "email": user.email
    })))
}

pub async fn login(State(state): State<AppState>, Json(req): Json<LoginRequest>) -> AppResult<Json<AuthResponse>> {
    let token = UserService::login(&state.db, req, &state.cfg.jwt_secret, state.cfg.jwt_exp_minutes).await?;
    Ok(Json(AuthResponse { token }))
}

pub async fn me(State(state): State<AppState>, auth_header: axum::http::HeaderMap) -> AppResult<Json<serde_json::Value>> {
    let token = auth_header.get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?;

    let claims = crate::utils::common::validate_jwt(token, &state.cfg.jwt_secret)
        .map_err(|_| AppError::Unauthorized)?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::BadRequest("invalid user id".into()))?;
    let user = UserService::get_by_id(&state.db, user_id).await?;

    Ok(Json(json!({
        "id": user.id,
        "email": user.email,
        "created_at": user.created_at,
        "updated_at": user.updated_at
    })))
}
