# Lesson 06 — `sqlx` with Postgres

**What you will learn**

- What `sqlx` is, and how it differs from an ORM.
- How to create and size a `PgPool`.
- How to query with `query_as` and `FromRow`, and write with `execute`.
- How transactions work, and why dropping one rolls it back.
- How migrations work: `sqlx-cli`, `sqlx::migrate!`, and the rules for changing a schema.
- How compile-time checked queries (`query!`) and offline mode (`cargo sqlx prepare`) work.

## Why `sqlx`

`sqlx` is an async SQL toolkit. You write real SQL. `sqlx` sends it, binds parameters, and maps rows into Rust types. It is not an ORM: there is no query DSL and no lazy loading.

Its standout feature is **compile-time checked queries**. The `query!` macros connect to a database while compiling, ask Postgres to prepare your SQL, and check the column types against your Rust types. A typo in a column name becomes a compile error.

> **Coming from Spring / JPA:** `sqlx` is closer to `JdbcTemplate` or jOOQ than to Hibernate. No entity manager, no dirty checking, no N+1 surprises behind your back. For a CQRS read side that is exactly right: read models are flat tables shaped for queries.

Alternatives: `diesel` (a typed query builder, sync by default), `sea-orm` (an ORM on top of `sqlx`). For event-sourced read models, plain SQL is the simplest fit.

```toml
[dependencies]
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "macros", "migrate", "uuid", "chrono",
] }
```

Add `"tls-rustls"` when your database requires TLS. Local Docker Compose does not.

## The pool

```rust
use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await
}
```

- A `PgPool` is a handle to shared connections. Cloning it is cheap (`Arc` inside). Put it in your app state.
- `max_connections` bounds load on Postgres. Total connections across all replicas must stay below the server's `max_connections` (100 by default).
- `acquire_timeout` turns pool exhaustion into a fast error instead of a hung request. Map it to 503.
- `connect` fails at startup if the database is unreachable. That is what you want: fail fast. Use `connect_lazy` only if the service can run without the database.

## Reading with `query_as`

```rust
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, FromRow)]
pub struct HistoryRow {
    pub session_id: Uuid,
    pub athlete_id: Uuid,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: String,
    pub set_count: i32,
    pub volume_grams: i64,
}

pub async fn history(
    pool: &PgPool,
    athlete_id: Uuid,
    limit: i64,
) -> Result<Vec<HistoryRow>, sqlx::Error> {
    sqlx::query_as::<_, HistoryRow>(
        "SELECT session_id, athlete_id, started_at, ended_at, status, set_count, volume_grams
         FROM session_history
         WHERE athlete_id = $1
         ORDER BY started_at DESC
         LIMIT $2",
    )
    .bind(athlete_id)
    .bind(limit)
    .fetch_all(pool)
    .await
}

pub async fn find_session(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<HistoryRow>, sqlx::Error> {
    sqlx::query_as::<_, HistoryRow>(
        "SELECT session_id, athlete_id, started_at, ended_at, status, set_count, volume_grams
         FROM session_history WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await
}
```

- `$1`, `$2` are Postgres placeholders. `.bind` supplies values in order. Never format values into the SQL string: that is SQL injection.
- `#[derive(FromRow)]` maps columns to fields by name. Nullable columns must be `Option<T>`.
- `fetch_all` → `Vec<T>`. `fetch_optional` → `Option<T>`. `fetch_one` → `T`, and **errors** with `RowNotFound` when there is no row. Use `fetch_optional` when "missing" is a normal outcome, such as a 404.

The tables are the ones sketched in `capstone/docs/read-models.md`. Volume is stored as integer grams in a `BIGINT`; the API converts to kilograms only when it renders JSON.

These are runtime-checked queries: a wrong column name fails when the query runs, not when it compiles. Your integration tests catch that. The next section shows the compile-time alternative.

### Type mapping

| Postgres | Rust | Note |
|---|---|---|
| `UUID` | `uuid::Uuid` | feature `uuid` |
| `TIMESTAMPTZ` | `chrono::DateTime<Utc>` | feature `chrono`; always use `TIMESTAMPTZ`, never `TIMESTAMP` |
| `BIGINT` | `i64` | Postgres has no unsigned types |
| `INTEGER` | `i32` | |
| `SMALLINT` | `i16` | Liftlog reps, set numbers |
| `DOUBLE PRECISION` | `f64` | approximate; never for loads or money |
| `NUMERIC(p, s)` | `f64` after a cast in SQL (`e1rm_kg::float8`) | exact storage, such as Liftlog's `e1rm_kg` |
| `TEXT` | `String` | |
| `JSONB` | `sqlx::types::Json<T>` or `serde_json::Value` | feature `json` |

> **Pitfall:** KurrentDB positions are `u64`. Postgres `BIGINT` is `i64`. Convert with `i64::try_from(position)` and handle the error; never `as`. An `as` cast silently wraps a huge value into a negative number, and your checkpoint comparison breaks.

## Writing and upserting

```rust
use sqlx::PgPool;
use uuid::Uuid;

pub async fn add_volume(
    pool: &PgPool,
    athlete_id: Uuid,
    (iso_year, iso_week): (i32, i16),
    volume_grams: i64,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO weekly_volume (athlete_id, iso_year, iso_week, volume_grams, set_count)
         VALUES ($1, $2, $3, $4, 1)
         ON CONFLICT (athlete_id, iso_year, iso_week)
         DO UPDATE SET volume_grams = weekly_volume.volume_grams + EXCLUDED.volume_grams,
                       set_count = weekly_volume.set_count + 1",
    )
    .bind(athlete_id)
    .bind(iso_year)
    .bind(iso_week)
    .bind(volume_grams)
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}
```

`INSERT ... ON CONFLICT DO UPDATE` is an **upsert**. Read models use it constantly: the first event for a key inserts, later ones update. `EXCLUDED` refers to the row you tried to insert.

Look closely: this upsert *adds*. If the same event is applied twice, the volume doubles. The SQL is not idempotent on its own. Lesson 07 makes it safe with a checkpoint in the same transaction.

## Transactions

```rust
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn complete_session(
    pool: &PgPool,
    session_id: Uuid,
    ended_at: DateTime<Utc>,
    position: i64,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    sqlx::query(
        "UPDATE session_history SET status = 'completed', ended_at = $2 WHERE session_id = $1",
    )
    .bind(session_id)
    .bind(ended_at)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE projection_checkpoints SET commit_position = $2 WHERE projection_name = $1",
    )
    .bind("workout_history")
        .bind(position)
        .execute(&mut *tx)
        .await?;

    tx.commit().await
}
```

- `ended_at` comes from the event, not from `now()`. A projection that reads the clock gives a different answer on every rebuild.
- `pool.begin()` takes a connection from the pool and starts a transaction.
- `&mut *tx` passes the transaction as the executor. (`*tx` derefs to the connection; `&mut` borrows it.) Every query inside uses the same connection.
- `tx.commit().await` commits. If you return early with `?`, the `Transaction` is **dropped**, and dropping rolls back. RAII from week 3, applied to a database.

> **Pitfall:** A transaction holds a pooled connection until it ends. Do not `await` slow, unrelated work (HTTP calls, sleeps, KurrentDB reads) inside one. Ten slow transactions exhaust a pool of ten, and every other request waits for `acquire_timeout`.

## Migrations

Install the CLI once: `cargo install sqlx-cli --no-default-features --features rustls,postgres`.

```bash
export DATABASE_URL=postgres://liftlog:liftlog@localhost:5432/liftlog
sqlx migrate add -r create_read_models   # creates ...up.sql and ...down.sql
sqlx migrate run                          # applies pending migrations
sqlx migrate revert                       # runs the last down.sql
```

A migration is a plain SQL file named `<version>_<description>.sql` (or `.up.sql` / `.down.sql` with `-r`):

```sql
-- migrations/20261201120000_create_checkpoints.up.sql
CREATE TABLE projection_checkpoints (
    projection_name   TEXT PRIMARY KEY,
    commit_position   BIGINT NOT NULL,
    prepare_position  BIGINT NOT NULL,
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

Embed and run migrations at startup:

```rust
use sqlx::PgPool;

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}
```

`migrate!` reads the folder at **compile time** (relative to the crate's `Cargo.toml`) and embeds the SQL in the binary. `run` applies what is missing and records each version and checksum in the `_sqlx_migrations` table. It takes an advisory lock, so two replicas starting together do not race.

Rules that keep migrations safe:

- **Never edit an applied migration.** The checksum changes and `run` refuses to start. Add a new migration instead.
- **Make changes backward compatible.** During a rolling deploy, old and new code run against the same schema. Add a nullable column first; backfill; make it required in a later release.
- **Read models are disposable.** A read model can always be rebuilt from events. For big changes, create a new table (`weekly_volume_v2`), project into it from position zero, switch reads, drop the old one. This is the event-sourcing superpower.

## Compile-time checked queries and offline mode

The macro versions check SQL against a real schema while compiling:

```rust,ignore
// Needs DATABASE_URL at compile time, or prepared offline data.
let row = sqlx::query_as!(
    HistoryRow,
    r#"SELECT session_id, athlete_id, started_at, ended_at, status,
              set_count, volume_grams
       FROM session_history WHERE session_id = $1"#,
    session_id
)
.fetch_optional(&pool)
.await?;
```

This block is marked `ignore` because it cannot compile without a database. How it works:

1. At compile time, the macro reads `DATABASE_URL`, connects, and asks Postgres to **prepare** the statement. Postgres reports parameter types, column types, and nullability.
2. The macro generates code that only compiles if your Rust types match.
3. Wrong column, wrong type, or a non-`Option` field for a nullable column: compile error.

Builds without a database (CI, a teammate's laptop, Docker image builds) use **offline mode**:

```bash
cargo sqlx prepare --workspace   # writes query metadata to .sqlx/
git add .sqlx                    # commit it
```

When `DATABASE_URL` is unset, or `SQLX_OFFLINE=true`, the macros read `.sqlx/` instead of connecting. CI runs `cargo sqlx prepare --workspace --check` to fail the build if `.sqlx/` is stale.

Nullability inference is good but not perfect, especially for expressions and outer joins. Override it in the column alias: `AS "total!"` forces non-null, `AS "ended_at?"` forces `Option`.

Which to use? The macros catch mistakes earlier; they also add a database to your build. The course uses runtime `query_as` in examples (they compile anywhere) and recommends the macros in the capstone once your schema settles. Either way, integration tests run every query against real Postgres.

## Testing with `#[sqlx::test]`

`#[sqlx::test]` creates a fresh, empty database for each test, runs your migrations, and passes in a pool:

```rust,ignore
#[sqlx::test(migrations = "./migrations")]
async fn upsert_adds_volume(pool: PgPool) -> sqlx::Result<()> {
    let athlete = uuid::Uuid::now_v7();
    add_volume(&pool, athlete, (2026, 14), 500_000).await?;
    add_volume(&pool, athlete, (2026, 14), 300_000).await?;
    // assert the row holds volume_grams = 800_000 and set_count = 2
    Ok(())
}
```

It needs `DATABASE_URL` pointing at a server where the user may create databases. The Liftlog Compose Postgres works. Lesson 10 covers test strategy in full.

**Key points**

- `sqlx` runs real SQL asynchronously and maps rows with `FromRow`; it is not an ORM.
- Size the pool deliberately and set `acquire_timeout`; a `PgPool` is cheap to clone.
- Use `fetch_optional` for "may be missing", `bind` for every value, and `try_from` for `u64` ↔ `i64`.
- A dropped `Transaction` rolls back; pass `&mut *tx` as the executor; keep transactions short.
- Migrations are append-only and embedded with `migrate!`; read-model tables can be rebuilt from events.
- `query!` checks SQL at compile time; `cargo sqlx prepare` plus committed `.sqlx/` makes it work offline.
