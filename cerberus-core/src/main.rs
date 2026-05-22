mod config;
mod error;
mod db;
mod rate_limit;
mod auth;
mod circuit_breaker;
mod proxy;
mod observability;

use crate::config::Config;
use crate::db::DbPools;
use crate::rate_limit::RateLimiter;
use crate::auth::auth_middleware;
use crate::circuit_breaker::CircuitBreaker;
use crate::proxy::{proxy_handler, ProxyClient};
use crate::observability::init_observability;

use axum::{
    middleware,
    routing::any,
    Router,
};
use std::sync::Arc;
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // 1. Initialize modern structured logging system
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            "cerberus_core=info,tower_http=info".into()
        }))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Initializing Project Cerberus API Gateway...");

    // 2. Load environment configuration details
    let config = Config::load();
    tracing::info!("Gateway configured to listen on: {}", config.server_addr);
    tracing::info!("Gateway downstream target configured to: {}", config.downstream_url);

    // 3. Establish PostgreSQL and Redis connection pools
    let pools = match DbPools::init(&config).await {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Failed to establish database connection pools: {}", e);
            std::process::exit(1);
        }
    };

    // 4. Start the Cost Observability engine background logger worker
    init_observability(pools.pg.clone());

    // 5. Initialize shared RateLimiter and CircuitBreaker instances
    let rate_limiter = Arc::new(RateLimiter::new(pools.clone()));
    
    // Circuit breaker with failure threshold of 3 and cooldown period of 30 seconds
    let circuit_breaker = Arc::new(CircuitBreaker::new(3, Duration::from_secs(30)));

    // 6. Build the reverse proxy client wrapper state
    let proxy_client = match ProxyClient::new(&config, circuit_breaker, pools.redis.clone()) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to initialize proxy client: {}", e);
            std::process::exit(1);
        }
    };

    // 7. Scaffold Axum Router with route middleware layers
    let app = Router::new()
        // Wildcard route intercepting and forwarding all HTTP requests
        .route("/*path", any(proxy_handler))
        // Apply Bearer validation and Redis sliding window rate limits middleware
        .route_layer(middleware::from_fn_with_state(rate_limiter, auth_middleware))
        // Set the proxy state for routing handlers
        .with_state(proxy_client);

    // 8. Bind listener socket and run Axum server in Tokio thread runtime
    let listener = match tokio::net::TcpListener::bind(&config.server_addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to bind TCP listener to socket {}: {}", config.server_addr, e);
            std::process::exit(1);
        }
    };

    tracing::info!("Project Cerberus is online and ready for traffic.");
    if let Err(e) = axum::serve(listener, app).await {
        tracing::error!("Gateway runtime error: {}", e);
    }
}
