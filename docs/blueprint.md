# Course Blueprint and Authoring Guide

This file is the single source of truth for everyone who writes course material.
The student can read it too. It explains how the course is built.

## 1. The student

- Knows Dart, Java, Kotlin, and Swift well. Knows classes, generics, closures, null safety, async/await, and GC-based memory.
- Does not know Rust.
- Writes all code by hand. No AI assistance. The material must teach well enough that the student never needs it.
- Goal: at the end of 6 weeks, interview with confidence for a **senior or staff Rust engineer** role.

## 2. Course shape

Six weeks. About 20–25 hours per week. Five study days per week plus a weekend capstone block.

| Week | Theme | Fundamentals track (DSA / principles) | Capstone milestone |
|---|---|---|---|
| 1 | Foundations and ownership | Complexity (Big-O), arrays, strings, hash maps, two pointers | M1: Domain model as pure types. Events, commands, `decide` and `evolve` functions. No I/O. |
| 2 | Traits, generics, errors, iterators, lifetimes | Stacks, queues, sorting, binary search, recursion, trees with `Box` | M2: Generic `Aggregate` trait, typed domain errors, `serde` event serialization, property tests. |
| 3 | Memory and smart pointers, modules, API design | Graphs (BFS/DFS, topological sort), heaps, tries, arenas | M3: `EventStore` trait with an in-memory implementation, optimistic concurrency, in-memory projections, a `clap` CLI. |
| 4 | Concurrency and async | Concurrent data structures, LRU cache, rate limiting, producer/consumer | M4: KurrentDB integration with the `kurrentdb` crate. Append with expected revision, read streams, catch-up subscriptions, async projections. |
| 5 | Building production services | Caching, idempotency, consistency models, CAP, back-pressure | M5: `axum` HTTP API for commands and queries, `tracing`, config, projection checkpoints, read models in Postgres via `sqlx`, integration tests. |
| 6 | Performance, unsafe, macros, and the senior bar | Profiling, memory layout, cache locality, system design interviews | M6: Event versioning and upcasting, snapshots, benchmarks with `criterion`, CI, final architecture review. |

Week-by-week topic lists (authors must cover these; they may add more):

- **Week 1** — rustup, cargo, rustfmt, clippy, rust-analyzer. Variables, mutability, shadowing. Scalar and compound types. Functions and expressions vs statements. Ownership, moves, `Copy` vs `Clone`. Borrowing (`&`, `&mut`), the borrow rules, slices. `String` vs `&str`. Structs, `impl`, methods. Enums with data, `match`, `if let`, `let else`. `Option` and `Result`, `?`. Modules and visibility basics. Unit tests and doc tests. `Vec`, `HashMap`.
- **Week 2** — Traits (defining, implementing, default methods, trait bounds, `impl Trait`, `dyn Trait`, object safety). Generics and monomorphization. Standard traits: `Debug`, `Display`, `Clone`, `PartialEq/Eq`, `Hash`, `Ord`, `Default`, `From/Into`, `TryFrom`, `AsRef`, `Deref` (and when not to use it). Error handling design: custom error enums, `thiserror`, `anyhow`, library vs application errors. Closures and `Fn/FnMut/FnOnce`. Iterators and adapters, writing your own `Iterator`. Lifetimes: elision rules, annotations, structs holding references. Newtype pattern, typestate pattern, "parse, don't validate". `serde` basics. `proptest`.
- **Week 3** — `Box`, `Rc`, `Weak`, `RefCell`, `Cell`, `Arc`, `Mutex`, `RwLock` (intro). Interior mutability. `Drop` and RAII. `Cow`. Stack vs heap, sizes, `Sized`, `?Sized`, fat pointers. Lifetime variance and `'static` in depth. Module system in depth, crates, workspaces, features, `pub(crate)`. Rust API Guidelines. Builder pattern. Trait objects vs enums vs generics: a design choice. `clap` for CLIs. Intro to `unsafe` (what it means, the five superpowers) — full treatment in week 6.
- **Week 4** — Threads, `move` closures, `Send` and `Sync`, scoped threads, channels (`std::sync::mpsc`, `crossbeam` mention), `Arc<Mutex<T>>`, atomics and memory ordering (intro), `rayon`. Async: futures, `async/await`, executors, `tokio` runtime, tasks, `tokio::sync` (mpsc, broadcast, oneshot, watch, Mutex), `select!`, cancellation safety, timeouts, `Pin` (what and why, not deep), `Stream`. Blocking in async. Event sourcing concepts in depth: streams, revisions, expected version, `$all`, catch-up vs persistent subscriptions, idempotent appends, event metadata (correlation and causation ids). KurrentDB with Docker.
- **Week 5** — `axum` (routers, extractors, state, error responses via `IntoResponse`), `tower` middleware, `tracing` and `tracing-subscriber`, configuration, graceful shutdown. `sqlx` with Postgres, migrations, compile-time checked queries (and offline mode). CQRS read models, projection checkpointing, at-least-once delivery, idempotent projections, eventual consistency in the UI/API. Testing: unit, integration, `testcontainers` or docker-compose based tests, test fixtures, given-when-then tests for aggregates. Workspace layout for a service (domain / application / infrastructure / api crates). Hexagonal architecture in Rust.
- **Week 6** — Benchmarking (`criterion`), profiling (`cargo flamegraph`, `samply`), allocation awareness, `SmallVec`/arena ideas, data layout and cache locality. `unsafe` in depth: invariants, raw pointers, `UnsafeCell`, soundness, Miri. FFI overview. Declarative macros (`macro_rules!`) and an overview of procedural macros (derive). API stability and semver, `#[non_exhaustive]`, docs with rustdoc. CI with GitHub Actions (fmt, clippy `-D warnings`, test, audit). Event versioning, upcasting, snapshots. Senior/staff interview preparation: Rust deep-dive questions, live coding patterns, system design with event sourcing, behavioural and leadership topics, code review exercise.

## 3. Repository layout

```
learn_rust/
  README.md                  Course home. Start here.
  Cargo.toml                 Workspace for all weekly exercise crates.
  docs/
    blueprint.md             This file.
    setup.md                 Toolchain, editor, Docker, KurrentDB setup.
    study-guide.md           How to study: hand-coding rules, daily routine, how to get unstuck.
    glossary.md              Rust and event sourcing terms.
    resources.md             Books, docs, talks — curated, short.
  weeks/
    week-01-foundations/
      README.md              Week overview: objectives, day-by-day schedule, checklist.
      lessons/               01-*.md, 02-*.md ... one topic per file.
      fundamentals.md        The DSA / programming principles lesson for the week.
      exercises/             A Cargo crate. Package name: week01 (week02, ...).
        Cargo.toml
        README.md            List of exercises, how to run, difficulty, hints.
        src/lib.rs           `pub mod` for each exercise module.
        src/<topic>.rs       Stubs with `todo!()` plus `#[cfg(test)] mod tests`.
      challenges.md          Harder open problems (algorithms, design katas). No starter code needed.
      capstone.md            This week's capstone milestone: goals, tasks, acceptance criteria.
      review.md              Self-check quiz + interview questions. Answers inside <details>.
    week-02-traits-and-errors/
    week-03-memory-and-design/
    week-04-concurrency-and-async/
    week-05-production-services/
    week-06-performance-and-mastery/
  capstone/
    README.md                Project overview and how milestones map to weeks.
    docs/                    Spec: domain, event catalog, commands, read models, architecture, ADRs.
    docker-compose.yml       KurrentDB (+ Postgres from week 5).
    (the student creates the Cargo workspace here in week 1)
```

Exact folder names (use these):
`week-01-foundations`, `week-02-traits-and-errors`, `week-03-memory-and-design`, `week-04-concurrency-and-async`, `week-05-production-services`, `week-06-performance-and-mastery`.

## 4. Writing style (all prose)

Clear and simple. Follow these rules:

1. Short sentences. One idea per sentence. Prefer under 20 words.
2. Active voice. Second person ("you"). Present tense.
3. Start every file with **What you will learn** (3–6 bullet objectives) and end every lesson with **Key points** (3–6 bullets).
4. No filler. No hype. No "In this section, we will dive deep into...". Get to the point.
5. Teach by contrast. Use a short **Coming from Kotlin/Swift/Java/Dart** callout when the comparison helps. Keep it to 2–5 lines.
6. Every concept gets a small, complete code example. Then a "why" explanation. Then the common mistake (show the compiler error text when useful).
7. Mark idioms with a **Idiom** callout and traps with a **Pitfall** callout. Use blockquotes: `> **Idiom:** ...`.
8. Lessons: 800–2000 words each. Prefer more, smaller lessons over one huge one.
9. Link to official docs (The Rust Book, std docs, Rust by Example, Rustonomicon, API Guidelines, crate docs) for depth. Do not copy them.
10. Use consistent terms from `docs/glossary.md`.
11. Do not tell the student to use AI tools. Do tell them to type every example by hand.

## 5. Code rules

- Rust edition **2024**. Stable toolchain. No nightly features.
- All code examples must compile (unless the example intentionally shows a compile error — then mark the code block ` ```rust,compile_fail ` and show the error).
- Code must pass `cargo fmt --check` and `cargo clippy -- -D warnings` (stubs with `todo!()` may need `#[allow(unused_variables)]` at module level — that is fine).
- Prefer the standard library. When a crate is the idiomatic choice, use it and say why. Approved crates: `serde`, `serde_json`, `thiserror`, `anyhow`, `uuid`, `chrono` or `time` (pick `chrono` everywhere for consistency), `proptest`, `clap`, `rayon`, `crossbeam`, `tokio`, `futures`, `kurrentdb`, `axum`, `tower`, `tower-http`, `tracing`, `tracing-subscriber`, `sqlx`, `criterion`, `testcontainers`. Ask before using anything else.
- Verify with Docker (no local Rust is installed on the authoring machine):
  ```bash
  docker run --rm -v "$PWD":/work -w /work rust:1 bash -c "rustup component add rustfmt clippy >/dev/null 2>&1; cargo fmt --check && cargo clippy --all-targets -p week01 -- -D warnings && cargo test -p week01 --no-run"
  ```
  Tests will fail at runtime because stubs call `todo!()`. That is expected. They must **compile**.
  To speed up repeated runs, add `-v learn_rust_cargo:/usr/local/cargo/registry -v learn_rust_target:/work/target`.

### Exercise format

- Each exercise is a function, type, or trait the student implements. The body is `todo!()`.
- Each stub has a doc comment: the task, input/output examples, constraints, and a target complexity when relevant.
- Each exercise has 3–8 unit tests that define "done". Tests cover edge cases.
- Order exercises from easy to hard. Tag difficulty in the doc comment: `Difficulty: ★☆☆`, `★★☆`, `★★★`.
- Hints go in `exercises/README.md` inside `<details><summary>Hint</summary>...</details>`. Never put solutions in the repo.
- 25–40 exercises per week, spread across 5–8 modules.
- Run one module: `cargo test -p week01 ownership` (module name is the test filter).

### Review files

- `review.md` has two parts: **Self-check** (15–25 short questions) and **Interview questions** (10–15 senior-level questions, with what a strong answer contains). Answers go inside `<details>`.

## 6. The capstone: "Liftlog"

An event-sourced system that helps people plan gym workouts and record results. Storage is **KurrentDB** (formerly EventStoreDB). The Rust client is the `kurrentdb` crate.

Core ideas (the capstone docs define the details; week authors must stay consistent with them):

- **Bounded contexts**: *Planning* (exercise catalog, workout templates, training programs) and *Training* (workout sessions, logged sets, personal records).
- **Aggregates** (one stream per instance, stream name `<category>-<id>`):
  - `Exercise` — `exercise-<uuid>`: a catalog movement (name, category, equipment, primary muscles).
  - `WorkoutPlan` — `workoutplan-<uuid>`: an ordered list of planned exercises with target sets, reps, load, rest. Lifecycle: Draft → Published → Archived.
  - `WorkoutSession` — `session-<uuid>`: an athlete performing a plan (or ad-hoc). Lifecycle: Started → (sets logged) → Completed or Abandoned.
- **Example events**: `ExerciseCreated`, `ExerciseRenamed`, `PlanDrafted`, `PlannedExerciseAdded`, `PlannedExerciseRemoved`, `PlannedExercisesReordered`, `PlanPublished`, `PlanArchived`, `SessionStarted`, `SetLogged`, `SetCorrected`, `SessionCompleted`, `SessionAbandoned`.
- **Read models**: athlete workout history, personal records per exercise (e.g. best estimated 1RM using the Epley formula), weekly training volume, plan catalog.
- **Functional core**: `decide(state, command) -> Result<Vec<Event>, DomainError>` and `evolve(state, event) -> state`. Pure. No I/O. Easy to test with given-when-then.
- **Imperative shell**: load events from a stream, fold with `evolve`, call `decide`, append with expected revision, retry on conflict.

Milestones grow the same codebase each week (see table in section 2). Each week's `capstone.md` defines tasks and acceptance criteria for its milestone and must build on the previous milestone without contradicting it. The capstone has no starter code: the student writes it all.

## 7. Quality bar

Before you finish, check:

- [ ] Every objective in the week README is taught in a lesson and practised in an exercise or the capstone.
- [ ] Code compiles (Docker check above).
- [ ] Prose follows section 4. Read it once more and cut 20% of the words.
- [ ] Interview questions reach senior/staff level: trade-offs, failure modes, "why", not only "what".
