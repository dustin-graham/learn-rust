//! `tokio::sync` channels: mpsc, oneshot, broadcast, watch, and `select!`.
//!
//! Lesson: `08-tokio-sync-select-cancellation.md`.
#![allow(unused_variables, unused_mut, dead_code)]

use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};

/// Messages for the counter actor. Done.
#[derive(Debug)]
pub enum CounterMsg {
    Add(u64),
    Get(oneshot::Sender<u64>),
}

/// A cheap, cloneable handle to the counter actor. Done.
#[derive(Debug, Clone)]
pub struct CounterHandle {
    tx: mpsc::Sender<CounterMsg>,
}

/// Exercise 1 — The actor pattern.
///
/// Spawn a task that owns a `u64` and processes [`CounterMsg`]s from a
/// bounded `mpsc` channel (capacity 32) one at a time. No `Mutex` needed: only
/// the actor task touches the state. The task ends when every handle is
/// dropped (the channel closes).
///
/// Then implement `add` and `get` on [`CounterHandle`]. `get` sends a
/// `oneshot::Sender` and awaits the reply.
///
/// Must be called inside a tokio runtime.
///
/// Difficulty: ★★☆
pub fn spawn_counter() -> CounterHandle {
    todo!()
}

impl CounterHandle {
    pub async fn add(&self, n: u64) {
        todo!()
    }

    pub async fn get(&self) -> u64 {
        todo!()
    }
}

/// Exercise 2 — Fan-out with `broadcast`.
///
/// Create a `broadcast` channel with capacity `events.len().max(1)`. Spawn
/// `subscribers` tasks. Each task collects every message until the channel
/// closes and returns its `Vec`. Send all events, close the channel, and
/// return each subscriber's `Vec` (in spawn order).
///
/// Subscribe **before** you send: a broadcast receiver only sees messages
/// sent after it was created.
///
/// Difficulty: ★☆☆
pub async fn fan_out(events: Vec<String>, subscribers: usize) -> Vec<Vec<String>> {
    todo!()
}

/// Exercise 3 — A periodic worker that stops on a `watch` signal.
///
/// Loop: sleep for `period`, then count one tick. Stop when the shutdown
/// value becomes `true` or the sender is dropped. Return the tick count.
///
/// - If shutdown is already `true` when you start, return `0` at once.
/// - Shutdown must interrupt a sleep in progress. Use `select!` over the
///   sleep and `shutdown.changed()`.
///
/// Difficulty: ★★☆
pub async fn ticker(period: Duration, mut shutdown: watch::Receiver<bool>) -> u64 {
    todo!()
}

/// Exercise 4 — Load shedding with a bounded channel.
///
/// Offer every item to `tx` with `try_send` (never wait). Return the items
/// that were rejected because the channel was full or closed, in order.
///
/// Difficulty: ★☆☆
pub fn try_enqueue_all(tx: &mpsc::Sender<u32>, items: Vec<u32>) -> Vec<u32> {
    todo!()
}

/// Exercise 5 — Merge two receivers with `select!`.
///
/// Receive from both `a` and `b` until **both** are closed and drained.
/// Return everything you received (any interleaving).
///
/// Careful: once one channel is closed, `recv()` on it returns `None` at once,
/// every time. Disable that branch (a `select!` precondition such as
/// `, if a_open`) or the loop spins.
///
/// Difficulty: ★★☆
pub async fn merge(mut a: mpsc::Receiver<i32>, mut b: mpsc::Receiver<i32>) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::sleep;

    #[tokio::test]
    async fn counter_add_and_get() {
        let c = spawn_counter();
        c.add(2).await;
        c.add(3).await;
        assert_eq!(c.get().await, 5);
    }

    #[tokio::test]
    async fn counter_many_concurrent_clients() {
        let c = spawn_counter();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..50 {
            let c = c.clone();
            tasks.spawn(async move {
                for _ in 0..10 {
                    c.add(1).await;
                }
            });
        }
        while let Some(r) = tasks.join_next().await {
            r.unwrap();
        }
        assert_eq!(c.get().await, 500);
    }

    #[tokio::test]
    async fn counter_starts_at_zero() {
        assert_eq!(spawn_counter().get().await, 0);
    }

    #[tokio::test]
    async fn fan_out_every_subscriber_sees_everything() {
        let events: Vec<String> = ["SetLogged", "SessionCompleted"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let out = fan_out(events.clone(), 3).await;
        assert_eq!(out.len(), 3);
        for got in out {
            assert_eq!(got, events);
        }
    }

    #[tokio::test]
    async fn fan_out_many_events_in_order() {
        let events: Vec<String> = (0..200).map(|i| format!("SetLogged-{i}")).collect();
        let out = fan_out(events.clone(), 2).await;
        assert_eq!(out, vec![events.clone(), events]);
    }

    #[tokio::test]
    async fn fan_out_edge_cases() {
        assert!(fan_out(vec!["x".into()], 0).await.is_empty());
        let out = fan_out(Vec::new(), 2).await;
        assert_eq!(out, vec![Vec::<String>::new(), Vec::new()]);
    }

    #[tokio::test(start_paused = true)]
    async fn ticker_stops_on_signal() {
        let (tx, rx) = watch::channel(false);
        let worker = tokio::spawn(ticker(Duration::from_millis(10), rx));
        sleep(Duration::from_millis(105)).await;
        tx.send(true).unwrap();
        assert_eq!(worker.await.unwrap(), 10);
    }

    #[tokio::test(start_paused = true)]
    async fn ticker_already_shut_down() {
        let (_tx, rx) = watch::channel(true);
        assert_eq!(ticker(Duration::from_millis(10), rx).await, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn ticker_stops_when_sender_dropped() {
        let (tx, rx) = watch::channel(false);
        let worker = tokio::spawn(ticker(Duration::from_millis(10), rx));
        sleep(Duration::from_millis(35)).await;
        drop(tx);
        assert_eq!(worker.await.unwrap(), 3);
    }

    #[tokio::test]
    async fn try_enqueue_sheds_when_full() {
        let (tx, mut rx) = mpsc::channel(2);
        assert_eq!(try_enqueue_all(&tx, vec![1, 2, 3, 4]), vec![3, 4]);
        assert_eq!(rx.recv().await, Some(1));
        assert_eq!(try_enqueue_all(&tx, vec![5, 6]), vec![6]);
    }

    #[tokio::test]
    async fn try_enqueue_nothing_to_send() {
        let (tx, _rx) = mpsc::channel(1);
        assert!(try_enqueue_all(&tx, Vec::new()).is_empty());
    }

    #[tokio::test]
    async fn try_enqueue_closed_rejects_all() {
        let (tx, rx) = mpsc::channel(8);
        drop(rx);
        assert_eq!(try_enqueue_all(&tx, vec![1, 2]), vec![1, 2]);
    }

    #[tokio::test]
    async fn merge_collects_both() {
        let (ta, ra) = mpsc::channel(4);
        let (tb, rb) = mpsc::channel(4);
        tokio::spawn(async move {
            for i in 0..50 {
                ta.send(i).await.unwrap();
            }
        });
        tokio::spawn(async move {
            for i in 100..130 {
                tb.send(i).await.unwrap();
            }
        });
        let mut out = merge(ra, rb).await;
        out.sort_unstable();
        let expected: Vec<i32> = (0..50).chain(100..130).collect();
        assert_eq!(out, expected);
    }

    #[tokio::test]
    async fn merge_both_closed_at_start() {
        let (ta, ra) = mpsc::channel::<i32>(1);
        let (tb, rb) = mpsc::channel::<i32>(1);
        drop(ta);
        drop(tb);
        assert!(merge(ra, rb).await.is_empty());
    }

    #[tokio::test]
    async fn merge_one_side_closed_early() {
        let (ta, ra) = mpsc::channel(4);
        let (tb, rb) = mpsc::channel::<i32>(4);
        drop(tb);
        tokio::spawn(async move {
            sleep(Duration::from_millis(20)).await;
            ta.send(7).await.unwrap();
        });
        assert_eq!(merge(ra, rb).await, vec![7]);
    }
}
