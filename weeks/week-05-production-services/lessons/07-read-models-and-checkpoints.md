# Lesson 07 — Read models, checkpoints, and idempotent projections

**What you will learn**

- How the CQRS read side is built: subscription → projection → read-model tables.
- Why subscriptions deliver events at least once, and what that does to naive projections.
- How to make projections idempotent by committing the checkpoint in the same transaction as the read model.
- How a guarded checkpoint update also fences off a second, concurrent worker.
- How to handle poison events, rebuilds, and batching.

## The read side

In week 4 you fed in-memory projections from a catch-up subscription. This week the read models move to Postgres, so they survive restarts and can be queried with SQL.

```text
            write side                              read side
  HTTP POST ─► decide ─► KurrentDB ──subscription──► projection ──► Postgres tables ◄── HTTP GET
                          (events)     (at-least-once)   (apply)      (read models)
```

A **read model** is a table shaped for one query. It is denormalized on purpose: `weekly_volume` stores the sum, so the query is a primary-key lookup. A **projection** is the code that keeps it up to date by applying events in order.

Read models are **disposable**. The events are the source of truth. You can drop a read model and rebuild it from position zero at any time.

## At-least-once delivery

A projection loop does two things per event: apply it, and remember how far it got (the **checkpoint**). A crash can happen between any two steps.

```text
1. receive event at position 120
2. UPDATE weekly_volume ...          ← applied
3. -- crash --
4. UPDATE checkpoint = 120           ← never happened
```

On restart, the projection resumes from its last checkpoint, say 110, and receives event 120 **again**. Network reconnects cause the same effect. No subscription can promise exactly-once delivery across a crash; `fundamentals.md` explains why. What you can build is **effectively-once processing**: each event changes the read model once, however often it is delivered.

If step 2 is `volume = volume + 500`, a redelivery doubles the volume. The bug is silent and permanent.

## Three ways to be idempotent

1. **Naturally idempotent writes.** `UPDATE session_history SET status = 'completed' WHERE session_id = $1` gives the same result twice. Upserts that write absolute values (`SET name = $2`) are idempotent too. Increments (`+ $3`) are not.
2. **Checkpoint in the same transaction.** Store the checkpoint in the read-model database, and update it in the **same transaction** as the read model. Either both change or neither does. On redelivery, the event's position is `<=` the stored checkpoint, so you skip it.
3. **Processed-event table.** Insert each event id into a `processed_events` table with a unique key, in the same transaction. A duplicate insert fails, and you skip. Useful when events arrive from several sources with no shared ordering.

Liftlog uses option 2 for every projection. It is cheap (one row per projection), works for increments, and gives you the "where are we" number you need for read-your-writes (lesson 08).

> **Pitfall:** Storing the checkpoint somewhere else (a file, Redis, a KurrentDB stream) brings back the gap. Two systems cannot commit atomically without a distributed transaction. Keep the checkpoint next to the data it describes.

## The checkpoint table

```sql
CREATE TABLE projection_checkpoints (
    projection_name   TEXT PRIMARY KEY,
    commit_position   BIGINT NOT NULL,
    prepare_position  BIGINT NOT NULL,
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

One row per projection: `workout_history`, `personal_records`, `weekly_volume`, `plan_catalog`. Each projection has its own checkpoint, so you can rebuild one without touching the others.

KurrentDB identifies a position in `$all` by two numbers, commit and prepare (`kurrentdb::Position`). Store both; you need both to resume a subscription.

## Applying one event, transactionally

```rust
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Checkpoint {
    pub commit: u64,
    pub prepare: u64,
}

pub enum TrainingEvent {
    SetLogged {
        athlete_id: Uuid,
        iso_year: i32,
        iso_week: i16,
        reps: u16,
        load_grams: u32,
    },
    SessionCompleted {
        session_id: Uuid,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    AlreadyApplied,
}

fn to_i64(value: u64) -> Result<i64, sqlx::Error> {
    i64::try_from(value).map_err(|e| sqlx::Error::Encode(Box::new(e)))
}

/// Move the checkpoint forward. Returns `false` if `pos` is not newer than
/// the stored checkpoint, which means the event was already applied.
async fn advance_checkpoint(
    conn: &mut PgConnection,
    projection: &str,
    pos: Checkpoint,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO projection_checkpoints (projection_name, commit_position, prepare_position)
         VALUES ($1, $2, $3)
         ON CONFLICT (projection_name) DO UPDATE
            SET commit_position = EXCLUDED.commit_position,
                prepare_position = EXCLUDED.prepare_position,
                updated_at = now()
            WHERE (projection_checkpoints.commit_position, projection_checkpoints.prepare_position)
                < (EXCLUDED.commit_position, EXCLUDED.prepare_position)",
    )
    .bind(projection)
    .bind(to_i64(pos.commit)?)
    .bind(to_i64(pos.prepare)?)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

async fn apply(conn: &mut PgConnection, event: &TrainingEvent) -> Result<(), sqlx::Error> {
    match event {
        TrainingEvent::SetLogged {
            athlete_id,
            iso_year,
            iso_week,
            reps,
            load_grams,
        } => {
            // Integer grams: exact, and `u16 × u32` always fits in `i64`.
            let volume_grams = i64::from(*reps) * i64::from(*load_grams);
            sqlx::query(
                "INSERT INTO weekly_volume (athlete_id, iso_year, iso_week, volume_grams, set_count)
                 VALUES ($1, $2, $3, $4, 1)
                 ON CONFLICT (athlete_id, iso_year, iso_week) DO UPDATE
                    SET volume_grams = weekly_volume.volume_grams + EXCLUDED.volume_grams,
                        set_count = weekly_volume.set_count + 1",
            )
            .bind(athlete_id)
            .bind(iso_year)
            .bind(iso_week)
            .bind(volume_grams)
            .execute(&mut *conn)
            .await?;
        }
        TrainingEvent::SessionCompleted { .. } => {} // not relevant to this read model
    }
    Ok(())
}

pub async fn handle(
    pool: &PgPool,
    projection: &str,
    pos: Checkpoint,
    event: &TrainingEvent,
) -> Result<Outcome, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if !advance_checkpoint(&mut tx, projection, pos).await? {
        return Ok(Outcome::AlreadyApplied); // `tx` dropped: rolled back, nothing changed
    }
    apply(&mut tx, event).await?;
    tx.commit().await?;
    Ok(Outcome::Applied)
}
```

Walk through it:

- **The guard is in SQL.** The `WHERE (...) < (...)` clause on the upsert only updates when the new position is newer. Postgres compares row values left to right, exactly like `Ord` on the `Checkpoint` struct. `rows_affected() == 0` means "already applied".
- **Checkpoint first, then apply.** The checkpoint upsert takes a row lock on that projection's row. A second worker running the same projection blocks on that lock, then sees the newer checkpoint and skips. The guard doubles as a **fence** against two instances during a deploy.
- **One transaction.** If `apply` fails, `?` returns early, the transaction drops, and the checkpoint does not move. The event will be retried.
- `&mut tx` coerces to `&mut PgConnection` because `Transaction` derefs to the connection.

## Resuming the subscription

At startup, read the checkpoint and subscribe from it:

```text
SELECT commit_position, prepare_position FROM projection_checkpoints WHERE projection_name = $1
  None             → SubscribeToAllOptions::default().position(StreamPosition::Start)
  Some((c, p))     → ....position(StreamPosition::Position(Position { commit: c, prepare: p }))
```

Whether the event *at* the stored position is delivered again depends on the client's semantics. With the guard you do not care: a duplicate is skipped.

Filter the subscription to the streams your projections need, with `SubscriptionFilter::on_stream_name()` and `add_prefix("session-")` and friends. That excludes system events (`$`-prefixed streams) too.

## Batching

One transaction per event is simple and correct. It costs one round trip per event. When a projection replays a million events, batch:

1. Collect up to N events, or wait at most T milliseconds.
2. Begin a transaction. Advance the checkpoint to the **last** position of the batch with the same guard. Apply events whose position is newer than the old checkpoint.
3. Commit.

You trade latency (up to T) for throughput. During a rebuild, use large batches. When caught up, small ones. The exercise `ProjectionDb::apply_batch` is this algorithm with the database replaced by a clone-and-swap.

## When an event cannot be applied

Some failures are temporary: the database restarts, a deadlock is detected. Retry those with backoff (`fundamentals.md`).

Some are permanent: the event cannot be deserialized, or violates a constraint because of a bug. This is a **poison event**. Retrying forever stalls the projection; skipping silently corrupts the read model.

The production answer:

1. Retry a few times with backoff.
2. Then **stop** that projection, log the position and error at `error` level, and expose it in health and metrics.
3. Fix the code, deploy, and the projection resumes from its checkpoint.

Other projections keep running. That is another reason for one checkpoint per projection.

> **Idiom:** Make "projection lag" a metric: the latest position in KurrentDB minus the projection's checkpoint. Alert when it grows. A stalled projection is invisible otherwise; the API keeps serving stale data with a 200.

## Rebuilding a read model

Because the events are the truth, a rebuild is a delete and a replay:

```sql
BEGIN;
TRUNCATE weekly_volume;
DELETE FROM projection_checkpoints WHERE projection_name = 'weekly_volume';
COMMIT;
```

Restart the projection; it starts from the beginning. For zero downtime, project into a new table (`weekly_volume_v2`) with its own checkpoint name while the old one serves reads. Switch when it catches up.

## Ordering and parallelism

KurrentDB guarantees order within a stream, and `$all` gives a single global order. A single projection worker reading `$all` sees every event in order. That is the simplest correct design, and it handles thousands of events per second.

If one worker is not enough, partition: run N workers, each handling the events whose aggregate id hashes to its partition, each with its own checkpoint. Events for one session always go to one worker, so per-aggregate order holds. You lose global order across partitions, so read models must not depend on it.

## Exercises

`exercises/src/projections.rs` — Epley e1RM, personal records with corrections, weekly volume in integer grams (abandoned sessions still count), `Checkpointed::handle` (skip redeliveries), and `ProjectionDb::apply_batch` (all-or-nothing batches).

**Key points**

- Subscriptions deliver at least once; projections must turn that into effectively-once.
- Commit the checkpoint in the same transaction as the read-model change; store it in the same database.
- A guarded checkpoint upsert (`WHERE old < new`) detects duplicates and fences concurrent workers.
- Increments are not idempotent on their own; absolute writes are.
- Retry transient failures; stop and alert on poison events instead of skipping them.
- Read models are disposable: rebuild by deleting the checkpoint and replaying.
