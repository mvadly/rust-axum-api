use dotenvy::dotenv;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_exp_minutes: u64,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenv().ok();
        let settings = config::Config::builder()
            .add_source(config::Environment::default())
            .build()?;

        Ok(Self {
            host: settings.get_string("APP_HOST")?,
            port: settings.get_int("APP_PORT")? as u16,
            database_url: settings.get_string("DATABASE_URL")?,
            jwt_secret: settings.get_string("JWT_SECRET")?,
            jwt_exp_minutes: settings.get_int("JWT_EXP_MINUTES")? as u64,
        })
    }
}
