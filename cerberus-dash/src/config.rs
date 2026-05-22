use std::env;
use std::net::SocketAddr;

/// Configuration for the dashboard backend API.
#[derive(Debug, Clone)]
pub struct Config {
    pub server_addr: SocketAddr,
    pub database_url: String,
    pub redis_url: String,
}

impl Config {
    pub fn load() -> Self {
        let _ = dotenvy::dotenv();

        let server_addr: SocketAddr = env::var("DASH_SERVER_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:8081".to_string())
            .parse()
            .expect("DASH_SERVER_ADDR must be a valid socket address like 127.0.0.1:8081");

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://postgres@127.0.0.1:5432/cerberus".to_string());

        let redis_url = env::var("REDIS_URL")
            .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());

        Self {
            server_addr,
            database_url,
            redis_url,
        }
    }
}
