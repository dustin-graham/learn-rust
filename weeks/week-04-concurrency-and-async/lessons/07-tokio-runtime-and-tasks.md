# 07 — The tokio runtime, tasks, and blocking

**What you will learn**

- Configure the tokio runtime with `#[tokio::main]` and the builder.
- Spawn tasks, await `JoinHandle`s, and manage groups with `JoinSet`.
- Explain cooperative scheduling and why blocking a worker is harmful.
- Move blocking and CPU-heavy work to `spawn_blocking`.
- Put deadlines on operations with `tokio::time::timeout`.

## The runtime

Tokio is an executor plus a reactor plus utilities. `#[tokio::main]` builds a runtime and blocks on your `async fn main`.

```rust
#[tokio::main]
async fn main() {
    println!("hello from tokio");
}
```

It expands to roughly this:

```rust
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all() // I/O driver and timers
        .build()
        .expect("failed to build runtime")
        .block_on(async {
            println!("hello from tokio");
        });
}
```

Two flavors:

- **Multi-thread** (default): one worker thread per core. Idle workers steal tasks from busy ones. Spawned futures must be `Send + 'static`, because they may move between workers.
- **Current-thread**: `#[tokio::main(flavor = "current_thread")]`. Everything runs on one thread. Good for tests, CLIs, and embedding. `#[tokio::test]` uses it by default.

The runtime must exist before you use tokio types that need it. Calling `tokio::spawn` or creating a `kurrentdb::Client` outside a runtime panics with `there is no reactor running, must be called from the context of a Tokio 1.x runtime`.

## Tasks

`tokio::spawn` hands a future to the runtime as an independent *task*. It returns a `JoinHandle<T>`.

```rust
use std::time::Duration;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        42
    });

    // The task runs in the background while main continues.
    let answer = handle.await.expect("task panicked");
    println!("{answer}");
}
```

- A task is lightweight: one allocation for the future, no stack of its own.
- `handle.await` returns `Result<T, JoinError>`. `Err` means the task panicked or was aborted. A panic in a task does not crash the runtime.
- Dropping a `JoinHandle` **detaches** the task. It keeps running. This differs from dropping a future, which cancels it.
- `handle.abort()` cancels the task the next time it yields at an `.await`. A task stuck in a loop with no `.await` cannot be aborted. Awaiting an aborted task's handle gives a `JoinError` where `is_cancelled()` is true.

> **Coming from Kotlin:** `tokio::spawn` is `GlobalScope.launch`, not `coroutineScope { launch }`. There is **no structured concurrency by default**. A parent that returns does not cancel or wait for its children. You build that yourself with `JoinSet` and shutdown signals.

> **Coming from Swift:** `tokio::spawn` resembles `Task.detached { }`. `JoinSet` resembles `withTaskGroup`, except a `JoinSet` aborts remaining tasks when it is dropped instead of awaiting them.

### `JoinSet`: a group of tasks

```rust
use tokio::task::JoinSet;

async fn project(stream: String) -> usize {
    stream.len()
}

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for s in ["session-1", "session-22", "workoutplan-7"] {
        set.spawn(project(s.to_string()));
    }

    let mut total = 0;
    while let Some(res) = set.join_next().await {
        total += res.expect("projection task panicked");
    }
    println!("{total}");
}
```

`join_next` yields results in **completion** order. When the `JoinSet` is dropped, all its remaining tasks are aborted. That gives you a scope: tasks do not outlive the set. Use it whenever you spawn a dynamic number of tasks.

### `spawn` vs `join!`

`join!` and `join_all` run futures concurrently **inside one task**. They never run in parallel on two cores. `spawn` creates separate tasks that the multi-thread runtime can run in parallel. Prefer `join!` for a handful of I/O calls that belong to one request. Prefer `spawn` for independent, long-running work: a subscription loop, a projection worker, a server connection.

## Cooperative scheduling and blocking

Tokio cannot preempt a task. A task gives the thread back only at an `.await` that returns `Pending`. Between two `.await`s, your code owns the worker thread.

So **blocking** inside async code stalls every other task on that worker:

```rust,ignore
async fn bad() {
    std::thread::sleep(Duration::from_secs(1)); // blocks the worker thread
    let text = std::fs::read_to_string("big.json").unwrap(); // blocking I/O
    let hash = expensive_cpu_work(&text); // 200 ms of CPU, no .await
}
```

What counts as blocking? Rough rule from the tokio team: **more than 10–100 microseconds without reaching an `.await`**. That includes `std::thread::sleep`, `std::fs`, `std::net`, synchronous database drivers, `Mutex::lock` on a contended lock, long CPU loops, and rayon's `par_iter`.

| Instead of | Use |
|---|---|
| `std::thread::sleep` | `tokio::time::sleep(..).await` |
| `std::fs::*` | `tokio::fs::*` (it uses `spawn_blocking` internally) |
| a long CPU loop | `tokio::task::spawn_blocking` or rayon via `spawn_blocking` |
| a blocking library call | `spawn_blocking` |

### `spawn_blocking`

```rust
fn estimate_all(weights: Vec<f64>) -> f64 {
    weights.iter().map(|w| w * (1.0 + 5.0 / 30.0)).sum()
}

#[tokio::main]
async fn main() {
    let weights: Vec<f64> = (0..1_000_000).map(f64::from).collect();

    let total = tokio::task::spawn_blocking(move || estimate_all(weights))
        .await
        .expect("blocking task panicked");

    println!("{total}");
}
```

`spawn_blocking` runs the closure on a separate pool of threads (up to 512 by default) made for blocking. The async workers stay free. The closure must be `Send + 'static`, so move owned data in.

> **Pitfall:** `spawn_blocking` tasks cannot be aborted. Once started, they run to completion. Do not use it for infinite loops. For a permanent blocking worker, use `std::thread::spawn` and talk to it over a channel.

### `block_in_place`

`tokio::task::block_in_place` tells the multi-thread runtime "this worker is about to block; move my other tasks elsewhere". It avoids moving data into a closure. But it panics on the current-thread runtime, and it still stalls everything inside the *current* task (for example, the other futures in a `join!`). Prefer `spawn_blocking`.

### Calling async from sync

The reverse direction: a synchronous function needs to call async code. Inside a runtime, do not call `Runtime::block_on`; it panics ("Cannot start a runtime from within a runtime"). At the top of a CLI, build a runtime once and `block_on` there. That is how the capstone's `clap` CLI moves from week 3's sync code to week 4's async store: `main` becomes `#[tokio::main] async fn main`, and the async boundary moves to the top.

## Timeouts

Any future can get a deadline:

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn read_stream() -> Vec<u8> {
    sleep(Duration::from_secs(5)).await; // pretend the server is slow
    vec![]
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(100), read_stream()).await {
        Ok(events) => println!("{} bytes", events.len()),
        Err(_elapsed) => eprintln!("read timed out"),
    }
}
```

`timeout` wraps the future. If the deadline passes first, it **drops** the inner future, which cancels it. Dropping is how cancellation works in Rust async. Lesson 08 explains what that means for correctness.

Related tools: `tokio::time::sleep_until(instant)`, `tokio::time::interval(period)` for periodic work (its first tick completes immediately), and `Instant` from `tokio::time`, which respects paused test time.

## Testing async code

```rust,ignore
#[tokio::test]
async fn appends_event() { /* ... */ }

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_lost_updates_under_contention() { /* ... */ }

#[tokio::test(start_paused = true)] // needs tokio's "test-util" feature
async fn retries_with_backoff() {
    let start = tokio::time::Instant::now();
    // sleeps auto-advance virtual time instantly
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert_eq!(start.elapsed(), Duration::from_secs(60));
}
```

Paused time makes timing tests exact and instant. When every task is idle, the runtime jumps the clock to the next timer. This week's exercises use it heavily.

Further reading: [tokio tutorial](https://tokio.rs/tokio/tutorial), [`tokio::task`](https://docs.rs/tokio/latest/tokio/task/index.html), Alice Ryhl, ["Async: What is blocking?"](https://ryhl.io/blog/async-what-is-blocking/).

## Key points

- `#[tokio::main]` builds a runtime. Multi-thread is the default; spawned futures must be `Send + 'static`.
- `tokio::spawn` makes an independent task. Dropping its handle detaches; `abort()` cancels. No structured concurrency by default.
- `JoinSet` groups tasks and aborts the rest when dropped.
- Never block a worker. Move blocking or CPU-heavy work to `spawn_blocking`; use tokio's async I/O and timers.
- `timeout` cancels by dropping the inner future.
- Test with `#[tokio::test]`, and use `start_paused = true` for deterministic time.
