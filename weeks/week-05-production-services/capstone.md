# Capstone Milestone M5 — Liftlog as a production service

**What you will learn**

- How to restructure a growing codebase into a hexagonal Cargo workspace.
- How to expose commands and queries over HTTP with axum, with correct status codes, idempotency keys, and problem JSON.
- How to trace a request from the HTTP edge into KurrentDB event metadata and back out through projections.
- How to persist read models in Postgres with transactional checkpoints, so projections are idempotent under at-least-once delivery.
- How to configure, start, and stop a service like one you would run in production, and how to test it against real infrastructure.

## Where you start

At the end of M4 you have four crates:

- `liftlog-domain` (M1–M2): events, commands, the `Aggregate` trait, `decide`, `evolve`, and the per-aggregate error enums `ExerciseError`, `PlanError`, `SessionError`.
- `liftlog-store` (M3–M4): the async `EventStore` port (`fn ... -> impl Future<Output = ...> + Send`), its types (`StreamName`, `ExpectedRevision`, `EventData`, `RecordedEvent`, `AppendResult`, `StoreError::WrongExpectedRevision`), the `MemoryEventStore`, and the KurrentDB adapter.
- `liftlog-app` (M3–M4): the command handler (load, fold, decide, append, retry on conflict), `CommandContext`, event metadata, and the projections fed by a catch-up subscription.
- `liftlog-cli` (M3–M4): the `clap` CLI, including `liftlog watch`.

You also have ADR 0003 in `capstone/docs/adr/`, which records how the CLI picks a store at run time.

M5 turns this into a service. Nothing in the domain changes. Everything you add lives around it.

**Time:** the weekend block (about 6–8 hours) plus any slack from the week. **Core** is Tasks 1–4, 6, 7, the fast tests and the Postgres projection tests of Task 10, and steps 1–2 of Task 9. Do Tasks 5 and 8 next. Items marked **(Stretch)** are optional.

Read the capstone spec in `capstone/docs/` first. Event names, fields, and read-model definitions there are authoritative. This file defines the M5 tasks and acceptance criteria.

## Target architecture

```text
                    ┌──────────────────────── liftlog-api ───────────────────────────┐
  HTTP ──► middleware (correlation id, trace, timeout, limits)                       │
           ├─ POST commands ──► idempotency ──► CommandHandler ──────────┐           │
           └─ GET  queries  ──► wait for min_position ──► ReadModels ─┐  │           │
                    └─────────────────────────────────────────────────┼──┼───────────┘
                                                                      │  │
          liftlog-application  (ports: EventStore, ReadModels; handlers; CommandContext)
          liftlog-domain       (decide, evolve, events, per-aggregate errors)
                                                                      │  │
          liftlog-infrastructure                                      ▼  ▼
             PgReadModels ◄── projection workers ◄── subscription ◄── KurrentDbEventStore
                 │ (sqlx, migrations, checkpoints)                         │
              Postgres :5432                                         KurrentDB :2113
```

## Running the infrastructure

`capstone/docker-compose.yml` runs both servers:

```bash
cd capstone
docker compose up -d --wait
export KURRENTDB_URL='kurrentdb://localhost:2113?tls=false'
export DATABASE_URL='postgres://liftlog:liftlog@localhost:5432/liftlog'
```

KurrentDB runs insecure on port 2113 (its UI is at `http://localhost:2113`). Postgres runs on port 5432 with user, password, and database all `liftlog`.

---

## Task 1 — Restructure into a hexagonal workspace

Lesson 09 explains the why. This task **renames and splits** your M3–M4 crates. The directory name is always the package name. Create this layout under `capstone/`:

```text
capstone/
  Cargo.toml                    [workspace], [workspace.package], [workspace.dependencies]
  docker-compose.yml            (exists)
  docs/adr/                     (exists; ADRs 0001–0003)
  crates/
    liftlog-domain/             unchanged from M4
    liftlog-application/        was liftlog-app, plus the port half of liftlog-store
    liftlog-infrastructure/     the adapter half of liftlog-store, plus Postgres (migrations/ lives here)
    liftlog-api/                NEW: axum service (src/lib.rs, src/main.rs, tests/)
    liftlog-cli/                unchanged role, new dependencies
```

Where each piece of M4 code goes:

| M4 location | M5 location | Why |
|---|---|---|
| `liftlog-domain` | `liftlog-domain` | Pure core. No change. |
| `liftlog-store`: `EventStore` trait, `StreamName`, `ExpectedRevision`, `EventData`, `RecordedEvent`, `AppendResult`, `StoreError` | `liftlog-application` (module `ports`) | A port belongs to the layer that needs it. |
| `liftlog-store`: `MemoryEventStore` (feature `memory`), KurrentDB store, `AnyStore` if you chose enum dispatch | `liftlog-infrastructure` | Adapters implement ports. |
| `liftlog-app`: handler, `CommandContext`, metadata, projection logic | `liftlog-application` | Use cases and pure projection logic. |
| `liftlog-app`: subscription task and projection *runners* | `liftlog-infrastructure` | They do I/O against KurrentDB. |
| `liftlog-cli` | `liftlog-cli` | Now depends on application + infrastructure. |

Steps:

1. Rename the directories and packages. Update every `path =` dependency and every `use liftlog_store::...` / `use liftlog_app::...`. Delete the old crates when nothing refers to them.
2. Keep the port's form from M4: `fn ... -> impl Future<Output = ...> + Send`. Do not go back to plain `async fn` in the trait (lesson 09 recaps why).
3. Run `cargo test --workspace` after each move, not only at the end.
4. Point the CLI at the new crates. It must still work, with both `--store memory` and `--store kurrent`.
5. Declare every shared dependency once in `[workspace.dependencies]`.
6. Update ADR 0003 if the move changes your store-selection design, or add a short ADR 0004 for the crate split.

**Rule check:** `liftlog-domain` and `liftlog-application` must not depend on `tokio`, `axum`, `sqlx`, or `kurrentdb`. (`tokio` may appear in their `[dev-dependencies]` for async tests.) Verify with `cargo tree -p liftlog-application -e normal`.

## Task 2 — Application layer: context and outcomes

Extend what you built in M4 in `liftlog-application`:

- `CommandContext` keeps its M4 fields (`command_id`, `correlation_id`, `actor`, `occurred_at`) and gains `idempotency_key: Option<String>`. The HTTP layer creates it per request: `actor` is `athlete:<uuid>` when the request names an athlete, else `system:api`. Since M4 does not change, the CLI still sets `actor = "system:cli"`.
- A `CommandOutcome { aggregate_id: Uuid, revision: u64, position: u64 }` returned by every command handler. `position` is the commit position from the append's `WriteResult` (`result.position.commit`); `revision` is the stream revision of the last appended event.
- Event metadata stays as in M4 and `capstone/docs/event-catalog.md`: JSON keys `$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at` (Rust fields are snake_case with `#[serde(rename = "$correlationId")]`). `$causationId` is the `command_id`. Lesson 04 shows the HTTP side.
- An application error type, for example `CommandError<E> { Domain(E), Conflict, NotFound, Unavailable(String) }`, where `E` is the aggregate's error enum. The handler retries `StoreError::WrongExpectedRevision` up to 3 times (as in M4) and only then returns `Conflict`.
- A read-side port, for example a `ReadModels` trait with one method per query (exercise catalog, plan catalog, history, records, volume) and `fn checkpoint(&self, projection_name: &str)`.

## Task 3 — Configuration, tracing, and `main`

- `Config::from_env()` built on a testable `from_lookup` (lesson 05, exercise `runtime`). Variables: `LIFTLOG_HTTP_ADDR` (default `0.0.0.0:8080`), `DATABASE_URL`, `KURRENTDB_URL`, `RUST_LOG` (default `info`), `LIFTLOG_LOG_FORMAT` (`pretty` | `json`, default `pretty`), `LIFTLOG_SHUTDOWN_GRACE_SECS` (default `10`). `Debug` must not print passwords.
- `tracing-subscriber` with `EnvFilter` and the chosen format (lesson 04).
- `main` is the composition root: load config, init tracing, connect the `PgPool`, run migrations, connect KurrentDB, build the command handler and read models, start projection workers, serve HTTP, shut down gracefully.
- Expose a `pub async fn build_app(config: &Config) -> anyhow::Result<(Router, Background)>` (or similar) from the `api` library target, so integration tests can build the real app without `main`.

## Task 4 — The HTTP API

Commands are `POST`. Queries are `GET`. Bodies are JSON. Authentication is out of scope for M5: the athlete id travels in request bodies and paths.

### Commands

| Route | Command | Success |
|---|---|---|
| `POST /exercises` | `CreateExercise` | `201`, `Location: /exercises/{id}` |
| `POST /exercises/{id}/rename` | `RenameExercise` | `200` |
| `POST /exercises/{id}/retire` | `RetireExercise` | `200` |
| `POST /plans` | `DraftPlan` | `201`, `Location: /plans/{id}` |
| `POST /plans/{id}/exercises` | `AddPlannedExercise` | `200` |
| `DELETE /plans/{id}/exercises/{planned_id}` | `RemovePlannedExercise` | `200` |
| `PUT /plans/{id}/order` | `ReorderPlannedExercises` | `200` |
| `POST /plans/{id}/publish` | `PublishPlan` | `200` |
| `POST /plans/{id}/archive` | `ArchivePlan` | `200` |
| `POST /sessions` | `StartSession` | `201`, `Location: /sessions/{id}` |
| `POST /sessions/{id}/sets` | `LogSet` | `200` |
| `PUT /sessions/{id}/sets/{set_id}` | `CorrectSet` | `200` |
| `POST /sessions/{id}/complete` | `CompleteSession` | `200` |
| `POST /sessions/{id}/abandon` | `AbandonSession` | `200` |

These routes follow the "HTTP mapping" table in `capstone/docs/commands.md`. Every success returns `{"id": "<uuid>", "revision": <u64>, "position": <u64>}` and the header `Liftlog-Position: <position>`. The server generates ids for creation commands and for `set_id` (UUID v7). A command that is already done (publish a published plan, complete a completed session) returns `Ok(vec![])` from `decide`; respond `200` with the current revision.

Request bodies take load in kilograms (`"load_kg": 102.5`), like the CLI. The DTO converts to grams once: it rejects negative, non-finite, or too-large values, rounds `kg × 1000` to the nearest gram, and builds a `Load` with `Load::try_from`. The `f64` lives only in the DTO. Nothing past it sees kg.

Use request DTOs in the `api` crate (`LogSetRequest`, ...) and convert them to domain commands in the handler. Do not derive `Deserialize` on domain commands for HTTP's sake.

`StartSession` with a `plan_id` checks the plan catalog read model: the plan must be `published` (`capstone/docs/commands.md`). That check is eventually consistent; say so in a comment.

### Queries

| Route | Read model | Notes |
|---|---|---|
| `GET /athletes/{athlete_id}/sessions?limit=&before=` | workout history | newest first; `limit` default 20, max 100 |
| `GET /athletes/{athlete_id}/records` | personal records | best estimated 1RM per exercise (Epley) |
| `GET /athletes/{athlete_id}/volume?from=2026-W10&to=2026-W14` | weekly volume | `volume_kg` computed from `volume_grams` |
| `GET /exercises` | exercise catalog | `?include_retired=true` to list retired ones |
| `GET /plans?status=published` | plan catalog | |
| `GET /plans/{id}` | plan catalog | `404` if not projected |
| `GET /health/live` | — | always `200` while the process runs |
| `GET /health/ready` | — | `200` if Postgres and KurrentDB respond and shutdown has not begun; else `503` |

Every query response has the header `Liftlog-Position: <checkpoint>` of the read model it came from. Every query accepts `?min_position=<u64>` (Task 8).

### Errors

One `ApiError` type in the `api` crate implements `IntoResponse` and renders `application/problem+json` (lesson 02, exercise `api_errors`).

| Cause | Status |
|---|---|
| Malformed JSON, bad path parameter, missing or invalid `Idempotency-Key` | `400` |
| Aggregate not found | `404` |
| Command not allowed in the current state (e.g. log a set on a completed session) | `409` |
| Concurrency conflict after the handler's retries | `409` |
| Business-rule violation in the command itself (e.g. zero reps, publish an empty plan) | `422` |
| Same `Idempotency-Key`, different request | `422` |
| Same `Idempotency-Key`, first request still running | `409` |
| Read model behind `min_position` after the wait | `503` + `Retry-After: 1` |
| KurrentDB or Postgres unavailable, pool timeout | `503` + `Retry-After` |
| Anything else | `500`, no detail; full error logged |

The mapping from each aggregate error enum (`ExerciseError`, `PlanError`, `SessionError`) must be an exhaustive `match` with no wildcard. Then adding a variant forces you to choose its status.

### Middleware

Apply, outermost first: correlation id → `TraceLayer` (request span with method, path, correlation id, status) → timeout (`503` after 10 s) → request body limit (64 KB). Handlers extract `Extension<CorrelationId>` to build the `CommandContext`. Event metadata stores the correlation id as a UUID (`capstone/docs/event-catalog.md`), so Task 6 defines what to do with other values. Every response carries `x-correlation-id`.

## Task 5 — Idempotency keys

All command routes accept an `Idempotency-Key` header. It is **required** on `POST /sessions/{id}/sets` and optional elsewhere.

- Store keys in Postgres (`idempotency_keys` table: key, fingerprint, status, response status, response body, created/completed timestamps), scoped by route.
- Claim a key with `INSERT ... ON CONFLICT DO NOTHING`; only the inserter runs the command.
- Replay `2xx` and `4xx` responses with `Idempotent-Replayed: true`; forget keys whose command failed with `5xx`.
- Expire keys after 24 hours.
- **(Stretch)** Derive the appended events' ids deterministically from the key (UUID v5 over key + index). KurrentDB then recognises a repeated append of the same events at the same expected revision. Treat this as defence in depth, not as the main guard: it is best effort with other expected revisions.
- For `LogSet`, also derive `set_id` from the key. A re-run of the same command after a crash then hits the domain's `DuplicateSet` rule instead of logging the set twice.

Your `exercises/src/idempotency.rs` solution is the in-memory version of this algorithm. Reuse its logic; replace the `HashMap` with SQL.

## Task 6 — Correlation ids end to end

- The middleware accepts an incoming `x-correlation-id` only if it parses as a UUID. Otherwise it generates a UUID v7 and records the client's value on the request span as `client_correlation_id`.
- The command handler writes `$correlationId` and `$causationId` into every event's metadata.
- Projection workers read the metadata and process each event inside a span with `projection_name`, `commit_position`, and `correlation_id` fields.

**Check:** log a set with `x-correlation-id: 0193a000-0000-7000-8000-000000000042`. `RUST_LOG=info` output shows that id on the HTTP span, on the append, and on every projection that handled the event. The KurrentDB UI shows the metadata on the event.

## Task 7 — Read models in Postgres

### Migrations

Create `crates/liftlog-infrastructure/migrations/` with `sqlx migrate add -r <name>`. Run them at startup with `sqlx::migrate!()`. The read-model tables come from `capstone/docs/read-models.md`. The checkpoint table is fixed:

```sql
CREATE TABLE projection_checkpoints (
    projection_name   TEXT PRIMARY KEY,
    commit_position   BIGINT NOT NULL,
    prepare_position  BIGINT NOT NULL,
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

The five read models (column details in `read-models.md`):

| Table | Key | Holds |
|---|---|---|
| `exercise_catalog` | `exercise_id` | name, category, equipment, muscles, retired |
| `plan_catalog`, `plan_entries` | `plan_id`; `(plan_id, planned_exercise_id)` | name, status, exercise count, timestamps; ordered entries |
| `session_history`, `session_sets` | `session_id`; `set_id` | athlete, plan, status, started/ended at, `set_count`, `volume_grams`; one row per set with `reps`, `load_grams` |
| `personal_records` | `(athlete_id, exercise_id)` | best e1RM, the set that achieved it, when |
| `weekly_volume` | `(athlete_id, iso_year, iso_week)` | `volume_grams BIGINT`, `set_count` |

Rules the tables must follow:

- Load is integer grams everywhere. Volume is Σ `reps × load_grams` in a `BIGINT`. Convert to kg only in the HTTP response (`volume_kg = volume_grams as f64 / 1000.0`).
- e1RM uses Epley: `load × (1 + reps / 30)` for `reps >= 2`; for `reps == 1` it is the load itself. Sets with 0 reps or 0 load never set a record.
- Sets from **abandoned** sessions count, in history, records, and volume. The lift happened.
- ISO week and year come from the set's `logged_at` in UTC (`iso_week()`), never from the time the projection ran.

Add the indexes your queries need (for example `session_history (athlete_id, started_at DESC)`).

### Projections

- One projection per read model, each with its own `projection_name` and checkpoint row: `exercise_catalog`, `plan_catalog`, `session_history`, `personal_records`, `weekly_volume`.
- A projection reads and writes **only its own tables**. `personal_records` needs every set's current values to recompute after a correction, and `weekly_volume` needs each session's athlete. Each keeps its own copy of the rows it needs (for example `pr_sets`), because `session_sets` may be ahead of or behind it. Alternatively, run `session_history` and `personal_records` as one projection with one checkpoint. Record your choice in an ADR.
- Each projection worker loads its checkpoint, subscribes to `$all` from that position with a stream-name prefix filter (`exercise-`, `workoutplan-`, `session-`), and applies each event in **one transaction** together with the guarded checkpoint update (lesson 07).
- The worker publishes its checkpoint on a `watch` channel after each commit (for Task 8).
- `SetCorrected` must produce the same read model as if the corrected values had been logged originally, including lowering a personal record. A correction to a set in an earlier week changes that week's volume, not the current one.
- Transient database errors are retried with jittered backoff (exercise `resilience`). A poison event stops that projection, logs the position and error, and makes `/health/ready` report it. Other projections keep running.
- Your M4 in-memory projections can remain as the in-memory `ReadModels` adapter for fast tests.

## Task 8 — Read your writes

- Queries accept `min_position`. If the read model's checkpoint is below it, wait up to 1 s (exercise `projections::wait_for_position`). If still behind, return `503` with `Retry-After: 1`.
- With API and projections in one process, wait on the `watch` channel. Document in a comment what you would do with separate processes (poll `projection_checkpoints`).

## Task 9 — Graceful shutdown

On Ctrl-C or `SIGTERM`:

1. `/health/ready` starts returning `503`.
2. The server stops accepting and drains in-flight requests (`with_graceful_shutdown`).
3. **(Stretch)** Projection workers finish their current transaction and stop.
4. **(Stretch)** The `PgPool` is closed.
5. **(Stretch)** The whole sequence is bounded by `LIFTLOG_SHUTDOWN_GRACE_SECS`; whatever is still running after that is aborted and logged.

## Task 10 — Tests

Fast tests (no Docker; run by plain `cargo test --workspace`):

- **Domain:** given-when-then tests for every command, with the `given_when_then<A: Aggregate>` helper you wrote in week 2 (lesson 10 shows how to extend it). Do not add a second harness.
- **Projection logic:** applying any event twice with the checkpoint guard equals applying it once. Corrections lower records.
- **HTTP:** the real router with in-memory adapters, driven by `oneshot`. Cover each status code in the error table, `Location` and `Liftlog-Position` headers, problem JSON, and idempotent replay.
- **Application:** conflict retry with a fake store that returns `StoreError::WrongExpectedRevision` once, then succeeds. Assert `decide` ran twice. A second fake that always conflicts must yield `Conflict` after 3 attempts.

Docker-backed tests (marked `#[ignore = "needs docker compose"]`, run with `cargo test --workspace -- --ignored`):

- **Event store contract (Stretch):** one generic async test suite run against both the in-memory and the KurrentDB `EventStore` (lesson 10). Unique stream ids per test.
- **Postgres projections:** apply a fixed event sequence through each projection into Postgres (`#[sqlx::test]` gives each test a fresh database), then assert the rows. Then simulate a crash: reset the checkpoint to an earlier position, redeliver, and assert the rows did not change.
- **End to end:** build the real app with `build_app`, then: draft and publish a plan, start a session, log three sets, correct one, complete the session; query history, records, and volume with `min_position` from the last command; assert the results.
- **Idempotency:** send the same `LogSet` with the same key twice; read the session stream from KurrentDB and assert exactly one `SetLogged`.

Use unique ids per test, never truncate shared tables, and never `sleep` to wait for projections.

---

## Acceptance criteria

- [ ] The workspace has `crates/liftlog-domain`, `liftlog-application`, `liftlog-infrastructure`, `liftlog-api`, and `liftlog-cli`; `liftlog-store` and `liftlog-app` are gone; `liftlog-domain` and `liftlog-application` have no I/O dependencies.
- [ ] `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass **without Docker**.
- [ ] `cargo test --workspace -- --ignored` passes with `docker compose up -d --wait`.
- [ ] Every command and query in Task 4 works; errors are problem JSON with the statuses in the error table.
- [ ] A concurrency conflict that survives the handler's retries returns `409`.
- [ ] Repeating a `LogSet` with the same `Idempotency-Key` returns the same response with `Idempotent-Replayed: true` and appends no new event.
- [ ] Events in KurrentDB carry `$correlationId` and `$causationId`; projection logs show the correlation id.
- [ ] Read models live in Postgres, created by migrations that run at startup. Loads and volumes are integer grams; sets from abandoned sessions count.
- [ ] Killing the process (`kill -9`) during a replay and restarting it produces exactly the same read-model rows as an uninterrupted run.
- [ ] A query with `min_position` from a just-completed command reflects that command (or returns `503` with `Retry-After`).
- [ ] `SIGTERM` stops the service within the grace period with no errors logged; in-flight requests complete.
- [ ] `Config`'s `Debug` output contains no password.

## Stretch goals

- `ETag` on `GET /plans/{id}` (stream revision) and `If-Match` on plan commands, returning `412` when stale (lesson 08).
- Compile-time checked queries with `query_as!` and a committed `.sqlx/` directory; CI runs `cargo sqlx prepare --workspace --check`.
- Batch projection transactions during catch-up (100 events or 50 ms), single events when live.
- `ConcurrencyLimitLayer` + `LoadShedLayer` on the command routes, with `503` under overload.
- A `GET /admin/projections` endpoint showing each projection's checkpoint and lag behind the head of `$all`.

## Hints and common pitfalls

- **`Send` errors in handlers.** If a handler stops compiling with `Handler<_, _> is not satisfied`, check for a `std::sync::MutexGuard` or a non-`Send` future from a port. Port methods must return `impl Future + Send`.
- **`u64` positions in `BIGINT` columns.** Convert with `i64::try_from`, never `as`.
- **Do not hold a transaction across a KurrentDB call.** Read the next event, *then* open the transaction.
- **Subscriptions drop.** The `kurrentdb` client reconnects, but your worker should also handle a subscription error by re-subscribing from the **database** checkpoint, not from an in-memory variable.
- **Layer order.** Correlation id outermost, so even timeouts and 404s carry it.
- **Test isolation.** A test that reads "all sessions" breaks when other tests run in parallel. Query by the ids your test created.

## Interview angle

Be ready to explain, with this code open:

- Why the checkpoint lives in Postgres and moves in the same transaction as the read model, and what goes wrong if it lives in KurrentDB.
- Why `409` and `422` differ for your commands, and where the conflict-retry loop lives.
- Which parts of the system are linearizable, which are eventually consistent, and how `min_position` gives read-your-writes.
- How a request's correlation id ends up in a projection's log line five seconds later.
- What happens, step by step, when the pod receives `SIGTERM` in the middle of a projection batch.
