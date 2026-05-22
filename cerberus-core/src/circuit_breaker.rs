use crate::error::AppError;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::RwLock;
use std::time::{Duration, Instant};

/// The three core states of the Circuit Breaker pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    /// Normal operation: Traffic flows freely downstream.
    Closed,
    /// Fault state: Downstream failures occurred. Outbound requests are blocked.
    Open,
    /// Trial state: Testing if downstream services have recovered.
    HalfOpen,
}

/// A thread-safe, ultra-low overhead custom Circuit Breaker.
/// Implemented using standard library synchronization primitives to avoid third-party runtime bloat.
pub struct CircuitBreaker {
    /// Active state of the breaker
    state: RwLock<CircuitState>,
    /// Sequential failure accumulator
    failure_count: AtomicU32,
    /// Timestamp of the last state transition
    last_state_change: RwLock<Instant>,
    /// Number of failures allowed before transitioning to OPEN
    failure_threshold: u32,
    /// Time period to wait in OPEN state before testing recovery in HALF-OPEN
    cooldown_period: Duration,
}

impl CircuitBreaker {
    /// Instantiates a new CircuitBreaker with configurable thresholds.
    pub fn new(failure_threshold: u32, cooldown_period: Duration) -> Self {
        Self {
            state: RwLock::new(CircuitState::Closed),
            failure_count: AtomicU32::new(0),
            last_state_change: RwLock::new(Instant::now()),
            failure_threshold,
            cooldown_period,
        }
    }

    /// Evaluates if an outbound request is permitted.
    /// If in OPEN state and cooldown elapsed, transitions to HALF-OPEN and permits request.
    pub fn check_allow(&self) -> Result<(), AppError> {
        let current_state = *self.state.read().unwrap();

        match current_state {
            CircuitState::Closed | CircuitState::HalfOpen => Ok(()),
            CircuitState::Open => {
                let elapsed = self.last_state_change.read().unwrap().elapsed();
                if elapsed >= self.cooldown_period {
                    // Cooldown has expired, transition to HALF-OPEN to permit a trial request
                    let mut state_writer = self.state.write().unwrap();
                    let mut time_writer = self.last_state_change.write().unwrap();
                    
                    *state_writer = CircuitState::HalfOpen;
                    *time_writer = Instant::now();
                    
                    tracing::warn!("Circuit Breaker transitioned from OPEN to HALF-OPEN. Permitting trial request.");
                    Ok(())
                } else {
                    Err(AppError::CircuitBreakerOpen)
                }
            }
        }
    }

    /// Logs a successful outbound request.
    /// Resets failure counters and closes the circuit if it was HALF-OPEN.
    pub fn record_success(&self) {
        let current_state = *self.state.read().unwrap();

        if current_state == CircuitState::HalfOpen {
            let mut state_writer = self.state.write().unwrap();
            let mut time_writer = self.last_state_change.write().unwrap();
            
            *state_writer = CircuitState::Closed;
            *time_writer = Instant::now();
            self.failure_count.store(0, Ordering::SeqCst);
            
            tracing::info!("Circuit Breaker transitioned from HALF-OPEN to CLOSED. Downstream recovered.");
        } else if current_state == CircuitState::Closed {
            // Under normal operation, keep clearing any scattered failure traces
            self.failure_count.store(0, Ordering::SeqCst);
        }
    }

    /// Logs a failed outbound request.
    /// Transitions circuit to OPEN if threshold reached or if a trial request failed.
    pub fn record_failure(&self) {
        let current_state = *self.state.read().unwrap();
        let current_failures = self.failure_count.fetch_add(1, Ordering::SeqCst) + 1;

        match current_state {
            CircuitState::Closed => {
                if current_failures >= self.failure_threshold {
                    let mut state_writer = self.state.write().unwrap();
                    let mut time_writer = self.last_state_change.write().unwrap();
                    
                    *state_writer = CircuitState::Open;
                    *time_writer = Instant::now();
                    
                    tracing::error!(
                        "Circuit Breaker tripped from CLOSED to OPEN due to {} consecutive failures.",
                        current_failures
                    );
                }
            }
            CircuitState::HalfOpen => {
                // Any single failure in HALF-OPEN trips the circuit right back to OPEN
                let mut state_writer = self.state.write().unwrap();
                let mut time_writer = self.last_state_change.write().unwrap();
                
                *state_writer = CircuitState::Open;
                *time_writer = Instant::now();
                
                tracing::error!("Trial request in HALF-OPEN failed. Circuit Breaker tripped back to OPEN.");
            }
            CircuitState::Open => {}
        }
    }

    /// Exposes the active circuit state. Useful for dashboard metrics.
    pub fn get_state(&self) -> CircuitState {
        *self.state.read().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_circuit_breaker_flow() {
        let cb = CircuitBreaker::new(3, Duration::from_millis(50));
        assert_eq!(cb.get_state(), CircuitState::Closed);

        // 1. Initial allow should succeed
        assert!(cb.check_allow().is_ok());

        // 2. Failure accumulation
        cb.record_failure();
        assert_eq!(cb.get_state(), CircuitState::Closed);
        cb.record_failure();
        assert_eq!(cb.get_state(), CircuitState::Closed);
        
        // Third failure trips the breaker
        cb.record_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);

        // 3. Request should be rejected in OPEN state
        assert!(cb.check_allow().is_err());

        // 4. Cooldown wait
        std::thread::sleep(Duration::from_millis(60));

        // 5. check_allow in OPEN after cooldown transitions to HALF-OPEN
        assert!(cb.check_allow().is_ok());
        assert_eq!(cb.get_state(), CircuitState::HalfOpen);

        // 6. Success resets back to CLOSED
        cb.record_success();
        assert_eq!(cb.get_state(), CircuitState::Closed);
    }

    #[test]
    fn test_half_open_failure_trips_back() {
        let cb = CircuitBreaker::new(2, Duration::from_millis(50));
        
        cb.record_failure();
        cb.record_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);

        std::thread::sleep(Duration::from_millis(60));
        assert!(cb.check_allow().is_ok());
        assert_eq!(cb.get_state(), CircuitState::HalfOpen);

        // Any failure in HALF-OPEN trips the circuit right back to OPEN
        cb.record_failure();
        assert_eq!(cb.get_state(), CircuitState::Open);
    }
}
