mod config;
mod db;
mod handlers;

use crate::config::Config;
use crate::db::DbPools;
use crate::handlers::{get_cost_ledger, get_health, get_metrics};

use axum::{
    routing::get,
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // 1. Initialize modern structured logging system
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            "cerberus_dash=info,tower_http=info".into()
        }))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting Project Cerberus Dashboard API Backend...");

    // 2. Load environmental configurations
    let config = Config::load();

    // 3. Establish PostgreSQL and Redis connection pools
    let pools = match DbPools::init(&config).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Failed to establish backend database connection pools: {}", e);
            std::process::exit(1);
        }
    };

    // 4. Configure CORS layer to permit web access from frontend client domains
    let cors = CorsLayer::new()
        .allow_origin(Any) // Let dashboard client fetch from any local development host
        .allow_methods(Any)
        .allow_headers(Any);

    // 5. Setup routing endpoints
    let app = Router::new()
        .route("/api/health", get(get_health))
        .route("/api/cost-ledger", get(get_cost_ledger))
        .route("/api/metrics", get(get_metrics))
        .layer(cors)
        .with_state(pools);

    // 6. Bind listener and run backend server
    let listener = match tokio::net::TcpListener::bind(&config.server_addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to bind TCP listener to socket {}: {}", config.server_addr, e);
            std::process::exit(1);
        }
    };

    tracing::info!("Dashboard API server is listening on: {}", config.server_addr);
    if let Err(e) = axum::serve(listener, app).await {
        tracing::error!("Dashboard API server runtime error: {}", e);
    }
}
