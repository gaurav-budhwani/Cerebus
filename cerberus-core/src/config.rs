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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_loading_and_overrides() {
        // Backup existing env vars to restore later
        let old_addr = env::var("SERVER_ADDR").ok();
        let old_db = env::var("DATABASE_URL").ok();
        let old_redis = env::var("REDIS_URL").ok();
        let old_downstream = env::var("DOWNSTREAM_URL").ok();

        // 1. Test Defaults
        std::env::remove_var("SERVER_ADDR");
        std::env::remove_var("DATABASE_URL");
        std::env::remove_var("REDIS_URL");
        std::env::remove_var("DOWNSTREAM_URL");

        let config = Config::load();
        assert_eq!(config.server_addr.to_string(), "127.0.0.1:8080");
        assert_eq!(config.database_url, "postgresql://postgres@127.0.0.1:5432/cerberus");
        assert_eq!(config.redis_url, "redis://127.0.0.1:6379");
        assert_eq!(config.downstream_url, "https://api.openai.com");

        // 2. Test Overrides
        std::env::set_var("SERVER_ADDR", "127.0.0.1:9090");
        std::env::set_var("DATABASE_URL", "postgresql://test_user@localhost:5432/test_db");
        std::env::set_var("REDIS_URL", "redis://127.0.0.1:9999");
        std::env::set_var("DOWNSTREAM_URL", "https://api.anthropic.com");

        let config = Config::load();
        assert_eq!(config.server_addr.to_string(), "127.0.0.1:9090");
        assert_eq!(config.database_url, "postgresql://test_user@localhost:5432/test_db");
        assert_eq!(config.redis_url, "redis://127.0.0.1:9999");
        assert_eq!(config.downstream_url, "https://api.anthropic.com");

        // Restore original env vars
        if let Some(val) = old_addr { std::env::set_var("SERVER_ADDR", val); } else { std::env::remove_var("SERVER_ADDR"); }
        if let Some(val) = old_db { std::env::set_var("DATABASE_URL", val); } else { std::env::remove_var("DATABASE_URL"); }
        if let Some(val) = old_redis { std::env::set_var("REDIS_URL", val); } else { std::env::remove_var("REDIS_URL"); }
        if let Some(val) = old_downstream { std::env::set_var("DOWNSTREAM_URL", val); } else { std::env::remove_var("DOWNSTREAM_URL"); }
    }
}
