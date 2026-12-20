# Week 4 challenges

**What you will learn**

- Apply concurrency patterns to open-ended problems without starter code.
- Make design trade-offs and defend them in writing, as you would in a staff-level review.
- Practise the async and concurrency problems that appear in senior Rust interviews.

Pick at least one from challenges 1, 2, 4, and 7 (two if you have time). The ones marked **Stretch** are extra: do them if you have time, or return to them before interviews. Write each in a scratch crate (`cargo new --lib w4-challenges`). Write tests first. Add a short `DESIGN.md` per challenge: the approach, the alternatives you rejected, and the failure modes.

## 1. Concurrent LRU with TTL ★★☆

Extend your `LruCache` into `TtlCache<K, V>` that is `Send + Sync` and shared via `Arc`.

- Each entry expires `ttl` after insertion. Expired entries are invisible to `get`.
- Use sharding: N shards, each a `Mutex<LruCache>`.
- Take the clock as an input (`now: Instant`) or behind a `trait Clock`, so tests are deterministic.
- Add a `get_or_insert_with(key, f)` where `f` is expensive. Two threads asking for the same missing key must call `f` **once** ("single-flight"). Hint: a per-key `Arc<OnceLock<V>>` placeholder.

Write a benchmark-style test (8 threads × 100 000 operations) and compare 1, 4, and 16 shards with `Instant`.

## 2. Async rate limiter middleware ★★☆

Build `RateLimiter` for async code: `async fn acquire(&self, key: &str)` waits until the key has a token, instead of rejecting.

- Token bucket per key, in a `Mutex<HashMap<String, Bucket>>`.
- Compute how long until the next token and `tokio::time::sleep` for that long — never hold the lock across the sleep.
- Evict idle buckets so memory stays bounded.
- Test with `start_paused = true`: 10 calls on a 2-per-second bucket with capacity 2 complete in exactly 4 seconds.

Then write one paragraph: how would you make this work across 10 service instances? What happens when your shared store is down?

## 3. A lock-free stack (Treiber stack) — read-only exercise ★★★ (Stretch)

Read the Treiber stack in *Rust Atomics and Locks* or the `crossbeam-epoch` docs. Do not write `unsafe` yet (week 6). Instead, answer in writing:

- What is the ABA problem, and how does epoch-based reclamation avoid it?
- Why can't you free a popped node immediately?
- Which memory orderings does `push` need, and why?

Bring your answers to week 6, where you implement it.

## 4. Dining philosophers, three ways ★★☆

Five philosophers, five forks (`Mutex<()>`), each eats 1000 times.

1. Naive (left then right): show it deadlocks (use a timeout to detect it).
2. Lock ordering: always pick up the lower-numbered fork first.
3. An arbiter: at most 4 philosophers may try to eat at once. `std` has no semaphore, so build a small one from `Mutex<usize>` + `Condvar` (like your `CountDownLatch`). Alternative: run the philosophers as tokio tasks with `tokio::sync::Mutex` forks and a `tokio::sync::Semaphore` with 4 permits.

Measure throughput and fairness (how many meals each philosopher gets in a fixed time). Which Coffman condition does each solution break?

## 5. Parallel event replay ★★★ (Stretch)

You have 1 000 000 Liftlog events in memory (`Vec<RecordedEvent>`) across 50 000 `session-*` streams. Rebuild a "personal records per athlete" read model as fast as possible.

- Version 1: sequential fold.
- Version 2: `rayon`. Partition by stream (events of one stream must stay in order), fold each partition, merge.
- Version 3: tokio with N projection tasks, each owning a partition, fed by a router over bounded channels (hash the stream name).

Explain why partitioning by stream preserves correctness, and when partitioning by athlete instead would break it.

## 6. Hedged requests with a budget ★★☆ (Stretch)

Extend `async_basics::hedged`:

- Hedge only if the request has not finished by the observed p95 latency (track a rolling window of the last 1000 latencies).
- Limit hedges to 5% of requests (a token bucket!) so a slow backend is not hit with 2× load exactly when it struggles.
- Return which attempt won, for metrics.

## 7. Interview kata: bounded `mpsc` from scratch ★★★

Implement an async bounded channel without `tokio::sync`: `Sender::send(&self, T).await`, `Receiver::recv(&mut self).await`, close-on-drop for both sides.

- State: `Mutex<Inner { queue: VecDeque<T>, senders: usize, receiver_alive: bool, recv_waker: Option<Waker>, send_wakers: VecDeque<Waker> }>`.
- Write the `Future` impls for the send and receive futures by hand. Name them `SendFut` and `RecvFut`: a type named `Send` would clash with the `Send` trait.
- Test: the cancellation case. A `send` future dropped while waiting must not leave a stale waker that swallows a wake-up meant for another sender.

This is a common "staff" interview prompt. Practise explaining it aloud in 10 minutes.

## 8. Design kata: projection rebuild without downtime ★★☆ (no code, Stretch)

Liftlog's personal-records projection has a bug. You fixed the code; now the read model must be rebuilt from `$all` (50 million events, about 2 hours). The API must keep serving reads.

Write one page: blue/green read models, a new checkpoint, how to switch over, how to handle events written during the rebuild, and how to roll back. Compare with rebuilding in place.
