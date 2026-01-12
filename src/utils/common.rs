use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, PasswordHash};
use rand::rngs::OsRng;
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Serialize, Deserialize};
use time::{Duration, OffsetDateTime};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user id (uuid)
    pub exp: usize,
}

pub fn hash_password(plain: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(plain.as_bytes(), &salt)
        .map_err(|e| anyhow::Error::msg(e.to_string()))?; 
    Ok(hash.to_string())
}


pub fn verify_password(plain: &str, hashed: &str) -> bool {
    let parsed = PasswordHash::new(hashed);
    if parsed.is_err() { return false; }
    Argon2::default().verify_password(plain.as_bytes(), &parsed.unwrap()).is_ok()
}

pub fn generate_jwt(user_id: &str, secret: &str, exp_minutes: u64) -> anyhow::Result<String> {
    let exp = OffsetDateTime::now_utc() + Duration::minutes(exp_minutes as i64);
    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp.unix_timestamp() as usize,
    };
    let token = encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))?;
    Ok(token)
}

pub fn validate_jwt(token: &str, secret: &str) -> anyhow::Result<Claims> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    Ok(data.claims)
}
