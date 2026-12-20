# Liftlog Milestones

## What you will learn

- The goal of each of the six milestones.
- How each milestone builds on the one before.
- Where to find the tasks and acceptance criteria for each week.

The week files hold the detail. This page is the map. Each milestone grows the same codebase in `capstone/`. You never start over.

## M1 — Domain model as pure types (week 1)

**Goal:** Create the `capstone/` Cargo workspace with one crate, `liftlog-domain`. Model ids (`pub struct ExerciseId(pub Uuid)` and five more), values, commands, and events with plain structs and enums. Loads, reps, and RPE are plain integers (`load_grams: u32`). Each aggregate gets a state enum that starts at `Initial`, a plain error enum (`ExerciseError`, `PlanError`, `SessionError`), `event_type()`, and two free functions: `decide(&State, Command)` and `evolve(State, &Event)`. Dependencies: `uuid`, and `chrono` without its `clock` feature, so the domain cannot read the time.

**Done when:** scenarios 1–10 in [example-scenarios.md](example-scenarios.md) pass as `scenario_01_…` to `scenario_10_…`, and every error variant is covered by a test.

Details: [weeks/week-01-foundations/capstone.md](../../weeks/week-01-foundations/capstone.md)

## M2 — Traits, errors, serialization (week 2)

**Goal:** Move the free functions behind one generic `Aggregate` trait, implemented by the marker types `Exercise`, `WorkoutPlan`, and `WorkoutSession`. Add newtypes that parse, not validate (`ExerciseName`, `PlanName`, `Reps`, `Load`, `Rpe`, `PlannedTarget`), so range checks leave `decide`. Add `thiserror` to M1's error enums and collect range errors in `ValueError`. Serialize events with `serde` to the exact JSON in [event-catalog.md](event-catalog.md), pinned by golden tests. Add `proptest` properties: deterministic replay, terminal states, invariants, round trips.

**Done when:** all M1 tests pass through one generic `given_when_then` helper, and every event type has a golden JSON test.

Details: [weeks/week-02-traits-and-errors/capstone.md](../../weeks/week-02-traits-and-errors/capstone.md)

## M3 — Event store, handler, projections, CLI (week 3)

**Goal:** Add three crates: `liftlog-store` (a sync `EventStore` trait with expected revisions and a JSON-storing in-memory implementation), `liftlog-app` (the command handler: load, fold, decide, append, retry on conflict; and in-memory projections), and `liftlog-cli` (a `clap` binary that persists events to a JSON-lines file). The domain crate does not change.

**Done when:** scenario 11 (two writers race) passes against the in-memory store, and the CLI can create, plan, log, and show personal records.

Details: [weeks/week-03-memory-and-design/capstone.md](../../weeks/week-03-memory-and-design/capstone.md)

## M4 — KurrentDB and async (week 4)

**Goal:** Make the `EventStore` port async. Implement it on the `kurrentdb` crate: append with `StreamState`, read streams, map errors at the edge. Write event metadata (`$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at`). Run projections from a filtered catch-up subscription to `$all` on `tokio` tasks, with graceful shutdown. The CLI chooses `--store memory|kurrent` and reads `KURRENTDB_URL`. Integration tests run against Docker and are `#[ignore]`d by default. Finish ADR 0003 (started in M3) and record how you dispatch between stores in `capstone/docs/adr/0003-event-store-port.md`.

Details: [weeks/week-04-concurrency-and-async/capstone.md](../../weeks/week-04-concurrency-and-async/capstone.md)

## M5 — Production service (week 5)

**Goal:** Rename and split the crates into the hexagonal layout in [architecture.md](architecture.md): `liftlog-domain`, `liftlog-application`, `liftlog-infrastructure`, `liftlog-api`, `liftlog-cli`. Serve commands and queries over `axum`, with `tracing`, config from the environment variables in [architecture.md](architecture.md#configuration), idempotency keys, and graceful shutdown. Move read models to Postgres with `sqlx`, with checkpoints in the same transaction. Write integration tests against Docker.

Details: [weeks/week-05-production-services/capstone.md](../../weeks/week-05-production-services/capstone.md)

## M6 — Evolution and polish (week 6)

**Goal:** Add `SetLogged` v2 with a `kind` field and an upcaster that defaults old events to `working`. Add snapshots in `session_snapshot-<uuid>` behind a port, and turn them on only if benchmarks justify it. Benchmark rehydration with `criterion` and profile it. Set up CI (fmt, clippy `-D warnings`, tests against service containers, dependency audit). Write ADRs in `capstone/docs/adr/` and do a final architecture review.

Details: [weeks/week-06-performance-and-mastery/capstone.md](../../weeks/week-06-performance-and-mastery/capstone.md)

## Key points

- Six milestones, one codebase, one per week.
- M1–M3 need no Docker. M4 adds KurrentDB. M5 adds Postgres.
- The week's `capstone.md` defines "done". This page only orients you.
