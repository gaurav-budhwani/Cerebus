use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// Base error enum capturing all possible operational failures in the Cerberus Gateway.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("API key validation failed: {0}")]
    Unauthorized(String),

    #[error("Rate limit exceeded: please retry after {reset_seconds} seconds")]
    RateLimitExceeded { reset_seconds: u64 },

    #[error("Downstream service is currently unavailable: circuit breaker is open")]
    CircuitBreakerOpen,

    #[error("Database persistence failure: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Database migration failure: {0}")]
    MigrationError(#[from] sqlx::migrate::MigrateError),

    #[error("Distributed cache failure: {0}")]
    RedisError(#[from] redis::RedisError),

    #[error("Network connection failure: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("Internal gateway error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    /// Maps internal errors directly to standard HTTP status codes and payloads.
    /// Allocations are minimized by using inline serde_json macros.
    fn into_response(self) -> Response {
        let (status, error_code, message) = match &self {
            AppError::Unauthorized(msg) => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
                msg.clone(),
            ),
            AppError::RateLimitExceeded { reset_seconds } => (
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_REQUESTS",
                format!("Rate limit exceeded. Reset in {} seconds.", reset_seconds),
            ),
            AppError::CircuitBreakerOpen => (
                StatusCode::SERVICE_UNAVAILABLE,
                "SERVICE_UNAVAILABLE",
                "Downstream service is unavailable. Please retry later (circuit breaker is open).".to_string(),
            ),
            AppError::DatabaseError(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "DATABASE_ERROR",
                format!("Persistent database failure: {}", err),
            ),
            AppError::MigrationError(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "DATABASE_MIGRATION_ERROR",
                format!("Database migration failure: {}", err),
            ),
            AppError::RedisError(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "CACHE_ERROR",
                format!("Distributed state failure: {}", err),
            ),
            AppError::NetworkError(err) => (
                StatusCode::BAD_GATEWAY,
                "BAD_GATEWAY",
                format!("Failed to connect to downstream service: {}", err),
            ),
            AppError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_GATEWAY_ERROR",
                msg.clone(),
            ),
        };

        // For RateLimitExceeded, append the header X-RateLimit-Reset to the response
        let body = Json(json!({
            "success": false,
            "error": {
                "code": error_code,
                "message": message
            }
        }));

        if let AppError::RateLimitExceeded { reset_seconds } = &self {
            let mut response = (status, body).into_response();
            response.headers_mut().insert(
                "X-RateLimit-Reset",
                reset_seconds.to_string().parse().unwrap(),
            );
            response
        } else {
            (status, body).into_response()
        }
    }
}
