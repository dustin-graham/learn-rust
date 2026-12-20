# Capstone M4 — KurrentDB and async

**What you will learn**

- Turn the sync M3 port (`EventStore`) into an async one with `Send` futures, and decide how to choose a store at run time without `dyn`.
- Implement the port on the `kurrentdb` crate: expected revisions, reads, error mapping, metadata.
- Feed projections from a filtered catch-up subscription to `$all`, using tokio tasks and bounded channels.
- Shut the whole thing down gracefully.
- Write integration tests that need a real server, without breaking `cargo test` for everyone else.

**Time:** the weekend block (about 6–7 hours after lesson 11). **Builds on:** M3.

## Where you start

M4 starts exactly from M3's end state, in `capstone/`:

- `liftlog-domain` (M1–M2): value types, the `Aggregate` trait on the marker types `Exercise`, `WorkoutPlan`, `WorkoutSession`, `DomainEvent::event_type`, and `codec::encode`/`decode`. **It does not change in M4.**
- `liftlog-store`: the **sync** `EventStore` trait (`append`, `read_stream`, `read_all`), `StreamName`, `ExpectedRevision { Any, NoStream, StreamExists, Exact(u64) }`, `EventData`, `RecordedEvent`, `AppendResult`, `StoreError::WrongExpectedRevision { stream, expected, actual }`, and `MemoryEventStore` behind the `memory` feature. It does not depend on the domain.
- `liftlog-app`: `CommandHandler<S: EventStore>` (load, fold, decide, append, retry up to `max_attempts`), `HandleError`, the `Projection` trait (`name()`, `apply(&RecordedEvent)`), and three read models: `ExerciseCatalog`, `PlanCatalog`, `PersonalRecords`.
- `liftlog-cli`: a `clap` CLI that keeps events in a JSON-lines file and loads them with `MemoryEventStore::from_recorded`.
- ADR `capstone/docs/adr/0003-event-store-port.md`, status Proposed.

M4 keeps these crate names. Week 5 renames and splits them (`liftlog-store` → `liftlog-infrastructure`, `liftlog-app` → `liftlog-application`).

## Where you finish

```text
liftlog (CLI)  --store memory | kurrent
   │
   ├── command ──► CommandHandler<AnyStore> ──► MemoryEventStore | KurrentEventStore ──► KurrentDB
   │                                                                                       │
   └── records / plans / watch                                                             │ $all, filtered
         ▲                                                                                 ▼
         │  query + oneshot      ┌────────────────────────┐   bounded mpsc<Feed>   ┌──────────────────┐
         └──────────────────────►│ projector task         │◄───────────────────────│ subscription task│
                                 │ owns the read models   │                        │ (catch-up, retry)│
                                 │ and the checkpoint     │                        └──────────────────┘
                                 └────────────────────────┘
                    watch<bool> shutdown ──► every task
```

Read first: lessons 07–11, and `capstone/docs/architecture.md` (sections "Optimistic concurrency" and "Subscriptions and checkpoints").

## Setup

```bash
cd capstone
docker compose up -d
docker compose ps            # wait for kurrentdb: healthy
curl -i http://localhost:2113/health/live   # 204 No Content
```

Connection string: `kurrentdb://localhost:2113?tls=false`. The UI at <http://localhost:2113> lets you browse streams. Use it to check your events and metadata.

Dependencies to add where they belong. Add the versions to `[workspace.dependencies]` first:

```toml
# liftlog-store: the KurrentDB adapter, behind a `kurrent` feature
kurrentdb = { version = "1.2", optional = true }
tokio = { version = "1", features = ["sync", "macros"] }

# liftlog-app: the projector task
tokio = { version = "1", features = ["sync", "macros", "rt", "time"] }

# liftlog-cli
tokio = { version = "1", features = ["full"] }
clap = { version = "4", features = ["derive", "env"] }

# everywhere you need new event ids
uuid = { version = "1", features = ["v4", "v7", "serde"] }
```

`kurrentdb` 1.2 needs no `protoc`. The domain crate must still not depend on `tokio` or `kurrentdb`.

## Tasks

### 1. Make the `EventStore` port async

Change the trait so each method returns a `Send` future:

```rust,ignore
pub trait EventStore: Send + Sync {
    fn append(
        &self,
        stream: &StreamName,
        expected: ExpectedRevision,
        events: Vec<EventData>,
    ) -> impl Future<Output = Result<AppendResult, StoreError>> + Send;

    fn read_stream(
        &self,
        stream: &StreamName,
    ) -> impl Future<Output = Result<Vec<RecordedEvent>, StoreError>> + Send;

    fn read_all(&self) -> impl Future<Output = Result<Vec<RecordedEvent>, StoreError>> + Send;
}
```

- Keep every M3 type name. Only the signatures change.
- Implementations may write `async fn`. The trait may not: write the desugared `-> impl Future<Output = ..> + Send`.
- Put a doc comment on the trait that explains why (lesson 09). A native `async fn` in a trait hides whether its future is `Send`. Generic callers then cannot `tokio::spawn` it, and they have no way to add the bound themselves. Writing `+ Send` in the trait moves the check to each implementation.
- Also explain the cost in the comment: a trait with `-> impl Future` methods is **not dyn compatible**. `Box<dyn EventStore>` no longer compiles.
- Use **your own** `ExpectedRevision` in the port, not `kurrentdb::StreamState`. The port must not leak the adapter.

Week 5 keeps exactly this form, so get it right now.

**Choosing a store at run time.** The CLI picks the store from a flag. Pick one approach and record it in ADR 0003 (below):

- **A. Enum dispatch (recommended).** `enum AnyStore { Memory(MemoryEventStore), Kurrent(KurrentEventStore) }` implements `EventStore` by matching and awaiting the inner store. No boxing. A closed set of stores is exactly your situation.
- **B. Generic `main`.** Build the store from the flag, then call `run(store).await` where `run<S: EventStore>`. Monomorphizes the app twice.
- **C. Boxed futures.** A second trait `DynEventStore` returning `Pin<Box<dyn Future<Output = ..> + Send + '_>>`, with a blanket impl for every `T: EventStore`. Mention `async-trait` as the macro that does this.

**Finish ADR 0003.** Open `capstone/docs/adr/0003-event-store-port.md` from M3. Add the async decision: the `-> impl Future + Send` form, the dyn-compatibility consequence, and your choice among A, B, and C with the options you rejected. Set the status to **Accepted**. From now on, a change to this decision needs a new ADR that supersedes it.

### 2. Port the in-memory store and the handler

- `MemoryEventStore` keeps its data behind `std::sync::Mutex` (not tokio's). Never hold the guard across an `.await`. Its methods do no I/O, so the guard never needs to cross one. Make it `Clone` (an `Arc` inside) so tasks can share it.
- The M3 test `assert_send_sync::<MemoryEventStore>()` still passes. Add one more compile-time check: a future returned by `append` is `Send` (`fn assert_send<T: Send>(_: &T) {}`).
- `CommandHandler::handle` becomes `async`. The algorithm does not change: read, fold, decide, append with the expected revision, retry only on `WrongExpectedRevision`, at most `max_attempts` (default 3), then `HandleError::Conflict`.
- Convert every M3 store and handler test to `#[tokio::test]`. Write the store tests as one generic `async fn` per behaviour (`async fn appends_with_no_stream<S: EventStore>(store: S)`). Task 8 runs the same functions against KurrentDB.
- Add a handler test with `flavor = "multi_thread"`: 10 concurrent `LogSet` commands on one session against the in-memory store, each in its own task. Each command either succeeds or returns `Conflict` after `max_attempts`. Assert that the stream holds exactly one `SetLogged` per success. No lost updates, no duplicates.

### 3. Add event metadata

Every appended event carries the metadata from `capstone/docs/event-catalog.md`. The JSON keys are `$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at`.

- Define `EventMetadata` in `liftlog-store`. It is about events in a store, not about workouts. Rust fields stay snake_case; use `#[serde(rename = "$correlationId")]` and `#[serde(rename = "$causationId")]` for the two ids (lesson 10).
- Write a golden test for the metadata JSON. It pins the `$` keys.
- `EventData` gains `metadata: EventMetadata`. `RecordedEvent` gains `metadata: Option<EventMetadata>` with `#[serde(default)]`. Events written by other tools may have none, and your M3 JSON-lines files load unchanged.
- `RecordedEvent::position` and `AppendResult::position` change from `u64` to your own `Position { commit: u64, prepare: u64 }`. KurrentDB needs both numbers to resume a subscription (lesson 11). Derive `Ord`, with `commit` as the first field. `MemoryEventStore` sets both to its log index.
- Add a `CommandContext { command_id, correlation_id, actor, occurred_at }` in `liftlog-app`. The CLI creates one per invocation: `actor = "system:cli"`, and `correlation_id = command_id` when there is no outer request. `handle` takes `&CommandContext` as its first argument.
- For events produced by a command: `causation_id = command_id`.
- Write a helper for the reaction case now, even though nothing uses it until later: metadata *caused by* a stored event keeps that event's correlation id and uses the event's **id** as causation id. (Exercise `event_store::Metadata` rehearsed both rules.)
- Event ids become UUID v7 (`Uuid::now_v7()`): time-ordered, so they index well. Generate them **once per decision**, before the append. A network-level retry of the same append must reuse them. A conflict retry decides again and gets new ids.

### 4. Implement `KurrentEventStore`

Put it in `liftlog-store`, module `kurrent`, behind a `kurrent` cargo feature (like `memory` in M3). The struct holds a `kurrentdb::Client`. Clone the client; do not rebuild it. Import the crate as `use kurrentdb as kdb;`, because its `EventData` and `RecordedEvent` names clash with yours (lesson 11).

- **`append`**: map `ExpectedRevision` → `kdb::StreamState`, all four variants. Build each event with `kdb::EventData::json(event_type, &data)?.id(event_id).metadata_as_json(&metadata)?`. The event type string is the one `codec::encode` returned, never a `Debug` string. Return an `AppendResult` from `WriteResult::next_expected_version` and `WriteResult::position`.
- **Map errors at the edge**: `kdb::Error::WrongExpectedVersion { expected, current }` → your `StoreError::WrongExpectedRevision { stream, expected, actual }` (the handler retries it). Add a `StoreError::Serialization` variant for serde failures. Everything else → `StoreError::Backend(..)` (no blind retry).
- **`read_stream`**: read forwards from the start. `kdb::Error::ResourceNotFound` means "no stream yet": return an empty `Vec`, exactly like the memory store. Decode data **and** metadata in one `to_recorded` function.
- **`read_all`**: read `$all` forwards and skip system events (stream names that start with `$`). The CLI uses it only in tests and for `liftlog events`. Projections use the subscription (task 5).
- No `kurrentdb` type appears in the trait, in `liftlog-app`, or in the domain.

### 5. Async projections from a catch-up subscription

Keep M3's `Projection` trait and read models as they are: `name()` and `apply(&RecordedEvent)`. Only the delivery changes. (`read-models.md`: "Keep the projection logic the same across all three.")

Define one message type for the feed in `liftlog-store`:

```rust,ignore
pub enum Feed {
    Event(RecordedEvent),
    CaughtUp,
}
```

Build two tasks:

1. **Subscription task** (`liftlog-store`, module `kurrent`). `client.subscribe_to_all(..)` with `SubscriptionFilter::on_stream_name()` and the prefixes `exercise-`, `workoutplan-`, `session-`, plus `RetryOptions::default().retry_forever()`. Start from `StreamPosition::Start`, or from a checkpoint (`StreamPosition::Position(..)`; the start is exclusive). Convert each event with `to_recorded` and send `Feed::Event` on a **bounded** `mpsc` channel. On `SubscriptionEvent::CaughtUp`, send `Feed::CaughtUp`.
   For `--store memory`, write a tiny feeder instead: send every event from `read_all()`, then `Feed::CaughtUp`.
2. **Projector task** (`liftlog-app`, module `projector`). It **owns** the three read models and a checkpoint (`Option<Position>`). It is the only code that touches them, so no `Mutex` is needed. It `select!`s over three inputs: the feed, a query channel, and shutdown.
   - It skips any event at or below its checkpoint, so redelivery is harmless.
   - Queries arrive as messages that carry a `oneshot::Sender` for the answer (lesson 08's actor pattern). For example, `Query::Records { athlete, reply }`.
   - It answers `Query::WaitCaughtUp { reply }` only after it has applied `Feed::CaughtUp`. The channel is FIFO, so every earlier event is applied by then.

Rules:

- All channels are bounded (start with 256). A slow projector must slow the subscription down, not grow memory.
- Checkpoints stay in memory this week. Week 5 moves them to Postgres, in the same transaction as the read model.

### 6. Graceful shutdown

- One `watch::channel(false)` for shutdown, cloned into every task.
- `tokio::signal::ctrl_c()` flips it.
- The subscription task `select!`s on `shutdown.changed()` and the next subscription event. On shutdown it returns, which drops the subscription and its `mpsc::Sender`. The projector sees the closed feed and stops too.
- `main` joins all tasks through a `JoinSet` inside `tokio::time::timeout(Duration::from_secs(5), ..)`. On timeout it prints the stragglers and drops the set, which aborts them.
- On the way out, the projector prints its final checkpoint. Run `liftlog watch` twice to see the restart point. (It starts from `Start` again, because the checkpoint is not saved yet.)

### 7. Wire up the CLI

- `main` becomes `#[tokio::main] async fn main()`. Create the `kurrentdb::Client` inside it.
- Global flags:
  - `--store memory|kurrent` (a `ValueEnum`; default `memory`, so your M3 CLI tests keep working without Docker).
  - `--kurrentdb-url <URL>`, also read from the environment variable `KURRENTDB_URL` (`#[arg(long, env = "KURRENTDB_URL", default_value = "kurrentdb://localhost:2113?tls=false")]`). Week 5's config uses the same variable.
- With `--store memory`, the JSON-lines file still works as in M3. With `--store kurrent`, there is no file: KurrentDB is the source of truth.
- Write commands run the handler once and print the new id, the revision, and the correlation id.
- Query commands (`records`, `plans`, `exercise list`) start the feed and the projector, send `WaitCaughtUp`, query, print, and shut down.
- New: `liftlog watch` runs the projector live and prints one line per projected event until Ctrl-C.

### 8. Integration tests against KurrentDB

Put them in `liftlog-store`'s `tests/` folder (for example `crates/liftlog-store/tests/kurrentdb_store.rs`), with `required-features = ["kurrent"]` on the `[[test]]` entry. Gate every test:

```rust,ignore
#[tokio::test]
#[ignore = "needs KurrentDB: cd capstone && docker compose up -d && cargo test --all-features -- --ignored"]
async fn second_create_conflicts() { /* ... */ }
```

Read the URL from `KURRENTDB_URL`, with the compose URL as the default. Use a fresh UUID in every stream name, so tests never collide and never need cleanup.

Required tests:

1. **Same contract.** Run your generic store test functions from task 2 against `KurrentEventStore`. Both stores must pass the same suite.
2. **Round trip.** Append two events to a new `session-<uuid>` with `NoStream`. Read them back. Payloads, event types, revisions (0 and 1), event ids, and all five metadata fields match.
3. **Conflict mapping.** A second `NoStream` append to the same stream returns `StoreError::WrongExpectedRevision` with `actual == Some(1)`.
4. **Idempotent retry.** Append a batch with fixed event ids and `NoStream`. Append the identical batch again with `NoStream`. The second call succeeds, and the stream still has exactly two events.
5. **Missing stream.** Reading `session-<new uuid>` returns an empty `Vec`.
6. **Subscription.** Start the subscription task from `Start` with a bounded channel. Append `SessionStarted` and `SetLogged` to a fresh session. Within 10 seconds (`tokio::time::timeout`) both events arrive on the channel, in revision order. (Ignore events from other streams.) Then flip the shutdown flag: the task returns within 5 seconds and the channel closes.

These tests live in `liftlog-store`, so they cannot use the projector in `liftlog-app` (that would be a dependency cycle). Test the projector itself in `liftlog-app` with the memory feeder. Check the full path by hand with `liftlog records --store kurrent`.

`cargo test` without Docker must still pass. The gated tests show as ignored.

## Acceptance criteria

- [ ] `EventStore` uses `-> impl Future<Output = ..> + Send` methods, with a doc comment that explains why. The domain crate has no `tokio` or `kurrentdb` dependency.
- [ ] M3 type names are unchanged: `ExpectedRevision`, `EventData`, `RecordedEvent`, `AppendResult`, `StoreError::WrongExpectedRevision`, `MemoryEventStore`, `Projection`.
- [ ] ADR 0003 is Accepted and records the async form, the dyn-compatibility choice, and the rejected options.
- [ ] The store and handler tests pass under `#[tokio::test]`, including the multi-threaded no-lost-updates test.
- [ ] Every stored event has a UUID v7 id and the five metadata fields, visible in the KurrentDB UI. The two ids appear as `$correlationId` and `$causationId`.
- [ ] `WrongExpectedVersion` becomes `WrongExpectedRevision`, which the handler retries at most `max_attempts` times. Domain errors are never retried.
- [ ] A missing stream loads as a new aggregate.
- [ ] The projector owns the read models, is fed by a filtered catch-up subscription over a bounded channel, and uses no `Mutex`.
- [ ] The projector skips events at or below its checkpoint.
- [ ] `liftlog watch` stops within 5 seconds of Ctrl-C and prints its final checkpoint.
- [ ] `liftlog records` against KurrentDB shows the same result as with `--store memory` for the same commands.
- [ ] All integration tests pass with `cargo test --all-features -- --ignored` while compose is up. `cargo test` passes without Docker.
- [ ] `cargo fmt --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` are clean.

## Hints

<details><summary>Hint — enum dispatch for the store</summary>

Each method of `AnyStore` is one `match self` with an arm per variant. Each arm awaits the inner store. The impl may use `async fn`. Ask yourself why the result still satisfies the trait's `+ Send`: what must be true of both inner futures?
</details>

<details><summary>Hint — "future cannot be sent between threads safely"</summary>

Read the note under the error. It names the value held across an `.await`: usually a `MutexGuard`, an `Rc`, or a `&` to something that is not `Sync`. Shrink the guard's scope with a block, or copy the data out before awaiting.
</details>

<details><summary>Hint — one decode function</summary>

`read_stream`, `read_all`, and the subscription all turn a `kdb::RecordedEvent` into your `RecordedEvent`. Write that conversion once. A missing or broken metadata document is not the same failure as broken data. Decide what each one means for a projection that must not crash on one bad event.
</details>

<details><summary>Hint — testing the subscription without flakiness</summary>

Other tests write to the same database. Filter what you assert on by your fresh stream id. Wrap the wait in `tokio::time::timeout`, and poll the projector every 50 ms instead of sleeping a fixed time.
</details>

## Pitfalls

- **Creating the client outside the runtime.** `kurrentdb::Client::new` calls `Handle::current()` and panics without a tokio runtime. Create it inside `#[tokio::main]` (or inside the test).
- **`?` on `Client::new` with `anyhow`.** It returns `eyre::Result`, which `?` does not convert into `anyhow::Error`. Use `.map_err(|e| anyhow::anyhow!(e))` (lesson 11).
- **Forgetting `stream_state`.** The default is `StreamState::Any`: no concurrency check, and only best-effort idempotency. Every aggregate append sets it.
- **New event ids on network retries.** That defeats deduplication. Ids are created once per decision.
- **`rename_all = "camelCase"` on the metadata.** It gives `correlationId` without the `$`. The golden test catches it.
- **Unbounded channels.** A replay of a large `$all` can flood memory.
- **Assuming the read model is current after a write.** It is eventually consistent. Query commands wait for caught-up; tests poll.

## Stretch goals

- One task per projection, with a router task that fans each feed message out to every projection's own bounded channel. What happens to the slowest projection's peers?
- Add a `WeeklyVolume` read model (`read-models.md`): Σ reps × load in grams per ISO week of `logged_at`, shown in kg. Sets from abandoned sessions count.
- Persist the checkpoint to a local file (`serde_json`) so `watch` resumes where it stopped. Note what goes wrong if the process crashes between applying and saving (at-least-once).
- Run two `liftlog watch` processes. Then sketch on paper how a persistent subscription would change the design, and why ordering would suffer.
- A process manager that reacts to a projected PR by appending a new event, with `$causationId` = the `SetLogged` event id. The event type is not in the catalog, so document it first. What stops it from emitting the same PR twice after a restart?

## Key points

- The port is async with `-> impl Future<Output = ..> + Send`. Implementations may use `async fn`; the trait must state `Send`.
- Such a trait is not dyn compatible. A closed set of stores is an enum (`AnyStore`), recorded in ADR 0003.
- Map adapter types and errors at the edge. Only `liftlog-store`'s `kurrent` module sees `kurrentdb`.
- Metadata keys are `$correlationId` and `$causationId` on the wire, snake_case in Rust.
- One task owns the read models; channels are bounded; a `watch` channel shuts everything down.
- Real-server tests are `#[ignore]`d and use unique stream names, so `cargo test` stays green without Docker.
