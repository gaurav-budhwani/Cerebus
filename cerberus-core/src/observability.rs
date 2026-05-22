use std::sync::OnceLock;
use tokio::sync::mpsc::{self, Sender};

/// Represents an observability logging event captured from completions responses.
#[derive(Debug, Clone)]
pub struct TransactionEvent {
    pub api_key: String,
    pub service: String,
    pub model: String,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
}

static LOG_SENDER: OnceLock<Sender<TransactionEvent>> = OnceLock::new();

/// Calculates the cost in USD based on model pricing matrix thresholds.
pub fn calculate_cost(model: &str, prompt_tokens: i32, completion_tokens: i32) -> f64 {
    let (prompt_rate, completion_rate) = match model {
        m if m.contains("gpt-4") => (0.03 / 1000.0, 0.06 / 1000.0),
        m if m.contains("gpt-3.5") => (0.0015 / 1000.0, 0.002 / 1000.0),
        m if m.contains("claude-3-opus") => (0.015 / 1000.0, 0.075 / 1000.0),
        m if m.contains("claude-3-sonnet") => (0.003 / 1000.0, 0.015 / 1000.0),
        m if m.contains("claude-3-haiku") => (0.00025 / 1000.0, 0.00125 / 1000.0),
        _ => (0.002 / 1000.0, 0.002 / 1000.0), // default fallback pricing
    };

    let prompt_cost = prompt_tokens as f64 * prompt_rate;
    let completion_cost = completion_tokens as f64 * completion_rate;
    prompt_cost + completion_cost
}

/// Dispatches a transaction event to the asynchronous bounded logging channel queue.
/// Non-blocking to guarantee sub-millisecond gateway response overhead.
pub fn log_transaction(api_key: &str, service: &str, model: &str, prompt_tokens: i32, completion_tokens: i32) {
    if let Some(sender) = LOG_SENDER.get() {
        let event = TransactionEvent {
            api_key: api_key.to_string(),
            service: service.to_string(),
            model: model.to_string(),
            prompt_tokens,
            completion_tokens,
        };

        if let Err(e) = sender.try_send(event) {
            tracing::error!("Failed to dispatch transaction event to channel: {}", e);
        }
    } else {
        tracing::warn!("Observability queue is not initialized. Transaction log discarded.");
    }
}

/// Initializes the Async Logging queue and spawns the background worker flushing to Postgres.
pub fn init_observability(pg: sqlx::PgPool) {
    let (tx, mut rx) = mpsc::channel::<TransactionEvent>(10000);
    if LOG_SENDER.set(tx).is_err() {
        tracing::warn!("Observability queue already initialized.");
        return;
    }

    tokio::spawn(async move {
        let mut buffer = Vec::new();
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(5));

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    if !buffer.is_empty() {
                        flush_buffer(&pg, &mut buffer).await;
                    }
                }
                Some(event) = rx.recv() => {
                    buffer.push(event);
                    if buffer.len() >= 100 { // Batch size threshold limit
                        flush_buffer(&pg, &mut buffer).await;
                    }
                }
                else => {
                    tracing::info!("Observability channel closed. Terminating logging worker.");
                    break;
                }
            }
        }
    });
    tracing::info!("Cost observability background engine started successfully.");
}

/// Performs transaction block insertion into Postgres to optimize performance under heavy load.
async fn flush_buffer(pg: &sqlx::PgPool, buffer: &mut Vec<TransactionEvent>) {
    let batch = std::mem::take(buffer);
    let count = batch.len();
    tracing::info!("Flushing {} transaction log entries to PostgreSQL cost_ledger...", count);

    let mut tx = match pg.begin().await {
        Ok(t) => t,
        Err(e) => {
            tracing::error!("Failed to open transaction for flushing cost ledger: {}", e);
            return;
        }
    };

    for event in batch {
        let cost = calculate_cost(&event.model, event.prompt_tokens, event.completion_tokens);
        let cost_str = format!("{:.6}", cost);

        let query_res = sqlx::query(
            "INSERT INTO cost_ledger (api_key, service, model, prompt_tokens, completion_tokens, cost_usd) \
             VALUES ($1, $2, $3, $4, $5, $6::numeric)"
        )
        .bind(&event.api_key)
        .bind(&event.service)
        .bind(&event.model)
        .bind(event.prompt_tokens)
        .bind(event.completion_tokens)
        .bind(cost_str)
        .execute(&mut *tx)
        .await;

        if let Err(e) = query_res {
            tracing::error!("Failed to insert cost ledger row: {}", e);
        }
    }

    if let Err(e) = tx.commit().await {
        tracing::error!("Failed to commit database transaction for cost ledger flush: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_cost_gpt4() {
        let cost = calculate_cost("gpt-4o", 1000, 1000);
        // Prompt rate: 0.03 / 1000.0 * 1000 = 0.03
        // Completion rate: 0.06 / 1000.0 * 1000 = 0.06
        // Total should be 0.09
        assert!((cost - 0.09).abs() < 1e-9);
    }

    #[test]
    fn test_calculate_cost_gpt3_5() {
        let cost = calculate_cost("gpt-3.5-turbo", 1000, 1000);
        // Prompt rate: 0.0015
        // Completion rate: 0.002
        // Total = 0.0035
        assert!((cost - 0.0035).abs() < 1e-9);
    }

    #[test]
    fn test_calculate_cost_claude_opus() {
        let cost = calculate_cost("claude-3-opus", 1000, 1000);
        // Prompt: 0.015
        // Completion: 0.075
        // Total = 0.09
        assert!((cost - 0.09).abs() < 1e-9);
    }

    #[test]
    fn test_calculate_cost_fallback() {
        let cost = calculate_cost("unknown-model", 1000, 1000);
        // Fallback: 0.002, 0.002
        // Total = 0.004
        assert!((cost - 0.004).abs() < 1e-9);
    }
}
