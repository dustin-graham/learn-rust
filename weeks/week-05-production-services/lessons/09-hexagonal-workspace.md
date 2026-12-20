# Lesson 09 — Hexagonal architecture in a Cargo workspace

**What you will learn**

- What ports and adapters are, and how they map to Rust traits and crates.
- How to split a service into domain, application, infrastructure, and api crates, and how your M3 crates map onto them.
- How to share dependency versions with `[workspace.dependencies]`.
- Why week 4's `-> impl Future + Send` port form matters for axum, and generics versus `dyn` once more.
- How the orphan rule shapes where your `IntoResponse` impls live.

## Ports and adapters

Hexagonal architecture (Alistair Cockburn's "ports and adapters") puts the business logic in the middle and pushes I/O to the edges.

- A **port** is an interface the core defines: "I need to load and append events", "I need the current time".
- An **adapter** implements a port with a technology: KurrentDB, Postgres, an in-memory map, the system clock.
- **Driving** adapters call into the core: the HTTP API, a CLI, a test.
- **Driven** adapters are called by the core: the event store, the read-model database.

In Rust, a port is a **trait** and an adapter is a **type that implements it**. The direction of dependencies is the whole point: the core depends on nothing; adapters depend on the core.

> **Coming from Spring:** you have seen this as "service interfaces + `@Repository` implementations". Rust adds teeth. If the port and the adapter live in different crates, Cargo **refuses** a dependency cycle. The architecture is enforced by the build, not by a wiki page.

## The five crates

Each directory has the same name as its package:

```text
capstone/
  Cargo.toml                       [workspace]
  crates/
    liftlog-domain/                events, commands, state, decide, evolve, error enums
    liftlog-application/           ports (traits), command handler, projection logic
    liftlog-infrastructure/        KurrentDB + in-memory event stores, Postgres read models, migrations
    liftlog-api/                   axum router, DTOs, error mapping, config, main.rs
    liftlog-cli/                   your clap CLI, now a second driving adapter
```

You do not start from zero. M3 gave you `liftlog-domain`, `liftlog-store`, `liftlog-app`, and `liftlog-cli`; M4 made the store async and added the KurrentDB adapter. Week 5 renames and splits them:

| M3/M4 crate | Goes to | Why |
|---|---|---|
| `liftlog-domain` | `liftlog-domain`, unchanged | already pure |
| `liftlog-store`: `EventStore` trait, `ExpectedRevision`, `StoreError`, event data types | `liftlog-application` | the port belongs to the core that needs it |
| `liftlog-store`: in-memory store; M4 KurrentDB store | `liftlog-infrastructure` | adapters are technology |
| `liftlog-app`: command handler, projection logic | `liftlog-application` | orchestration without I/O types |
| `liftlog-cli` | `liftlog-cli` | now depends on application + infrastructure |

Allowed dependencies, and nothing else:

```text
api ──► application ──► domain
 │            ▲
 └──► infrastructure        (cli has the same arrows as api)
```

| Crate | Depends on | Must not depend on |
|---|---|---|
| `domain` | `serde`, `thiserror`, `uuid`, `chrono` | tokio, axum, sqlx, kurrentdb |
| `application` | `domain`, `tracing`, `thiserror` | axum, sqlx, kurrentdb |
| `infrastructure` | `application`, `domain`, `kurrentdb`, `sqlx`, `tokio` | axum |
| `api` | all of the above, `axum`, `tower-http`, `tracing-subscriber` | — |
| `cli` | `application`, `infrastructure`, `clap`, `tokio` | axum |

The `api` crate's `main.rs` is the **composition root**: the one place that chooses concrete adapters and wires them together.

Why split into crates at all, instead of modules?

- **Enforced boundaries.** `domain` cannot `use sqlx` because `sqlx` is not in its `Cargo.toml`.
- **Faster builds.** Changing a handler recompiles `api` only. `domain` stays cached.
- **Reuse.** The CLI and the API share `application` and `infrastructure`.

The cost: more `Cargo.toml` files, and `pub` items at crate boundaries. Four library crates plus the binaries is the sweet spot here. Do not make one crate per aggregate.

## The workspace manifest

```toml
# capstone/Cargo.toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
edition = "2024"
version = "0.5.0"

[workspace.dependencies]
liftlog-domain = { path = "crates/liftlog-domain" }
liftlog-application = { path = "crates/liftlog-application" }
liftlog-infrastructure = { path = "crates/liftlog-infrastructure" }
axum = "0.8"
serde = { version = "1", features = ["derive"] }
sqlx = { version = "0.9", default-features = false, features = ["runtime-tokio", "postgres", "macros", "migrate", "uuid", "chrono"] }
tokio = { version = "1", features = ["full"] }
tracing = "0.1"
```

```toml
# capstone/crates/liftlog-application/Cargo.toml
[package]
name = "liftlog-application"
edition.workspace = true
version.workspace = true

[dependencies]
liftlog-domain.workspace = true
tracing.workspace = true
thiserror = "2"
```

`[workspace.dependencies]` declares each version once. Member crates opt in with `name.workspace = true`. All crates share one `Cargo.lock` and one `target/` directory.

## The async port, revisited

Week 4 made your `EventStore` port async. Here is a trimmed copy, with the M3 types it uses, a generic command handler, and the in-memory adapter. Compare it with your own:

```rust
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub struct StoredEvent {
    pub event_type: String,
    pub data: Vec<u8>,
}

/// Your M3 type. The adapter maps it to `kurrentdb::StreamState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedRevision {
    Any,
    NoStream,
    StreamExists,
    Exact(u64),
}

impl ExpectedRevision {
    fn matches(self, actual: Option<u64>) -> bool {
        match self {
            ExpectedRevision::Any => true,
            ExpectedRevision::NoStream => actual.is_none(),
            ExpectedRevision::StreamExists => actual.is_some(),
            ExpectedRevision::Exact(n) => actual == Some(n),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("wrong expected revision on {stream}: expected {expected:?}, actual {actual:?}")]
    WrongExpectedRevision {
        stream: String,
        expected: ExpectedRevision,
        actual: Option<u64>,
    },
    #[error("store unavailable: {0}")]
    Unavailable(String),
}

/// Port. Lives in `liftlog-application`.
pub trait EventStore: Send + Sync + 'static {
    fn read(
        &self,
        stream: &str,
    ) -> impl Future<Output = Result<(Vec<StoredEvent>, Option<u64>), StoreError>> + Send;

    fn append(
        &self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<StoredEvent>,
    ) -> impl Future<Output = Result<u64, StoreError>> + Send;
}

/// Application service. Generic over the port: no boxing, no `dyn`.
pub struct CommandHandler<S> {
    store: S,
}

impl<S: EventStore> CommandHandler<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub async fn append_one(&self, stream: &str, event: StoredEvent) -> Result<u64, StoreError> {
        let (_history, revision) = self.store.read(stream).await?;
        // real code: fold history, decide, retry on conflict
        let expected = revision.map_or(ExpectedRevision::NoStream, ExpectedRevision::Exact);
        self.store.append(stream, expected, vec![event]).await
    }
}

/// Adapter. Lives in `liftlog-infrastructure` (or a `testing` module).
#[derive(Clone, Default)]
pub struct InMemoryEventStore {
    streams: Arc<Mutex<HashMap<String, Vec<StoredEvent>>>>,
}

impl EventStore for InMemoryEventStore {
    async fn read(&self, stream: &str) -> Result<(Vec<StoredEvent>, Option<u64>), StoreError> {
        let streams = self.streams.lock().expect("poisoned");
        let events = streams.get(stream).cloned().unwrap_or_default();
        let revision = events.len().checked_sub(1).map(|r| r as u64);
        Ok((events, revision))
    }

    async fn append(
        &self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<StoredEvent>,
    ) -> Result<u64, StoreError> {
        let mut streams = self.streams.lock().expect("poisoned");
        let current = streams.entry(stream.to_owned()).or_default();
        let actual = current.len().checked_sub(1).map(|r| r as u64);
        if !expected.matches(actual) {
            return Err(StoreError::WrongExpectedRevision {
                stream: stream.to_owned(),
                expected,
                actual,
            });
        }
        current.extend(events);
        Ok(current.len() as u64 - 1)
    }
}
```

### Why `-> impl Future + Send` instead of `async fn` (recap)

You wrote this form in week 4. Here is why it matters more now. Rust supports `async fn` in traits since 1.75. In a **public** trait, though, it has a hole: callers cannot require the returned future to be `Send`. axum handlers must be `Send`, so a generic handler calling `store.read(..)` would not compile. The compiler warns about this (`async_fn_in_trait` lint).

Writing the desugared form, `fn read(..) -> impl Future<Output = ..> + Send`, puts the `Send` bound in the contract. Implementors may still write `async fn` in their `impl` blocks, as `InMemoryEventStore` does. The compiler checks that their futures are `Send`.

### Generics or `dyn`?

Your ADR 0003 (week 4) already chose how the CLI picks a store at run time. The API faces the same choice. `CommandHandler<S>` is generic. Every handler, router, and state type that holds it becomes generic too: `AppState<S>`, `fn router<S: EventStore>()`. In return you get static dispatch and no allocation.

The alternative is `Arc<dyn EventStore>`. But a trait with `-> impl Future` methods is **not dyn compatible**:

```rust,compile_fail
use std::future::Future;
use std::sync::Arc;

pub trait EventStore: Send + Sync {
    fn read(&self, stream: &str) -> impl Future<Output = Vec<u8>> + Send;
}

pub struct AppState {
    store: Arc<dyn EventStore>,
}

```

```text
error[E0038]: the trait `EventStore` is not dyn compatible
  |
5 |     fn read(&self, stream: &str) -> impl Future<Output = Vec<u8>> + Send;
  |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ ...because method `read`
  |                                     references an `impl Trait` type in its return type
```

The `dyn` object needs one concrete return type per method, and every implementor's future is a different type. To use `dyn`, return a boxed future:

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait DynEventStore: Send + Sync {
    fn read<'a>(&'a self, stream: &'a str) -> BoxFuture<'a, Vec<u8>>;
}

pub struct Fixed(Vec<u8>);

impl DynEventStore for Fixed {
    fn read<'a>(&'a self, _stream: &'a str) -> BoxFuture<'a, Vec<u8>> {
        Box::pin(async move { self.0.clone() })
    }
}

pub struct AppState {
    pub store: Arc<dyn DynEventStore>,
}
```

That is what the `async-trait` crate generates for you. One allocation per call is irrelevant next to a network round trip.

Rule of thumb for Liftlog: **generics** in the application layer (`CommandHandler<S>`), and pick concrete types in `main`. If generic parameters start to spread through every handler signature, switch the API state to `Arc<dyn ...>` with boxed futures. Both are defensible in an interview; know the trade-off.

## The orphan rule decides where impls go

You may implement a trait for a type only if your crate owns the trait **or** the type. This is the **orphan rule**. It guarantees that two crates cannot provide conflicting impls.

So in the `api` crate you cannot write `impl IntoResponse for DomainError`: `IntoResponse` belongs to axum, and `DomainError` belongs to `liftlog-domain`. Same error, smaller example:

```rust,compile_fail
use axum::response::{IntoResponse, Response};

impl IntoResponse for std::io::Error {
    fn into_response(self) -> Response {
        todo!()
    }
}

```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
```

This is not a nuisance; it is the architecture talking. The fix is a type the `api` crate owns, `ApiError`, with `From<CommandError>`. HTTP knowledge stays in the HTTP crate, and `domain` never imports axum.

## Where things live

| Thing | Crate | Why |
|---|---|---|
| `SetLogged`, `decide`, `evolve` | domain | pure business rules |
| `EventStore`, `ReadModelStore`, `Clock` traits | application | ports are owned by the core |
| `LogSetHandler` (load → decide → append → retry) | application | orchestration, no I/O types |
| `CommandContext` (correlation, causation) | application | crosses the HTTP/store boundary |
| `KurrentDbEventStore`, `PgReadModels`, migrations | infrastructure | technology |
| `InMemoryEventStore` | infrastructure (or application behind a `testing` feature) | used by tests of other crates |
| `LogSetRequest` DTO, `ApiError`, router, `main` | api | HTTP only |

> **Pitfall:** Do not let HTTP DTOs and domain commands be the same struct "to save typing". The day the API needs a new optional field, the domain changes too. Convert explicitly in the handler: `LogSetRequest` → `LogSet` command.

## Exercises

`exercises/src/architecture.rs` exercises 2–4 — an in-memory adapter for a `PlanRepository` port, a generic `PlanService<R>` with a conflict-retry loop, and generic axum handlers routed with `post(publish::<R>)`.

**Key points**

- Ports are traits owned by the core; adapters are types in outer crates; `main` is the composition root.
- Five crates (domain, application, infrastructure, api, cli), each directory named after its package, make dependency rules compile-time facts.
- Declare shared versions once in `[workspace.dependencies]`.
- Keep week 4's `fn ... -> impl Future<Output = T> + Send` port form so generic callers, such as axum handlers, can rely on `Send`.
- `impl Future` methods are not dyn compatible; use generics, or boxed futures for `dyn`.
- The orphan rule forces an `ApiError` newtype in the api crate, which is the boundary you want anyway.
