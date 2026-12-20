# Liftlog Architecture

## What you will learn

- The functional core / imperative shell split, and why it makes testing easy.
- Stream naming and how revisions give optimistic concurrency.
- How the command path works, step by step, including retries.
- How subscriptions and checkpoints feed the read models.
- The final hexagonal crate layout you reach in M5.

## Functional core, imperative shell

The core is pure. It has no I/O, no clock, no randomness. It is two functions per aggregate:

```rust
fn decide(state: &State, command: Command) -> Result<Vec<Event>, DomainError>;
fn evolve(state: State, event: &Event) -> State;
```

Current state is a left fold over the stream:

```rust
let state = events.iter().fold(State::default(), evolve);
```

The shell does everything else: load events, call the core, append events, retry, log, serve HTTP.

```mermaid
flowchart LR
    subgraph Shell["Imperative shell (async, I/O)"]
        API[HTTP / CLI] --> H[Command handler]
        H --> ST[(Event store)]
        ST --> SUB[Subscription] --> P[Projections] --> RM[(Read models)]
        API --> RM
    end
    subgraph Core["Functional core (pure)"]
        D[decide]
        E[evolve]
    end
    H -- "state, command" --> D
    D -- "events or error" --> H
    H -- "fold events" --> E
```

**Why it matters.** You test the core with plain values. Given events, when command, then events or error. No mocks, no Docker. Most of your tests live here.

> **Coming from Kotlin/Java:** This is like a Redux reducer, or a sealed-class state machine in Kotlin. The difference is that Rust's `match` forces you to handle every command in every state. Add a variant and the compiler lists every place to update.

## Streams

One stream per aggregate instance. The name is `<category>-<uuid>`:

| Aggregate | Stream name | Category |
|---|---|---|
| `Exercise` | `exercise-<uuid>` | `exercise` |
| `WorkoutPlan` | `workoutplan-<uuid>` | `workoutplan` |
| `WorkoutSession` | `session-<uuid>` | `session` |

Rules:

- The category has no dash. KurrentDB's system projections split on the first dash to build `$ce-<category>` streams.
- The UUID is the lowercase hyphenated form (`Uuid::to_string()`).
- Build names in one function. Do not format strings by hand all over the code.

```rust
pub fn stream_name(category: &str, id: Uuid) -> String {
    format!("{category}-{id}")
}
```

## Optimistic concurrency

Every event in a stream has a **revision**. The first event is revision 0. When you append, you say what you expect the stream to look like:

| You expect | `kurrentdb::StreamState` | Use when |
|---|---|---|
| Stream does not exist | `NoStream` | Create commands |
| Last event has revision `n` | `StreamRevision(n)` | Every other command |
| Anything | `Any` | Never in Liftlog |

If another writer appended first, the store rejects your append. You get a wrong-expected-version error. Nothing was written. You reload and try again.

### The command path

```mermaid
sequenceDiagram
    participant C as Caller
    participant H as Command handler
    participant S as Event store
    participant D as decide / evolve
    C->>H: command
    loop up to 3 attempts
        H->>S: read stream
        S-->>H: events, last revision n
        H->>D: fold evolve, then decide(state, command)
        D-->>H: Ok(events) or Err(domain error)
        alt domain error
            H-->>C: error (no retry)
        else no events
            H-->>C: ok, nothing to do
        else events
            H->>S: append(events, expected = n)
            alt success
                S-->>H: new revision
                H-->>C: ok
            else wrong expected version
                S-->>H: conflict, retry
            end
        end
    end
```

Rules:

- Retry only on conflict. Never retry a domain error. It will fail again.
- Cap retries (3 is fine). Return `Conflict` after that.
- `decide` runs again on every retry. It sees the new state. That is the point.

## Subscriptions and checkpoints

Read models follow the store through a **catch-up subscription** to `$all`. It first reads history from a position, then switches to live events. Use a filter so you receive only Liftlog streams: a stream-name prefix filter for `exercise-`, `workoutplan-`, and `session-`. This also skips system events (types starting with `$`).

```mermaid
sequenceDiagram
    participant P as Projector
    participant DB as Postgres
    participant K as KurrentDB
    P->>DB: read checkpoint for projection
    DB-->>P: position (or none)
    P->>K: subscribe to $all from position, filtered
    loop each event
        K-->>P: event at position p
        P->>DB: BEGIN
        P->>DB: update read model
        P->>DB: upsert checkpoint = p
        P->>DB: COMMIT
    end
```

Delivery is **at least once**. A crash between handling and checkpointing replays events. The transactional checkpoint closes that gap for Postgres. The read-model write and the checkpoint commit together, or not at all.

**Eventual consistency.** After a command returns, the read model may lag a few milliseconds. The API returns the new stream revision. A client that needs read-your-writes can wait until the projection passes that event. Week 5 covers the options.

Catch-up vs persistent subscriptions:

| | Catch-up | Persistent |
|---|---|---|
| Who stores the position | You | The server |
| Ordering | Strict, in order | Not guaranteed with many consumers |
| Use in Liftlog | All projections | Not used. Discussed in week 4 |

## Hexagonal layout (M5)

By M5 the code is a Cargo workspace with one crate per layer. Dependencies point inward. The domain depends on nothing of yours.

```text
capstone/
  Cargo.toml                    [workspace]
  docker-compose.yml
  crates/
    liftlog-domain/             Types, commands, events, decide, evolve, errors. Pure.
    liftlog-application/        Ports (EventStore, Clock, IdGen traits), command handlers, projection logic.
    liftlog-infrastructure/     Adapters: in-memory store, KurrentDB store, Postgres read models, upcasters.
      migrations/               sqlx migrations for the read models
    liftlog-api/                axum binary: routes, extractors, error mapping, projector task, config, tracing.
    liftlog-cli/                clap binary. Calls the application layer.
```

```mermaid
flowchart TB
    API[liftlog-api] --> APP[liftlog-application]
    CLI[liftlog-cli] --> APP
    API --> INFRA[liftlog-infrastructure]
    CLI --> INFRA
    INFRA --> APP
    APP --> DOM[liftlog-domain]
    INFRA --> DOM
```

| Crate | May depend on | Must not depend on |
|---|---|---|
| `liftlog-domain` | `serde`, `serde_json` (event codec), `uuid`, `chrono` (no `clock`), `thiserror` | `tokio`, `kurrentdb`, `sqlx`, `axum` |
| `liftlog-application` | domain, `std::future::Future` in trait signatures | `kurrentdb`, `sqlx`, `axum` |
| `liftlog-infrastructure` | domain, application, `kurrentdb`, `sqlx`, `tokio` | `axum`, `clap` |
| `liftlog-api` | all of the above, `axum`, `tower-http`, `tracing` | — |
| `liftlog-cli` | domain, application, infrastructure, `clap` | `axum` |

The directory name equals the package name, for example `crates/liftlog-domain/` holds package `liftlog-domain`.

Earlier milestones use fewer crates. Each week's `capstone.md` says when to split. The rule from day one: domain code has no I/O.

| Milestone | Crates under `capstone/crates/` |
|---|---|
| M1–M2 | `liftlog-domain` |
| M3–M4 | `liftlog-domain`, `liftlog-store` (the `EventStore` port and its adapters), `liftlog-app` (command handler, projections), `liftlog-cli` |
| M5–M6 | `liftlog-domain`, `liftlog-application`, `liftlog-infrastructure`, `liftlog-api`, `liftlog-cli` |

In M5 you rename and split the M3 crates. The `EventStore` trait moves from `liftlog-store` to `liftlog-application`, because ports belong to the layer that uses them. The in-memory and KurrentDB adapters move to `liftlog-infrastructure`. `liftlog-app` becomes `liftlog-application`. Week 5 Task 1 walks you through it.

### Ports

The application layer defines traits. Infrastructure implements them.

- `EventStore`: read a stream, append with expected revision. Sync in M3, async from M4. Async methods are written as `fn append(...) -> impl Future<Output = Result<...>> + Send`, so the futures can move across `tokio` threads. Week 4 explains why.
- `Clock`: returns `DateTime<Utc>`. Tests use a fixed clock.
- `IdGenerator`: returns new UUIDs. Tests use a sequence.
- `ReadModelQueries`: the queries the API needs.

Swapping the in-memory store for KurrentDB changes one line of wiring in `main`. If it changes more, a port leaks.

## Configuration

From M4 the binaries read configuration from environment variables. Use these names everywhere: code, tests, CI, and docs.

| Variable | Used from | Default | Meaning |
|---|---|---|---|
| `KURRENTDB_URL` | M4 | `kurrentdb://localhost:2113?tls=false` | KurrentDB connection string |
| `DATABASE_URL` | M5 | none (required by the API) | Postgres URL. `sqlx` also reads it at compile time |
| `LIFTLOG_HTTP_ADDR` | M5 | `0.0.0.0:8080` | Address the API binds to |
| `RUST_LOG` | M5 | `info` | `tracing-subscriber` filter |
| `LIFTLOG_LOG_FORMAT` | M5 | `pretty` | `pretty` or `json` |
| `LIFTLOG_SHUTDOWN_GRACE_SECS` | M5 | `10` | Seconds to drain work on shutdown |

## Serialization boundary

Domain events are a Rust enum per aggregate. Infrastructure maps them to and from KurrentDB records:

| Rust | KurrentDB |
|---|---|
| enum variant name | event type string (see [event-catalog.md](event-catalog.md)) |
| variant fields | JSON data |
| `EventMetadata` struct | JSON metadata |

Keep a single `fn event_type(&self) -> &'static str` per enum. Do not rely on `Debug` output or `std::any::type_name`. Those can change.

In M6, reading goes through the upcaster first: raw JSON + type + `schema_version` → current JSON → domain event.

## Snapshots (M6)

Liftlog streams are short. A session has at most about 200 events. Snapshots are not needed for speed. You add them in M6 to learn the pattern and to measure it with `criterion`. Store a snapshot in a side stream, for example `session_snapshot-<uuid>`, with the revision it covers. Load the snapshot, then read events after that revision.

## Key points

- Pure `decide` and `evolve` in the core. All I/O in the shell.
- One stream per aggregate: `exercise-<uuid>`, `workoutplan-<uuid>`, `session-<uuid>`.
- Append with the expected revision. Retry on conflict, never on domain errors.
- Projections use a filtered catch-up subscription and a transactional checkpoint.
- In M5, crates follow the hexagon: domain ← application ← infrastructure ← api/cli.
