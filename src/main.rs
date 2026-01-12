use axum::{serve};
use log::{info, warn};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::net::SocketAddr;
use tokio::net::TcpListener;

mod config;
mod routes;
mod models;
mod repositories;
mod services;
mod handlers;
mod utils;

use config::config::AppConfig;
use config::db::Db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // init tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    
    info!("Server starting..."); 
    warn!("This is a warning");

    // load config
    let cfg = AppConfig::from_env()?;

    // init db
    let db = Db::connect(&cfg.database_url).await?;

    // build app
    let app = routes::build_router(cfg.clone(), db.clone())
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port).parse()?;
    tracing::info!("listening on {}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    serve(listener, app).await.unwrap();

    Ok(())
}
