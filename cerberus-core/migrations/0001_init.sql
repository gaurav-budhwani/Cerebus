-- Initial schema migration for Project Cerberus

-- Table storing authenticated clients and their respective product tiers & rate limits
CREATE TABLE IF NOT EXISTS api_keys (
    key_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    api_key VARCHAR(255) UNIQUE NOT NULL,
    tier VARCHAR(50) NOT NULL DEFAULT 'Free',
    rate_limit_per_min INT NOT NULL DEFAULT 60,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index on api_key for rapid lookups on inbound requests
CREATE INDEX IF NOT EXISTS idx_api_keys_hash ON api_keys(api_key);

-- Table storing persistent cost metrics collected asynchronously from third-party completions
CREATE TABLE IF NOT EXISTS cost_ledger (
    ledger_id SERIAL PRIMARY KEY,
    api_key VARCHAR(255) NOT NULL,
    service VARCHAR(100) NOT NULL,
    model VARCHAR(100) NOT NULL,
    prompt_tokens INT NOT NULL DEFAULT 0,
    completion_tokens INT NOT NULL DEFAULT 0,
    cost_usd NUMERIC(12, 6) NOT NULL DEFAULT 0.000000,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for cost reporting metrics and dashboard time-series aggregates
CREATE INDEX IF NOT EXISTS idx_cost_ledger_api_key ON cost_ledger(api_key);
CREATE INDEX IF NOT EXISTS idx_cost_ledger_created_at ON cost_ledger(created_at);
