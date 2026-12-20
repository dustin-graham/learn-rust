//! Futures, `async`/`await`, tokio tasks, timeouts, `select!`, and a hand-written `Future`.
//!
//! Lessons: `06-async-fundamentals.md`, `07-tokio-runtime-and-tasks.md`,
//! `08-tokio-sync-select-cancellation.md`.
//!
//! Most tests use `#[tokio::test(start_paused = true)]`. Time is virtual: a
//! `sleep(100ms)` completes instantly in real time, but `Instant::now()` moves
//! forward by exactly 100 ms. That makes timing assertions deterministic.
#![allow(unused_variables, unused_mut, dead_code)]

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

/// A fake remote call. It takes 100 ms. Done; use it in Exercise 1.
pub async fn fetch_name(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(100)).await;
    format!("item-{id}")
}

/// Exercise 1 — Run futures concurrently.
///
/// Call [`fetch_name`] for every id and return the names in input order.
/// All calls must run **concurrently**: 10 ids take about 100 ms, not 1 s.
/// Use `futures::future::join_all`. Do not spawn tasks.
///
/// Difficulty: ★☆☆
pub async fn fetch_all(ids: Vec<u32>) -> Vec<String> {
    todo!()
}

/// Returned by [`with_timeout`] when the deadline passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedOut;

/// Exercise 2 — Put a deadline on any future.
///
/// Return `Ok(output)` if `fut` finishes within `limit`, else `Err(TimedOut)`.
/// Use `tokio::time::timeout`.
///
/// Difficulty: ★☆☆
pub async fn with_timeout<F: Future>(fut: F, limit: Duration) -> Result<F::Output, TimedOut> {
    todo!()
}

/// Exercise 3 — Retry with exponential backoff.
///
/// Call `op(attempt)` with `attempt` = 1, 2, 3, ... up to `max_attempts`.
/// Return the first `Ok`. After a failed attempt `k` (and if another attempt
/// remains) sleep `base_delay * 2^(k-1)`: so `base`, `2*base`, `4*base`, ...
/// If every attempt fails, return the last error. Treat `max_attempts == 0`
/// as `1`.
///
/// Difficulty: ★★☆
pub async fn retry_with_backoff<T, E, F, Fut>(
    mut op: F,
    max_attempts: u32,
    base_delay: Duration,
) -> Result<T, E>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    todo!()
}

/// Exercise 4 — Move CPU-heavy work off the async workers.
///
/// Return the sum of `n * n` for every `n` in `data` (use `wrapping_mul` and
/// `wrapping_add`). Run the loop inside `tokio::task::spawn_blocking`.
/// Propagate a panic in the blocking task by panicking too.
///
/// Difficulty: ★☆☆
pub async fn sum_of_squares_blocking(data: Vec<u64>) -> u64 {
    todo!()
}

/// Exercise 5 — Write a `Future` by hand.
///
/// `Countdown::new(n)` returns `Poll::Pending` the first `n` times it is polled
/// and `Poll::Ready("liftoff")` after that. Before it returns `Pending`, it must
/// call `cx.waker().wake_by_ref()`. Without that, the executor never polls it
/// again and `.await` hangs forever.
///
/// `Countdown` holds no self-references, so it is `Unpin`. You can use
/// `self.get_mut()` or plain field access through `Pin<&mut Self>`.
///
/// Difficulty: ★★☆
#[derive(Debug)]
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    pub fn new(n: u32) -> Self {
        Self { remaining: n }
    }
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        todo!()
    }
}

/// Exercise 6 — Hedged requests with `select!`.
///
/// Tail latency trick: start one request. If it has not finished after
/// `hedge_after`, start a second, identical request. Return whichever finishes
/// first and drop the other.
///
/// - If the first request finishes before `hedge_after`, call `make` only once.
/// - Call `make` at most twice.
///
/// Use `tokio::pin!` and `tokio::select!`.
///
/// Difficulty: ★★★
pub async fn hedged<T, F, Fut>(make: F, hedge_after: Duration) -> T
where
    F: Fn() -> Fut,
    Fut: Future<Output = T>,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::Waker;
    use tokio::time::{Instant, sleep};

    #[tokio::test(start_paused = true)]
    async fn fetch_all_is_concurrent() {
        let start = Instant::now();
        let names = fetch_all((1..=10).collect()).await;
        assert!(start.elapsed() < Duration::from_millis(150));
        assert_eq!(names[0], "item-1");
        assert_eq!(names[9], "item-10");
        assert_eq!(names.len(), 10);
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_all_keeps_input_order() {
        let names = fetch_all(vec![3, 1, 2]).await;
        assert_eq!(names, vec!["item-3", "item-1", "item-2"]);
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_all_empty() {
        assert!(fetch_all(Vec::new()).await.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_ok_and_err() {
        let fast = async {
            sleep(Duration::from_millis(10)).await;
            7
        };
        assert_eq!(with_timeout(fast, Duration::from_millis(50)).await, Ok(7));

        let slow = sleep(Duration::from_secs(10));
        let start = Instant::now();
        assert_eq!(
            with_timeout(slow, Duration::from_millis(50)).await,
            Err(TimedOut)
        );
        assert_eq!(start.elapsed(), Duration::from_millis(50));
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_zero_limit_still_returns_a_ready_future() {
        // `timeout` polls the inner future before it checks the deadline.
        assert_eq!(
            with_timeout(async { "ready" }, Duration::ZERO).await,
            Ok("ready")
        );
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_drops_the_inner_future() {
        struct SetOnDrop(Arc<AtomicUsize>);
        impl Drop for SetOnDrop {
            fn drop(&mut self) {
                self.0.store(1, Ordering::SeqCst);
            }
        }

        let dropped = Arc::new(AtomicUsize::new(0));
        let guard = SetOnDrop(Arc::clone(&dropped));
        let slow = async move {
            let _guard = guard;
            sleep(Duration::from_secs(10)).await;
        };
        assert_eq!(
            with_timeout(slow, Duration::from_millis(5)).await,
            Err(TimedOut)
        );
        // Cancellation is dropping: the future's locals were dropped.
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn retry_succeeds_after_failures() {
        let start = Instant::now();
        let result: Result<u32, String> = retry_with_backoff(
            |attempt| async move {
                if attempt < 3 {
                    Err(format!("fail {attempt}"))
                } else {
                    Ok(attempt)
                }
            },
            5,
            Duration::from_millis(100),
        )
        .await;
        assert_eq!(result, Ok(3));
        assert_eq!(start.elapsed(), Duration::from_millis(300));
    }

    #[tokio::test(start_paused = true)]
    async fn retry_returns_last_error_without_final_sleep() {
        let start = Instant::now();
        let result: Result<(), u32> = retry_with_backoff(
            |attempt| async move { Err(attempt) },
            3,
            Duration::from_millis(10),
        )
        .await;
        assert_eq!(result, Err(3));
        assert_eq!(start.elapsed(), Duration::from_millis(30));
    }

    #[tokio::test(start_paused = true)]
    async fn retry_zero_attempts_means_one() {
        let calls = AtomicUsize::new(0);
        let result: Result<(), ()> = retry_with_backoff(
            |_| {
                calls.fetch_add(1, Ordering::SeqCst);
                async { Err(()) }
            },
            0,
            Duration::from_millis(10),
        )
        .await;
        assert!(result.is_err());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn blocking_sum() {
        assert_eq!(sum_of_squares_blocking(vec![1, 2, 3]).await, 14);
        assert_eq!(sum_of_squares_blocking(Vec::new()).await, 0);
    }

    #[tokio::test]
    async fn blocking_sum_wraps_on_overflow() {
        // (2^64 - 1)^2 wraps to 1.
        assert_eq!(sum_of_squares_blocking(vec![u64::MAX]).await, 1);
    }

    #[tokio::test]
    async fn blocking_sum_large_input() {
        let data: Vec<u64> = (1..=1000).collect();
        assert_eq!(sum_of_squares_blocking(data).await, 333_833_500);
    }

    #[tokio::test]
    async fn countdown_awaits() {
        assert_eq!(Countdown::new(3).await, "liftoff");
        assert_eq!(Countdown::new(0).await, "liftoff");
    }

    #[test]
    fn countdown_polls_by_hand() {
        let mut cd = Countdown::new(2);
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut cd).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut cd).poll(&mut cx), Poll::Pending);
        assert_eq!(Pin::new(&mut cd).poll(&mut cx), Poll::Ready("liftoff"));
    }

    #[test]
    fn countdown_wakes_before_every_pending() {
        struct CountingWaker(AtomicUsize);
        impl std::task::Wake for CountingWaker {
            fn wake(self: Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
            fn wake_by_ref(self: &Arc<Self>) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }

        let counter = Arc::new(CountingWaker(AtomicUsize::new(0)));
        let waker = Waker::from(Arc::clone(&counter));
        let mut cx = Context::from_waker(&waker);
        let mut cd = Countdown::new(3);
        let mut pendings = 0;
        while Pin::new(&mut cd).poll(&mut cx).is_pending() {
            pendings += 1;
            assert_eq!(counter.0.load(Ordering::SeqCst), pendings);
        }
        assert_eq!(pendings, 3);
    }

    fn slow_then_fast(
        calls: Arc<AtomicUsize>,
    ) -> impl Fn() -> Pin<Box<dyn Future<Output = usize>>> {
        move || {
            let n = calls.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move {
                let ms = if n == 0 { 500 } else { 50 };
                sleep(Duration::from_millis(ms)).await;
                n
            })
        }
    }

    #[tokio::test(start_paused = true)]
    async fn hedge_fires_when_first_is_slow() {
        let calls = Arc::new(AtomicUsize::new(0));
        let start = Instant::now();
        let winner = hedged(
            slow_then_fast(Arc::clone(&calls)),
            Duration::from_millis(100),
        )
        .await;
        assert_eq!(winner, 1, "the hedge request should win");
        assert_eq!(start.elapsed(), Duration::from_millis(150));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn first_can_still_win_after_the_hedge_starts() {
        let calls = Arc::new(AtomicUsize::new(0));
        let c = Arc::clone(&calls);
        let start = Instant::now();
        let winner = hedged(
            move || {
                let n = c.fetch_add(1, Ordering::SeqCst);
                async move {
                    // First call: 150 ms. Hedge (started at 100 ms): 200 ms.
                    let ms = if n == 0 { 150 } else { 200 };
                    sleep(Duration::from_millis(ms)).await;
                    n
                }
            },
            Duration::from_millis(100),
        )
        .await;
        assert_eq!(
            winner, 0,
            "the first request was still running and finished first"
        );
        assert_eq!(start.elapsed(), Duration::from_millis(150));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn no_hedge_when_first_is_fast() {
        let calls = Arc::new(AtomicUsize::new(0));
        let c = Arc::clone(&calls);
        let start = Instant::now();
        let out = hedged(
            move || {
                c.fetch_add(1, Ordering::SeqCst);
                async {
                    sleep(Duration::from_millis(20)).await;
                    "fast"
                }
            },
            Duration::from_millis(100),
        )
        .await;
        assert_eq!(out, "fast");
        assert_eq!(start.elapsed(), Duration::from_millis(20));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
