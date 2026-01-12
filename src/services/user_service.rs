use uuid::Uuid;
// use sqlx::Row;

use crate::{config::db::Db, utils::errors::{AppError, AppResult}, utils};
use crate::models::user::{User, RegisterRequest, LoginRequest};
use crate::repositories::user_repository::UserRepository;

pub struct UserService;

impl UserService {
    pub async fn register(db: &Db, req: RegisterRequest) -> AppResult<User> {
        // check existing
        let exists: Option<(Uuid,)> = UserRepository::check_email_exists(db, &req.email).await?;

        if exists.is_some() {
            return Err(AppError::Conflict("email already exists".into()));
        }

        let id = Uuid::new_v4();
        let user: User = UserRepository::register(db, id, req).await?;

        Ok(user)
    }

    pub async fn login(db: &Db, req: LoginRequest, jwt_secret: &str, exp_minutes: u64) -> AppResult<String> {
        let user: Option<User> = UserRepository::check_user_password(db, &req.email, &req.password).await?;
        let user = match user {
            Some(u) => u,
            None => return Err(AppError::Unauthorized),
        };

        let ok = utils::common::verify_password(&req.password, &user.password_hash);
        if !ok {
            return Err(AppError::Unauthorized);
        }

        let token = utils::common::generate_jwt(&user.id.to_string(), jwt_secret, exp_minutes)
            .map_err(|_| AppError::Internal)?;

        Ok(token)
    }

    pub async fn get_by_id(db: &Db, id: Uuid) -> AppResult<User> {
        let user: Option<User> = UserRepository::get_by_id(db, id).await?;

        user.ok_or(AppError::NotFound)
    }
}
