use crate::config::Config;
use crate::error::AppError;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::time::Duration;

/// Holds reusable connection pools for PostgreSQL and Redis.
/// Pooling avoids TCP handshake overheads for every incoming gateway request.
#[derive(Clone)]
pub struct DbPools {
    /// PostgreSQL connection pool for ledger writes and metadata reads
    pub pg: PgPool,
    /// Redis connection pool for high-throughput rate-limiting lookups
    pub redis: Pool<RedisConnectionManager>,
}

impl DbPools {
    /// Establishes pools for both PostgreSQL and Redis.
    /// Optimizations applied:
    /// - Max connection caps to avoid overloading database servers
    /// - Idle connection timeouts to reclaim SSD resources
    /// - Acquire timeouts to prevent client requests from hanging indefinitely
    pub async fn init(config: &Config) -> Result<Self, AppError> {
        // 1. Initialize PostgreSQL Connection Pool
        // Cap max connections to 50 (suitable for high concurrent load without database exhaustion)
        let pg = PgPoolOptions::new()
            .max_connections(50)
            .min_connections(5)
            .acquire_timeout(Duration::from_secs(3))
            .idle_timeout(Duration::from_secs(600))
            .connect(&config.database_url)
            .await?;

        tracing::info!("PostgreSQL connection pool initialized successfully.");

        // Run migrations automatically
        sqlx::migrate!("./migrations")
            .run(&pg)
            .await?;
        tracing::info!("Database migrations applied successfully.");


        // 2. Initialize Redis Connection Pool via bb8
        let redis_manager = RedisConnectionManager::new(config.redis_url.as_str())?;
        let redis = Pool::builder()
            .max_size(100) // Cap max redis connections to 100
            .min_idle(Some(10))
            .connection_timeout(Duration::from_secs(2))
            .build(redis_manager)
            .await?;

        tracing::info!("Redis (bb8) connection pool initialized successfully.");

        Ok(Self { pg, redis })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_db_pools_invalid_url() {
        let mut config = Config::load();
        // Inject an invalid protocol to guarantee parsing/connection failure
        config.database_url = "invalid-db-protocol://127.0.0.1:9999/test".to_string();
        
        let result = DbPools::init(&config).await;
        assert!(result.is_err(), "DbPools initialization should fail on invalid database URL");
    }
}
