use crate::circuit_breaker::CircuitBreaker;
use crate::config::Config;
use crate::error::AppError;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;

/// Optimized reverse proxy client that manages outbound connection pooling and resilience.
#[derive(Clone)]
pub struct ProxyClient {
    /// Reusable HTTP client with custom TCP keep-alives and connection pool caps
    pub client: Client,
    /// Resilience state machine protecting against downstream cascade failures
    pub circuit_breaker: Arc<CircuitBreaker>,
    /// Address of downstream targets (e.g. https://api.openai.com)
    pub downstream_url: String,
    /// Redis connection pool for live request telemetry metrics logging
    pub redis: Pool<RedisConnectionManager>,
}

impl ProxyClient {
    /// Initializer creating an optimized Client Pool.
    /// Reuses sockets to minimize TCP handshakes and reduce request latency under load.
    pub fn new(
        config: &Config,
        circuit_breaker: Arc<CircuitBreaker>,
        redis: Pool<RedisConnectionManager>,
    ) -> Result<Self, AppError> {
        let client = Client::builder()
            .pool_max_idle_per_host(50) // Cap pooled idle connections to prevent SSD exhaustion
            .pool_idle_timeout(Duration::from_secs(90)) // Keep connections alive for high RPS
            .tcp_keepalive(Some(Duration::from_secs(60)))
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| AppError::Internal(format!("Failed to build reqwest client: {}", e)))?;

        Ok(Self {
            client,
            circuit_breaker,
            downstream_url: config.downstream_url.clone(),
            redis,
        })
    }

    /// Increments live routed traffic telemetry counter in Redis.
    pub async fn record_routed(&self) {
        if let Ok(mut conn) = self.redis.get().await {
            let now_sec = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let key = format!("traffic:routed:{}", now_sec);
            let _: Result<(), _> = redis::cmd("INCR").arg(&key).query_async(&mut *conn).await;
            let _: Result<(), _> = redis::cmd("EXPIRE").arg(&key).arg(120).query_async(&mut *conn).await;
        }
    }

    /// Increments live blocked traffic telemetry counter in Redis.
    pub async fn record_blocked(&self) {
        if let Ok(mut conn) = self.redis.get().await {
            let now_sec = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let key = format!("traffic:blocked:{}", now_sec);
            let _: Result<(), _> = redis::cmd("INCR").arg(&key).query_async(&mut *conn).await;
            let _: Result<(), _> = redis::cmd("EXPIRE").arg(&key).arg(120).query_async(&mut *conn).await;
        }
    }

    /// Propagates the Circuit Breaker's internal state directly to Redis.
    pub async fn sync_circuit_state(&self, state: crate::circuit_breaker::CircuitState) {
        if let Ok(mut conn) = self.redis.get().await {
            let state_str = match state {
                crate::circuit_breaker::CircuitState::Closed => "CLOSED",
                crate::circuit_breaker::CircuitState::Open => "OPEN",
                crate::circuit_breaker::CircuitState::HalfOpen => "HALF-OPEN",
            };
            let _: Result<(), _> = redis::cmd("SET")
                .arg("cerberus:circuit_state")
                .arg(state_str)
                .query_async(&mut *conn)
                .await;
        }
    }
}

/// Dynamic routing handler intercepting incoming payloads and proxying to downstream targets.
/// Evaluates circuit state and tracks failures to trigger tripping.
pub async fn proxy_handler(
    State(proxy_client): State<ProxyClient>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    // 1. Evaluate Circuit Breaker state
    let prev_state = proxy_client.circuit_breaker.get_state();
    if let Err(e) = proxy_client.circuit_breaker.check_allow() {
        proxy_client.record_blocked().await;
        let new_state = proxy_client.circuit_breaker.get_state();
        if prev_state != new_state {
            proxy_client.sync_circuit_state(new_state).await;
        }
        return Err(e);
    }
    let new_state = proxy_client.circuit_breaker.get_state();
    if prev_state != new_state {
        proxy_client.sync_circuit_state(new_state).await;
    }

    // Record routed traffic metric
    proxy_client.record_routed().await;

    // 2. Format exact target destination
    let path_query = uri.path_and_query().map(|pq| pq.as_str()).unwrap_or("");
    let target_url = format!("{}{}", proxy_client.downstream_url, path_query);

    tracing::info!("Proxying {} request to {}", method, target_url);

    // 3. Clone and clean headers to avoid downstream mapping conflicts
    let mut outbound_headers = HeaderMap::new();
    for (name, value) in headers.iter() {
        if name != axum::http::header::HOST && name != axum::http::header::AUTHORIZATION {
            outbound_headers.insert(name.clone(), value.clone());
        }
    }

    // Authenticate outbound request via environment variables if configured
    let auth_val = std::env::var("DOWNSTREAM_API_KEY")
        .or_else(|_| std::env::var("OPENAI_API_KEY"))
        .ok();

    if let Some(token) = auth_val {
        if let Ok(hdr) = format!("Bearer {}", token).parse() {
            outbound_headers.insert(axum::http::header::AUTHORIZATION, hdr);
        }
    } else if let Some(orig_auth) = headers.get(axum::http::header::AUTHORIZATION) {
        outbound_headers.insert(axum::http::header::AUTHORIZATION, orig_auth.clone());
    }

    // 4. Dispatch outbound asynchronous payload
    let req_builder = proxy_client.client
        .request(method.clone(), &target_url)
        .headers(outbound_headers)
        .body(body.clone()); // Keep clone of body bytes for logging/analysis

    let start = std::time::Instant::now();
    let res = req_builder.send().await;

    match res {
        Ok(response) => {
            let status = response.status();
            tracing::info!(
                "Downstream responded with status {} in {}ms",
                status,
                start.elapsed().as_millis()
            );

            // Record execution success/failure to update Circuit state
            let prev_state = proxy_client.circuit_breaker.get_state();
            if status.is_server_error() {
                proxy_client.circuit_breaker.record_failure();
            } else {
                proxy_client.circuit_breaker.record_success();
            }
            let new_state = proxy_client.circuit_breaker.get_state();
            if prev_state != new_state {
                proxy_client.sync_circuit_state(new_state).await;
            }

            // Copy response metadata and clean payload
            let mut axum_res_builder = Response::builder().status(status);
            if let Some(headers_mut) = axum_res_builder.headers_mut() {
                for (name, value) in response.headers().iter() {
                    headers_mut.insert(name.clone(), value.clone());
                }
            }

            let body_bytes = response.bytes().await.map_err(|e| {
                AppError::Internal(format!("Failed to read downstream response bytes: {}", e))
            })?;

            // Extract token costs asynchronously for the Cost Observability engine (Phase 4 integration)
            if status.is_success() {
                if let Some(client_meta) = headers.get("Authorization")
                    .and_then(|auth| auth.to_str().ok())
                    .map(|auth| auth.trim_start_matches("Bearer ").trim().to_string())
                {
                    // Check if request was chat/completions and parse token counts
                    if path_query.contains("/chat/completions") {
                        if let Ok(resp_json) = serde_json::from_slice::<serde_json::Value>(&body_bytes) {
                            if let Ok(req_json) = serde_json::from_slice::<serde_json::Value>(&body) {
                                let model = req_json["model"].as_str().unwrap_or("unknown").to_string();
                                let prompt_tokens = resp_json["usage"]["prompt_tokens"].as_i64().unwrap_or(0) as i32;
                                let completion_tokens = resp_json["usage"]["completion_tokens"].as_i64().unwrap_or(0) as i32;

                                // Trigger asynchronous logging using custom channel (wire to observability)
                                crate::observability::log_transaction(&client_meta, "OpenAI", &model, prompt_tokens, completion_tokens);
                            }
                        }
                    }
                }
            }

            let axum_res = axum_res_builder
                .body(Body::from(body_bytes))
                .map_err(|e| AppError::Internal(format!("Failed to compile proxy response: {}", e)))?;

            Ok(axum_res)
        }
        Err(err) => {
            tracing::error!("Downstream request failed: {}", err);
            let prev_state = proxy_client.circuit_breaker.get_state();
            proxy_client.circuit_breaker.record_failure();
            let new_state = proxy_client.circuit_breaker.get_state();
            if prev_state != new_state {
                proxy_client.sync_circuit_state(new_state).await;
            }
            Err(AppError::NetworkError(err))
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn test_openai_response_token_parsing() {
        let req_json = json!({
            "model": "gpt-4o",
            "messages": [{"role": "user", "content": "hello"}]
        });

        let resp_json = json!({
            "id": "chatcmpl-123",
            "object": "chat.completion",
            "created": 1677652288,
            "model": "gpt-4o",
            "usage": {
                "prompt_tokens": 15,
                "completion_tokens": 25,
                "total_tokens": 40
            },
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": "Hello! I am ready to process your requests."
                },
                "finish_reason": "stop",
                "index": 0
            }]
        });

        // Verify we can parse exact fields using the same selectors as proxy.rs
        let model = req_json["model"].as_str().unwrap_or("unknown");
        let prompt_tokens = resp_json["usage"]["prompt_tokens"].as_i64().unwrap_or(0);
        let completion_tokens = resp_json["usage"]["completion_tokens"].as_i64().unwrap_or(0);

        assert_eq!(model, "gpt-4o");
        assert_eq!(prompt_tokens, 15);
        assert_eq!(completion_tokens, 25);
    }
}
