# Week 4 exercises — `week04`

**What you will learn**

- Write threaded code that the compiler proves free of data races.
- Build lock-based and lock-free shared state, and avoid deadlocks.
- Write async code with tokio: tasks, channels, `select!`, timeouts, and streams.
- Implement the core of an event store: optimistic concurrency, idempotency, catch-up subscriptions, and a retrying command handler.

40 exercises in 8 modules. Each stub has a doc comment with the task, examples, and difficulty. The tests define "done".

## How to run

```bash
cargo test -p week04 threads            # one module
cargo test -p week04 event_store::tests::catch_up   # one group of tests
cargo test -p week04                    # everything (most will panic at todo!() until you start)
```

From inside this folder you can drop `-p week04`. Many async tests use `#[tokio::test(start_paused = true)]`: time is virtual, so a 60-second sleep finishes instantly and `Instant::elapsed()` is exact.

Rules: type every line by hand. Do not change the tests. If a test seems wrong, re-read the doc comment first; the edge cases are deliberate.

## Suggested order

Follow the week's schedule in `../README.md`. Inside a module, go top to bottom.

| # | Module | Exercise | Difficulty | Lesson |
|---|---|---|---|---|
| 1 | `threads` | `parallel_sum` | ★☆☆ | 01 |
| 2 | `threads` | `char_counts_on_threads` | ★☆☆ | 01 |
| 3 | `threads` | `shared_counter` | ★☆☆ | 03 |
| 4 | `threads` | `pipeline` | ★★☆ | 03 |
| 5 | `threads` | `parallel_word_freq` | ★★☆ | 01, 05 |
| 6 | `sync` | `AtomicCounter` | ★☆☆ | 04 |
| 7 | `sync` | `HighWaterMark` | ★★☆ | 04 |
| 8 | `sync` | `CountDownLatch` | ★★☆ | 03 |
| 9 | `sync` | `Bank::transfer` | ★★☆ | fundamentals §5 |
| 10 | `sync` | `ConfigCell` | ★☆☆ | 03 |
| 11 | `parallel` | `par_word_count` | ★★☆ | 05 |
| 12 | `parallel` | `best_e1rm` | ★★☆ | 05 |
| 13 | `parallel` | `par_sort_by_volume` | ★☆☆ | 05 |
| 14 | `concurrent_ds` | `LruCache` | ★★★ | fundamentals §1 |
| 15 | `concurrent_ds` | `ShardedMap` | ★★☆ | fundamentals §2 |
| 16 | `concurrent_ds` | `TokenBucket` | ★★☆ | fundamentals §3 |
| 17 | `concurrent_ds` | `SlidingWindowLimiter` | ★★☆ | fundamentals §3 |
| 18 | `concurrent_ds` | `BoundedQueue` | ★★★ | fundamentals §4 |
| 19 | `concurrent_ds` | `run_pool` | ★★☆ | fundamentals §4 |
| 20 | `async_basics` | `fetch_all` | ★☆☆ | 06 |
| 21 | `async_basics` | `with_timeout` | ★☆☆ | 07 |
| 22 | `async_basics` | `retry_with_backoff` | ★★☆ | 07 |
| 23 | `async_basics` | `sum_of_squares_blocking` | ★☆☆ | 07 |
| 24 | `async_basics` | `Countdown` (a hand-written `Future`) | ★★☆ | 06 |
| 25 | `async_basics` | `hedged` | ★★★ | 08 |
| 26 | `channels` | `spawn_counter` actor | ★★☆ | 08 |
| 27 | `channels` | `fan_out` | ★☆☆ | 08 |
| 28 | `channels` | `ticker` | ★★☆ | 08 |
| 29 | `channels` | `try_enqueue_all` | ★☆☆ | 08 |
| 30 | `channels` | `merge` | ★★☆ | 08 |
| 31 | `streams` | `Ticks` (a hand-written `Stream`) | ★★☆ | 09 |
| 32 | `streams` | `running_totals` | ★☆☆ | 09 |
| 33 | `streams` | `fetch_with_limit` | ★★☆ | 09 |
| 34 | `event_store` | `satisfies` | ★☆☆ | 10 |
| 35 | `event_store` | `Metadata::for_command` / `caused_by` | ★☆☆ | 10 |
| 36 | `event_store` | `append`, `read_stream`, `read_all` | ★★☆ | 10 |
| 37 | `event_store` | idempotent `append` | ★★☆ | 10 |
| 38 | `event_store` | `subscribe_all` (catch-up), **Stretch** | ★★★ | 08, 10 |
| 39 | `event_store` | `run_projection` | ★★☆ | 08, 10 |
| 40 | `event_store` | `execute` (load–decide–append–retry) | ★★★ | 10 |

The `event_store` module is a rehearsal for the capstone. It has the same semantics as KurrentDB, without a server.

## Hints

Try for at least 20 minutes before you open a hint.

### `threads`

<details><summary>Hint — parallel_sum</summary>

`data.chunks(size)` with `size = data.len().div_ceil(n)` gives at most `n` chunks. Handle an empty slice first: `chunks(0)` panics. Inside `thread::scope(|s| ...)`, collect the `ScopedJoinHandle`s into a `Vec` **before** joining any of them; joining inside the same iterator chain runs the threads one at a time.
</details>

<details><summary>Hint — char_counts_on_threads</summary>

Spawn every thread first and keep the `JoinHandle`s in a `Vec`. Only then join them. If you join in the same order you spawned, the results come back in input order.
</details>

<details><summary>Hint — shared_counter</summary>

Clone the `Arc` once per thread, before the `move` closure. Join every handle before you read the final value.
</details>

<details><summary>Hint — pipeline</summary>

Two channels: stage 1 → stage 2, stage 2 → main. Each stage's thread owns its `Sender`. When stage 1's loop ends, its sender drops, which ends stage 2's `for n in rx` loop, which drops stage 2's sender, which ends the main thread's loop. Join the threads at the end.
</details>

<details><summary>Hint — parallel_word_freq</summary>

`str::trim_matches(|c: char| c.is_ascii_punctuation())` strips both ends. Each scoped thread returns its own `HashMap`; merge with `*total.entry(k).or_insert(0) += v`. The comment should mention lock contention: a shared map serializes every word on one lock.
</details>

### `sync`

<details><summary>Hint — AtomicCounter</summary>

`fetch_add` returns the previous value. `Ordering::Relaxed` is enough: the counter publishes no other data, and atomicity of the single variable is all you need.
</details>

<details><summary>Hint — HighWaterMark</summary>

Load the current value once, before the loop. Inside the loop, first ask: would `v` raise the mark at all? If not, you are done. When `compare_exchange_weak` fails, its `Err` carries the value another thread wrote. Use it for the next round instead of loading again.
</details>

<details><summary>Hint — CountDownLatch</summary>

Fields: `count: Mutex<usize>`, `cv: Condvar`. `count_down` decrements if above zero and calls `notify_all` when it reaches zero. `wait` uses `cv.wait_while(guard, |c| *c > 0)`. `wait_timeout` uses `wait_timeout_while` and returns whether the count is zero afterwards.
</details>

<details><summary>Hint — Bank::transfer</summary>

Validate first. Then `let (lo, hi) = (from.min(to), from.max(to));` lock `lo`, then `hi`. Now decide which guard is the source. Check the balance while holding both guards. The deadlock test runs six threads in all directions; with ordering it finishes in well under a second.
</details>

<details><summary>Hint — ConfigCell</summary>

`load` only needs to clone the `Arc` while it holds the read guard. For `update`, ask what happens if you read under one lock and write under another: two threads can read the same old value. Hold one write guard for the whole read-compute-write.
</details>

### `parallel`

<details><summary>Hint — par_word_count</summary>

Same shape as `reps_per_exercise` in lesson 05: `fold` with `HashMap::new` as the identity, then `reduce` to merge the partial maps.
</details>

<details><summary>Hint — best_e1rm</summary>

Same fold/reduce shape as word count. In the merge, keep the larger value: `let e = a.entry(k).or_insert(v); if v > *e { *e = v; }`. Filter `reps == 0` first.
</details>

<details><summary>Hint — par_sort_by_volume</summary>

`f64::total_cmp` gives a total order on floats. For descending order, swap which side you compare. Chain the tie-break on `id` with `Ordering::then` (or `then_with`).
</details>

### `concurrent_ds`

<details><summary>Hint — LruCache</summary>

Read fundamentals §1. Fields: `map: HashMap<K, usize>`, `nodes: Vec<Node<K, V>>`, `head`, `tail`, using `usize::MAX` as "none". Write `unlink(i)` and `push_front(i)` first and test them on paper. When full, reuse the tail slot: `std::mem::replace` its key and value, update the map, move it to the front, and return the old pair. `peek` takes `&self`, so it cannot move anything.
</details>

<details><summary>Hint — ShardedMap</summary>

`DefaultHasher::new()`, `key.hash(&mut h)`, `h.finish() as usize % self.shards.len()`. `get` takes a read lock and clones the value out (`.cloned()`).
</details>

<details><summary>Hint — TokenBucket</summary>

Write a private `refill(&mut self, now)`: `let dt = now.saturating_duration_since(self.last).as_secs_f64();` then add `dt * rate`, cap at capacity, and move `last` forward only if `now > last`. Call it at the start of both public methods.
</details>

<details><summary>Hint — SlidingWindowLimiter</summary>

Fields: `max`, `window`, `log: VecDeque<Instant>`. Pop from the front while `now.saturating_duration_since(front) >= window`. Then push and allow if `log.len() < max`.
</details>

<details><summary>Hint — BoundedQueue</summary>

Fields: `queue: Mutex<VecDeque<T>>`, `capacity`, `not_full: Condvar`, `not_empty: Condvar`. `push`: `not_full.wait_while(guard, |q| q.len() >= cap)`, push, `not_empty.notify_one()`. `pop` mirrors it. `pop_timeout` uses `wait_timeout_while` and notifies `not_full` only if it took an item.
</details>

<details><summary>Hint — run_pool</summary>

Create `crossbeam::channel::unbounded()` for jobs and one for results. Send all `(i, input)` jobs, then drop the job sender. In `thread::scope`, spawn `workers.max(1)` threads, each with a clone of the job receiver and result sender, looping `for (i, t) in jobs_rx`. After the scope, drop your own result sender and collect into a `Vec<Option<R>>` by index.
</details>

### `async_basics`

<details><summary>Hint — fetch_all / with_timeout</summary>

`join_all` takes any iterator of futures and returns their outputs in the same order. `tokio::time::timeout` returns `Result<T, Elapsed>`; map the error to `TimedOut`.
</details>

<details><summary>Hint — retry_with_backoff</summary>

Keep an attempt counter that starts at 1. After a failure, return the error if that was the last attempt; otherwise sleep and go again. `Duration` can be multiplied by a `u32`. Do not sleep after the last attempt — the test checks the total time.
</details>

<details><summary>Hint — sum_of_squares_blocking</summary>

`tokio::task::spawn_blocking(move || ...).await.unwrap()`. The closure must own `data`, hence `move`.
</details>

<details><summary>Hint — Countdown</summary>

Write `fn poll(mut self: Pin<&mut Self>, cx: ...)`. Because `Countdown: Unpin`, `self.remaining -= 1` works through the `Pin`. Call `cx.waker().wake_by_ref()` before returning `Poll::Pending`.
</details>

<details><summary>Hint — hedged</summary>

Pin the first future (`tokio::pin!`) so you can poll it by `&mut` in two different `select!`s without dropping it. The first `select!` races it against the hedge timer. Create the second future only if the timer wins.
</details>

### `channels`

<details><summary>Hint — spawn_counter</summary>

The task owns the receiver and a plain `u64`. It loops on `recv().await` until it gets `None`. For `Get`, send the current count back on the `oneshot`, and ignore the error if the caller already gave up. The handle methods just send messages; `get` creates the `oneshot` pair and awaits the receiving half.
</details>

<details><summary>Hint — fan_out</summary>

Call `tx.subscribe()` for each subscriber **before** sending. Each task loops `while let Ok(e) = rx.recv().await`. Drop `tx` after sending so the loops end. `send` returns `Err` when there are zero receivers; ignore it.
</details>

<details><summary>Hint — ticker</summary>

Check `*shutdown.borrow()` first. Then loop `select!` on `sleep(period)` (count a tick) and `shutdown.changed()` (return if it is `Err`, or if the new value is `true`).
</details>

<details><summary>Hint — try_enqueue_all / merge</summary>

`try_enqueue_all`: `try_send` gives the item back inside its error, both when the channel is full and when it is closed. Keep the ones that come back. `merge`: track whether each side is still open, loop while either is, and guard each branch with a `select!` precondition.
</details>

### `streams`

<details><summary>Hint — Ticks</summary>

`fn poll_next(mut self: Pin<&mut Self>, _cx: ...)`. If `next == 0`, return `Poll::Ready(None)`. Otherwise return the current value and decrement. Always ready, so no waker is needed.
</details>

<details><summary>Hint — running_totals / fetch_with_limit</summary>

`StreamExt::scan` takes an initial state and a closure that returns a **future** of `Option<item>`. `futures::future::ready` wraps a plain value; returning `None` would end the stream. For the limit: `stream::iter(ids).map(..)` gives a stream of futures that are not running yet, and `buffer_unordered(n)` runs up to `n` of them. Results arrive in completion order, so sort at the end.
</details>

### `event_store`

<details><summary>Hint — satisfies / Metadata</summary>

`satisfies` is one `match` with an arm per variant; compare against `Option<u64>` directly. For `caused_by`, redraw the C1 → E1 → E2 tree from lesson 10 and read off which id goes where.
</details>

<details><summary>Hint — append / read_stream / read_all</summary>

Keep the global log once, and per stream only the global positions of its events (the arena idea from week 3). The current revision of a stream follows from how many events it has. Do the duplicate check, the concurrency check, and the writes under **one** lock acquisition, or two appends can both pass the check.
</details>

<details><summary>Hint — idempotent append</summary>

Work out the first revision the batch *would* occupy from `expected`. Then compare ids one by one with what is stored from there. A partial match is not a retry.
</details>

<details><summary>Hint — subscribe_all</summary>

The bug to avoid: an event appended between "copy the history" and "start listening" is lost. Find a way to make those two steps happen with nothing in between (the store lock helps). Then the task keeps track of the next position it expects; anything below it is a duplicate, and a gap means you lagged and must read the missing range from the log.
</details>

<details><summary>Hint — run_projection</summary>

`select!` over shutdown and the next event. Decide what each "closed" result means (a dropped shutdown sender counts as shutdown). `biased;` makes shutdown win when both are ready. The checkpoint check is one comparison.
</details>

<details><summary>Hint — execute</summary>

Loop at most `max_attempts` times (at least once). Each round: read the stream, derive the expected revision from the last event you read, call `decide` (a domain error ends the loop at once), build the events with command metadata, and append. Only `WrongExpectedVersion` means "try again". Yielding once (`tokio::task::yield_now`) before a retry lets the winning writer finish.
</details>
