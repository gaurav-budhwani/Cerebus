use crate::error::AppError;
use crate::rate_limit::RateLimiter;
use axum::extract::State;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::IntoResponse;
use std::sync::Arc;

/// Middleware extension containing authenticated client metadata.
/// Cloning this metadata is cheap as it only contains small strings.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ClientMeta {
    pub api_key: String,
}

/// Authentication and rate limiting Axum middleware function.
/// Parses the Authorization header, validates the API key, runs the Redis rate limit check,
/// and attaches metadata to request extensions.
pub async fn auth_middleware(
    State(rate_limiter): State<Arc<RateLimiter>>,
    mut request: Request,
    next: Next,
) -> impl IntoResponse {
    // 1. Extract the Authorization header
    let auth_header = match request.headers().get("Authorization") {
        Some(header) => match header.to_str() {
            Ok(str) => str,
            Err(_) => {
                return AppError::Unauthorized("Invalid authorization header encoding".to_string())
                    .into_response()
            }
        },
        None => {
            return AppError::Unauthorized("Missing Authorization header".to_string())
                .into_response()
        }
    };

    // 2. Parse Bearer token format ("Bearer <api_key>")
    if !auth_header.starts_with("Bearer ") {
        return AppError::Unauthorized("Authorization format must be Bearer <key>".to_string())
            .into_response();
    }

    let api_key = auth_header["Bearer ".len()..].trim().to_string();
    if api_key.is_empty() {
        return AppError::Unauthorized("API key cannot be empty".to_string()).into_response();
    }

    // 3. Validate key credentials and evaluate rate limit atomically in Redis
    match rate_limiter.check_limit(&api_key).await {
        Ok(()) => {
            // Attach api_key metadata to Axum request extensions for access in proxy and logging layers
            let client_meta = ClientMeta { api_key };
            request.extensions_mut().insert(client_meta);
            
            // Continue down the middleware chain
            next.run(request).await
        }
        Err(err) => {
            rate_limiter.record_blocked().await;
            err.into_response()
        }
    }
}
