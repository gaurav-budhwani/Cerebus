use std::env;
use std::net::SocketAddr;

/// Gateway configuration details loaded from environmental variables.
/// All strings are allocated once at start-up to avoid hot-path allocations.
#[derive(Debug, Clone)]
pub struct Config {
    /// Address of the proxy server (e.g. 127.0.0.1:8080)
    pub server_addr: SocketAddr,
    /// Connection string for the persistent PostgreSQL ledger
    pub database_url: String,
    /// Connection string for the distributed Redis rate-limiting state
    pub redis_url: String,
    /// Predefined downstream endpoint to forward client payloads
    pub downstream_url: String,
}

impl Config {
    /// Loads variables from the active environment or returns fallback defaults.
    /// Memory allocation is optimized by checking env variables once during initialization.
    pub fn load() -> Self {
        // Load .env file if it exists, ignoring errors if it is missing (standard cloud environment behavior)
        let _ = dotenvy::dotenv();

        let server_addr: SocketAddr = env::var("SERVER_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:8080".to_string())
            .parse()
            .expect("SERVER_ADDR must be a valid socket address like 127.0.0.1:8080");

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres@127.0.0.1:5432/cerberus".to_string());

        let redis_url = env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());

        let downstream_url = env::var("DOWNSTREAM_URL")
            .unwrap_or_else(|_| "https://api.openai.com".to_string());

        Self {
            server_addr,
            database_url,
            redis_url,
            downstream_url,
        }
    }
}
