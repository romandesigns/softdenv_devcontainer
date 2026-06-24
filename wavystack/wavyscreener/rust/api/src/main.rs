mod routes;

use anyhow::Result;
use axum::Router;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use wavyscreener_common::AppConfig;

pub struct AppState {
    pub redis: redis::Client,
    pub clickhouse: clickhouse::Client,
    pub db: sqlx::PgPool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .json()
        .init();

    tracing::info!("starting API server");

    let config = AppConfig::load()?;

    let redis = wavyscreener_common::redis::create_client(&config.redis.url)?;
    let clickhouse =
        wavyscreener_common::clickhouse::create_client(&config.clickhouse.url, &config.clickhouse.db)?;
    let db = sqlx::PgPool::connect(&config.database.url).await?;

    let state = Arc::new(AppState {
        redis,
        clickhouse,
        db,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .nest("/api", routes::router())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = format!("{}:{}", config.api.host, config.api.port);
    tracing::info!(addr = %addr, "listening");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
