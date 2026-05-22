# Project Cerberus API Gateway

Project Cerberus is a high-performance, cloud-native API Gateway and intelligent reverse proxy designed to sit between client applications and expensive downstream LLM/Payment APIs (e.g. OpenAI, Anthropic, Stripe). 

Cerberus enforces strict sliding window rate-limiting via atomic Redis Lua scripts, tracks financial and token transaction costs in real-time using an asynchronous PostgreSQL ledger worker, and protects downstream reliability through thread-safe circuit breaking with automatic transition states.

## Architecture Overview

```mermaid
graph TD
    Client[Client App] -->|HTTPS Requests| Gateway[Cerberus API Gateway - Rust/Axum]
    Gateway -->|Verify limits & authorization| Redis[(Redis distributed cache)]
    Gateway -->|Asynchronous logging queue| Postgres[(PostgreSQL cost ledger)]
    Gateway -->|Proxy route if allowed| Downstream[Downstream LLM API]
    DashboardAPI[Dashboard API - Rust/Axum] -->|Query ledgers & metrics| Postgres
    DashboardAPI -->|Query active state| Redis
    DashboardUI[Next.js Dashboard UI] -->|REST API / SSE| DashboardAPI
```

---

## Technical Stack

- **Core Gateway (`cerberus-core`)**: Built in Rust using `Axum` and `Tokio` for low-overhead asynchronous networking, connection pooling, and sub-millisecond overhead.
- **Dashboard Backend (`cerberus-dash`)**: Lightweight API service exposing aggregated gateway metrics and real-time ledger records.
- **Dashboard Frontend (`cerberus-ui`)**: Next.js (TypeScript) dashboard with custom zinc-dark themes, area/bar metric charts, API key credentials management, and high-fidelity fallback modes.
- **Distributed State**: Redis-based sliding window rate-limiting and circuit breaker state propagation.
- **Database persistence**: PostgreSQL-based cost logging and transaction audits.

---

## Getting Started

### 1. Pre-requisites & Environment
Verify Redis and Postgres are running locally:
- **Redis**: Port `6379`
- **Postgres**: Port `5432` with a database named `cerberus`

Environment overrides can be configured via a `.env` file at the workspace root:
```env
SERVER_ADDR=127.0.0.1:8080
DATABASE_URL=postgresql://postgres@127.0.0.1:5432/cerberus
REDIS_URL=redis://127.0.0.1:6379
DOWNSTREAM_URL=https://api.openai.com
```

### 2. Sourcing External Environment (For macOS/T7 Volumes)
```bash
export RUSTUP_HOME="/Volumes/Gaurav's T7/rustup"
export CARGO_HOME="/Volumes/Gaurav's T7/cargo"
export PATH="/Volumes/Gaurav's T7/cargo/bin:$PATH"
```

### 3. Running Unit and Integration Tests
```bash
cargo test --workspace
```

### 4. Compiling & Booting the Gateway
```bash
cargo run --package cerberus-core
```

### 5. Launching the Next.js UI Dashboard
```bash
cd cerberus-ui
npm install
npm run dev
```

---

## Verification & Testing Features

- **Rate-Limiter Lua script tests**: Validates sliding window request logging and boundaries directly on Redis connection managers.
- **Circuit Breaker state engine tests**: Verifies state transitions (`CLOSED` <-> `OPEN` -> `HALF-OPEN` <-> `CLOSED`) under failure inject tests.
- **Config & Default checks**: Assures correct fallback environment parses.
- **Proxy token cost pricing calculations**: Asserts proper dollar conversion rates across different model thresholds.
