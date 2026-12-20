# 08 — `tokio::sync`, `select!`, cancellation safety, and graceful shutdown

**What you will learn**

- Pick the right channel: `mpsc`, `oneshot`, `broadcast`, or `watch`.
- Build an actor: a task that owns state and serves requests over channels.
- Choose between `std::sync::Mutex` and `tokio::sync::Mutex`.
- Use `select!` and reason about cancellation safety.
- Shut a set of tasks down gracefully.

## Four channels

| Channel | Shape | Typical use |
|---|---|---|
| `mpsc` | many senders → one receiver, bounded or unbounded | work queues, actor mailboxes, event feeds |
| `oneshot` | one value, once | a reply to one request |
| `broadcast` | many senders → many receivers, each gets every message | fan-out of events |
| `watch` | one latest value, receivers see changes | config, status, **shutdown signals** |

All of them work outside tokio's runtime too, and they are `Send` when the message type is. `send` on a bounded `mpsc` is `async`: it waits for space. That is back-pressure. Unlike `std::sync::mpsc::sync_channel(0)`, a tokio `mpsc::channel(0)` panics: the capacity must be at least 1.

### `mpsc` + `oneshot` = the actor pattern

An actor is a task that owns its state. Others talk to it only through messages. No locks, because only one task touches the state.

```rust
use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};

enum Msg {
    Record { exercise: String, kg: f64 },
    Best { exercise: String, reply: oneshot::Sender<Option<f64>> },
}

#[derive(Clone)]
struct PrHandle {
    tx: mpsc::Sender<Msg>,
}

impl PrHandle {
    fn spawn() -> Self {
        let (tx, mut rx) = mpsc::channel(64);
        tokio::spawn(async move {
            let mut best: HashMap<String, f64> = HashMap::new();
            while let Some(msg) = rx.recv().await {
                match msg {
                    Msg::Record { exercise, kg } => {
                        let e = best.entry(exercise).or_insert(kg);
                        *e = e.max(kg);
                    }
                    Msg::Best { exercise, reply } => {
                        let _ = reply.send(best.get(&exercise).copied());
                    }
                }
            }
            // All handles dropped: the loop ends and the actor stops.
        });
        Self { tx }
    }

    async fn record(&self, exercise: &str, kg: f64) {
        let msg = Msg::Record { exercise: exercise.into(), kg };
        self.tx.send(msg).await.expect("actor stopped");
    }

    async fn best(&self, exercise: &str) -> Option<f64> {
        let (reply, rx) = oneshot::channel();
        let msg = Msg::Best { exercise: exercise.into(), reply };
        self.tx.send(msg).await.expect("actor stopped");
        rx.await.expect("actor dropped the reply")
    }
}

#[tokio::main]
async fn main() {
    let prs = PrHandle::spawn();
    prs.record("squat", 140.0).await;
    prs.record("squat", 150.0).await;
    println!("{:?}", prs.best("squat").await);
}
```

> **Coming from Kotlin:** this is the `actor {}` coroutine builder, or a `Channel` plus a `CompletableDeferred` reply. In Swift, it is what the `actor` keyword gives you, written out by hand.

### `broadcast`

Every receiver sees every message sent after it subscribed. The channel keeps a ring buffer of `capacity` messages. A receiver that falls behind by more than that gets `Err(RecvError::Lagged(n))`: it missed `n` messages and continues from the oldest still in the buffer.

```rust
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, mut rx1) = broadcast::channel::<String>(16);
    let mut rx2 = tx.subscribe();

    tx.send("SetLogged".into()).unwrap();
    drop(tx); // closes the channel once the buffer drains

    assert_eq!(rx1.recv().await.unwrap(), "SetLogged");
    assert_eq!(rx2.recv().await.unwrap(), "SetLogged");
    assert!(rx1.recv().await.is_err()); // Closed
}
```

> **Pitfall:** `broadcast` loses messages for slow receivers, by design. Never feed a projection straight from a `broadcast` without a way to recover (re-read from the store). Exercise `event_store::subscribe_all` makes you handle `Lagged`.

### `watch`

A `watch` channel holds one value. Receivers can read the latest value and await changes. Intermediate values may be skipped. That makes it ideal for "current state" signals such as shutdown.

```rust
use std::time::Duration;
use tokio::sync::watch;

#[tokio::main]
async fn main() {
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);

    let worker = tokio::spawn(async move {
        let mut ticks = 0u32;
        loop {
            tokio::select! {
                _ = tokio::time::sleep(Duration::from_millis(10)) => ticks += 1,
                _ = shutdown_rx.changed() => break,
            }
        }
        ticks
    });

    tokio::time::sleep(Duration::from_millis(55)).await;
    shutdown_tx.send(true).unwrap();
    println!("worker ticked {} times", worker.await.unwrap());
}
```

`changed()` also returns `Err` when the sender is dropped. Treat both as "stop".

> **Pitfall:** `rx.borrow()` returns a guard that holds a read lock on the value. Holding it across an `.await` blocks the sender. Copy or clone the value out (`let stop = *rx.borrow();`) and drop the guard at once.

## `std::sync::Mutex` or `tokio::sync::Mutex`?

Surprising but true: **prefer `std::sync::Mutex` in async code**, as long as you never hold the guard across an `.await`. It is faster, and a short critical section does not block for long.

The compiler enforces the "never across `.await`" rule for spawned tasks, because `MutexGuard` is not `Send`:

```rust,compile_fail
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn save(_n: u64) {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

#[tokio::main]
async fn main() {
    let count = Arc::new(Mutex::new(0u64));
    let c = Arc::clone(&count);
    tokio::spawn(async move {
        let mut guard = c.lock().unwrap();
        *guard += 1;
        save(*guard).await;
    })
    .await
    .unwrap();
}
```

```text
error: future cannot be sent between threads safely
    = help: within `{async block@src/main.rs:12:18: 12:28}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, u64>`
note: future is not `Send` as this value is used across an await
    |
 13 |         let mut guard = c.lock().unwrap();
    |             --------- has type `std::sync::MutexGuard<'_, u64>` which is not `Send`
 15 |         save(*guard).await;
    |                      ^^^^^ await occurs here, with `mut guard` maybe used later
```

Fix: copy the value out and drop the guard before awaiting.

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;

async fn save(_n: u64) {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

#[tokio::main]
async fn main() {
    let count = Arc::new(Mutex::new(0u64));
    let c = Arc::clone(&count);
    tokio::spawn(async move {
        let n = {
            let mut guard = c.lock().unwrap();
            *guard += 1;
            *guard
        }; // guard dropped here
        save(n).await;
    })
    .await
    .unwrap();
}
```

Use `tokio::sync::Mutex` only when you truly must hold the lock across an `.await` — for example, to serialize access to a connection while you write to it. Its `lock()` is async and its guard is `Send`. Often an actor is the cleaner design.

## `select!`

`tokio::select!` waits on several futures and runs the branch of the **first** one to complete. The other futures are **dropped**.

```rust,ignore
tokio::select! {
    Some(event) = events.recv() => project(event),
    _ = shutdown.changed() => return,
    _ = tokio::time::sleep(idle_timeout) => flush().await,
}
```

Details that matter:

- **Random fairness.** Each time, `select!` starts polling at a random branch. So if several are ready, a random one wins. Add `biased;` as the first line to poll branches top to bottom (useful to make shutdown win). With `biased;`, a branch that is always ready can starve the ones below it.
- **Patterns.** `Some(event) = rx.recv()` — if the pattern does not match (`None`), that branch is disabled for this `select!` and the others continue.
- **Preconditions.** `x = rx.recv(), if open => ...` disables a branch when `open` is false. Use this when one of two channels closes (exercise `channels::merge`).
- **`else`** runs when all branches are disabled. Without an `else`, `select!` panics in that case.

## Cancellation and cancellation safety

In Rust, **cancelling a future means dropping it**. No exception, no `CancellationException`. The future simply never gets polled again, and its destructors run. `select!`, `timeout`, `JoinHandle::abort`, and dropping a `JoinSet` all cancel this way.

Cancellation can happen at any `.await`. So ask of every `.await` inside a `select!` branch: *if this future is dropped half-way, is any data lost?*

A future is **cancellation safe** if dropping it before completion loses nothing. Tokio documents this per method:

| Cancellation safe | Not cancellation safe |
|---|---|
| `mpsc::Receiver::recv` | `tokio::io::AsyncReadExt::read_exact` (partial bytes are lost) |
| `broadcast::Receiver::recv` | `AsyncWriteExt::write_all` (unknown amount written) |
| `watch::Receiver::changed` | `tokio::sync::Mutex::lock` (loses your place in the queue — no data lost, but fairness is) |
| `oneshot::Receiver` (by `&mut`) | your own `async fn` that does two awaits with state between them |
| `tokio::time::sleep` (a new `sleep` starts its timer again) | `mpsc::Sender::send` (nothing is sent, but the message is dropped with the future) |

The bug pattern:

```rust,ignore
loop {
    tokio::select! {
        // BAD: if the timer wins while read_event is half-way through
        // reading a message, the partial message is lost.
        event = read_event(&mut socket) => handle(event?),
        _ = ticker.tick() => send_heartbeat().await,
    }
}
```

Fixes:

1. Use only cancellation-safe operations in `select!` branches. Move the unsafe work into its own task and talk to it over an `mpsc` channel (whose `recv` is safe).
2. Create the future **once**, outside the loop, pin it, and `select!` on `&mut fut`. Then it is never dropped half-way; it resumes next iteration. After it completes, replace it with a fresh one (`fut.set(next())`) before you poll it again.

For `mpsc::Sender::send`, tokio's docs suggest a third fix. Cancelling `tx.reserve().await` loses only your place in the queue, never a message. So reserve a slot inside the `select!`, and send into the permit after it.

> **Pitfall:** The `kurrentdb` crate does not document its subscription's `next_subscription_event()` (or `next()`) as cancellation safe. In the capstone you `select!` between `subscription.next()` and the shutdown signal — which is fine only because, when shutdown wins, you drop the whole subscription anyway. Do not race it against a timer in a loop.

## Graceful shutdown

Graceful shutdown means: stop taking new work, finish or checkpoint the work in flight, then exit. A common shape:

```rust
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;

async fn worker(id: u32, mut jobs: mpsc::Receiver<u32>, mut shutdown: watch::Receiver<bool>) -> u32 {
    let mut done = 0;
    loop {
        tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            job = jobs.recv() => match job {
                Some(_job) => done += 1,
                None => break, // producer finished
            },
        }
    }
    println!("worker {id} stopping after {done} jobs");
    done
}

#[tokio::main]
async fn main() {
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut tasks = JoinSet::new();
    let mut senders = Vec::new();

    for id in 0..3 {
        let (tx, rx) = mpsc::channel(16);
        senders.push(tx);
        tasks.spawn(worker(id, rx, stop_rx.clone()));
    }
    for (i, tx) in senders.iter().enumerate() {
        tx.send(i as u32).await.unwrap();
    }

    // In a real service: tokio::signal::ctrl_c().await
    tokio::time::sleep(Duration::from_millis(20)).await;
    stop_tx.send(true).unwrap();

    let deadline = tokio::time::timeout(Duration::from_secs(5), async {
        while let Some(res) = tasks.join_next().await {
            res.expect("worker panicked");
        }
    });
    if deadline.await.is_err() {
        eprintln!("workers did not stop in time; aborting");
        // dropping `tasks` aborts whatever is left
    }
}
```

The ingredients:

1. **A signal.** `tokio::signal::ctrl_c()` (and `tokio::signal::unix::signal(SignalKind::terminate())` for SIGTERM in containers) triggers shutdown.
2. **A broadcast of intent.** A `watch::channel(false)` that every task clones. (`tokio_util::sync::CancellationToken` is a popular alternative with child tokens; it lives in `tokio-util`, which is not on this course's crate list.)
3. **Tasks that listen.** Each loop `select!`s on its work and on `shutdown.changed()`.
4. **A join with a deadline.** Wait for tasks with `JoinSet::join_next` inside a `timeout`. After the deadline, drop the set to abort the stragglers.
5. **Checkpoint before exit.** A projection saves its last processed position on the way out, so the next run resumes there. Week 5 stores checkpoints in Postgres.

Further reading: [`tokio::sync`](https://docs.rs/tokio/latest/tokio/sync/index.html), [`tokio::select!`](https://docs.rs/tokio/latest/tokio/macro.select.html) (read the "Cancellation safety" section), [tokio: Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown), Alice Ryhl, ["Actors with Tokio"](https://ryhl.io/blog/actors-with-tokio/).

## Key points

- `mpsc` for queues, `oneshot` for replies, `broadcast` for fan-out (lossy when lagging), `watch` for latest-value signals.
- An actor owns state in one task and serves messages; no locks needed.
- Prefer `std::sync::Mutex` in async code; never hold its guard across `.await`. Use `tokio::sync::Mutex` only when you must.
- `select!` runs the first branch to finish and drops the rest. Use `biased;` and branch preconditions when order or closed channels matter.
- Cancellation is dropping. Put only cancellation-safe futures in `select!` loops.
- Graceful shutdown: signal → `watch` → tasks stop → join with a deadline → checkpoint.
