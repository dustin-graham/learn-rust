# Capstone Milestone M2: A typed, generic, serializable domain

## What you will learn

- Abstract three aggregates behind one generic `Aggregate` trait with associated types and default methods.
- Replace primitive fields with validated newtypes ("parse, don't validate").
- Turn M1's plain error enums into `thiserror` errors that explain themselves.
- Serialize events with `serde` to the exact JSON in the event catalog, and pin it with golden tests.
- Prove domain rules with `proptest`: deterministic replay, terminal states, invariants, round trips.

M2 builds on M1. You still write no I/O. At the end of this milestone, `liftlog-domain` is a library that weeks 3 to 6 plug into storage, a CLI, and an HTTP API without changing its core.

The spec in `capstone/docs/` wins over this file. Where it defines payloads, field names, commands, or errors, follow it.

**Time:** the weekend block, about 6–8 hours. Items marked **Stretch** can wait.

## Where you start

M1 left you a workspace in `capstone/` with one crate, `crates/liftlog-domain`. It has:

- `ids.rs`: `ExerciseId`, `PlanId`, `PlannedExerciseId`, `SessionId`, `SetId`, `AthleteId`. Each is `pub struct X(pub Uuid)` and derives `Debug, Clone, Copy, PartialEq, Eq, Hash`.
- `values.rs`: `ExerciseCategory`, `Equipment`, `MuscleGroup`, and `PlannedTarget { sets: u8, reps: u16, load_grams: Option<u32>, rest_seconds: u16 }`.
- `exercise.rs`, `plan.rs`, `session.rs`. Each has a state enum with `Initial` as `#[default]`, a command enum, an event enum with `event_type(&self) -> &'static str`, and an error enum (`ExerciseError`, `PlanError`, `SessionError`).
- Free functions per aggregate: `decide(&State, Command) -> Result<Vec<Event>, Error>` and `evolve(State, &Event) -> State`.
- Range checks inside `decide` on plain integers: reps, load grams, RPE, target, and name length.
- Given-when-then unit tests, including `scenario_01_…` to `scenario_10_…`.
- `uuid` and `chrono` (no `clock` feature) as the only dependencies.

M2 keeps all of that. It changes three things:

1. Plain integers and `String`s that carry rules become newtypes. The range checks move out of `decide` into constructors.
2. The error enums gain `thiserror` messages and data. You do not replace them; you upgrade them.
3. The free functions move behind one generic trait. Events gain `serde`.

## Dependencies

Extend the workspace table in `capstone/Cargo.toml`:

```toml
[workspace.dependencies]
uuid = { version = "1", features = ["serde"] }
chrono = { version = "0.4", default-features = false, features = ["std", "serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
proptest = "1"
```

Then opt in from `crates/liftlog-domain/Cargo.toml`:

```toml
[dependencies]
uuid.workspace = true
chrono.workspace = true
serde.workspace = true
serde_json.workspace = true
thiserror.workspace = true

[dev-dependencies]
proptest.workspace = true
```

Why these choices:

- `chrono` gains `serde` and still has **no** `clock`. `Utc::now()` stays impossible in the domain. Keep that guarantee.
- `uuid` gains `serde`, not `v4` or `v7`. The domain still never creates ids. The shell does, from M3.
- `serde_json` is here only for the `codec` module (Task 4). It is the one format the course uses.

## Task 1: Value objects (newtypes)

Lessons: 4 (conversions), 9 (type-driven design), 10 (serde). Exercise 7.2 is a warm-up for `Load`.

Add these types to `values.rs`. Each validated type has a **private field**, a **fallible constructor**, and an **accessor**.

| Type | Wraps | Rule | JSON |
|---|---|---|---|
| `ExerciseName` | `String` | Trimmed, 1–80 `char`s | string |
| `PlanName` | `String` | Trimmed, 1–100 `char`s | string |
| `Reps` | `u16` | 1–100 | integer |
| `Load` | `u32` grams | 0–1,000,000 | integer grams |
| `Rpe` | `u8` | 1–10 | integer |
| `PlannedTarget` | its four fields | sets 1–20, reps 1–100, load ≤ 1,000,000 g if present, rest 0–600 s | object, as in the catalog |

Requirements:

1. Build validated types only through `TryFrom` (numbers), `FromStr` or `TryFrom<String>` (names), or a `new` that returns `Result`. There is no other way to make an invalid value.
2. One `thiserror` enum for value parsing: `ValueError`. It takes over M1's range variants: `InvalidName`, `InvalidReps`, `InvalidLoad`, `InvalidRpe`, `InvalidTarget`. Each variant carries the bad input.
3. Ids keep their public field. Every UUID is a valid id, so there is no invariant to protect, and `const E1: ExerciseId = ExerciseId(Uuid::from_u128(1))` keeps working in tests. Add `Display` (the bare UUID) and `#[serde(transparent)]`.
4. Every type implements `Serialize` and `Deserialize`. Deserialization **must not** bypass validation. Use `#[serde(try_from = "u32", into = "u32")]` and friends for validated types.
5. `Load` serializes as an integer number of grams. In events the field is still named `load_grams`, so the JSON matches the catalog: `"load_grams": 100000`. A float such as `82.5` must fail to deserialize.
6. Give `Load` a `Display` that shows kilograms (`"82.5 kg"`). Optionally add `Load::from_kg(f64) -> Result<Load, ValueError>` that rounds to the nearest gram and rejects NaN, negative, and too-heavy input. The CLI uses it in M3. Events never hold kilograms.
7. `PlannedTarget` validates four ranges but keeps the JSON of a plain struct. One way: a private `PlannedTargetRaw` struct with the four integer fields, plus `#[serde(try_from = "PlannedTargetRaw", into = "PlannedTargetRaw")]`.
8. Derive `Debug`, `Clone`, `PartialEq`, `Eq`, and `Copy` where the type is small. Do **not** implement `Deref` on any of them.

Now change every command, event, and state field to use these types. For example, `LogSet { reps: Reps, load_grams: Load, rpe: Option<Rpe>, .. }` and `PlannedTarget` everywhere a target appears. Delete the range checks from `decide`. They now live in one place: the constructor.

Move M1's tests for range errors into `values` tests. A test helper such as `fn reps(n: u16) -> Reps { Reps::try_from(n).unwrap() }` keeps the aggregate tests readable.

> **Why this matters:** After this task, the aggregate error enums contain only *business rule* violations ("plan is not editable"). Input validation lives in `ValueError`. Week 5 maps them differently: `ValueError` becomes HTTP 422, a state rule becomes 409, `NotFound` becomes 404 (commands.md, "HTTP mapping").

> **Pitfall:** `TryFrom<u32> for Load` plus `#[serde(try_from = "u32")]` validates JSON input. A `pub` field or a `From<u32>` impl would quietly reopen the door. Grep for both before you finish.

## Task 2: The `Aggregate` trait

Lessons: 1 (traits), 2 (generics and associated types), 6 (closures), 7 (iterators).

Create an `aggregate` module with this trait. The listing is a specification. Write the default method bodies yourself.

```text
pub trait Aggregate {
    /// Stream category: "exercise", "workoutplan", or "session".
    const CATEGORY: &'static str;

    type Id: Copy + std::fmt::Display;
    type Command;
    type Event: DomainEvent;
    type Error: std::error::Error + Send + Sync + 'static;
    type State: Default;

    /// Pure. Returns the new events, an empty Vec if the goal is already true,
    /// or the reason the command is rejected.
    fn decide(state: &Self::State, command: Self::Command) -> Result<Vec<Self::Event>, Self::Error>;

    /// Pure and total: applying any event to any state returns a state. Never panics.
    fn evolve(state: Self::State, event: &Self::Event) -> Self::State;

    /// Default method: fold `evolve` over the events, starting from `State::default()`.
    fn replay<'a, I>(events: I) -> Self::State
    where
        I: IntoIterator<Item = &'a Self::Event>,
        Self::Event: 'a;

    /// Default method: replay `history`, then `decide`.
    fn handle(history: &[Self::Event], command: Self::Command) -> Result<Vec<Self::Event>, Self::Error>;

    /// Default method: "<CATEGORY>-<id>", for example "workoutplan-7f3c...".
    fn stream_name(id: Self::Id) -> String;
}
```

Implement it for three **marker types**: `pub struct Exercise;`, `pub struct WorkoutPlan;`, and `pub struct WorkoutSession;`. Put each in its aggregate's module. Their `CATEGORY` values are the M1 constants: `"exercise"`, `"workoutplan"`, and `"session"`. M1 named the exercise data struct `ExerciseDetails`, so the name `Exercise` is free.

The signatures of `decide` and `evolve` are exactly M1's. So the move is mechanical:

1. Inside `impl Aggregate for Exercise`, set `type State = ExerciseState;` and the other associated types.
2. Move the bodies of M1's free `decide` and `evolve` into the impl.
3. Move each event enum's `event_type` into its `DomainEvent` impl (Task 4).
4. Keep M1's `stream_name(category, id)` helper if you like. The id methods such as `ExerciseId::stream_name` can now call `Exercise::stream_name(self)`, or go.

Derive `Clone` on every command enum (M1 already does). Week 3's handler retries after a write conflict and calls `decide` again. It needs a fresh copy of the command each time.

Design notes. Answer each in two or three sentences in `//!` module docs at the top of `aggregate.rs`:

- Why associated types and not generic parameters (`Aggregate<C, E>`)? (Lesson 2: one command type per aggregate.)
- Why marker types and not `impl Aggregate for ExerciseState`? (The state is data. The aggregate is a *behaviour* namespace. The marker keeps the category, the types, and the functions in one place.)
- Why does `decide` take `&State` but `evolve` take `State` by value? (Deciding must not change state. Evolving produces the next state and can reuse the old one's allocations.)
- `Aggregate` is **not** dyn compatible: its functions take no `self`, it has a generic method, and it has an associated const. Is that a problem? (No. Callers are generic over `A: Aggregate`. Week 3's handler is `CommandHandler<A: Aggregate, S: EventStore>`.)

> **Pitfall:** Do not put `Clone`, `PartialEq`, or `Debug` bounds on `State` in the trait just because a test needs them. Put them on the test helper: `where A::State: PartialEq + Debug`. Bounds belong where they are used.

### Given-when-then helper

Write one generic test helper in `src/testing.rs`, declared in `lib.rs` as `#[cfg(test)] pub(crate) mod testing;`:

```text
fn given_when_then<A: Aggregate>(given: &[A::Event], when: A::Command, then: Result<Vec<A::Event>, A::Error>)
where
    A::Event: PartialEq + Debug,
    A::Error: PartialEq + Debug;
```

It calls `A::handle(given, when)` and compares the whole result with `then`. Rewrite your M1 aggregate tests to use it: `given_when_then::<WorkoutPlan>(&[...], PlanCommand::PublishPlan { .. }, Ok(vec![...]))`. One helper now serves all three aggregates. That is the payoff of the trait.

**Stretch:** week 5 wants the same helper in other crates' tests. Make it `pub mod testing` behind `#[cfg(any(test, feature = "testing"))]` and a `testing` cargo feature. Other crates then enable it in `[dev-dependencies]`.

## Task 3: Typed domain errors

Lesson: 5 (error handling).

M1 already has one error enum per aggregate. Keep the names from commands.md. Upgrade each enum:

| Enum | Variants after M2 |
|---|---|
| `ExerciseError` | `AlreadyExists`, `NotFound`, `Retired`, `NoMuscleGroups`, `DuplicateMuscleGroup(MuscleGroup)` |
| `PlanError` | `AlreadyExists`, `NotFound`, `NotEditable { status: PlanStatus }`, `TooManyExercises`, `DuplicatePlannedExercise(PlannedExerciseId)`, `PlannedExerciseNotFound(PlannedExerciseId)`, `InvalidOrder`, `Archived`, `EmptyPlan` |
| `SessionError` | `AlreadyStarted`, `NotFound`, `NotInProgress`, `DuplicateSet(SetId)`, `TooManySets`, `SetNotFound(SetId)`, `NoSetsLogged`, `AlreadyCompleted` |

The range variants (`InvalidName`, `InvalidReps`, and so on) moved to `ValueError` in Task 1. The data in parentheses is a suggestion. `PlanStatus` is whatever your M1 plan state uses to tell draft, published, and archived apart.

Requirements:

1. Derive `thiserror::Error`. Every `#[error("...")]` message is lowercase, with no trailing period, per the std convention: `"planned exercise {0} is not in this plan"`.
2. Errors carry data (an id, a status), not a pre-formatted `String`.
3. Derive `Debug`, `Clone`, `PartialEq`, `Eq` so tests can compare errors.
4. Optionally add a crate-level `DomainError` with `#[from]` for each aggregate error and for `ValueError`. Later layers that handle "any aggregate" can use it. `decide` keeps returning its own aggregate's error.
5. No `panic!`, `unwrap`, or `expect` in non-test domain code.

The idempotency rule is fixed by the spec, not by you: **a command whose goal is already true returns `Ok(vec![])`**. Renaming to the same name, retiring twice, publishing a published plan, archiving twice, completing a completed session, abandoning an abandoned one, and a correction with unchanged values all return no events. Your M1 tests already pin this. Keep them green. Retries in weeks 3 and 4 depend on it.

## Task 4: Event serialization

Lesson: 10 (serde). Exercise 7.5 is a warm-up.

Events are the permanent record. Their JSON is a contract with every future version of your code.

1. Derive `Serialize` and `Deserialize` on each event enum with adjacent tagging: `#[serde(tag = "type", content = "data")]`.
2. Every variant is a struct variant that carries its aggregate id (M1 already does this).
3. Variant names are already the catalog's type strings (`ExerciseCreated`, …, `SessionAbandoned`, 14 in all, including `ExerciseRetired`). Pin each one anyway with `#[serde(rename = "SetLogged")]`. Then renaming a Rust variant later cannot change stored data.
4. Field names inside `data` are `snake_case`, as in the catalog. Rust fields are already `snake_case`, so you need no `rename_all` on event enums.
   > **Pitfall:** `#[serde(rename_all = "snake_case")]` on an **event enum** renames the *variants*, so the type tag becomes `"set_logged"`. Use it only on value enums such as `ExerciseCategory` (`"squat"`, `"barbell"`, `"quads"`).
5. Define the `DomainEvent` trait used by `Aggregate::Event`, and implement it with a `match` (move M1's `event_type` here):

   ```text
   pub trait DomainEvent: Serialize + DeserializeOwned {
       /// The stable event type name. Equal to the serde "type" tag.
       fn event_type(&self) -> &'static str;
   }
   ```

6. Add a `codec` module with two functions:
   - `encode<E: DomainEvent>(event: &E) -> Result<(&'static str, serde_json::Value), CodecError>` returns the event type and only the `data` part.
   - `decode<E: DomainEvent>(event_type: &str, data: serde_json::Value) -> Result<E, CodecError>` rebuilds the event.

   KurrentDB stores the type and the data separately (week 4). These two functions are the bridge. `CodecError` is a `thiserror` enum. It wraps `serde_json::Error` with `#[from]` and has an `UnknownEventType(String)` variant.

**Golden tests.** In `tests/golden_json.rs`, write one test per event type. Encode a fixed example with `codec::encode` and compare the `data` with a hard-coded `serde_json::json!` value taken from event-catalog.md. These tests fail if anyone renames a variant or a field. That is their job. When one fails, the right fix is almost never "update the expected JSON". It is "add a new event version" (week 6).

Also test that bad JSON fails: a `SetLogged` with `"reps": 0`, or `"load_grams": 82.5`, must not decode.

## Task 5: Property tests

Lesson: 10 (proptest). Exercises 7.5 and 8.3 show the patterns.

Create `tests/properties.rs`. First write strategies:

- One strategy per value type, built from valid ranges through your constructors, for example `(0u32..=1_000_000).prop_map(|g| Load::try_from(g).unwrap())`.
- One `any_command()` strategy per aggregate, with `prop_oneof!`. Generate *plausible* commands. Reuse a small pool of ids (`Uuid::from_u128(1..=3)`) so commands often hit the same plan entry or set. Random UUIDs would make almost every command irrelevant.

Then write a helper that runs a command sequence through `A::handle`, keeps the accepted events, and ignores rejections. Use it in these properties, for every aggregate:

1. **Replay is deterministic.** For any generated history, `A::replay(&events)` twice gives equal states. Replaying the full history equals evolving step by step as events were accepted.
2. **Terminal states stay terminal.** After a plan is archived, or a session is abandoned, every command returns `Err` or `Ok(vec![])`. After a session is completed, only `CorrectSet` may emit events. Assert that the history grows by nothing else.
3. **Invariants hold after any history.** At least one per aggregate, checked on the replayed state. For example: planned exercise ids in a plan are unique and there are at most 30; set numbers per exercise run `1..=k` with no gaps; a completed session has at least one set.
4. **Every emitted event round-trips.** For every accepted event, `codec::decode(codec::encode(&e)?)` equals `e`, and the encoded type equals `e.event_type()`.
5. **Stretch: replay composes.** Split the history at any index `k`. Folding the tail onto `replay(&events[..k])` gives `replay(&events)`. This is what makes snapshots in week 6 safe.
6. **Stretch: already done means no events.** For each idempotent command (table in Task 3): if `handle(h, c)` returns events `e`, then `handle(h ++ e, c)` returns `Ok(vec![])`.

> **Pitfall:** If `decide` read the clock or generated a UUID, property 1 could still pass while production is non-deterministic. M1's dependency choices make both impossible: no `clock` feature, no `v4`/`v7` feature. Ids and times arrive *in the command*. `decide` copies them into the event. Keep it that way.

When a property fails, proptest prints a minimal command sequence. Turn it into a plain given-when-then unit test, fix the bug, and commit the `proptest-regressions/` file.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass for the whole capstone workspace.
- [ ] `Exercise`, `WorkoutPlan`, and `WorkoutSession` implement `Aggregate`. `stream_name` returns `exercise-<uuid>`, `workoutplan-<uuid>`, and `session-<uuid>`.
- [ ] `replay`, `handle`, and `stream_name` are default methods, written once.
- [ ] No command or event field is a raw `String`, `u16`, `u32`, or `u8` where a value type exists. Ids stay `pub struct X(pub Uuid)`.
- [ ] No validated type has a public field or an infallible `From` from its raw type. Deserializing out-of-range JSON into a value type fails.
- [ ] `ExerciseError`, `PlanError`, `SessionError`, and `ValueError` derive `thiserror::Error`. No `String` errors, no panics, no `unwrap` outside tests.
- [ ] Already-done commands return `Ok(vec![])`. Archiving works from `Draft` and from `Published`.
- [ ] `liftlog-domain` has no `clock`, `v4`, or `v7` feature enabled. `decide` and `evolve` do no I/O.
- [ ] Every one of the 14 event types has a golden JSON test that matches event-catalog.md.
- [ ] `tests/properties.rs` covers properties 1–4 for all three aggregates.
- [ ] All M1 tests still pass, now through `given_when_then`, including `scenario_01_…` to `scenario_10_…`.
- [ ] `aggregate.rs` starts with `//!` docs that answer the four design questions.

## Stretch goals

- Implement `Arbitrary` for your value types (`impl Arbitrary for Reps`) so tests can write `any::<Reps>()`.
- Make `primary_muscles` a `PrimaryMuscles` newtype: non-empty, no duplicates. Then `NoMuscleGroups` and `DuplicateMuscleGroup` move to `ValueError` too.
- Add `#[non_exhaustive]` to the error enums. Write down what it costs callers in this crate versus other crates.
- Raise `PROPTEST_CASES` to 10 000 once. How long does it take? Which property is slowest, and why?

## Key points

- M2 upgrades M1 in place. Same signatures, same error enum names, same tests.
- One trait with associated types lets every later layer be generic over `A: Aggregate`.
- Newtypes move validation to the edge. `decide` then checks only business rules.
- Event type names and JSON shapes are permanent contracts. Golden tests pin them.
- Property tests check rules over thousands of histories. Determinism of `decide` and `evolve` is the rule everything else depends on.
