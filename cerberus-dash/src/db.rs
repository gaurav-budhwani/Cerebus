use crate::config::Config;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::time::Duration;

/// Shared connection pools for Postgres and Redis.
#[derive(Clone)]
pub struct DbPools {
    pub pg: PgPool,
    pub redis: Pool<RedisConnectionManager>,
}

impl DbPools {
    /// Initialize backend dashboard database connection pooling.
    pub async fn init(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let pg = PgPoolOptions::new()
            .max_connections(10) // Dashboard is query-only and can share a small pool
            .acquire_timeout(Duration::from_secs(3))
            .connect(&config.database_url)
            .await?;

        let redis_manager = RedisConnectionManager::new(config.redis_url.as_str())?;
        let redis = Pool::builder()
            .max_size(20)
            .connection_timeout(Duration::from_secs(2))
            .build(redis_manager)
            .await?;

        Ok(Self { pg, redis })
    }
}
