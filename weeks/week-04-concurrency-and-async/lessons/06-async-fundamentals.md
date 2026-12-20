# 06 — Async fundamentals: futures, `poll`, executors, and `Pin`

**What you will learn**

- Explain what a `Future` is and how `poll` and `Waker` drive it.
- Explain why Rust futures are lazy and why Rust needs an external runtime.
- Read `async fn` as "a function that returns a state machine".
- Say what `Pin` is for, and use `Box::pin` / `tokio::pin!` when the compiler asks.
- Run several futures concurrently on one task with `join!`.

## The `Future` trait

```rust,ignore
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

A future is a value that *may* produce an `Output` later. Someone calls `poll`. The future either finishes (`Ready(value)`) or says "not yet" (`Pending`). Before it returns `Pending`, it must arrange for `cx.waker()` to be called when progress is possible. The waker tells the executor: "poll this future again." If a later `poll` brings a different waker, the future must wake that newer one (`Waker::will_wake` checks whether it changed).

That is the whole contract. Everything else — `async`, `.await`, tokio — is built on it.

> **Coming from Kotlin/Swift:** a Kotlin `suspend fun` and a Swift `async func` are also compiled into state machines. The difference is who drives them. Kotlin has `Dispatchers` and Swift has a built-in cooperative pool. Rust's language has **no runtime**. You pick one (tokio, in this course).

## Futures are lazy

```rust
async fn log_set(reps: u32) -> u32 {
    println!("logging {reps}");
    reps
}

#[tokio::main]
async fn main() {
    let fut = log_set(5); // nothing printed yet
    println!("created the future");
    let reps = fut.await; // now it runs
    println!("done: {reps}");
}
```

Output:

```text
created the future
logging 5
done: 5
```

Calling an `async fn` runs **none** of its body. It returns a future. The body runs only when something polls it. `.await` polls it from inside another async function. A future that nobody awaits or spawns does nothing.

> **Pitfall:** Forgetting `.await`. The compiler warns: ``unused implementer of `Future` that must be used``, with the note ``futures do nothing unless you `.await` or poll them``. Kotlin's `launch {}` starts work at once; Rust's `async fn` call does not.

## What `async fn` compiles to

The compiler turns an `async fn` into a state machine. Each `.await` is a possible suspension point. Local variables that live across an `.await` are stored in the state machine, because the stack frame disappears when the function returns `Pending`.

```rust,ignore
async fn record(store: &Store, set: Set) -> Result<(), Error> {
    let stream = load(store, &set.session).await?; // state 1: waiting on load
    let events = decide(&stream, set)?;
    append(store, events).await                    // state 2: waiting on append
}
```

Roughly, the compiler generates an enum: `Start { store, set }`, `WaitingLoad { store, set, load_future }`, `WaitingAppend { append_future }`, `Done`. Each `poll` advances it as far as it can.

Two consequences follow.

1. **Size.** The future's size is the size of its largest state. Huge local arrays across an `.await` make huge futures. Clippy has `large_futures` for this.
2. **Auto traits.** The future is `Send` only if every field — every value live across an `.await` — is `Send` (lesson 02).

## Executors and wakers

An *executor* owns a queue of tasks. It polls a task. If the task returns `Pending`, it parks it. When the task's waker fires, the executor puts it back in the queue.

A *reactor* (in tokio, the I/O driver plus the timer) talks to the OS. It registers sockets with `epoll`/`kqueue`, and when one is ready, it calls the waker for the task that was waiting.

You rarely write futures by hand. But writing one once makes the contract concrete. This future is ready after being polled `n` times:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct YieldTimes(u32);

impl Future for YieldTimes {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }
        self.0 -= 1;
        cx.waker().wake_by_ref(); // "poll me again soon"
        Poll::Pending
    }
}

#[tokio::main]
async fn main() {
    YieldTimes(3).await;
    println!("done");
}
```

Remove the `wake_by_ref()` line, and the program hangs forever. The executor never learns that the future wants another poll. That is the most common bug in hand-written futures. Exercise `async_basics::Countdown` asks you to write this yourself.

## `Pin`: what and why

Look at `poll`'s receiver: `self: Pin<&mut Self>`. Why not `&mut self`?

The state machine of an `async fn` can contain **references to its own fields**. Example: `let v = vec![1, 2]; let r = &v; something().await; use(r);`. Both `v` and `r` live in the same state machine, and `r` points into it. If you moved the future to another address after it started, `r` would dangle.

`Pin<P>` is a wrapper around a pointer `P` that promises: *the value behind this pointer will not move again* (unless it is `Unpin`). Once a future is pinned and polled, it stays at that address until it is dropped. That makes self-references safe.

What you need to know as a user:

- **Most types are `Unpin`.** `u32`, `String`, `Vec`, your own structs without self-references. For them, `Pin` changes nothing; `Pin::new(&mut x)` works.
- **`async` blocks and `async fn` futures are `!Unpin`.** To poll them by hand, or to keep one in a variable and poll it repeatedly with `&mut`, you must pin it first.
- **Two ways to pin:** `Box::pin(fut)` pins on the heap (one allocation, movable box, works anywhere). `tokio::pin!(fut)` or `std::pin::pin!(fut)` pins on the stack (no allocation, the variable cannot leave the function).

You meet this most often with `select!` in a loop:

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let deadline = sleep(Duration::from_millis(50));
    tokio::pin!(deadline); // pin once, poll many times by &mut

    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = &mut deadline => break,
            _ = sleep(Duration::from_millis(10)) => ticks += 1,
        }
    }
    println!("{ticks} ticks before the deadline");
}
```

Without `tokio::pin!`, `&mut deadline` does not compile:

```text
error[E0277]: `PhantomPinned` cannot be unpinned
   = note: consider using the `pin!` macro
           consider using `Box::pin` if you need to access the pinned value outside of the current scope
   = note: required for `Sleep` to implement `Unpin`
   = note: required for `&mut Sleep` to implement `Future`
```

`&mut F` is a future only if `F: Unpin`. `Sleep` is not. When you see this error, pin the future.

> **Idiom:** Do not fight `Pin`. If the compiler mentions `Unpin`, reach for `tokio::pin!` (stack) or `Box::pin` (heap, or when you need to store or return the future). Deep `Pin` projection is library-author territory; the `pin-project` crate handles it.

## Concurrency without threads: `join!`

`.await` in sequence runs one future after another. To run several at once **on the same task**, poll them together:

```rust
use std::time::Duration;
use tokio::time::{Instant, sleep};

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    name.to_uppercase()
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (a, b) = tokio::join!(fetch("plan", 100), fetch("session", 100));
    println!("{a} {b} in {:?}", start.elapsed()); // ~100 ms, not 200 ms
}
```

`join!` polls both futures in turn. While one waits on its timer, the other can make progress. This is *concurrency* (interleaving), not *parallelism* (simultaneous execution). Both futures live inside one task, and a task runs on one thread at a time. No extra threads are needed.

For a dynamic number of futures, use `futures::future::join_all(vec_of_futures)`. For "stop at the first error", use `tokio::try_join!` or `futures::future::try_join_all`.

| Tool | Runs on | Use when |
|---|---|---|
| `a.await; b.await` | one task, sequential | `b` needs `a`'s result |
| `join!(a, b)` / `join_all` | one task, interleaved | independent I/O, a few to hundreds of futures |
| `tokio::spawn` | separate tasks, maybe parallel | long-lived work, or CPU parallelism across cores |

## Async closures

Rust 1.85 stabilized async closures: `async |x| { ... }`, and the traits `AsyncFn`, `AsyncFnMut`, `AsyncFnOnce`. They let a closure return a future that borrows from the closure's captures. Before that, people wrote `|x| async move { ... }` (a normal closure returning an async block). You will see both forms in real code. The exercises use the older `F: Fn(u32) -> Fut` style because you will meet it in most crates today.

Further reading: [Async Book](https://rust-lang.github.io/async-book/), [`std::future::Future`](https://doc.rust-lang.org/std/future/trait.Future.html), [`std::pin`](https://doc.rust-lang.org/std/pin/index.html), [tokio tutorial: Async in depth](https://tokio.rs/tokio/tutorial/async).

## Key points

- A `Future` is polled; it returns `Ready` or `Pending`, and must arrange a wake-up before `Pending`.
- Futures are lazy. Nothing runs until something awaits, polls, or spawns them.
- `async fn` compiles to a state machine; values live across `.await` become fields (size and `Send` follow).
- `Pin` guarantees a future will not move once polled, which makes self-references safe. Use `tokio::pin!` or `Box::pin` when asked.
- `join!` gives concurrency on one task. `spawn` gives separate tasks that can run in parallel.
