# Capstone Milestone M3 — Event store, command handling, projections, and a CLI

**What you will learn**

- To define a storage port (`EventStore`) whose semantics match KurrentDB: streams, revisions, expected revision, a global order.
- To implement it in memory with the right interior mutability, behind a `&self` API.
- To write the imperative shell around your pure domain: load → fold → decide → append, with retry on conflict.
- To build read models (projections) from the global event log.
- To ship a `clap` CLI that runs commands and shows read models.

**Time:** the weekend block (about 8–10 hours). **Builds on:** M2.

## Where you are

After M2 your workspace has a `liftlog-domain` crate with:

- Value types (`Load` in grams, `Reps`, `Rpe`, the id newtypes) that validate on construction.
- Three marker types, `Exercise`, `WorkoutPlan`, and `WorkoutSession`, that implement the `Aggregate` trait.
- For each, a command enum, an event enum, and a typed `thiserror` error (`ExerciseError`, `PlanError`, `SessionError`).
- The `DomainEvent` trait (`event_type()`), and the `codec` module (`encode` / `decode`).
- Golden JSON tests and property tests.

M3 adds no business rules. It adds the **imperative shell**: storage, a
command handler, read models, and a user interface. The domain stays pure:
no I/O, no clocks, no `clap`, no locks.

### The M2 pieces this milestone uses

M3 uses the `Aggregate` trait exactly as you wrote it in M2. Recap of the parts the shell calls:

```text
pub trait Aggregate {
    const CATEGORY: &'static str;          // "exercise", "workoutplan", "session"
    type Id: Copy + std::fmt::Display;
    type Command;
    type Event: DomainEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    type State: Default;

    fn decide(state: &Self::State, command: Self::Command) -> Result<Vec<Self::Event>, Self::Error>;
    fn evolve(state: Self::State, event: &Self::Event) -> Self::State;
    fn replay<'a, I>(events: I) -> Self::State where ...;       // default method
    fn handle(history: &[Self::Event], command: Self::Command)
        -> Result<Vec<Self::Event>, Self::Error>;                 // default method
    fn stream_name(id: Self::Id) -> String;                      // default method
}
```

And from the `codec` module:

- `codec::encode(&event)` gives `(event_type, data)`, where `data` is a `serde_json::Value`.
- `codec::decode::<E>(event_type, data)` gives the event back, or a `CodecError`.

Nothing in the domain changes this week. Two consequences for the shell:

- `decide` takes the command **by value**. The handler may decide more than once when it retries after a conflict. So the handler asks for `A::Command: Clone` in its own `where` clause. The bound sits where it is used, not on the trait (the M2 pitfall).
- The marker type is never a value. The shell calls associated functions: `A::handle(&history, command)`, `A::stream_name(id)`.

## Why the trait is synchronous this week

The real store, KurrentDB, is a network service. Its Rust client (`kurrentdb`)
is `async`. So the final `EventStore` trait will be async. **In M3 you write
it synchronous on purpose. Week 4 converts it to async.**

The trade-off:

| Sync now | Async now |
|---|---|
| You focus on this week's topics: ownership, interior mutability, trait design. | You would need futures, executors, `Send` bounds, and `async fn` in traits before you learn them. |
| The in-memory store needs no runtime. Tests are plain `#[test]`. | Every test needs `#[tokio::test]`. |
| The migration in week 4 touches every signature (`-> impl Future<Output = ..> + Send` in the trait, `.await` at call sites). | No migration later. |

The migration is mechanical if you follow three rules now:

1. **Return owned data.** `read_stream` returns `Vec<RecordedEvent>`, not an
   iterator or a reference tied to a lock guard. Guards must never escape a
   method (and in async code they must never be held across an `.await`).
2. **Take `&self`.** A store is a shared handle, like a database pool. Week 4
   shares it across tasks with `Arc`.
3. **Make the in-memory store `Send + Sync`.** Use `Mutex` or `RwLock`, not
   `RefCell`. Then it can sit behind an `Arc` and move between threads.

## Target layout

```text
capstone/
  Cargo.toml                    [workspace] members = ["crates/*"]
  crates/
    liftlog-domain/             M1–M2. No changes.
    liftlog-store/              NEW. EventStore trait, types, errors, MemoryEventStore.
    liftlog-app/                NEW. Command handler, projections.
    liftlog-cli/                NEW. clap binary + JSON-lines persistence.
```

Dependency direction: `liftlog-cli` → `liftlog-app` → (`liftlog-domain`,
`liftlog-store`). `liftlog-store` does **not** depend on the domain: it stores
JSON payloads and knows nothing about workouts. That keeps it reusable and
makes the KurrentDB adapter in week 4 a drop-in sibling.

Week 5 reshapes the workspace into the final hexagonal layout. There,
`liftlog-store` becomes part of `liftlog-infrastructure`, and `liftlog-app`
becomes `liftlog-application`. The trait moves with it. Keep the M3 names
until then: the split is clearer once you have a second adapter (week 4)
and an HTTP API (week 5).

Put `#![forbid(unsafe_code)]` at the top of every `lib.rs` and `main.rs`.

## Tasks

### T1 — Workspace and crates

- Add the three new crates. Use `[workspace.dependencies]` for shared versions
  (`serde`, `serde_json`, `thiserror`, `uuid` with `v4` and `serde`, `chrono`
  with `serde`, `clap` with `derive`, `anyhow` for the binary only).
- In `liftlog-store`, put the in-memory implementation in a `memory` module
  behind a default-on cargo feature `memory`. Re-export the public types at the
  crate root (`pub use`), and keep internal modules private.

### T2 — Store types (`liftlog-store`)

Define these types. Derive `Debug`, `Clone`, `PartialEq` where sensible, and
`Serialize`/`Deserialize` on the two event types.

- `StreamName` — a newtype over `String` in the form `<category>-<uuid>`.
  Constructor `StreamName::new(category: &str, id: Uuid)`, plus `as_str()`,
  `category()`, `Display`, and `FromStr` (validate the format).
- `ExpectedRevision` — `Any`, `NoStream`, `StreamExists`, `Exact(u64)`.
  These are the same four options KurrentDB offers.
- `EventData` — what you append: `event_id: Uuid`, `event_type: String`,
  `data: serde_json::Value`. No metadata yet: week 4 adds correlation and
  causation ids.
- `RecordedEvent` — what you read back: `stream: StreamName`, `revision: u64`,
  `position: u64`, `event_id: Uuid`, `event_type: String`,
  `data: serde_json::Value`, `recorded_at: chrono::DateTime<Utc>`.
- `AppendResult` — `next_expected_revision: u64` (the revision of the last
  event written) and `position: u64` (the global position of the last event).
- `StoreError` (`thiserror`) — at least
  `WrongExpectedRevision { stream: StreamName, expected: ExpectedRevision, actual: Option<u64> }`
  (`actual: None` means the stream does not exist), `InvalidStreamName(String)`
  for `FromStr`, and a catch-all `Backend(String)` for future adapters.

Revision rules (match KurrentDB):

- Revisions are per stream and start at **0**. The first event is revision 0.
- `Exact(n)` means "the last event in the stream has revision `n`".
- `NoStream` means "the stream has no events". `StreamExists` means "it has at least one".
- Positions are global and strictly increasing in append order. Do not rely on
  them being contiguous: KurrentDB's are not.

### T3 — The `EventStore` trait

```rust,ignore
pub trait EventStore {
    /// Appends `events` atomically if `expected` matches the stream's current revision.
    fn append(
        &self,
        stream: &StreamName,
        expected: ExpectedRevision,
        events: Vec<EventData>,
    ) -> Result<AppendResult, StoreError>;

    /// All events of one stream, in revision order. Unknown stream: empty Vec.
    fn read_stream(&self, stream: &StreamName) -> Result<Vec<RecordedEvent>, StoreError>;

    /// Every event in every stream, in global (append) order.
    fn read_all(&self) -> Result<Vec<RecordedEvent>, StoreError>;
}
```

Document each method with `# Errors`. Decide and document what an append of
zero events does (recommended: check `expected`, write nothing, return the
current revision; reject it with an error if the stream does not exist).

Write the trait first, then its tests (T4) against it, then the implementation.

### T4 — `MemoryEventStore`

- Methods take `&self`. Choose `Mutex<Inner>` or `RwLock<Inner>`, and write a
  three-sentence justification in the type's doc comment. (Lesson 3 compares them.)
- The expected-revision check and the write happen under **one** lock
  acquisition. Otherwise two appends can both pass the check.
- Suggested internals: one global `Vec<RecordedEvent>` (the `$all` log) plus a
  `HashMap<StreamName, Vec<usize>>` of indices into it. That is the arena idea
  from fundamentals section 5: data stored once, linked by index.
- `MemoryEventStore::from_recorded(Vec<RecordedEvent>)` rebuilds a store from a
  saved log (the CLI needs it). Validate that revisions and positions are consistent.
- Add a compile-time check that the store is thread-safe:

  ```rust
  #[test]
  fn store_is_send_and_sync() {
      fn assert_send_sync<T: Send + Sync>() {}
      assert_send_sync::<MemoryEventStore>();
  }
  ```

### T5 — Command handler (`liftlog-app`)

A generic handler that runs any aggregate's command against any store:

```rust,ignore
pub struct CommandHandler<S> {
    store: S,
    max_attempts: u32,
}

impl<S: EventStore> CommandHandler<S> {
    pub fn handle<A>(
        &self,
        id: A::Id,
        command: A::Command,
    ) -> Result<Handled<A::Event>, HandleError<A::Error>>
    where
        A: Aggregate,
        A::Command: Clone,
    {
        todo!("T5: load, fold, decide, append, retry")
    }
}
```

A caller names the aggregate with turbofish:
`handler.handle::<WorkoutPlan>(plan_id, PlanCommand::PublishPlan { .. })`.

Algorithm, per attempt:

1. **Load:** build the stream name from `A::stream_name(id)` (parse it into a
   `StreamName`) and call `read_stream`. Decode each record with
   `codec::decode::<A::Event>(&record.event_type, record.data.clone())`.
   Remember the last revision.
2. **Fold and decide:** `A::handle(&history, command.clone())`. It replays
   and decides in one call (your M2 default method). A domain error returns at
   once. Do not retry it.
3. **No-op:** if `decide` returns no events, return without appending. This is
   how already-done commands look (`PublishPlan` on a published plan).
4. **Append:** map each event to `EventData` with a new `Uuid::new_v4()` and
   `codec::encode(&event)`. Expected revision: `NoStream` if the stream was
   empty, else `Exact(last_revision)`.
5. **Retry:** on `WrongExpectedRevision`, start again from step 1, up to
   `max_attempts` attempts in total (default 3, as in `capstone/docs/commands.md`).
   Then return `HandleError::Conflict`.

`HandleError<E>` (`thiserror`) separates `Domain(E)`, `Conflict { stream, attempts }`,
`Store(StoreError)`, and `Codec(CodecError)`. Callers react differently
to each: a domain error is the user's fault, a conflict may succeed later, a
store error is an outage, a codec error is a bug or a schema mismatch.

`Handled<E>` returns at least the new events and the new revision (or `None`
for a no-op). Return what your CLI needs.

Why retrying is safe here: `decide` is pure, and each attempt decides again on
fresh state. If another writer published the plan in the meantime, the retry
may now *reject* the command. That is the correct outcome.

### T6 — Projections (`liftlog-app`)

```rust,ignore
pub trait Projection {
    fn name(&self) -> &'static str;
    fn apply(&mut self, event: &RecordedEvent) -> Result<(), ProjectionError>;
}
```

A projection decodes the events it cares about (use `stream.category()` and
`event_type` to filter, then deserialize `data`) and ignores the rest.
Write a runner that feeds `read_all()` to several projections:
`fn run(store: &impl EventStore, projections: &mut [&mut dyn Projection])`.
(A mixed set of projections is a natural trait-object use; lesson 8.)

Build three read models:

1. **`ExerciseCatalog`** — id → current name, category, equipment. Handles
   `ExerciseCreated` and `ExerciseRenamed`.
2. **`PlanCatalog`** — id → name, status (Draft / Published / Archived), and the
   ordered exercise list. Handles every plan event.
3. **`PersonalRecords`** — per athlete and exercise: the best **estimated
   one-rep max** and the set that produced it. (`SetLogged` has no athlete id.
   Remember each session's athlete from `SessionStarted`.)
   - Epley formula, as in `capstone/docs/read-models.md`: for `reps >= 2`,
     `e1rm = load × (1 + reps / 30)`. For `reps == 1`, `e1rm = load` exactly.
     Ignore sets with zero reps or zero load: they never set a record.
   - `SetCorrected` replaces the set's values. A correction can *lower* a record,
     so keep each set's current values (keyed by `set_id`) and recompute the best
     for that exercise.
   - Sets from an abandoned session **still count**. The lift happened.
     `SessionAbandoned` changes the session's status, not its sets.
   - Keep loads as `Load` (integer grams). Compute e1RM in `f64` kilograms.
     Compare unrounded values; round only for display.

### T7 — The CLI (`liftlog-cli`)

A `clap` derive CLI. Keep the binary thin: `main.rs` parses and calls
`liftlog_cli::run(cli, &mut out) -> anyhow::Result<()>` in the crate's
`lib.rs`, so tests can call `run` directly.

Persistence: the memory store dies with the process, so the CLI keeps a
JSON-lines file (one `RecordedEvent` per line). Global option
`--data <PATH>` (default `.liftlog/events.jsonl`). On start, load the file into
`MemoryEventStore::from_recorded`. After a successful command, append only the
new events to the file. (The file is a stand-in for KurrentDB until week 4.)

Commands (adapt names to your domain; keep the shape). Fields follow
`capstone/docs/commands.md`:

```text
liftlog exercise create <NAME> --category <CATEGORY> [--equipment <E>] --muscle <M>...
liftlog exercise rename <EXERCISE_ID> <NEW_NAME>
liftlog exercise retire <EXERCISE_ID>
liftlog exercise list

liftlog plan draft <NAME> --author <ATHLETE_ID>
liftlog plan add-exercise <PLAN_ID> <EXERCISE_ID> --sets 5 --reps 5 [--load-kg 100] [--rest-secs 180]
liftlog plan remove-exercise <PLAN_ID> <PLANNED_EXERCISE_ID>
liftlog plan publish <PLAN_ID>
liftlog plan archive <PLAN_ID>
liftlog plan list
liftlog plan show <PLAN_ID>

liftlog session start --athlete <ATHLETE_ID> [--plan <PLAN_ID>]
liftlog session log-set <SESSION_ID> <EXERCISE_ID> --reps 5 --load-kg 100 [--rpe 8]
liftlog session correct-set <SESSION_ID> <SET_ID> --reps 5 --load-kg 102.5 [--rpe 8]
liftlog session complete <SESSION_ID>
liftlog session abandon <SESSION_ID>

liftlog records [--athlete <ATHLETE_ID>] [--exercise <EXERCISE_ID>]
liftlog events [--stream <STREAM>]
```

- The CLI is part of the shell, so it reads the clock and makes new ids
  (`Utc::now()`, `Uuid::new_v4()`) and puts them in the command. `decide` never does.
- The CLI takes kilograms (`--load-kg 102.5`) and converts to a `Load` in grams.
  The domain never sees kilograms.
- Creating commands print the new id on stdout, so scripts can capture it.
  `log-set` prints the new `set_id`.
- Cross-aggregate checks live here, not in `decide` (`commands.md`, "Application
  layer"). `plan add-exercise` looks the exercise up in `ExerciseCatalog`,
  rejects unknown or retired ones, and copies the name into the command.
  `session start --plan` checks in `PlanCatalog` that the plan is `Published`.
- Parse ids with `Uuid`'s `FromStr`. Parse categories with `ValueEnum`.
- Errors go to stderr with a non-zero exit code. A domain error message should
  read like a sentence ("plan is already published"), not like `Debug` output.
- Convert clap types into domain commands inside the CLI crate. The domain must
  not depend on `clap`.

Example session:

```text
$ ME=$(uuidgen)
$ SQUAT=$(liftlog exercise create "Back Squat" --category squat --muscle quads --muscle glutes)
$ PLAN=$(liftlog plan draft "Strength A" --author $ME)
$ liftlog plan add-exercise $PLAN $SQUAT --sets 5 --reps 5 --load-kg 100
$ liftlog plan publish $PLAN
$ S=$(liftlog session start --athlete $ME --plan $PLAN)
$ liftlog session log-set $S $SQUAT --reps 5 --load-kg 100
$ liftlog session complete $S
$ liftlog records
EXERCISE      BEST e1RM   FROM SET
Back Squat    116.7 kg    100.0 kg x 5
```

### T8 — Write it down

Write an Architecture Decision Record. Copy `capstone/docs/adr/template.md`
to `capstone/docs/adr/0003-event-store-port.md`. Title it as the decision, for
example "0003. Event store port with KurrentDB semantics".

Cover:

- The port's semantics: revisions from 0, the four expected-revision modes, global positions.
- The lock choice (`Mutex` or `RwLock`), and why the check and the write share one lock.
- The plan: sync now, async in week 4. List it under "Consequences".

Set its status to **Proposed**. Week 4 finishes this ADR with the async
design and the dyn-compatibility choice, then sets it to Accepted. (The
template's rule is that you never edit an *accepted* ADR. A proposed one is
still open.)

## Acceptance criteria

Run from `capstone/`:

- [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass.
- [ ] `liftlog-domain` is unchanged: no new dependencies and no I/O.
- [ ] `liftlog-store` does not depend on `liftlog-domain`.
- [ ] Every crate has `#![forbid(unsafe_code)]`.

**Store tests** (write them against the trait, so week 4 can reuse them for KurrentDB):

- [ ] Appending 3 events to a new stream with `NoStream` gives revisions 0, 1, 2 and `next_expected_revision == 2`.
- [ ] `NoStream` on an existing stream fails with `WrongExpectedRevision { actual: Some(2), .. }`.
- [ ] `Exact(n)` succeeds when `n` is the last revision and fails otherwise, reporting the actual revision.
- [ ] `StreamExists` on a missing stream fails with `actual: None`. `Any` always succeeds.
- [ ] A failed append writes nothing (check `read_stream` and `read_all`).
- [ ] `read_stream` of an unknown stream returns an empty `Vec`.
- [ ] `read_all` returns events from several streams in append order with strictly increasing positions.
- [ ] `MemoryEventStore` is `Send + Sync` (compile-time check above).
- [ ] Stretch (week 4 preview): eight scoped threads (`std::thread::scope`) each append to one stream with `Exact(0)`; exactly one succeeds.

**Handler tests** (given-when-then on top of the memory store):

- [ ] Given no events, when `CreateExercise`, then one `ExerciseCreated` is stored at revision 0.
- [ ] Given an archived plan, when `PublishPlan`, then `PlanError::Archived` is returned and nothing is appended.
- [ ] Given a published plan, when `PublishPlan` again, then the handler returns a no-op (`Ok`, no events) and appends nothing.
- [ ] **Conflict retry:** wrap the memory store in a test double that, on its first `append`, sneaks in a competing event for the same stream before forwarding. The handler retries and succeeds. With `max_attempts = 1` it returns `HandleError::Conflict`. (Use a `Cell<bool>` or `AtomicBool` in the double to fire only once: interior mutability in a test double is a classic use.)

**Projection tests:**

- [ ] `PersonalRecords`: 100 kg × 5 gives an e1RM of 116.7 (to one decimal); 120 kg × 1 gives 120.0 and becomes the record.
- [ ] A `SetCorrected` that lowers the record's set lowers the record.
- [ ] Sets from an abandoned session still count: a record set in a session that is later abandoned stays the record.
- [ ] A set with load 0 (bodyweight) never becomes a record.
- [ ] `PlanCatalog` shows status and exercise order after add, remove, reorder, publish, and archive.
- [ ] Rebuilding all projections from `read_all()` twice gives equal results.
- [ ] ADR 0003 exists in `capstone/docs/adr/` with status Proposed.

**CLI:**

- [ ] `Cli::command().debug_assert()` passes.
- [ ] A test parses each subcommand with `try_parse_from`.
- [ ] A test calls `run` for the example session above against a temp data file and checks the `records` output.
- [ ] `plan add-exercise` with an unknown exercise id fails with a clear message and writes nothing.
- [ ] Running the CLI twice keeps state between runs (the JSON-lines file works).

## Stretch goals

- `read_all_from(position)` so projections can resume instead of re-reading everything (week 5 builds checkpoints on this idea).
- A `--format json` flag for read-model commands.
- `liftlog plan show` accepts a plan name as well as an id (the `PlanCatalog` resolves it).
- A `Clock` trait injected into the store so tests can pin `recorded_at`.

## Key points

- The store is a port with KurrentDB's semantics: per-stream revisions from 0, four expected-revision modes, one global order.
- The in-memory adapter uses `Mutex` or `RwLock` behind `&self`, with the revision check and the write under one lock.
- The handler is the imperative shell: load, fold, decide, append, retry on conflict. The domain stays pure.
- The handler is generic over `A: Aggregate` and reuses M2's `handle` and `codec`. The domain does not change.
- Projections fold the global log into read models; corrections make that state design non-trivial.
- The trait is sync now so you can focus on ownership; week 4 makes it async, and owned return types make that easy.
- `liftlog-store` and `liftlog-app` become `liftlog-infrastructure` and `liftlog-application` in week 5.
