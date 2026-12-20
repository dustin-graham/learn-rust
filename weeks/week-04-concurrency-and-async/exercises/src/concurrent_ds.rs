//! Fundamentals: an LRU cache, a sharded concurrent map, rate limiters,
//! a blocking bounded queue, and a worker pool.
//!
//! Lesson: `fundamentals.md`.
#![allow(unused_variables, unused_imports, dead_code)]

use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use crossbeam::channel;

/// Exercise 1 — An LRU cache with O(1) `get` and `put`.
///
/// - `get` returns the value and marks the key as most recently used.
/// - `peek` returns the value and does **not** change recency.
/// - `put` inserts or updates. The key becomes most recently used. If the
///   cache is over capacity after an insert, evict the least recently used
///   entry and return it as `Some((key, value))`. Updating an existing key
///   never evicts and returns `None`.
/// - `new(0)` panics.
///
/// Target: O(1) average for `get`, `peek`, and `put`. A `VecDeque` scan is
/// O(n) — not good enough. See `fundamentals.md` for the index-linked-list
/// design. Replace the placeholder field with your own fields.
///
/// Difficulty: ★★★
pub struct LruCache<K, V> {
    capacity: usize,
    _todo: PhantomData<(K, V)>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!()
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        todo!()
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        todo!()
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Exercise 2 — A sharded concurrent map.
///
/// Keep `n` shards. Each shard is a `RwLock<HashMap<K, V>>`. Pick the shard
/// from the key's hash (`std::hash::DefaultHasher` is fine). Two writers to
/// different shards never wait for each other.
///
/// - `new(0)` panics.
/// - `insert` returns the old value, like `HashMap::insert`.
/// - `get` returns a clone of the value.
/// - `len` sums all shards.
///
/// Difficulty: ★★☆
pub struct ShardedMap<K, V> {
    shards: Vec<RwLock<HashMap<K, V>>>,
}

impl<K: Eq + Hash, V: Clone> ShardedMap<K, V> {
    pub fn new(n: usize) -> Self {
        todo!()
    }

    pub fn insert(&self, key: K, value: V) -> Option<V> {
        todo!()
    }

    pub fn get(&self, key: &K) -> Option<V> {
        todo!()
    }

    pub fn remove(&self, key: &K) -> Option<V> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Exercise 3 — A token-bucket rate limiter.
///
/// The bucket holds at most `capacity` tokens and starts full. It gains
/// `refill_per_sec` tokens per second, continuously (fractions count).
/// `try_acquire(n, now)` takes `n` tokens if there are at least `n`, and returns
/// `true`. Otherwise it takes nothing and returns `false`.
///
/// Time is passed in as `now` so tests are deterministic. A `now` earlier than
/// the last call counts as no time passing.
///
/// Difficulty: ★★☆
pub struct TokenBucket {
    capacity: f64,
    refill_per_sec: f64,
    tokens: f64,
    last: Instant,
}

impl TokenBucket {
    pub fn new(capacity: u32, refill_per_sec: f64, now: Instant) -> Self {
        todo!()
    }

    pub fn try_acquire(&mut self, n: u32, now: Instant) -> bool {
        todo!()
    }

    /// Whole tokens available at `now` (rounded down).
    pub fn available(&mut self, now: Instant) -> u32 {
        todo!()
    }
}

/// Exercise 4 — A sliding-window-log rate limiter.
///
/// Allow at most `max` requests in any window of length `window`. A request
/// allowed at time `t` counts while `now - t < window`. Rejected requests are
/// not recorded.
///
/// Target: amortised O(1) per call (use a `VecDeque<Instant>`).
///
/// Difficulty: ★★☆
pub struct SlidingWindowLimiter {
    // TODO: your fields
}

impl SlidingWindowLimiter {
    pub fn new(max: usize, window: Duration) -> Self {
        todo!()
    }

    pub fn allow(&mut self, now: Instant) -> bool {
        todo!()
    }
}

/// Exercise 5 — A blocking bounded queue (producer/consumer).
///
/// - `push` blocks while the queue is full.
/// - `pop` blocks while the queue is empty.
/// - `try_push` never blocks. It returns `Err(item)` when full.
/// - `pop_timeout` waits at most `timeout` and returns `None` if still empty.
/// - `new(0)` panics.
///
/// Use one `Mutex<VecDeque<T>>` and two `Condvar`s (`not_full`, `not_empty`).
///
/// Difficulty: ★★★
pub struct BoundedQueue<T> {
    // TODO: your fields
    _todo: PhantomData<T>,
}

impl<T> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        todo!()
    }

    pub fn push(&self, item: T) {
        todo!()
    }

    pub fn try_push(&self, item: T) -> Result<(), T> {
        todo!()
    }

    pub fn pop(&self) -> T {
        todo!()
    }

    pub fn pop_timeout(&self, timeout: Duration) -> Option<T> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Exercise 6 — A worker pool with `crossbeam` channels.
///
/// Run `f` on every input using `workers` threads (treat `0` as `1`). Return
/// the results in **input** order.
///
/// Use `crossbeam::channel` (multi-producer, multi-consumer) to hand out
/// `(index, input)` jobs and to collect `(index, result)` pairs. Use
/// `std::thread::scope` so `f` can be borrowed.
///
/// Difficulty: ★★☆
pub fn run_pool<T, R, F>(inputs: Vec<T>, workers: usize, f: F) -> Vec<R>
where
    T: Send,
    R: Send,
    F: Fn(T) -> R + Sync,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread;

    #[test]
    fn lru_get_and_put() {
        let mut c = LruCache::new(2);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.put("b", 2), None);
        assert_eq!(c.get(&"a"), Some(&1));
        assert_eq!(c.put("c", 3), Some(("b", 2)));
        assert_eq!(c.get(&"b"), None);
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn lru_update_refreshes_without_evicting() {
        let mut c = LruCache::new(2);
        c.put(1, "one");
        c.put(2, "two");
        assert_eq!(c.put(1, "uno"), None);
        assert_eq!(c.put(3, "three"), Some((2, "two")));
        assert_eq!(c.get(&1), Some(&"uno"));
    }

    #[test]
    fn lru_peek_does_not_refresh() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.peek(&1), Some(&10));
        assert_eq!(c.put(3, 30), Some((1, 10)));
    }

    #[test]
    fn lru_capacity_one() {
        let mut c = LruCache::new(1);
        assert!(c.is_empty());
        c.put('x', 1);
        assert_eq!(c.put('y', 2), Some(('x', 1)));
        assert_eq!(c.len(), 1);
    }

    #[test]
    #[should_panic]
    fn lru_zero_capacity_panics() {
        let _c: LruCache<u8, u8> = LruCache::new(0);
    }

    #[test]
    fn lru_many_operations() {
        let mut c = LruCache::new(100);
        for i in 0..10_000u32 {
            c.put(i, i * 2);
            if i >= 1 {
                // keep key 0 hot
                assert_eq!(c.get(&0), Some(&0));
            }
        }
        assert_eq!(c.len(), 100);
        assert_eq!(c.get(&9_999), Some(&19_998));
        assert_eq!(c.get(&9_900), None);
    }

    #[test]
    fn sharded_basic() {
        let m = ShardedMap::new(4);
        assert!(m.is_empty());
        assert_eq!(m.insert("squat", 1), None);
        assert_eq!(m.insert("squat", 2), Some(1));
        assert_eq!(m.get(&"squat"), Some(2));
        assert_eq!(m.remove(&"squat"), Some(2));
        assert_eq!(m.get(&"squat"), None);
    }

    #[test]
    fn sharded_concurrent_inserts() {
        let m = ShardedMap::new(8);
        thread::scope(|s| {
            for t in 0..8u32 {
                let m = &m;
                s.spawn(move || {
                    for i in 0..1000u32 {
                        m.insert(t * 1000 + i, i);
                    }
                });
            }
        });
        assert_eq!(m.len(), 8000);
        assert_eq!(m.get(&7999), Some(999));
    }

    #[test]
    #[should_panic]
    fn sharded_zero_panics() {
        let _m: ShardedMap<u8, u8> = ShardedMap::new(0);
    }

    #[test]
    fn bucket_starts_full_and_drains() {
        let t0 = Instant::now();
        let mut b = TokenBucket::new(3, 1.0, t0);
        assert!(b.try_acquire(2, t0));
        assert!(b.try_acquire(1, t0));
        assert!(!b.try_acquire(1, t0));
    }

    #[test]
    fn bucket_refills_over_time() {
        let t0 = Instant::now();
        let mut b = TokenBucket::new(10, 2.0, t0);
        assert!(b.try_acquire(10, t0));
        assert_eq!(b.available(t0 + Duration::from_millis(500)), 1);
        assert_eq!(b.available(t0 + Duration::from_millis(1750)), 3);
        assert!(b.try_acquire(3, t0 + Duration::from_millis(1750)));
        assert!(!b.try_acquire(1, t0 + Duration::from_millis(1750)));
    }

    #[test]
    fn bucket_never_exceeds_capacity() {
        let t0 = Instant::now();
        let mut b = TokenBucket::new(5, 100.0, t0);
        assert_eq!(b.available(t0 + Duration::from_secs(60)), 5);
        assert!(!b.try_acquire(6, t0 + Duration::from_secs(60)));
    }

    #[test]
    fn bucket_failed_acquire_takes_nothing() {
        let t0 = Instant::now();
        let mut b = TokenBucket::new(4, 1.0, t0);
        assert!(!b.try_acquire(5, t0));
        assert!(b.try_acquire(4, t0));
    }

    #[test]
    fn sliding_window_limits() {
        let t0 = Instant::now();
        let mut l = SlidingWindowLimiter::new(2, Duration::from_secs(1));
        assert!(l.allow(t0));
        assert!(l.allow(t0 + Duration::from_millis(100)));
        assert!(!l.allow(t0 + Duration::from_millis(900)));
        // t0 expires at exactly t0 + 1s.
        assert!(l.allow(t0 + Duration::from_secs(1)));
        assert!(!l.allow(t0 + Duration::from_millis(1050)));
        assert!(l.allow(t0 + Duration::from_millis(1100)));
    }

    #[test]
    fn sliding_window_rejections_are_not_recorded() {
        let t0 = Instant::now();
        let mut l = SlidingWindowLimiter::new(1, Duration::from_secs(1));
        assert!(l.allow(t0));
        for ms in [100, 200, 900] {
            assert!(!l.allow(t0 + Duration::from_millis(ms)));
        }
        assert!(l.allow(t0 + Duration::from_millis(1000)));
    }

    #[test]
    fn sliding_window_long_idle_allows_full_burst() {
        let t0 = Instant::now();
        let mut l = SlidingWindowLimiter::new(3, Duration::from_millis(500));
        for _ in 0..3 {
            assert!(l.allow(t0));
        }
        assert!(!l.allow(t0));
        let later = t0 + Duration::from_secs(60);
        for _ in 0..3 {
            assert!(l.allow(later));
        }
        assert!(!l.allow(later));
    }

    #[test]
    fn queue_fifo_and_try_push() {
        let q = BoundedQueue::new(2);
        assert_eq!(q.try_push(1), Ok(()));
        assert_eq!(q.try_push(2), Ok(()));
        assert_eq!(q.try_push(3), Err(3));
        assert_eq!(q.len(), 2);
        assert_eq!(q.pop(), 1);
        assert_eq!(q.pop(), 2);
        assert!(q.is_empty());
    }

    #[test]
    fn queue_pop_timeout_on_empty() {
        let q: BoundedQueue<u8> = BoundedQueue::new(1);
        let start = Instant::now();
        assert_eq!(q.pop_timeout(Duration::from_millis(30)), None);
        assert!(start.elapsed() >= Duration::from_millis(30));
    }

    #[test]
    fn queue_push_blocks_until_space() {
        let q = Arc::new(BoundedQueue::new(1));
        q.push(1);
        let q2 = Arc::clone(&q);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            q2.push(2); // blocks until the main thread pops
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err());
        assert_eq!(q.pop(), 1);
        rx.recv_timeout(Duration::from_secs(5))
            .expect("push never unblocked");
        assert_eq!(q.pop(), 2);
    }

    #[test]
    fn queue_many_producers_and_consumers() {
        let q = BoundedQueue::new(4);
        let total: u64 = thread::scope(|s| {
            for p in 0..4u64 {
                let q = &q;
                s.spawn(move || {
                    for i in 0..1000u64 {
                        q.push(p * 1000 + i);
                    }
                });
            }
            let consumers: Vec<_> = (0..4)
                .map(|_| s.spawn(|| (0..1000).map(|_| q.pop()).sum::<u64>()))
                .collect();
            consumers.into_iter().map(|c| c.join().unwrap()).sum()
        });
        assert_eq!(total, (0..4000).sum());
    }

    #[test]
    #[should_panic]
    fn queue_zero_capacity_panics() {
        let _q: BoundedQueue<u8> = BoundedQueue::new(0);
    }

    #[test]
    fn pool_keeps_input_order() {
        let out = run_pool((1..=100).collect(), 4, |x: u64| x * x);
        assert_eq!(out, (1..=100).map(|x| x * x).collect::<Vec<u64>>());
    }

    #[test]
    fn pool_empty_and_zero_workers() {
        let empty: Vec<u8> = run_pool(Vec::<u8>::new(), 3, |x| x);
        assert!(empty.is_empty());
        assert_eq!(run_pool(vec![1, 2], 0, |x: i32| x + 1), vec![2, 3]);
    }

    #[test]
    fn pool_runs_jobs_in_parallel() {
        // Each job waits until a second job is running at the same time (or a
        // 5-second deadline passes). A pool that runs one job at a time never
        // reaches 2. No sleeps, so a slow machine cannot make this test fail.
        let in_flight = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let deadline = Instant::now() + Duration::from_secs(5);
        let ids = Mutex::new(HashSet::new());
        let out = run_pool((0..16).collect(), 4, |x: u32| {
            ids.lock().unwrap().insert(thread::current().id());
            let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            while peak.load(Ordering::SeqCst) < 2 && Instant::now() < deadline {
                peak.fetch_max(in_flight.load(Ordering::SeqCst), Ordering::SeqCst);
                thread::yield_now();
            }
            in_flight.fetch_sub(1, Ordering::SeqCst);
            x
        });
        assert_eq!(out, (0..16).collect::<Vec<u32>>());
        assert!(peak.load(Ordering::SeqCst) >= 2, "jobs never overlapped");
        assert!(ids.lock().unwrap().len() > 1);
    }
}
