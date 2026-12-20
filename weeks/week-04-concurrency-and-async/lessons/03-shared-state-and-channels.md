# 03 — Shared state and message passing

**What you will learn**

- Share mutable state with `Arc<Mutex<T>>` and `Arc<RwLock<T>>`.
- Keep critical sections short, and understand lock poisoning.
- Wait for a condition with `Condvar`.
- Pass messages with `std::sync::mpsc`, and know when to reach for `crossbeam`.
- Choose between sharing memory and passing messages.

## `Arc<Mutex<T>>`

`Arc` gives many owners. `Mutex` gives one writer at a time. Together they give shared mutable state.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let total_reps = Arc::new(Mutex::new(0u32));

    let handles: Vec<_> = (0..4)
        .map(|_| {
            let total = Arc::clone(&total_reps);
            thread::spawn(move || {
                for _ in 0..1000 {
                    *total.lock().unwrap() += 1;
                }
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }
    println!("{}", *total_reps.lock().unwrap()); // 4000
}
```

Three things to notice.

1. The data lives **inside** the mutex. You cannot touch it without locking. In Java you can forget `synchronized`. Here the type system forbids it.
2. `lock()` returns a `MutexGuard`. The guard derefs to `&mut T`. The lock is released when the guard is dropped (RAII, from week 3).
3. `Arc::clone(&x)` is the idiomatic spelling. It makes clear that you clone the pointer, not the data.

> **Coming from Kotlin/Java:** `Mutex<T>` is like a `ReentrantLock` that owns the object it protects. It is **not** reentrant: locking it twice on the same thread deadlocks (or panics).

### Keep the critical section short

The guard lives until the end of its scope. That is often longer than you want.

```rust
use std::collections::HashMap;
use std::sync::Mutex;

fn slow_format(name: &str, reps: u32) -> String {
    format!("{name}: {reps} reps")
}

fn report(state: &Mutex<HashMap<String, u32>>) -> Vec<String> {
    // Copy out what you need, then release the lock.
    let snapshot: Vec<(String, u32)> = {
        let guard = state.lock().unwrap();
        guard.iter().map(|(k, v)| (k.clone(), *v)).collect()
    }; // guard dropped here

    snapshot
        .iter()
        .map(|(name, reps)| slow_format(name, *reps))
        .collect()
}

fn main() {
    let state = Mutex::new(HashMap::from([("squat".to_string(), 25)]));
    println!("{:?}", report(&state));
}
```

> **Pitfall:** A temporary guard in a `match` or `if let` scrutinee lives for the whole statement:
> ```rust,ignore
> match state.lock().unwrap().get("squat") { // guard lives until the end of the match
>     Some(_) => state.lock().unwrap().clear(), // second lock on the same thread: deadlock
>     None => {}
> }
> ```
> Bind the value you need with `let` first, so the guard drops at the semicolon. Edition 2024 shortened some temporary lifetimes (`if let` scrutinees now drop before the `else` block), but do not rely on it. Make the scope explicit.

### Poisoning

If a thread panics while it holds the guard, the mutex becomes *poisoned*. Later `lock()` calls return `Err(PoisonError)`. The data might be half-updated, and Rust makes you acknowledge it.

Most code calls `.unwrap()`, which spreads the panic. That is usually correct: a broken invariant should stop the program. If you can repair the data, call `err.into_inner()` to get the guard anyway.

## `RwLock<T>`

`RwLock` allows many readers **or** one writer. It helps when reads dominate and the critical section is long enough that readers would otherwise queue.

```rust
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone)]
struct Config {
    max_sets_per_exercise: u8,
}

fn main() {
    let config = Arc::new(RwLock::new(Config { max_sets_per_exercise: 10 }));

    let max = config.read().unwrap().max_sets_per_exercise; // shared
    config.write().unwrap().max_sets_per_exercise = max + 2; // exclusive

    println!("{:?}", config.read().unwrap());
}
```

> **Pitfall:** `RwLock` is not automatically faster. Each `read()` still writes to a shared counter, so cache lines bounce between cores. For tiny critical sections a `Mutex` often wins. Measure. Also, whether a waiting writer blocks new readers depends on the OS, so a steady stream of readers can starve writers on some platforms. A popular pattern for read-mostly config is `RwLock<Arc<Config>>`: readers clone the `Arc` and drop the lock at once (exercise `sync::ConfigCell`).

## `Condvar`: wait for a condition

A condition variable lets a thread sleep until another thread says "something changed". It always pairs with a `Mutex`.

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let p = Arc::clone(&pair);

    thread::spawn(move || {
        let (ready, cv) = &*p;
        *ready.lock().unwrap() = true;
        cv.notify_one();
    });

    let (ready, cv) = &*pair;
    let guard = cv.wait_while(ready.lock().unwrap(), |r| !*r).unwrap();
    println!("ready = {}", *guard);
}
```

`wait` releases the lock while it sleeps and takes it back on wake-up. Wake-ups can be *spurious*: the thread may wake with nothing changed. `wait_while` re-checks the condition in a loop for you. The bounded queue and the countdown latch in this week's exercises are built on this.

## Message passing with `std::sync::mpsc`

"Do not communicate by sharing memory; share memory by communicating." A channel moves ownership of values from producers to a consumer.

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<(String, u32)>();

    for athlete in ["ana", "ben"] {
        let tx = tx.clone();
        thread::spawn(move || {
            for reps in [5, 5, 3] {
                tx.send((athlete.to_string(), reps)).unwrap();
            }
        });
    }
    drop(tx); // drop the original, or the loop below never ends

    for (athlete, reps) in rx {
        println!("{athlete} logged {reps}");
    }
}
```

- `mpsc` means multi-producer, single-consumer. Clone the `Sender` for each producer.
- The receiver's iterator ends when **every** sender is dropped. Forgetting `drop(tx)` is the classic hang.
- `send` fails only if the receiver is gone. `recv` fails only if all senders are gone **and** the buffer is empty. Messages already sent are still delivered.
- `mpsc::channel()` is unbounded. `mpsc::sync_channel(n)` is bounded: `send` blocks when `n` items wait. Bounded channels give *back-pressure*: a fast producer slows to the consumer's pace instead of filling memory.
- `sync_channel(0)` is a *rendezvous* channel. It has no buffer, so `send` blocks until a receiver takes the value. Use it as a hand-off point between two threads.

> **Pitfall:** An unbounded channel between a fast producer and a slow consumer is a memory leak that grows with load. Default to bounded channels in services.

### `crossbeam`

The `crossbeam` crate adds what `std` lacks:

- `crossbeam::channel` — multi-producer **multi-consumer** channels, plus a `select!` macro over several channels. (Since Rust 1.67, `std::sync::mpsc` is built on crossbeam's implementation, but it still exposes only one receiver.)
- `crossbeam::scope` — the ancestor of `std::thread::scope`.
- `crossbeam::queue::{ArrayQueue, SegQueue}` — lock-free queues.
- `crossbeam::epoch` — memory reclamation for lock-free data structures.

Use `crossbeam::channel` when several workers must pull from one queue. The exercise `concurrent_ds::run_pool` does exactly that.

## Shared memory or messages?

| Choose | When |
|---|---|
| `Mutex`/`RwLock` | Many threads need random access to one data structure (a cache, a map). |
| Channels | Work flows in one direction (pipelines, worker pools, event feeds). |
| Atomics | A single counter or flag (lesson 04). |
| Ownership per thread + merge | Data-parallel jobs: each thread owns a piece; combine at the end. Fastest when it fits. |

The capstone uses channels heavily: a subscription task feeds events to projection tasks. Each projection owns its state. No locks.

Further reading: [The Rust Book, ch. 16.2–16.3](https://doc.rust-lang.org/book/ch16-02-message-passing.html), [`std::sync`](https://doc.rust-lang.org/std/sync/index.html), [crossbeam docs](https://docs.rs/crossbeam).

## Key points

- `Arc<Mutex<T>>` is the default for shared mutable state. The data lives inside the lock.
- Drop guards early. Never call slow code or lock the same mutex again while holding a guard.
- A panic while locked poisons the mutex. `unwrap()` on `lock()` is usually right.
- `Condvar` waits for a condition. Always re-check it (`wait_while`).
- Channels move ownership. Receivers end when all senders drop. Prefer bounded channels for back-pressure.
- `crossbeam::channel` adds multi-consumer channels and `select!`.
