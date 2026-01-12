use sqlx::{Pool, Postgres};

#[derive(Clone)]
pub struct Db(pub Pool<Postgres>);

impl Db {
    pub async fn connect(database_url: &str) -> anyhow::Result<Self> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await?;
        Ok(Self(pool))
    }
}
