//! Retries with jittered exponential backoff, and back-pressure.
//!
//! Read `fundamentals.md` (Retries, Back-pressure) first.
//!
//! The backoff functions are pure: randomness comes in as a parameter.
//! That makes them deterministic in tests. In production you pass a value
//! from a random number generator.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::future::Future;
use std::time::Duration;

use thiserror::Error;
use tokio::sync::mpsc;

/// Exercise 1 — capped exponential backoff.
///
/// Difficulty: ★☆☆
///
/// `delay = min(cap, base * 2^attempt)`, where `attempt` starts at 0.
///
/// ```text
/// base = 100ms, cap = 2s
/// attempt 0 -> 100ms, 1 -> 200ms, 2 -> 400ms, 5 -> 2s (capped), 64 -> 2s
/// ```
///
/// Must not panic or overflow for any `attempt` (`u32::MAX` included).
/// Hint: `u32::checked_pow`, `Duration::checked_mul`, or `saturating_*`.
pub fn exponential_backoff(attempt: u32, base: Duration, cap: Duration) -> Duration {
    todo!()
}

/// Exercise 2 — "full jitter".
///
/// Difficulty: ★☆☆
///
/// `delay = exponential_backoff(attempt, base, cap) * unit`, where `unit`
/// is a random number in `[0.0, 1.0)`. Clamp `unit` into `[0.0, 1.0]` first
/// so a bad input cannot produce a negative or huge delay. Treat NaN as 0.
///
/// Why jitter: without it, every client that failed at the same moment
/// retries at the same moment, and the retries cause the next outage.
pub fn full_jitter(attempt: u32, base: Duration, cap: Duration, unit: f64) -> Duration {
    todo!()
}

/// Errors that know whether a retry can help.
pub trait Transient {
    /// `true` for timeouts, 503s, connection resets, concurrency conflicts.
    /// `false` for validation errors and other permanent failures.
    fn is_transient(&self) -> bool;
}

/// How many times to try, and how long to wait between tries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Total attempts, including the first. `1` means "never retry".
    pub max_attempts: u32,
    pub base: Duration,
    pub cap: Duration,
}

impl RetryPolicy {
    /// Exercise 3 — decide whether to retry.
    ///
    /// Difficulty: ★☆☆
    ///
    /// `attempt` is the 1-based number of the attempt that just failed.
    /// Retry only if the error is transient **and** `attempt < max_attempts`.
    pub fn should_retry(&self, attempt: u32, err: &impl Transient) -> bool {
        todo!()
    }
}

/// Exercise 4 — run an async operation with retries.
///
/// Difficulty: ★★★
///
/// - Call `op(attempt)` with `attempt = 1, 2, 3, ...`.
/// - On `Ok`, return it.
/// - On `Err(e)`: if `policy.should_retry(attempt, &e)`, sleep
///   `full_jitter(attempt - 1, policy.base, policy.cap, jitter())` with
///   `tokio::time::sleep`, then try again. Otherwise return `Err(e)`.
///
/// Log each retry with `tracing::warn!` (attempt number and delay).
///
/// Why `FnMut(u32) -> Fut` and not a single future: a future runs once.
/// To retry, you need a way to make a fresh future for each attempt.
pub async fn retry<T, E, F, Fut, J>(policy: &RetryPolicy, mut jitter: J, mut op: F) -> Result<T, E>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: Transient,
    J: FnMut() -> f64,
{
    todo!()
}

/// Why a submission was rejected. The item is handed back to the caller.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum Rejected<T> {
    /// The queue is full. Tell the client to back off (HTTP 503 or 429).
    #[error("queue is full")]
    Overloaded(T),
    /// The consumer is gone. The service is shutting down.
    #[error("queue is closed")]
    Closed(T),
}

/// The producer side of a bounded work queue. Provided.
#[derive(Debug, Clone)]
pub struct Ingress<T> {
    tx: mpsc::Sender<T>,
}

/// Create a bounded queue. Provided.
pub fn bounded<T>(capacity: usize) -> (Ingress<T>, mpsc::Receiver<T>) {
    let (tx, rx) = mpsc::channel(capacity);
    (Ingress { tx }, rx)
}

impl<T> Ingress<T> {
    /// Exercise 5 — submit without waiting.
    ///
    /// Difficulty: ★★☆
    ///
    /// Use `Sender::try_send`. Map `TrySendError::Full(item)` to
    /// `Rejected::Overloaded(item)` and `TrySendError::Closed(item)` to
    /// `Rejected::Closed(item)`.
    ///
    /// Why not `send().await`: an HTTP handler that waits for queue space
    /// holds a connection, memory, and a client timeout. Under overload,
    /// failing fast with 503 is kinder than queueing forever. That is
    /// back-pressure made visible.
    pub fn try_submit(&self, item: T) -> Result<(), Rejected<T>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn backoff_doubles_from_base() {
        let base = 100 * MS;
        let cap = Duration::from_secs(2);
        assert_eq!(exponential_backoff(0, base, cap), 100 * MS);
        assert_eq!(exponential_backoff(1, base, cap), 200 * MS);
        assert_eq!(exponential_backoff(2, base, cap), 400 * MS);
        assert_eq!(exponential_backoff(4, base, cap), 1600 * MS);
    }

    #[test]
    fn backoff_is_capped_and_never_overflows() {
        let base = 100 * MS;
        let cap = Duration::from_secs(2);
        assert_eq!(exponential_backoff(5, base, cap), cap);
        assert_eq!(exponential_backoff(64, base, cap), cap);
        assert_eq!(exponential_backoff(u32::MAX, base, cap), cap);
        assert_eq!(
            exponential_backoff(40, Duration::from_secs(u64::MAX / 2), Duration::MAX),
            Duration::MAX
        );
    }

    #[test]
    fn full_jitter_scales_the_backoff() {
        let base = 100 * MS;
        let cap = Duration::from_secs(2);
        assert_eq!(full_jitter(2, base, cap, 0.0), Duration::ZERO);
        assert_eq!(full_jitter(2, base, cap, 0.5), 200 * MS);
        assert_eq!(full_jitter(10, base, cap, 0.25), 500 * MS);
    }

    #[test]
    fn full_jitter_clamps_bad_input() {
        let base = 100 * MS;
        let cap = Duration::from_secs(2);
        assert_eq!(full_jitter(0, base, cap, -3.0), Duration::ZERO);
        assert_eq!(full_jitter(0, base, cap, 7.0), 100 * MS);
        assert_eq!(full_jitter(0, base, cap, f64::NAN), Duration::ZERO);
    }

    #[derive(Debug, PartialEq)]
    enum TestError {
        Timeout,
        Invalid,
    }

    impl Transient for TestError {
        fn is_transient(&self) -> bool {
            matches!(self, TestError::Timeout)
        }
    }

    fn policy(max_attempts: u32) -> RetryPolicy {
        RetryPolicy {
            max_attempts,
            base: 100 * MS,
            cap: Duration::from_secs(1),
        }
    }

    #[test]
    fn should_retry_transient_within_budget() {
        let p = policy(3);
        assert!(p.should_retry(1, &TestError::Timeout));
        assert!(p.should_retry(2, &TestError::Timeout));
    }

    #[test]
    fn should_not_retry_when_budget_is_spent() {
        assert!(!policy(3).should_retry(3, &TestError::Timeout));
        assert!(!policy(1).should_retry(1, &TestError::Timeout));
    }

    #[test]
    fn should_not_retry_permanent_errors() {
        assert!(!policy(3).should_retry(1, &TestError::Invalid));
    }

    #[tokio::test(start_paused = true)]
    async fn retry_succeeds_after_transient_failures() {
        let calls = Cell::new(0);
        let start = tokio::time::Instant::now();
        let result = retry(
            &policy(5),
            || 1.0,
            |attempt| {
                calls.set(calls.get() + 1);
                async move {
                    if attempt < 3 {
                        Err(TestError::Timeout)
                    } else {
                        Ok(attempt)
                    }
                }
            },
        )
        .await;
        assert_eq!(result, Ok(3));
        assert_eq!(calls.get(), 3);
        // Slept full_jitter(0) + full_jitter(1) with unit 1.0 = 100ms + 200ms.
        assert_eq!(start.elapsed(), 300 * MS);
    }

    #[tokio::test(start_paused = true)]
    async fn retry_gives_up_after_max_attempts() {
        let calls = Cell::new(0);
        let result: Result<(), _> = retry(
            &policy(3),
            || 0.5,
            |_| {
                calls.set(calls.get() + 1);
                async { Err(TestError::Timeout) }
            },
        )
        .await;
        assert_eq!(result, Err(TestError::Timeout));
        assert_eq!(calls.get(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn retry_does_not_retry_permanent_errors() {
        let calls = Cell::new(0);
        let start = tokio::time::Instant::now();
        let result: Result<(), _> = retry(
            &policy(5),
            || 1.0,
            |_| {
                calls.set(calls.get() + 1);
                async { Err(TestError::Invalid) }
            },
        )
        .await;
        assert_eq!(result, Err(TestError::Invalid));
        assert_eq!(calls.get(), 1);
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test]
    async fn try_submit_accepts_until_full() {
        let (ingress, mut rx) = bounded::<u32>(2);
        assert_eq!(ingress.try_submit(1), Ok(()));
        assert_eq!(ingress.try_submit(2), Ok(()));
        assert_eq!(ingress.try_submit(3), Err(Rejected::Overloaded(3)));
        assert_eq!(rx.recv().await, Some(1));
        assert_eq!(ingress.try_submit(4), Ok(()));
    }

    #[tokio::test]
    async fn try_submit_reports_closed() {
        let (ingress, rx) = bounded::<&str>(2);
        drop(rx);
        assert_eq!(ingress.try_submit("late"), Err(Rejected::Closed("late")));
    }
}
