mod database;
mod error;
mod models;
mod routes;
mod services;
mod state;

use std::net::SocketAddr;

use axum::{
    http::{header, Method},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:///data/streaming-home.db".to_string());
    let media_root =
        std::env::var("MEDIA_ROOT").unwrap_or_else(|_| "/media".to_string());
    let bind_addr: SocketAddr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()?;

    let pool = database::init_pool(&database_url).await?;
    database::run_migrations(&pool).await?;

    let state = AppState::new(pool, media_root);

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::RANGE, header::ACCEPT])
        .expose_headers([
            header::CONTENT_LENGTH,
            header::CONTENT_RANGE,
            header::ACCEPT_RANGES,
        ])
        .allow_origin(parse_allowed_origins());

    let app = Router::new()
        .merge(routes::health::router())
        .merge(routes::videos::router())
        .merge(routes::libraries::router())
        .merge(routes::scan::router())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    tracing::info!("backend listening on {}", bind_addr);
    axum::serve(listener, app).await?;

    Ok(())
}

fn parse_allowed_origins() -> AllowOrigin {
    let raw = std::env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:5173,http://localhost:3000,http://127.0.0.1:5173".to_string());
    let origins: Vec<_> = raw
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    AllowOrigin::list(origins)
}
