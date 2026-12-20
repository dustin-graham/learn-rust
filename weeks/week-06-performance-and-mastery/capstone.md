# Capstone Milestone M6 — Evolve, measure, harden, and review

## What you will learn

- To evolve a live event schema without rewriting history: versioned metadata and upcasting.
- To add snapshots behind a port, and to decide with measurements whether to turn them on.
- To benchmark aggregate rehydration with Criterion and profile it with a flamegraph.
- To protect `main` with CI: fmt, clippy `-D warnings`, tests with real services, and supply-chain checks.
- To record architecture decisions and review your own system at a senior/staff bar.

## Where you start

**Time:** the weekend block (about 6–8 hours). **Core** is Tasks 1, 2, 3, 5, and 6. Task 4, Task 7's peer review, and items marked **(Stretch)** are optional.

After M5 you have a Cargo workspace in `capstone/` with five crates under `capstone/crates/`:

- **`liftlog-domain`**: pure types, `decide` and `evolve` for `Exercise`, `WorkoutPlan`, and `WorkoutSession`. No I/O.
- **`liftlog-application`**: ports (`EventStore`, `ReadModels`), command handlers, the load–decide–append–retry loop, `CommandContext`.
- **`liftlog-infrastructure`**: the KurrentDB adapter (`kurrentdb` crate), event encoding and decoding, Postgres read models with `sqlx`, projection runners with checkpoints in `projection_checkpoints`.
- **`liftlog-api`**: the `axum` service, configuration from `KURRENTDB_URL`, `DATABASE_URL`, `LIFTLOG_HTTP_ADDR`, `RUST_LOG`, `LIFTLOG_LOG_FORMAT`, `LIFTLOG_SHUTDOWN_GRACE_SECS`, `tracing`, graceful shutdown.
- **`liftlog-cli`**: the `clap` CLI.

Docker Compose runs KurrentDB on `localhost:2113` (insecure) and Postgres on `localhost:5432` (user, password, and database `liftlog`). Streams are `exercise-<uuid>`, `workoutplan-<uuid>`, and `session-<uuid>`. Every event's metadata already carries `schema_version: 1` (since M4).

Your `SetLogged` event is version 1: `session_id`, `set_id`, `exercise_id`, `set_number`, `reps`, `load_grams`, `rpe`, `logged_at` (`capstone/docs/event-catalog.md`). Your local KurrentDB already holds many of these events. That is the point: you must keep reading them.

## Tasks

### Task 1 — `SetLogged` v2 (domain + infrastructure)

**Goal:** `SetLogged` v2 adds `kind`: `warmup`, `working`, `drop`, or `failure` (`capstone/docs/event-catalog.md`, "Event versions"). Every v1 event was a working set. All old v1 events still load. The domain only knows v2. Personal records ignore warm-up sets.

1. In **`liftlog-domain`**, add `enum SetKind { Warmup, Working, Drop, Failure }` with `#[serde(rename_all = "lowercase")]`. Exercise E1 is a template.
2. Add `kind: SetKind` to the `LogSet` command and to `SetLogged`. Update `decide`, `evolve`, and every test. The domain event enum has **one** `SetLogged` variant: v2. `SetCorrected` does not change: a correction keeps the set's kind.
3. In **`liftlog-infrastructure`**, keep one table of current versions, for example `fn current_schema_version(event_type: &str) -> u32`. It returns 2 for `SetLogged` and 1 for every other type. The adapter writes this value into each event's metadata.
4. Build an upcaster registry keyed by `(event_type, from_version)`, with JSON steps of type `fn(Value) -> Result<Value, UpcastError>` (exercises E3–E4). Register `SetLogged` 1 → 2: add `"kind": "working"`.
5. Route **all** reads through one decoding function: `(event_type, metadata bytes, data bytes) -> Result<DomainEvent, DecodeError>`. Treat a missing `schema_version` as 1. A version newer than the reader knows is an error, never a guess. The event store adapter (rehydration) and the projection runners must both use this function.
6. Update the read models:
   - `personal_records` skips `kind = "warmup"` sets, both when a set is logged and when it recomputes after a correction. Store `kind` on the set rows it keeps.
   - `weekly_volume` and `session_history` keep counting every set, warm-ups included (`capstone/docs/read-models.md`).
   - Add a migration that adds `kind TEXT NOT NULL DEFAULT 'working'` to the set tables. Then rebuild `personal_records` (delete its rows and its checkpoint row, restart). Write down why the rebuild is needed: existing rows were computed without the warm-up rule.
7. Update the API and CLI. `POST /sessions/{id}/sets` accepts an optional `"kind"`; `liftlog session log` gets `--kind`. Decide what a missing `kind` means for clients that predate v2: default to `working` (backwards compatible) or reject with `400` (explicit). Record the decision in an ADR.

**Tests to write:**

- A fixture file `crates/liftlog-infrastructure/tests/fixtures/set_logged_v1.json` with real v1 payloads and metadata copied from your KurrentDB (use the web UI at `http://localhost:2113`). A test decodes every one to `kind: Working`.
- Round trip: encode a v2 event, decode it, compare. Do it for all four kinds.
- An unknown future version (`schema_version: 99`) returns the right error.
- A projection test: a warm-up set heavier than the current record does not change `personal_records`, but does add to `weekly_volume`.
- An end-to-end test (`#[ignore = "needs docker compose"]`): append raw v1 `SetLogged` JSON to a fresh `session-<uuid>` stream (bypassing the domain), then load the aggregate through the handler, then log a v2 warm-up set. Both must appear correctly in the read models.

> **Pitfall:** Do not "migrate" by rewriting old events in place or by copying streams. That destroys the audit history that justified event sourcing. Upcast on read.

### Task 2 — Snapshots behind a port (application + infrastructure)

**Goal:** you can turn snapshots on per aggregate type with configuration. You turn them on only where Task 3's numbers justify it.

1. In **`liftlog-application`**, define a port. Snapshots are a cache, so every method must be allowed to fail without failing the command:

   ```rust
   use std::future::Future;

   pub struct Snapshot<S> {
       pub schema_version: u32,
       pub revision: u64,
       pub state: S,
   }

   pub trait SnapshotStore<S>: Send + Sync {
       type Error: std::error::Error + Send + Sync + 'static;

       fn load(
           &self,
           stream: &str,
       ) -> impl Future<Output = Result<Option<Snapshot<S>>, Self::Error>> + Send;

       fn save(
           &self,
           stream: &str,
           snapshot: Snapshot<S>,
       ) -> impl Future<Output = Result<(), Self::Error>> + Send;
   }
   ```

2. Change the load path: try the snapshot; if it is missing, stale (`schema_version` differs from the state's current version), or fails to load, fall back to a full replay. Read events **after** the snapshot revision only. Log fallbacks at `warn` with the stream name.
3. Implement the store in **`liftlog-infrastructure`** for `WorkoutSession`, as a KurrentDB stream per session: `session_snapshot-<uuid>`. Set the stream's `$maxCount` metadata to 1 so KurrentDB keeps only the latest. The name puts snapshots in their own category, so `$ce-session` and your projections' `session-` prefix filter never see them (lesson 11). Alternative: a Postgres table. Pick one and write down why.
4. Take snapshots **after** a successful append, when the new revision crosses a multiple of N (configurable per aggregate type). Do it without blocking the response: spawn a task or send to a background worker over a bounded channel. Drop snapshot requests when the channel is full; never apply back-pressure to commands because of a cache.
5. Give the session state a `const SNAPSHOT_SCHEMA: u32`. Bump it whenever the state struct or `evolve` changes meaning. (Task 1 is such a change if your state tracks set kinds.)

**Tests to write:**

- Property test (`proptest`, from week 2): for any generated sequence of valid events and any snapshot point, `snapshot + tail` equals full replay.
- A stale-schema snapshot is ignored.
- A failing `SnapshotStore` (a test double that always errors) does not fail commands.

> **Idiom:** Snapshots must never be the source of truth. If you delete every snapshot stream, the system must still work, only slower.

### Task 3 — Benchmark rehydration (domain + infrastructure)

**Goal:** numbers that decide Task 2's configuration.

1. Add `criterion = "0.8"` as a dev-dependency of **`liftlog-domain`** and create `benches/rehydrate.rs` (`[[bench]]` with `harness = false`). Use `std::hint::black_box`.
2. Benchmark the pure fold for `WorkoutSession` and `WorkoutPlan` at 10, 100, 1,000, and 10,000 events. The domain caps a session at 200 sets, so build the large inputs by calling `evolve` directly; you measure the fold, not `decide`. Use `BenchmarkId` and `Throughput::Elements`. Generate realistic events with a deterministic generator (not all identical).
3. In **`liftlog-infrastructure`**, add a benchmark for decode + fold: start from JSON bytes, half v1 and half v2, through your decoding function, then fold. This measures the real cost of upcasting.
4. Add a benchmark for snapshot + tail: a snapshot at revision n − 50 plus 50 events, for the same sizes.
5. Write `capstone/docs/perf/rehydration.md`: a table of results, your machine, and a conclusion. Include a rough estimate of the KurrentDB read time for each size (measure it with a `tracing` span around the read in your integration test).

Typical findings to check against yours: folding is microseconds even at 1,000 events; JSON decoding dominates the pure fold; upcasting adds a modest cost per v1 event; the network read dominates below a few thousand events.

**Decision:** a session has at most about 200 sets. Does it need snapshots? Configure accordingly (off is a valid answer) and write the ADR (Task 6). Note what would make you revisit it.

### Task 4 — Profile with a flamegraph (Stretch)

1. Add a `profiling` profile to the workspace `Cargo.toml` (`inherits = "release"`, `debug = true`).
2. Produce a flamegraph of the decode + fold benchmark at 10,000 events: `cargo flamegraph --profile profiling --bench decode_rehydrate -p liftlog-infrastructure -- --bench --profile-time 10` (or use `samply record`).
3. Save the SVG as `capstone/docs/perf/rehydrate-flamegraph.svg`.
4. In `capstone/docs/perf/rehydration.md`, answer: Which three frames are widest? How much is allocation (`malloc`, `free`, `drop_in_place`, `clone`)? What one change would you make?
5. Make that one change (examples: avoid cloning event payloads in the decode path, deserialize from `&[u8]` with `serde_json::from_slice` instead of via `String`, pre-size vectors, avoid re-parsing metadata twice). Re-run the benchmark against a saved baseline. Record before and after. If the change does not help, revert it and record that too.

### Task 5 — Continuous integration

1. Add `rust-toolchain.toml` pinning the stable channel with `rustfmt` and `clippy` components.
2. Add `.github/workflows/ci.yml` (lesson 10 has a full template) with jobs:
   - `fmt`: `cargo fmt --all --check`
   - `clippy`: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
   - `test`: KurrentDB (`docker.kurrent.io/kurrent-lts/kurrentdb:26.0.4`, same environment as `capstone/docker-compose.yml`) and Postgres (`postgres:17`) as service containers, then `cargo test --workspace -- --include-ignored` and `cargo bench --workspace --no-run`
   - `deny`: `cargo-deny` with a `deny.toml` (or `cargo audit` if you prefer; justify it)
3. Set the same environment variables as M5: `KURRENTDB_URL=kurrentdb://localhost:2113?tls=false`, `DATABASE_URL=postgres://liftlog:liftlog@localhost:5432/liftlog`, `RUST_LOG`.
4. If you did the M5 stretch goal with `query!` macros, set `SQLX_OFFLINE=true` for the clippy job and commit the `.sqlx/` directory (`cargo sqlx prepare --workspace`). Otherwise skip this step.
5. Push to a GitHub repository, open a pull request, and get it green. Enable branch protection on `main` with these checks required.
6. Turn on `clippy::undocumented_unsafe_blocks` for the workspace if you have any `unsafe` (you probably should not).

### Task 6 — Architecture decision records

Write ADRs in `capstone/docs/adr/`, next to the course's 0001 and 0002 and your own 0003 (week 4). Copy `capstone/docs/adr/template.md`. Number on from your last ADR. If an older ADR no longer holds, supersede it; never edit its decision.

Required ADRs (you may split or add more; reuse one you already wrote in M5 if it covers the topic):

1. **Hexagonal workspace layout**: the five crates, dependency direction, where ports live, and why `liftlog-store`/`liftlog-app` were split.
2. **Read models in Postgres with checkpoints**: at-least-once delivery, idempotency, which projection owns which tables, rebuild strategy.
3. **Event schema versioning**: version in metadata per event type, upcast on read, readers before writers, the API decision for a missing `kind` from Task 1.
4. **Snapshot policy**: per aggregate, with the numbers from Task 3. Include "when we would revisit this".
5. **Error handling strategy**: domain errors vs infrastructure errors, `thiserror` vs `anyhow`, mapping to HTTP status codes.

Keep each to one page. A reader who joins the team next year should understand *why*, not only *what*.

### Task 7 — Final self-review

Score your system honestly against this rubric. For every row below "senior", write one concrete improvement in `capstone/docs/self-review.md`. Then ask someone else to review one crate with the [code review checklist](interview-prep/code-review.md).

| Dimension | Needs work | Senior | Staff |
|---|---|---|---|
| **Domain model** | Logic leaks into handlers; invalid states representable | Pure `decide`/`evolve`; newtypes; typed errors; given-when-then tests | Model choices justified (aggregate boundaries, stream length); evolution path documented |
| **Correctness under concurrency** | Last write wins | Expected revision, retry on conflict, idempotent commands | Failure modes enumerated and tested (duplicates, reordering, crash between append and projection) |
| **Projections** | Rebuild requires manual SQL | Checkpointed, idempotent, rebuildable | Lag measured and exposed; read-your-writes strategy chosen and documented |
| **Schema evolution** | Old events break on load | Upcasting with fixture tests; version in metadata | Rollout plan (readers first); policy for semantic changes; deprecation of API fields |
| **Performance** | No numbers | Benchmarks for rehydration; one evidence-based improvement | Snapshot policy derived from data; budget per endpoint; regression detection plan |
| **Error handling** | `unwrap` in handlers; 500s for user errors | `thiserror` in libraries, `anyhow` at the edge; correct HTTP mapping | Errors carry context for operators; no sensitive data in responses; retries only for retryable errors |
| **Observability** | `println!` | `tracing` spans with correlation ids; structured logs | Key metrics (command latency, projection lag, conflict rate) and what alert each would drive |
| **API design** | Leaky types; breaking changes unnoticed | Stable DTOs separate from domain types; documented errors | Versioning and deprecation policy; `#[non_exhaustive]` where growth is expected |
| **Testing** | Only happy paths | Unit, property, and integration tests against real KurrentDB/Postgres | Tests target risks; flaky tests have owners; test pyramid justified |
| **Delivery** | Manual checks | Green CI on every PR: fmt, clippy, tests, deny | CI under 10 minutes; reproducible locally; branch protection; dependency policy |
| **Documentation** | README only | ADRs for major decisions | ADRs record alternatives and revisit triggers; onboarding path for a new engineer |

## Acceptance criteria

- [ ] Every appended event has the right `schema_version` in its metadata: 2 for `SetLogged`, 1 for the rest.
- [ ] v1 `SetLogged` events from your real local store load as `kind: working` through the event store adapter and the projections. A fixture test proves it.
- [ ] Warm-up sets never set a personal record; they still count in weekly volume.
- [ ] `liftlog-domain` contains no v1 types and no knowledge of upcasting.
- [ ] A future `schema_version` produces a clear error, not a silent default.
- [ ] Snapshots exist behind a port in `session_snapshot-<uuid>` streams, are versioned, are written off the command path, and can be disabled by configuration. A property test shows snapshot + tail equals full replay.
- [ ] `cargo bench --workspace` runs rehydration benchmarks at four sizes; results and a conclusion are in `capstone/docs/perf/rehydration.md`.
- [ ] (Stretch) A flamegraph is committed, with written analysis and one measured change (kept or reverted).
- [ ] CI is green on a pull request with fmt, clippy `-D warnings`, tests against service containers, and `cargo-deny` or `cargo-audit`.
- [ ] `capstone/docs/adr/` holds the five ADRs above (or earlier ones that cover them), following the template.
- [ ] `capstone/docs/self-review.md` scores every rubric row and lists concrete improvements.

## Stretch goals

- Add `cargo-semver-checks` to CI for `liftlog-domain` as if it were published.
- Add a CI job that runs Miri on any crate that contains `unsafe`.
- Add a load test with an external HTTP load tool (such as `oha` or `k6`) and record p50 and p99 for `POST /sessions/{id}/sets` at three request rates. Explain the curve with Little's law.
- If you skipped M5 Task 8, implement read-your-writes now: commands return the commit position, and queries wait for the projection checkpoint to pass it, with a timeout.

## Key points

- Old events live forever; upcast them on read and keep the domain on the latest version.
- Snapshots are a versioned, optional cache; turn them on only where benchmarks say so.
- Benchmarks and flamegraphs turn performance opinions into decisions.
- CI is the team's contract: every change passes the same gates.
- ADRs and a self-review show the judgement that separates senior from staff.
