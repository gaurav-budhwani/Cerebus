use crate::db::DbPools;
use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::Row;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
pub struct CostSummary {
    pub total_usd: f64,
    pub total_requests: i64,
}

#[derive(Serialize, Deserialize)]
pub struct LedgerEntry {
    pub created_at: String,
    pub api_key: String,
    pub service: String,
    pub model: String,
    pub cost_usd: f64,
}

#[derive(Serialize, Deserialize)]
pub struct RpsMetric {
    pub time: String,
    pub routed: i64,
    pub blocked: i64,
}

/// Endpoint: GET /api/health
/// Returns the current state of the Circuit Breakers and general system status.
pub async fn get_health(State(pools): State<DbPools>) -> impl IntoResponse {
    let mut conn = match pools.redis.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "status": "unhealthy", "error": format!("Redis connection error: {}", e) })),
            );
        }
    };

    // Retrieve global circuit state written by gateway proxy nodes
    let circuit_state: String = redis::cmd("GET")
        .arg("cerberus:circuit_state")
        .query_async(&mut *conn)
        .await
        .unwrap_or_else(|_| "CLOSED".to_string());

    let db_status = match sqlx::query("SELECT 1").execute(&pools.pg).await {
        Ok(_) => "connected",
        Err(_) => "disconnected",
    };

    (
        StatusCode::OK,
        Json(json!({
            "status": "healthy",
            "database": db_status,
            "redis": "connected",
            "circuit_breaker": circuit_state,
        })),
    )
}

/// Endpoint: GET /api/cost-ledger
/// Returns historical ledger events and aggregate sum summaries.
pub async fn get_cost_ledger(State(pools): State<DbPools>) -> impl IntoResponse {
    // 1. Fetch total burn summary for today
    let sum_query = sqlx::query(
        "SELECT COALESCE(SUM(cost_usd), 0.0) as total_usd, COUNT(*) as total_requests \
         FROM cost_ledger WHERE created_at >= NOW() - INTERVAL '24 hours'"
    )
    .fetch_one(&pools.pg)
    .await;

    let summary = match sum_query {
        Ok(row) => {
            // Retrieve NUMERIC as a string to avoid decimal encoding issues, and parse
            let total_str: String = row.get(0);
            let total_usd = total_str.parse::<f64>().unwrap_or(0.0);
            let total_requests: i64 = row.get(1);
            CostSummary { total_usd, total_requests }
        }
        Err(_) => CostSummary { total_usd: 0.0, total_requests: 0 },
    };

    // 2. Fetch last 50 individual transaction entries
    let entries_query = sqlx::query(
        "SELECT created_at::text, api_key, service, model, cost_usd::text \
         FROM cost_ledger ORDER BY created_at DESC LIMIT 50"
    )
    .fetch_all(&pools.pg)
    .await;

    let entries = match entries_query {
        Ok(rows) => rows
            .into_iter()
            .map(|row| LedgerEntry {
                created_at: row.get(0),
                api_key: row.get(1),
                service: row.get(2),
                model: row.get(3),
                cost_usd: row.get::<String, _>(4).parse::<f64>().unwrap_or(0.0),
            })
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };

    (
        StatusCode::OK,
        Json(json!({
            "summary": summary,
            "entries": entries,
        })),
    )
}

/// Endpoint: GET /api/metrics
/// Builds a 60-second historical timeseries of incoming RPS routed vs. blocked traffic.
pub async fn get_metrics(State(pools): State<DbPools>) -> impl IntoResponse {
    let mut conn = match pools.redis.get().await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": format!("Redis connection error: {}", e) })),
            ).into_response();
        }
    };

    let now_sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut metrics = Vec::new();

    // Fetch the last 60 seconds of traffic count keys
    for i in (0..60).rev() {
        let ts = now_sec - i;
        
        let routed_key = format!("traffic:routed:{}", ts);
        let blocked_key = format!("traffic:blocked:{}", ts);

        let routed: i64 = redis::cmd("GET")
            .arg(&routed_key)
            .query_async(&mut *conn)
            .await
            .unwrap_or(0);

        let blocked: i64 = redis::cmd("GET")
            .arg(&blocked_key)
            .query_async(&mut *conn)
            .await
            .unwrap_or(0);

        // Format timestamp as human-readable time e.g. "10:05:23"
        let time_str = chrono::NaiveDateTime::from_timestamp_opt(ts as i64, 0)
            .map(|dt| dt.format("%H:%M:%S").to_string())
            .unwrap_or_else(|| "00:00:00".to_string());

        metrics.push(RpsMetric {
            time: time_str,
            routed,
            blocked,
        });
    }

    (StatusCode::OK, Json(metrics)).into_response()
}
