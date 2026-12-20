# 09 — Streams and async traits

**What you will learn**

- Consume and transform async sequences with `Stream` and `StreamExt`.
- Limit concurrency with `buffer_unordered`.
- Write `async fn` in traits, and add the `Send` bound that `tokio::spawn` needs.
- Explain why async traits are not dyn compatible, and pick between generics, boxed futures, and `async-trait`.

## `Stream`: the async `Iterator`

`Iterator::next` returns `Option<Item>`. Its async twin returns a future of `Option<Item>`. The trait lives in `futures` (it is not yet in `std`):

```rust,ignore
pub trait Stream {
    type Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
}
```

`poll_next` follows the same rules as `Future::poll`: `Ready(Some(item))`, `Ready(None)` for the end, or `Pending` with a wake-up arranged. Exercise `streams::Ticks` has you write one.

You almost never call `poll_next` yourself. The extension trait `futures::StreamExt` adds `next()` and combinators:

```rust
use futures::{StreamExt, stream};

#[tokio::main]
async fn main() {
    let reps = stream::iter(vec![5, 5, 3, 0, 8]);

    let mut working_sets = reps.filter(|r| futures::future::ready(*r > 0)).map(|r| r * 100);

    while let Some(volume) = working_sets.next().await {
        println!("{volume}");
    }
}
```

`while let Some(x) = s.next().await` is the standard loop. `next()` needs `Self: Unpin`. If the stream is not `Unpin`, pin it first (`tokio::pin!(s)` or `s.boxed()`).

> **Coming from Kotlin:** `Stream` is a cold `Flow`. `StreamExt::map`/`filter`/`then` are the `Flow` operators, and `next().await` replaces `collect {}`. A `tokio::sync::broadcast` receiver is closer to a `SharedFlow`.

Note that `filter` takes a closure returning a **future** of `bool`. Async combinators can await inside. `futures::future::ready(x)` wraps a plain value when you do not need to.

### Where streams come from

- `futures::stream::iter(iterable)` — from an iterator.
- `futures::stream::unfold(state, |state| async { ... })` — from a state machine, one item at a time.
- A channel receiver, wrapped with `unfold`:
  ```rust,ignore
  let s = futures::stream::unfold(rx, |mut rx| async move { rx.recv().await.map(|v| (v, rx)) });
  ```
  (`tokio-stream` offers `ReceiverStream` for this; it is not on this course's crate list.)
- Library APIs. Many clients return a `Stream`. The `kurrentdb` crate instead gives you a struct with an `async fn next()`, which you loop over the same way.

There are no stable async generators (`yield` inside `async`). The `async-stream` crate provides a macro for that, and `kurrentdb` uses it internally.

## Bounded concurrency with `buffer_unordered`

Process 10 000 items, at most 16 at a time:

```rust
use futures::{StreamExt, stream};
use std::time::Duration;

async fn rebuild_projection(stream_name: String) -> usize {
    tokio::time::sleep(Duration::from_millis(5)).await;
    stream_name.len()
}

#[tokio::main]
async fn main() {
    let streams: Vec<String> = (0..100).map(|i| format!("session-{i}")).collect();

    let total: usize = stream::iter(streams)
        .map(rebuild_projection) // a stream of futures, not yet running
        .buffer_unordered(16) // run up to 16 at once
        .fold(0, |acc, n| async move { acc + n })
        .await;

    println!("{total}");
}
```

`map` turns each item into a future without running it. `buffer_unordered(n)` polls up to `n` of those futures at once and yields results as they finish. `buffered(n)` keeps input order at the cost of head-of-line blocking.

This runs on one task. For CPU parallelism across cores, spawn tasks instead and limit them with a `tokio::sync::Semaphore`.

> **Idiom:** `stream::iter(items).map(work).buffer_unordered(n)` is the async counterpart of a bounded worker pool. Reach for it before spawning thousands of tasks.

## `async fn` in traits

Since Rust 1.75 you can write `async fn` in a trait. The capstone's `EventStore` trait goes async this week:

```rust,ignore
pub trait EventStore {
    async fn read_stream(&self, stream: &str) -> Result<Vec<StoredEvent>, StoreError>;
}
```

It compiles. Static dispatch works. But there is a catch.

### The `Send` problem

An `async fn` in a trait returns an anonymous future type chosen by each impl. The trait does not say whether that future is `Send`. So generic code cannot prove it is, and `tokio::spawn` refuses:

```rust,compile_fail
pub trait EventStore {
    async fn read_stream(&self, stream: &str) -> Vec<String>;
}

async fn load<S: EventStore + Send + Sync + 'static>(store: std::sync::Arc<S>) {
    tokio::spawn(async move {
        let events = store.read_stream("session-1").await;
        println!("{}", events.len());
    });
}
```

```text
error: future cannot be sent between threads safely
    = help: within `{async block@src/lib.rs:6:18: 6:28}`, the trait `Send` is not implemented for `impl Future<Output = Vec<String>>`
note: future is not `Send` as it awaits another future which is not `Send`
help: `Send` can be made part of the associated future's guarantees for all implementations of `EventStore::read_stream`
    |
  2 -     async fn read_stream(&self, stream: &str) -> Vec<String>;
  2 +     fn read_stream(&self, stream: &str) -> impl std::future::Future<Output = Vec<String>> + Send;
```

The compiler's suggestion is the fix. Write the desugared form in the trait, with `+ Send`. Implementations can still use `async fn`:

```rust
use std::future::Future;
use std::sync::Arc;

pub trait EventStore: Send + Sync {
    fn read_stream(&self, stream: &str) -> impl Future<Output = Vec<String>> + Send;
}

pub struct InMemory;

impl EventStore for InMemory {
    async fn read_stream(&self, stream: &str) -> Vec<String> {
        vec![format!("{stream}: SessionStarted")]
    }
}

async fn load<S: EventStore + 'static>(store: Arc<S>) -> usize {
    tokio::spawn(async move { store.read_stream("session-1").await.len() })
        .await
        .unwrap()
}

#[tokio::main]
async fn main() {
    println!("{}", load(Arc::new(InMemory)).await);
}
```

The impl's `async fn` must produce a `Send` future, or the impl fails to compile. That is the check you want: it moves to the implementer, where the fix belongs.

The compiler nudges you the same way. A `pub` trait with `async fn` triggers the warn-by-default lint `async_fn_in_public_trait`, for exactly this reason: downstream callers can never add the `Send` bound themselves. (A future feature, return-type notation, will let callers write `S: EventStore<read_stream(..): Send>`. It is not stable yet.)

The trade-off is small. You lose `async fn` sugar in the trait declaration, and every implementation is forced to be `Send`. For a server that runs on tokio's multi-threaded runtime, that is what you want anyway.

> **Idiom:** For public async traits used with tokio, write `fn method(..) -> impl Future<Output = T> + Send` in the trait. The `trait-variant` crate (from the Rust async working group) can generate a `Send` variant for you; it is not on this course's crate list, so write it out.

### Dyn compatibility

A trait with `async fn` (or `-> impl Trait`) is **not dyn compatible**. You cannot write `Box<dyn EventStore>`:

```rust,compile_fail
pub trait EventStore {
    async fn read_stream(&self, stream: &str) -> Vec<String>;
}

pub struct InMemory;

impl EventStore for InMemory {
    async fn read_stream(&self, _stream: &str) -> Vec<String> {
        Vec::new()
    }
}

fn main() {
    let store: Box<dyn EventStore> = Box::new(InMemory);
    let _ = store;
}
```

```text
error[E0038]: the trait `EventStore` is not dyn compatible
  --> src/main.rs:14:24
   |
14 |     let store: Box<dyn EventStore> = Box::new(InMemory);
   |                        ^^^^^^^^^^ `EventStore` is not dyn compatible
   |
 1 | pub trait EventStore {
   |           ---------- this trait is not dyn compatible...
 2 |     async fn read_stream(&self, stream: &str) -> Vec<String>;
   |              ^^^^^^^^^^^ ...because method `read_stream` is `async`
```

Why: a vtable entry needs one concrete return type. Each impl returns a different, unnamed future type with a different size. There is no single type to put in the vtable. ("Dyn compatible" is the current name for what older docs call "object safe".)

You have three options.

**1. Generics (static dispatch).** `fn handle<S: EventStore>(store: &S)`. Zero cost. Most code, including the capstone, should do this. The only "cost" is a type parameter on the structs that hold a store.

**2. Return boxed futures.** Make the return type concrete: a heap-allocated, type-erased future.

```rust
use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait DynEventStore: Send + Sync {
    fn read_stream<'a>(&'a self, stream: &'a str) -> BoxFuture<'a, Vec<String>>;
}

pub struct InMemory;

impl DynEventStore for InMemory {
    fn read_stream<'a>(&'a self, stream: &'a str) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move { vec![format!("{stream}: SessionStarted")] })
    }
}

#[tokio::main]
async fn main() {
    let stores: Vec<Box<dyn DynEventStore>> = vec![Box::new(InMemory)];
    for s in &stores {
        println!("{:?}", s.read_stream("session-1").await);
    }
}
```

One allocation per call. For a database call that costs milliseconds, that is noise. (`futures::future::BoxFuture` is the same alias.)

**3. The `async-trait` crate.** `#[async_trait]` on the trait and each impl rewrites `async fn` into option 2 for you. Before Rust 1.75 it was the only way. It is still common in older code bases and in crates that need `dyn`. It is not on this course's approved list; know how it works, because interviewers ask.

| Need | Choose |
|---|---|
| One implementation chosen at compile time (most apps) | generics + `impl Future + Send` |
| A runtime-chosen implementation, plugin lists, `Arc<dyn Trait>` in DI-style code | boxed futures (by hand or `async-trait`) |
| Both | a generic trait for the fast path plus a blanket `impl<T: EventStore> DynEventStore for T` that boxes |

> **Coming from Java/Kotlin:** in those languages every interface method is virtual and every object is on the heap, so this question never comes up. In Rust, `dyn` is opt-in, and async makes its cost (boxing) visible.

Further reading: [Rust blog: Announcing async fn and RPIT in traits](https://blog.rust-lang.org/2023/12/21/async-fn-rpit-in-traits.html), [`futures::StreamExt`](https://docs.rs/futures/latest/futures/stream/trait.StreamExt.html), [Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility).

## Key points

- `Stream` is the async `Iterator`. Loop with `while let Some(x) = s.next().await` using `StreamExt`.
- `stream::iter(..).map(f).buffer_unordered(n)` gives bounded concurrency without spawning.
- `async fn` in traits works, but generic callers cannot assume `Send`. Write `-> impl Future<Output = T> + Send` in the trait; impls may still use `async fn`. The capstone's `EventStore` port uses this form from M4 on.
- Async traits are not dyn compatible: each impl returns a different future type.
- Prefer generics. For `dyn`, return `Pin<Box<dyn Future + Send + 'a>>` by hand or with `async-trait`.
