use crate::db::DbPools;
use crate::error::AppError;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;
use redis::{AsyncCommands, Script};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};

/// Database tier information retrieved from Postgres and cached in Redis.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ApiKeyConfig {
    pub tier: String,
    pub rate_limit_per_min: i32,
}

/// The Rate Limiter state wrapper.
pub struct RateLimiter {
    pg: PgPool,
    redis: Pool<RedisConnectionManager>,
    lua_script: Script,
}

impl RateLimiter {
    /// Creates a new Rate Limiter and parses the Lua script once during startup.
    pub fn new(pools: DbPools) -> Self {
        // Atomic sliding window log Redis Lua script
        let lua_script = Script::new(r#"
            local key = KEYS[1]
            local now = tonumber(ARGV[1])
            local window = tonumber(ARGV[2])
            local limit = tonumber(ARGV[3])
            local clear_before = now - window

            -- Remove logs older than the sliding window boundary
            redis.call('ZREMRANGEBYSCORE', key, '-inf', clear_before)

            -- Count total requests remaining in this sliding window
            local current_requests = redis.call('ZCARD', key)

            if current_requests < limit then
                -- Add current request timestamp as both member and score
                redis.call('ZADD', key, now, now)
                -- Maintain window expire threshold
                redis.call('EXPIRE', key, window)
                return {1, 0}
            else
                -- Blocked. Calculate remaining time for the oldest request to clear
                local oldest = redis.call('ZRANGE', key, 0, 0, 'WITHSCORES')
                local reset_time = 0
                if oldest[2] then
                    reset_time = math.ceil(tonumber(oldest[2]) + window - now)
                end
                if reset_time <= 0 then
                    reset_time = 1
                end
                return {0, reset_time}
            end
        "#);

        Self {
            pg: pools.pg,
            redis: pools.redis,
            lua_script,
        }
    }

    /// Evaluates rate-limiting for a given API Key.
    /// Returns Ok(()) if the request is permitted.
    /// Returns Err(AppError::RateLimitExceeded) with reset seconds if blocked.
    pub async fn check_limit(&self, api_key: &str) -> Result<(), AppError> {
        let now_sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 1. Resolve API key limit configuration (check Redis cache first)
        let config = self.get_key_config(api_key).await?;

        // 2. Execute atomic Redis Lua script
        let mut conn = self.redis.get().await.map_err(|e| {
            AppError::Internal(format!("Failed to acquire Redis connection: {}", e))
        })?;

        let key = format!("rate_limit_log:{}", api_key);
        // Window size of 60 seconds
        let window_size = 60;

        let result: Vec<u64> = self
            .lua_script
            .key(&key)
            .arg(now_sec)
            .arg(window_size)
            .arg(config.rate_limit_per_min)
            .invoke_async(&mut *conn)
            .await?;

        if result.len() < 2 {
            return Err(AppError::Internal("Invalid Lua script output".to_string()));
        }

        let is_allowed = result[0] == 1;
        let reset_seconds = result[1];

        if is_allowed {
            Ok(())
        } else {
            Err(AppError::RateLimitExceeded { reset_seconds })
        }
    }

    /// Resolves Key configuration, falling back to PostgreSQL if not cached in Redis.
    /// Leverages Redis hashes for serialized configurations, adding a TTL of 1 hour.
    async fn get_key_config(&self, api_key: &str) -> Result<ApiKeyConfig, AppError> {
        let mut conn = self.redis.get().await.map_err(|e| {
            AppError::Internal(format!("Failed to acquire Redis connection: {}", e))
        })?;

        let cache_key = format!("rate_limit_cfg:{}", api_key);

        // Attempt to fetch from Redis
        if let Ok(cached_data) = conn.get::<_, String>(&cache_key).await {
            if let Ok(config) = serde_json::from_str::<ApiKeyConfig>(&cached_data) {
                return Ok(config);
            }
        }

        // Cache miss: Query persistent PostgreSQL
        let db_row = sqlx::query(
            "SELECT tier, rate_limit_per_min FROM api_keys WHERE api_key = $1"
        )
        .bind(api_key)
        .fetch_optional(&self.pg)
        .await?;

        match db_row {
            Some(row) => {
                use sqlx::Row;
                let config = ApiKeyConfig {
                    tier: row.get("tier"),
                    rate_limit_per_min: row.get("rate_limit_per_min"),
                };

                // Cache the config in Redis with a 1-hour expiration
                if let Ok(serialized) = serde_json::to_string(&config) {
                    let _: Result<(), _> = conn
                        .set_ex::<_, _, ()>(&cache_key, serialized, 3600)
                        .await;
                }

                Ok(config)
            }
            None => Err(AppError::Unauthorized("Invalid API Key".to_string())),
        }
    }

    /// Increments live blocked traffic telemetry counter in Redis.
    pub async fn record_blocked(&self) {
        if let Ok(mut conn) = self.redis.get().await {
            let now_sec = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let key = format!("traffic:blocked:{}", now_sec);
            let _: Result<(), _> = redis::cmd("INCR").arg(&key).query_async(&mut *conn).await;
            let _: Result<(), _> = redis::cmd("EXPIRE").arg(&key).arg(120).query_async(&mut *conn).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::db::DbPools;

    #[tokio::test]
    async fn test_rate_limiting_lua_script() {
        let config = Config::load();
        if let Ok(pools) = DbPools::init(&config).await {
            let limiter = RateLimiter::new(pools);
            let test_key = "test_rate_limit_lua_key_999";
            
            // Acquire Redis connection
            let mut conn = limiter.redis.get().await.expect("Failed to get redis connection");
            
            // Clear any existing key
            let _: Result<(), _> = redis::cmd("DEL").arg(test_key).query_async(&mut *conn).await;

            let now = 1000000; // arbitrary fixed starting timestamp
            let window = 60;   // 60 seconds sliding window
            let limit = 2;     // max 2 requests

            // Request 1: should be allowed
            let res: Vec<u64> = limiter.lua_script
                .key(test_key)
                .arg(now)
                .arg(window)
                .arg(limit)
                .invoke_async(&mut *conn)
                .await
                .expect("Failed to invoke Lua script");
            assert_eq!(res[0], 1, "First request must be allowed");

            // Request 2: should be allowed
            let res: Vec<u64> = limiter.lua_script
                .key(test_key)
                .arg(now + 1)
                .arg(window)
                .arg(limit)
                .invoke_async(&mut *conn)
                .await
                .expect("Failed to invoke Lua script");
            assert_eq!(res[0], 1, "Second request must be allowed");

            // Request 3: should be BLOCKED (since limit is 2)
            let res: Vec<u64> = limiter.lua_script
                .key(test_key)
                .arg(now + 2)
                .arg(window)
                .arg(limit)
                .invoke_async(&mut *conn)
                .await
                .expect("Failed to invoke Lua script");
            assert_eq!(res[0], 0, "Third request must be blocked");
            assert!(res[1] > 0, "Reset time must be greater than 0");

            // Clean up test key
            let _: Result<(), _> = redis::cmd("DEL").arg(test_key).query_async(&mut *conn).await;
        } else {
            println!("Skipping rate limit Lua script integration tests because Redis is offline.");
        }
    }
}
