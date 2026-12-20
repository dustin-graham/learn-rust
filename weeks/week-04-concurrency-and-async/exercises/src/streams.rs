//! Async streams with the `futures` crate.
//!
//! Lesson: `09-streams-and-async-traits.md`.
#![allow(unused_variables, dead_code)]

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::Stream;
use futures::stream::BoxStream;

/// Exercise 1 — Implement `Stream` by hand.
///
/// `Ticks::new(n)` yields `n, n - 1, ..., 1` and then ends (`None`).
/// `Ticks::new(0)` ends at once. After it ends, it keeps returning `None`.
///
/// It is always ready, so it never needs to store a waker.
///
/// Difficulty: ★★☆
#[derive(Debug)]
pub struct Ticks {
    next: u32,
}

impl Ticks {
    pub fn new(n: u32) -> Self {
        Self { next: n }
    }
}

impl Stream for Ticks {
    type Item = u32;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        todo!()
    }
}

/// Exercise 2 — Transform a stream with combinators.
///
/// Return a stream of running totals: `[1, 2, 3]` → `[1, 3, 6]`.
/// Use `StreamExt::scan` (or `map` with captured state). Box the result with
/// `.boxed()`.
///
/// Difficulty: ★☆☆
pub fn running_totals<S>(input: S) -> BoxStream<'static, i64>
where
    S: Stream<Item = i64> + Send + 'static,
{
    todo!()
}

/// Exercise 3 — Bounded concurrency with `buffer_unordered`.
///
/// Call `fetch(id)` for every id, with **at most** `limit` calls in flight at
/// once. Return all results sorted ascending. Treat `limit == 0` as `1`.
///
/// This is the standard way to say "process 10 000 items, 16 at a time"
/// without spawning 10 000 tasks.
///
/// Difficulty: ★★☆
pub async fn fetch_with_limit<F, Fut>(ids: Vec<u32>, limit: usize, fetch: F) -> Vec<String>
where
    F: Fn(u32) -> Fut,
    Fut: Future<Output = String>,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    use tokio::time::{Instant, sleep};

    #[tokio::test]
    async fn ticks_counts_down() {
        let got: Vec<u32> = Ticks::new(3).collect().await;
        assert_eq!(got, vec![3, 2, 1]);
    }

    #[tokio::test]
    async fn ticks_zero_and_fused() {
        let mut t = Ticks::new(0);
        assert_eq!(t.next().await, None);
        assert_eq!(t.next().await, None);
        let mut t = Ticks::new(1);
        assert_eq!(t.next().await, Some(1));
        assert_eq!(t.next().await, None);
        assert_eq!(t.next().await, None);
    }

    #[tokio::test]
    async fn ticks_works_with_combinators() {
        let doubled: Vec<u32> = Ticks::new(4).map(|x| x * 2).collect().await;
        assert_eq!(doubled, vec![8, 6, 4, 2]);
        let sum: u32 = Ticks::new(100)
            .fold(0, |acc, x| async move { acc + x })
            .await;
        assert_eq!(sum, 5050);
    }

    #[tokio::test]
    async fn running_totals_basic() {
        let out: Vec<i64> = running_totals(futures::stream::iter(vec![1, 2, 3]))
            .collect()
            .await;
        assert_eq!(out, vec![1, 3, 6]);
    }

    #[tokio::test]
    async fn running_totals_empty_and_negative() {
        let out: Vec<i64> = running_totals(futures::stream::empty()).collect().await;
        assert!(out.is_empty());
        let out: Vec<i64> = running_totals(futures::stream::iter(vec![5, -10, 5]))
            .collect()
            .await;
        assert_eq!(out, vec![5, -5, 0]);
    }

    #[tokio::test]
    async fn running_totals_long_input() {
        let out: Vec<i64> = running_totals(futures::stream::iter(vec![1; 1000]))
            .collect()
            .await;
        assert_eq!(out.len(), 1000);
        assert_eq!(out[999], 1000);
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_with_limit_respects_limit() {
        let in_flight = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let (f, p) = (Arc::clone(&in_flight), Arc::clone(&peak));
        let start = Instant::now();
        let out = fetch_with_limit((0..10).rev().collect(), 3, move |id| {
            let (f, p) = (Arc::clone(&f), Arc::clone(&p));
            async move {
                let now = f.fetch_add(1, Ordering::SeqCst) + 1;
                p.fetch_max(now, Ordering::SeqCst);
                sleep(Duration::from_millis(100)).await;
                f.fetch_sub(1, Ordering::SeqCst);
                format!("{id:02}")
            }
        })
        .await;
        assert_eq!(peak.load(Ordering::SeqCst), 3);
        // 10 items, 3 at a time = 4 rounds of 100 ms.
        assert_eq!(start.elapsed(), Duration::from_millis(400));
        let expected: Vec<String> = (0..10).map(|i| format!("{i:02}")).collect();
        assert_eq!(out, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_with_limit_larger_than_input() {
        let start = Instant::now();
        let out = fetch_with_limit(vec![3, 1, 2], 50, |id| async move {
            sleep(Duration::from_millis(100)).await;
            id.to_string()
        })
        .await;
        assert_eq!(out, vec!["1", "2", "3"]);
        // All three ran at once: one round of 100 ms.
        assert_eq!(start.elapsed(), Duration::from_millis(100));
        assert!(
            fetch_with_limit(Vec::new(), 4, |id| async move { id.to_string() })
                .await
                .is_empty()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn fetch_with_limit_zero_means_one() {
        let start = Instant::now();
        let out = fetch_with_limit(vec![2, 1], 0, |id| async move {
            sleep(Duration::from_millis(10)).await;
            id.to_string()
        })
        .await;
        assert_eq!(out, vec!["1", "2"]);
        assert_eq!(start.elapsed(), Duration::from_millis(20));
    }
}
