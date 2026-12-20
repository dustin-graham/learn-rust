# Liftlog

## What you will learn

- What Liftlog is and who uses it.
- The user stories the system must support.
- How the six milestones map to the six weeks.
- How to start the infrastructure and run the app.
- Where to find each part of the spec.

## What Liftlog is

Liftlog helps people plan gym workouts and record what they lift. It is event-sourced. Every change is an event in **KurrentDB** (formerly EventStoreDB). Read models in memory, and later in Postgres, answer queries.

You write all of it by hand. There is no starter code. You create the Cargo workspace in this folder in week 1 and grow it every week.

## User stories

Planning:

1. As an athlete, I add exercises to a shared catalog, so plans and logs use the same names.
2. As an athlete, I rename or retire an exercise, so the catalog stays clean without losing history.
3. As an athlete, I draft a workout plan with exercises and targets (sets, reps, load, rest).
4. As an athlete, I reorder or remove exercises while the plan is a draft.
5. As an athlete, I publish a plan, so it is fixed and ready to follow.
6. As an athlete, I archive a plan I no longer use.
7. As an athlete, I browse published plans.

Training:

8. As an athlete, I start a session from a plan, or ad hoc.
9. As an athlete, I log each set: exercise, reps, load, and optional RPE.
10. As an athlete, I correct a set I logged wrong, even after the session ends.
11. As an athlete, I complete a session, or abandon it.
12. As an athlete, I see my workout history.
13. As an athlete, I see my personal records (best estimated 1RM per exercise).
14. As an athlete, I see my training volume per week.

## Milestones

| Milestone | Week | You build |
|---|---|---|
| M1 | 1 | Domain types, commands, events, pure `decide` and `evolve` |
| M2 | 2 | `Aggregate` trait, `thiserror` errors, newtypes, `serde`, `proptest` |
| M3 | 3 | Sync `EventStore` trait, in-memory store, command handler, in-memory projections, `clap` CLI |
| M4 | 4 | Async `EventStore` on `kurrentdb`, catch-up subscription, async projections |
| M5 | 5 | Hexagonal workspace, `axum` API, `tracing`, Postgres read models with `sqlx`, transactional checkpoints |
| M6 | 6 | Upcasting, snapshots, `criterion` benchmarks, CI, ADRs |

See [docs/milestones.md](docs/milestones.md) for the goals and links to each week's `capstone.md`.

## The spec

| File | Read it for |
|---|---|
| [docs/domain.md](docs/domain.md) | Language, bounded contexts, aggregates, invariants, lifecycles |
| [docs/event-catalog.md](docs/event-catalog.md) | Every event, its fields, its stream, and the metadata schema |
| [docs/commands.md](docs/commands.md) | Every command, its preconditions, events, and errors |
| [docs/read-models.md](docs/read-models.md) | Projections, formulas, Postgres tables |
| [docs/architecture.md](docs/architecture.md) | Core and shell, streams, concurrency, subscriptions, crate layout |
| [docs/example-scenarios.md](docs/example-scenarios.md) | Given-when-then scenarios to turn into tests |
| [docs/adr/](docs/adr/) | Decision records and a template for your own |

Read `domain.md` and `event-catalog.md` before you write any code in week 1.

## How to run it

You need the tools from [../docs/setup.md](../docs/setup.md).

### M1–M3: no infrastructure

```bash
cd capstone
cargo test
cargo run -p liftlog-cli -- --help      # from M3; the crate name is set in week 3
```

### M4 onward: start KurrentDB and Postgres

```bash
cd capstone
docker compose up -d --wait               # returns when both containers are healthy
export KURRENTDB_URL='kurrentdb://localhost:2113?tls=false'
```

- KurrentDB UI: <http://localhost:2113>
- KurrentDB connection string: `kurrentdb://localhost:2113?tls=false`
- Postgres URL (M5): `postgres://liftlog:liftlog@localhost:5432/liftlog`

Check KurrentDB by hand:

```bash
curl -i http://localhost:2113/health/live     # expect 204 No Content
```

Run the CLI against KurrentDB (M4):

```bash
cargo run -p liftlog-cli -- --store kurrent --help
cargo test -- --ignored                        # integration tests that need Docker
```

### M5 onward: run the API

```bash
export KURRENTDB_URL='kurrentdb://localhost:2113?tls=false'
export DATABASE_URL='postgres://liftlog:liftlog@localhost:5432/liftlog'
export LIFTLOG_HTTP_ADDR='127.0.0.1:8080'      # optional; default 0.0.0.0:8080
export RUST_LOG=info                           # optional
cargo run -p liftlog-api                       # runs migrations on start, then serves
```

All configuration comes from environment variables. The full list, with defaults, is in [docs/architecture.md](docs/architecture.md#configuration). `DATABASE_URL` is also read by `sqlx` at compile time for checked queries. Week 5 covers offline mode.

### Stop and reset

```bash
docker compose down        # stop, keep data
docker compose down -v     # stop and delete all events and read models
```

> **Pitfall:** `down -v` deletes every event. That is fine in development. Your read models rebuild from events, but the events themselves are gone.

## Key points

- Liftlog has two contexts: Planning (exercises, plans) and Training (sessions, sets).
- Events in KurrentDB are the source of truth. Read models are disposable.
- One codebase grows over six milestones. Never start over.
- Docker is needed from M4. `docker compose up -d` starts everything.
