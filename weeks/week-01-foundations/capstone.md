# Capstone M1: The Domain Model as Pure Types

**What you will learn**

- How to set up a Cargo workspace with a first library crate.
- How to model ids, values, commands, and events with structs and enums.
- How to write `decide` and `evolve` as pure functions, with no I/O.
- How to test an aggregate with given-when-then unit tests.
- How ownership shapes the signatures of a functional core.

This milestone uses only week 1 Rust: structs, enums, `match`, `Option`, `Result`, `Vec`, modules, and tests. No traits of your own, no `serde`, no `thiserror`. Those arrive in M2. Plain code now makes the M2 refactor meaningful.

## Read first

The spec lives in `capstone/docs/`. It is the source of truth. This file tells you what to build this week and how to know you are done.

1. [capstone/README.md](../../capstone/README.md): what Liftlog is.
2. [domain.md](../../capstone/docs/domain.md): the language, the three aggregates, their invariants.
3. [event-catalog.md](../../capstone/docs/event-catalog.md): every event and its fields.
4. [commands.md](../../capstone/docs/commands.md): every command, its preconditions, and its errors.
5. [example-scenarios.md](../../capstone/docs/example-scenarios.md): scenarios 1–10 are your acceptance tests.
6. [architecture.md](../../capstone/docs/architecture.md): read "Functional core, imperative shell" and "Streams" only.

Ignore metadata, JSON, KurrentDB, and read models for now.

## What you build

```text
capstone/
  Cargo.toml                  workspace root
  crates/
    liftlog-domain/
      Cargo.toml
      src/
        lib.rs                module declarations, re-exports, stream_name
        ids.rs                id newtypes
        values.rs             ExerciseCategory, Equipment, MuscleGroup, PlannedTarget
        exercise.rs           Exercise aggregate: state, commands, events, error, decide, evolve, tests
        plan.rs               WorkoutPlan aggregate
        session.rs            WorkoutSession aggregate
```

`capstone/docs/` and `capstone/docker-compose.yml` already exist. Leave them alone.

## Step 1: the workspace

From the `capstone/` folder:

```bash
cargo new crates/liftlog-domain --lib
```

Then create `capstone/Cargo.toml` by hand:

```toml
[workspace]
resolver = "3"
members = ["crates/liftlog-domain"]

[workspace.package]
edition = "2024"
version = "0.1.0"
publish = false

[workspace.dependencies]
uuid = "1"
chrono = { version = "0.4", default-features = false, features = ["std"] }
```

And make `crates/liftlog-domain/Cargo.toml` inherit from it:

```toml
[package]
name = "liftlog-domain"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
uuid.workspace = true
chrono.workspace = true
```

Why these choices:

- A **workspace** shares one `Cargo.lock` and one `target/` folder across crates. In M5 you add four more crates here.
- `[workspace.dependencies]` pins each dependency version once. Member crates opt in with `.workspace = true`.
- `uuid` gives you the `Uuid` type. You do not need its `v4` or `v7` features: the domain never *creates* ids. Ids arrive in commands.
- `chrono` without default features has no `clock` feature, so `Utc::now()` does not exist in this crate. The compiler now enforces "`decide` never reads a clock". This is a cheap, strong guarantee. Use it.

`cargo new` may have created a nested `.git` folder or `.gitignore` in the crate. Delete the nested `.git` if your repository already has one.

Check: `cargo build` and `cargo test` from `capstone/` both succeed.

## Step 2: ids and shared values

### Ids

Create one tuple-struct newtype per id: `ExerciseId`, `PlanId`, `PlannedExerciseId`, `SessionId`, `SetId`, `AthleteId`. Each wraps a `Uuid`.

```rust
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExerciseId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlanId(pub Uuid);
```

Why newtypes? `fn add(plan: Uuid, exercise: Uuid)` lets a caller swap the arguments. `fn add(plan: PlanId, exercise: ExerciseId)` does not compile if they do. The wrapper costs nothing at runtime. `Uuid` is `Copy`, so your ids are `Copy` too.

### Stream names

In `lib.rs`, write one function that builds every stream name. The spec is in architecture.md.

- `pub fn stream_name(category: &str, id: Uuid) -> String` returns `"<category>-<id>"`.
- Three constants: `EXERCISE_CATEGORY = "exercise"`, `PLAN_CATEGORY = "workoutplan"`, `SESSION_CATEGORY = "session"`.
- A method on each aggregate id: `ExerciseId::stream_name(&self) -> String`, and so on. Each calls `stream_name`.

Test it: `stream_name("exercise", Uuid::from_u128(1))` is `"exercise-00000000-0000-0000-0000-000000000001"`.

### Values

In `values.rs`, define the enums from the "Shared value types" table in event-catalog.md: `ExerciseCategory`, `Equipment`, `MuscleGroup`. Derive `Debug, Clone, Copy, PartialEq, Eq, Hash`.

Define `PlannedTarget` as a struct with `sets: u8`, `reps: u16`, `load_grams: Option<u32>`, `rest_seconds: u16`.

> **Idiom:** Loads are integer grams (`u32`), never `f64` kilograms. Integers compare exactly, so your events can derive `Eq`. The spec explains why in "Rules for all events". In M2 you wrap `u32` in a `Load` newtype.

## Step 3: the Exercise aggregate

Start here. It is the smallest aggregate. Get the whole loop working (types, `decide`, `evolve`, tests) before you touch the others.

### Types

Type this by hand. It is the model for the other two aggregates. The id lives in `ids.rs` and the three value enums in `values.rs`. They are repeated here so the listing is complete.

```rust
use uuid::Uuid;

// ids.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExerciseId(pub Uuid);

// values.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExerciseCategory {
    Squat,
    Hinge,
    Push,
    Pull,
    Lunge,
    Carry,
    Core,
    Conditioning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Equipment {
    Barbell,
    Dumbbell,
    Kettlebell,
    Machine,
    Cable,
    Bodyweight,
    Band,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MuscleGroup {
    Chest,
    Back,
    Shoulders,
    Biceps,
    Triceps,
    Forearms,
    Quads,
    Hamstrings,
    Glutes,
    Calves,
    Core,
}

// exercise.rs

/// What the aggregate remembers between commands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ExerciseState {
    /// No events yet: the stream is empty.
    #[default]
    Initial,
    Active(ExerciseDetails),
    Retired(ExerciseDetails),
}

/// The data of an exercise that exists. In M2 the name `Exercise` goes to the aggregate itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExerciseDetails {
    pub id: ExerciseId,
    pub name: String,
    pub category: ExerciseCategory,
    pub equipment: Equipment,
    pub primary_muscles: Vec<MuscleGroup>,
}

// Variant names match the command and event names in the spec exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExerciseCommand {
    CreateExercise {
        exercise_id: ExerciseId,
        name: String,
        category: ExerciseCategory,
        equipment: Equipment,
        primary_muscles: Vec<MuscleGroup>,
    },
    RenameExercise {
        exercise_id: ExerciseId,
        name: String,
    },
    RetireExercise {
        exercise_id: ExerciseId,
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExerciseEvent {
    ExerciseCreated {
        exercise_id: ExerciseId,
        name: String,
        category: ExerciseCategory,
        equipment: Equipment,
        primary_muscles: Vec<MuscleGroup>,
    },
    ExerciseRenamed {
        exercise_id: ExerciseId,
        name: String,
    },
    ExerciseRetired {
        exercise_id: ExerciseId,
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExerciseError {
    AlreadyExists,
    NotFound,
    Retired,
    InvalidName,
    NoMuscleGroups,
    DuplicateMuscleGroup,
}
```

Notes:

- `#[default]` on a variant tells `#[derive(Default)]` which variant `ExerciseState::default()` returns.
- The state is an enum, not a struct with an `is_retired: bool`. "Retired but never created" cannot be expressed. That is the point.
- `Eq` is derivable here because nothing holds an `f64`.

### Functions

Write these two functions in `exercise.rs`:

```rust,ignore
pub fn decide(state: &ExerciseState, command: ExerciseCommand) -> Result<Vec<ExerciseEvent>, ExerciseError>
pub fn evolve(state: ExerciseState, event: &ExerciseEvent) -> ExerciseState
```

Also write `ExerciseEvent::event_type(&self) -> &'static str`. It returns the catalog type string, for example `"ExerciseCreated"`. The shell will use it in M3.

Rules for `decide` come from commands.md. Rules for you:

- `decide` checks preconditions in the order the table in commands.md lists them, and returns the first error.
- `decide` returns `Ok(vec![])` when the goal is already true (renaming to the same trimmed name, retiring a retired exercise).
- `decide` stores the **trimmed** name in the event.
- "1–80 characters" means `char`s, not bytes. Lesson 05 explains the difference.

Rules for `evolve`:

- `evolve` never fails and never validates. Events are facts. They already happened.
- If an event does not fit the state (it should never happen), return the state unchanged. Do not panic. A panic here would make a stream unreadable forever.
- `evolve` takes `state` by value. You can move the `ExerciseDetails` out of the old state, change it, and wrap it in the new state. No clone needed.

### Why these signatures

| Choice | Reason |
|---|---|
| `decide(state: &State, ...)` | `decide` only reads the state. A shared borrow says so, and the caller keeps the state. |
| `decide(..., command: Command)` | The command is consumed. Its `String`s move into the events with no clone. |
| `-> Result<Vec<Event>, Error>` | One command can produce zero, one, or several events. Zero means "already done". |
| `evolve(state: State, ...)` | Ownership flows through the fold. Each step consumes the old state and returns the new one. No clones of the `Vec`s inside. |
| `evolve(..., event: &Event)` | Events belong to the stream. `evolve` reads them. `events.iter().fold(State::default(), evolve)` then works directly. |

## Step 4: tests in given-when-then form

Put tests at the bottom of each aggregate file in `#[cfg(test)] mod tests`. Use a helper so every test reads like the scenario:

```rust,ignore
fn given_when_then(
    given: &[ExerciseEvent],
    when: ExerciseCommand,
) -> Result<Vec<ExerciseEvent>, ExerciseError> {
    let state = given.iter().fold(ExerciseState::default(), evolve);
    decide(&state, when)
}

const E1: ExerciseId = ExerciseId(Uuid::from_u128(1));

fn back_squat_created() -> ExerciseEvent {
    ExerciseEvent::ExerciseCreated {
        exercise_id: E1,
        name: "Back Squat".to_string(),
        category: ExerciseCategory::Squat,
        equipment: Equipment::Barbell,
        primary_muscles: vec![MuscleGroup::Quads, MuscleGroup::Glutes],
    }
}

#[test]
fn scenario_01_renaming_to_the_same_name_does_nothing() {
    let result = given_when_then(
        &[back_squat_created()],
        ExerciseCommand::RenameExercise {
            exercise_id: E1,
            name: "  Back Squat ".to_string(),
        },
    );
    assert_eq!(result, Ok(vec![]));
}
```

- `Uuid::from_u128` is a `const fn`, so fixed ids can be `const`. Tests stay deterministic.
- For times, write a helper such as `fn t(minutes: i64) -> DateTime<Utc>` built on `DateTime::from_timestamp(1_772_000_000 + minutes * 60, 0).unwrap()`. `unwrap` is fine in tests.
- Compare whole results with `assert_eq!`. That checks the variant, every field, and the order of events.
- Name tests after behaviour. Prefix the ten spec scenarios with `scenario_01_` … `scenario_10_` so you can run them all with `cargo test scenario`.
- Never build a state by hand in a test. Always fold events. The state type is private detail; the events are the contract.

## Step 5: the WorkoutPlan aggregate

Follow the same shape in `plan.rs`: `PlanState`, `PlanCommand`, `PlanEvent`, `PlanError`, `decide`, `evolve`, `event_type`, and tests.

Use the fields from event-catalog.md and commands.md exactly. Plan events carry times (`drafted_at`, `published_at`, `archived_at`) as `DateTime<Utc>`, and the matching commands carry `at`.

Design decisions to make yourself:

- **State shape.** One option: `enum PlanState { Initial, Exists(Plan) }` where `Plan` has a `status: PlanStatus` field (`Draft`, `Published`, `Archived`). Another: `enum PlanState { Initial, Draft(Plan), Published(Plan), Archived(Plan) }`. Try one. Write two sentences in a comment on why you chose it.
- **Entries.** A `Vec<PlannedExercise>` keeps order. Each entry needs its `planned_exercise_id`, `exercise_id`, `exercise_name`, and `target`. At most 30 entries, so linear search is fine. Say so in a comment: it is an O(n) choice made on purpose.
- **Reorder check.** "A permutation of the current ids" means: same length, every id present, no duplicates. Fundamentals: a `HashSet` makes this O(n). Remember the no-op rule: the same order as now emits nothing.
- **Target validation.** Sets 1–20, reps 1–100, rest 0–600, load at most 1,000,000 grams when present. Return `PlanError::InvalidTarget`. In M2 these checks move into newtype constructors.

Watch the lifecycle subtleties in commands.md:

- `PublishPlan` on a published plan returns `Ok(vec![])`. On an archived plan it returns `Err(Archived)`.
- `ArchivePlan` works from `Draft` or `Published`. On an archived plan it returns `Ok(vec![])`.

Scenarios 3–7 must pass.

## Step 6: the WorkoutSession aggregate

Same shape in `session.rs`. This aggregate has the richest rules.

- Session status: `Started`, `Completed`, `Abandoned`.
- Keep logged sets in a `Vec<LoggedSet>` in log order. Each `LoggedSet` holds `set_id`, `exercise_id`, `set_number: u16`, `reps: u16`, `load_grams: u32`, `rpe: Option<u8>`.
- `decide` computes `set_number` as "sets already logged for this exercise, plus 1". Scenario 8.
- Range checks on `LogSet` and `CorrectSet`: reps 1–100 (`InvalidReps`), load ≤ 1,000,000 g (`InvalidLoad`), RPE 1–10 when present (`InvalidRpe`). At most 200 sets (`TooManySets`).
- `CorrectSet` emits the full new values, copies `exercise_id` from the original set, and emits nothing when nothing changes. Scenario 10.
- `evolve` for `SetCorrected` replaces the values of the matching set in place. Find it with `iter_mut().find(...)`.
- Read the status rules for each command carefully. `CompleteSession` on a completed session is a no-op; on an abandoned session it is `NotInProgress`. `AbandonSession` on a completed session is `AlreadyCompleted`.

Scenarios 8–10 must pass.

## Step 7: tidy up

- `lib.rs` declares `pub mod ids; pub mod values; pub mod exercise; pub mod plan; pub mod session;`. Callers write `liftlog_domain::exercise::decide`. Re-export the ids and values at the root (`pub use ids::*;`) so they are easy to reach. Do not re-export the three `decide` functions: their names would clash.
- Each public item has a one-line `///` doc comment.
- Add one doc test in `lib.rs` that shows `stream_name` in use.
- Run `cargo doc --open` and read your own API as a stranger would.

## Acceptance criteria

You are done when all of these hold. Run every command from `capstone/`.

- [ ] `cargo fmt --check` passes.
- [ ] `cargo clippy --all-targets -- -D warnings` passes, with no `#[allow(...)]` in non-test code.
- [ ] `cargo test` passes, including the doc test.
- [ ] Scenarios 1–10 from example-scenarios.md exist as tests named `scenario_01_…` to `scenario_10_…`. Each When/Then pair is checked.
- [ ] Every error variant of `ExerciseError`, `PlanError`, and `SessionError` is returned by at least one test.
- [ ] Every command has at least one success test and, where the spec defines one, one "no events" test.
- [ ] Every event variant is applied by `evolve` in at least one test (through `given`).
- [ ] `liftlog-domain` depends only on `uuid` and `chrono` (with `default-features = false`). No `Utc::now()`, no randomness, no `println!`, no file or network access.
- [ ] No `unwrap()`, `expect()`, or `panic!` outside `#[cfg(test)]` code.
- [ ] No `.clone()` of a whole state or a whole `Vec` inside `evolve`.
- [ ] `stream_name` produces `exercise-<uuid>`, `workoutplan-<uuid>`, and `session-<uuid>`, with a test for each.

## Pitfalls

> **Pitfall:** Validating inside `evolve`. If `evolve` rejects an event, a stream that is already stored can never be loaded again. Validate in `decide`. Trust events in `evolve`.

> **Pitfall:** Reading state you do not own. `decide` for a plan must not ask "does this exercise exist?". It cannot see other aggregates. The application layer checks that before calling `decide` (domain.md, "Rules across aggregates").

> **Pitfall:** `name.len()` for the 80-character rule. That counts bytes. `"Élévation latérale"` has 18 characters but 21 bytes.

> **Pitfall:** Forgetting the no-op cases. "Already done" returns `Ok(vec![])`, not an error. The shell relies on this to make retries safe.

## Stretch goals

- Write a test helper `fn then_state(given: &[PlanEvent]) -> PlanState` and assert on the folded state after a long event sequence.
- Check that the command's aggregate id matches the state's id. Which error would you return? The spec does not say. Write down the decision.
- Count your allocations. Which `String`s in `decide` are moved, and which are copied? Can you remove any `to_string()` calls?

## Key points

- A workspace holds the capstone. `liftlog-domain` is a pure library crate with two small dependencies.
- Ids are `Copy` newtypes. Loads are integer grams. Times come in through commands.
- `decide(&State, Command) -> Result<Vec<Event>, Error>` checks rules. `evolve(State, &Event) -> State` applies facts and never fails.
- State is an enum that starts at `Initial`. Illegal states have no representation.
- Tests fold given events, run one command, and compare the whole result. The ten spec scenarios define "done".
