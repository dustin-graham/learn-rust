//! Shared state: atomics, `Mutex` + `Condvar`, `RwLock`, and lock ordering.
//!
//! Lessons: `03-shared-state-and-channels.md`, `04-atomics-and-memory-ordering.md`.
//! Fundamentals: deadlocks and lock ordering.
#![allow(unused_variables, dead_code)]

use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

/// Exercise 1 — A lock-free counter.
///
/// Store the count in an `AtomicU64`.
///
/// - `increment` adds 1 and returns the **previous** value.
/// - `add(n)` adds `n` and returns the previous value.
/// - `get` returns the current value.
///
/// Pick the weakest memory ordering that is correct. Write one comment that
/// says why it is enough. (Nothing else is published through this counter.)
///
/// Difficulty: ★☆☆
#[derive(Debug, Default)]
pub struct AtomicCounter {
    value: AtomicU64,
}

impl AtomicCounter {
    pub fn new(start: u64) -> Self {
        todo!()
    }

    pub fn increment(&self) -> u64 {
        todo!()
    }

    pub fn add(&self, n: u64) -> u64 {
        todo!()
    }

    pub fn get(&self) -> u64 {
        todo!()
    }
}

/// Exercise 2 — A high-water mark with a compare-and-swap loop.
///
/// `observe(v)` records `v`. It returns `true` only if `v` is strictly greater
/// than every value seen before (so the first observation of `0` returns
/// `false`, because the mark starts at `0`). `max()` returns the current mark.
///
/// Use `compare_exchange_weak` in a loop. Do **not** use `fetch_max`: the goal
/// is to learn the CAS loop that `fetch_max` hides.
///
/// Difficulty: ★★☆
#[derive(Debug, Default)]
pub struct HighWaterMark {
    value: AtomicU64,
}

impl HighWaterMark {
    pub fn observe(&self, v: u64) -> bool {
        todo!()
    }

    pub fn max(&self) -> u64 {
        todo!()
    }
}

/// Exercise 3 — A countdown latch with `Mutex` + `Condvar`.
///
/// `new(n)` creates a latch that opens after `n` calls to `count_down`.
/// `wait` blocks until the count reaches zero. `wait_timeout` waits at most
/// `timeout` and returns `true` if the latch opened. Extra `count_down` calls
/// after zero do nothing.
///
/// Remember: condition variables can wake up spuriously. Check the condition
/// in a loop (or use `Condvar::wait_while`).
///
/// Add the fields you need.
///
/// Difficulty: ★★☆
pub struct CountDownLatch {
    // TODO: your fields, for example a Mutex<usize> and a Condvar.
}

impl CountDownLatch {
    pub fn new(count: usize) -> Self {
        todo!()
    }

    pub fn count_down(&self) {
        todo!()
    }

    pub fn wait(&self) {
        todo!()
    }

    pub fn wait_timeout(&self, timeout: Duration) -> bool {
        todo!()
    }
}

/// Errors from [`Bank::transfer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    SameAccount,
    NoSuchAccount(usize),
    InsufficientFunds { available: i64, requested: i64 },
}

/// A bank with one `Mutex` per account. `new`, `balance`, and `total` are done.
pub struct Bank {
    accounts: Vec<Mutex<i64>>,
}

impl Bank {
    pub fn new(balances: &[i64]) -> Self {
        Self {
            accounts: balances.iter().map(|b| Mutex::new(*b)).collect(),
        }
    }

    pub fn balance(&self, id: usize) -> i64 {
        *self.accounts[id].lock().unwrap()
    }

    pub fn total(&self) -> i64 {
        self.accounts.iter().map(|a| *a.lock().unwrap()).sum()
    }

    /// Exercise 4 — Transfer without deadlocks.
    ///
    /// Move `amount` from account `from` to account `to`. Hold **both** locks
    /// while you check and move the money, so no one sees a half-done transfer.
    ///
    /// Two threads that transfer A→B and B→A at the same time must not
    /// deadlock. Use a global lock order: always lock the lower index first.
    ///
    /// Errors, checked in this order: `SameAccount`, `NoSuchAccount(id)` (check
    /// `from` before `to`), `InsufficientFunds`.
    ///
    /// Difficulty: ★★☆
    pub fn transfer(&self, from: usize, to: usize, amount: i64) -> Result<(), TransferError> {
        todo!()
    }
}

/// Exercise 5 — Read-mostly configuration with `RwLock<Arc<T>>`.
///
/// `load` returns the current value as an `Arc<T>`. Readers hold the read lock
/// only long enough to clone the `Arc`. `store` replaces the value. `update`
/// computes a new value from the old one; two concurrent `update`s must not
/// lose a change (hold the write lock for the whole read-compute-write).
///
/// Difficulty: ★☆☆
pub struct ConfigCell<T> {
    current: RwLock<Arc<T>>,
}

impl<T> ConfigCell<T> {
    pub fn new(value: T) -> Self {
        todo!()
    }

    pub fn load(&self) -> Arc<T> {
        todo!()
    }

    pub fn store(&self, value: T) {
        todo!()
    }

    pub fn update(&self, f: impl FnOnce(&T) -> T) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Instant;

    #[test]
    fn counter_returns_previous() {
        let c = AtomicCounter::new(5);
        assert_eq!(c.increment(), 5);
        assert_eq!(c.add(10), 6);
        assert_eq!(c.get(), 16);
    }

    #[test]
    fn counter_is_correct_across_threads() {
        let c = AtomicCounter::new(0);
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..10_000 {
                        c.increment();
                    }
                });
            }
        });
        assert_eq!(c.get(), 80_000);
    }

    #[test]
    fn counter_previous_values_are_unique() {
        let c = AtomicCounter::new(0);
        let mut seen: Vec<u64> = thread::scope(|s| {
            let handles: Vec<_> = (0..4)
                .map(|_| s.spawn(|| (0..1000).map(|_| c.increment()).collect::<Vec<_>>()))
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        seen.sort_unstable();
        assert_eq!(seen, (0..4000).collect::<Vec<_>>());
    }

    #[test]
    fn high_water_mark_sequential() {
        let h = HighWaterMark::default();
        assert!(!h.observe(0));
        assert!(h.observe(3));
        assert!(!h.observe(3));
        assert!(!h.observe(1));
        assert!(h.observe(9));
        assert_eq!(h.max(), 9);
    }

    #[test]
    fn high_water_mark_starts_at_zero_and_handles_max() {
        let h = HighWaterMark::default();
        assert_eq!(h.max(), 0);
        assert!(h.observe(u64::MAX));
        assert!(!h.observe(u64::MAX));
        assert!(!h.observe(5));
        assert_eq!(h.max(), u64::MAX);
    }

    #[test]
    fn high_water_mark_concurrent() {
        let h = HighWaterMark::default();
        let wins: usize = thread::scope(|s| {
            let handles: Vec<_> = (0..8u64)
                .map(|t| {
                    let h = &h;
                    s.spawn(move || (0..1000u64).filter(|i| h.observe(i * 8 + t)).count())
                })
                .collect();
            handles.into_iter().map(|j| j.join().unwrap()).sum()
        });
        assert_eq!(h.max(), 7999);
        assert!(wins >= 1);
    }

    #[test]
    fn latch_opens_after_count_downs() {
        let latch = Arc::new(CountDownLatch::new(3));
        for _ in 0..3 {
            let l = Arc::clone(&latch);
            thread::spawn(move || l.count_down());
        }
        let (tx, rx) = mpsc::channel();
        let l = Arc::clone(&latch);
        thread::spawn(move || {
            l.wait();
            tx.send(()).unwrap();
        });
        rx.recv_timeout(Duration::from_secs(5))
            .expect("latch did not open");
    }

    #[test]
    fn latch_zero_is_open() {
        let latch = CountDownLatch::new(0);
        latch.wait();
        assert!(latch.wait_timeout(Duration::from_millis(1)));
    }

    #[test]
    fn latch_times_out_when_not_open() {
        let latch = CountDownLatch::new(2);
        latch.count_down();
        let start = Instant::now();
        assert!(!latch.wait_timeout(Duration::from_millis(50)));
        assert!(start.elapsed() >= Duration::from_millis(50));
    }

    #[test]
    fn latch_extra_count_downs_are_ignored() {
        let latch = CountDownLatch::new(1);
        latch.count_down();
        latch.count_down();
        assert!(latch.wait_timeout(Duration::from_millis(1)));
    }

    #[test]
    fn transfer_moves_money() {
        let bank = Bank::new(&[100, 0]);
        assert_eq!(bank.transfer(0, 1, 40), Ok(()));
        assert_eq!(bank.balance(0), 60);
        assert_eq!(bank.balance(1), 40);
    }

    #[test]
    fn transfer_errors() {
        let bank = Bank::new(&[10, 0]);
        assert_eq!(bank.transfer(1, 1, 5), Err(TransferError::SameAccount));
        assert_eq!(bank.transfer(7, 1, 5), Err(TransferError::NoSuchAccount(7)));
        assert_eq!(bank.transfer(0, 9, 5), Err(TransferError::NoSuchAccount(9)));
        assert_eq!(
            bank.transfer(0, 1, 11),
            Err(TransferError::InsufficientFunds {
                available: 10,
                requested: 11
            })
        );
        assert_eq!(bank.total(), 10);
    }

    #[test]
    fn opposite_transfers_do_not_deadlock() {
        let bank = Arc::new(Bank::new(&[1_000_000, 1_000_000, 1_000_000]));
        let (tx, rx) = mpsc::channel();
        for t in 0..6 {
            let bank = Arc::clone(&bank);
            let tx = tx.clone();
            thread::spawn(move || {
                let (a, b) = [(0, 1), (1, 0), (1, 2), (2, 1), (2, 0), (0, 2)][t];
                for _ in 0..20_000 {
                    bank.transfer(a, b, 1).unwrap();
                }
                tx.send(()).unwrap();
            });
        }
        for _ in 0..6 {
            rx.recv_timeout(Duration::from_secs(20))
                .expect("deadlock: a transfer thread never finished");
        }
        assert_eq!(bank.total(), 3_000_000);
    }

    #[test]
    fn config_load_and_store() {
        let cell = ConfigCell::new(String::from("v1"));
        let old = cell.load();
        cell.store(String::from("v2"));
        assert_eq!(*old, "v1");
        assert_eq!(*cell.load(), "v2");
    }

    #[test]
    fn config_update_sees_latest_value() {
        let cell = ConfigCell::new(vec![1]);
        cell.update(|v| {
            let mut next = v.clone();
            next.push(2);
            next
        });
        cell.store(vec![10]);
        cell.update(|v| v.iter().map(|x| x * 3).collect());
        assert_eq!(*cell.load(), vec![30]);
    }

    #[test]
    fn config_concurrent_updates_are_not_lost() {
        let cell = ConfigCell::new(0u64);
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..1000 {
                        cell.update(|v| v + 1);
                    }
                });
            }
        });
        assert_eq!(*cell.load(), 8000);
    }
}
