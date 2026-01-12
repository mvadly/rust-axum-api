use uuid::Uuid;
// use sqlx::Row;

use crate::{config::db::Db, utils::errors::{AppError, AppResult}, utils};
use crate::models::user::{User, RegisterRequest};


pub struct UserRepository;

impl UserRepository {
    pub async fn check_email_exists(db: &Db, email: &str) -> AppResult<Option<(Uuid,)>> {
        let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(&db.0)
            .await
            .map_err(|_| AppError::Internal)?;

        Ok(exists)
    }

    pub async fn check_user_password(db: &Db, email: &str, password: &str) -> AppResult<Option<User>> {
        let user: Option<User> = sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, created_at, updated_at FROM users WHERE email = $1"
        )
        .bind(email)
        .fetch_optional(&db.0)
        .await
        .map_err(|_| AppError::Internal)?;

        if let Some(ref u) = user {
            let ok = utils::common::verify_password(password, &u.password_hash);
            if !ok {
                return Ok(None);
            }
        }

        Ok(user)
    }

    pub async fn register(db: &Db, id: Uuid, req: RegisterRequest) -> AppResult<User> {
        let password_hash = utils::common::hash_password(&req.password)
            .map_err(|_| AppError::Internal)?;

        let user: User = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (id, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING id, email, password_hash, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(&req.email)
        .bind(&password_hash)
        .fetch_one(&db.0)
        .await
        .map_err(|_| AppError::Internal)?;

        Ok(user)
    }

    pub async fn get_by_id(db: &Db, id: Uuid) -> AppResult<Option<User>> {
        let user: Option<User> = sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, created_at, updated_at FROM users WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&db.0)
        .await
        .map_err(|_| AppError::Internal)?;

        Ok(user)
    }
}
