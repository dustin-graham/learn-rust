# Liftlog Read Models

## What you will learn

- The five read models Liftlog builds from events.
- Which events each read model consumes and what it does with them.
- The formulas for e1RM (Epley) and weekly volume.
- Postgres table sketches for M5.
- How corrections and replays stay correct.

## The idea

The write side stores events. It is good at "is this command allowed?". It is bad at "show me my best squat". Read models answer queries. Each one is a projection: a function that folds events into a shape built for one query.

You build read models three times:

| Milestone | Where the read model lives | How events arrive |
|---|---|---|
| M3 | `HashMap`s in memory | Read all events from the in-memory store |
| M4 | In memory, async | KurrentDB catch-up subscription |
| M5 | Postgres tables via `sqlx` | Catch-up subscription with a stored checkpoint |

Keep the projection logic the same across all three. Only the storage changes.

## Units and formulas

Events store load in grams (`u32`). Read models may store grams as `BIGINT` or kilograms as `NUMERIC(8,2)`. Pick one per column and say so in the column name.

### Estimated one-rep max (Epley)

```text
reps == 1:  e1rm = load
reps >= 2:  e1rm = load × (1 + reps / 30)
```

- Use floating point division: `reps as f64 / 30.0`.
- Example: 100 kg × 5 reps → `100 × (1 + 5/30)` = **116.67 kg**.
- Example: 100 kg × 1 rep → **100 kg**. A single is an actual one-rep max, not an estimate. The raw formula would say 103.33 kg, which overstates a lift you just did.
- Reps 0 or load 0 (bodyweight) → no e1RM. The set is ignored for PRs. It never sets a record.
- Round to 2 decimals only when you store or display. Compare unrounded values.

Put this in one pure function in the domain or application crate, for example `fn e1rm_grams(load_grams: u32, reps: u16) -> Option<f64>`. Every milestone calls the same function.

### Volume

```text
volume = Σ (reps × load) over all logged sets
```

Each `SetLogged` is one set. Compute in integer grams: `reps as u64 × load_grams as u64`. Convert to kg only for display. So for 5 sets of 5 at 100 kg (100,000 g), volume = 5 × 5 × 100,000 = 2,500,000 g, shown as 2,500 kg. This equals "sets × reps × load" when all sets match.

Weekly volume groups sets by the **ISO week** of `logged_at` in UTC. Use `chrono`'s `iso_week()`. ISO weeks start on Monday. Week 1 is the week with the year's first Thursday.

### Which sets count

Sets from abandoned sessions **count** in every read model: history, PRs, and volume. The lift physically happened. Abandoning a session only means the athlete stopped early. From M6 on, PRs ignore `kind = "warmup"` sets.

## 1. Exercise catalog

Answers: "Which exercises exist? Is this one active?" The application layer also uses it to check cross-aggregate rules.

| Event | Effect |
|---|---|
| `ExerciseCreated` | Insert row |
| `ExerciseRenamed` | Update `name` |
| `ExerciseRetired` | Set `retired = true` |

```sql
CREATE TABLE exercise_catalog (
    exercise_id     UUID PRIMARY KEY,
    name            TEXT NOT NULL,
    category        TEXT NOT NULL,
    equipment       TEXT NOT NULL,
    primary_muscles TEXT[] NOT NULL,
    retired         BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX exercise_catalog_name ON exercise_catalog (lower(name));
```

## 2. Plan catalog

Answers: "Which plans can I start? What is in this plan?"

| Event | Effect |
|---|---|
| `PlanDrafted` | Insert plan with status `draft` |
| `PlannedExerciseAdded` | Insert entry at position `max + 1` |
| `PlannedExerciseRemoved` | Delete entry, close the gap in positions |
| `PlannedExercisesReordered` | Rewrite all positions from `order` |
| `PlanPublished` | Set status `published`, `published_at` |
| `PlanArchived` | Set status `archived`, `archived_at` |
| `ExerciseRenamed` | Optional: update `current_exercise_name` on entries |

```sql
CREATE TABLE plan_catalog (
    plan_id        UUID PRIMARY KEY,
    name           TEXT NOT NULL,
    description    TEXT,
    author_id      UUID NOT NULL,
    status         TEXT NOT NULL CHECK (status IN ('draft', 'published', 'archived')),
    exercise_count INT  NOT NULL DEFAULT 0,
    drafted_at     TIMESTAMPTZ NOT NULL,
    published_at   TIMESTAMPTZ,
    archived_at    TIMESTAMPTZ
);

CREATE TABLE plan_entries (
    plan_id             UUID NOT NULL REFERENCES plan_catalog (plan_id),
    planned_exercise_id UUID NOT NULL,
    position            INT  NOT NULL,
    exercise_id         UUID NOT NULL,
    exercise_name       TEXT NOT NULL,
    target_sets         SMALLINT NOT NULL,
    target_reps         SMALLINT NOT NULL,
    target_load_grams   INT,
    rest_seconds        SMALLINT NOT NULL,
    PRIMARY KEY (plan_id, planned_exercise_id)
);
```

> **Pitfall:** Do not add `UNIQUE (plan_id, position)`. A reorder updates many rows. Postgres checks a plain unique constraint row by row, so the update fails halfway. Use no constraint, or `DEFERRABLE INITIALLY DEFERRED`.

## 3. Workout history

Answers: "What sessions did this athlete do, and what sets were in each?"

| Event | Effect |
|---|---|
| `SessionStarted` | Insert session with status `started` |
| `SetLogged` | Insert set row; add to session `set_count` and `volume_grams` |
| `SetCorrected` | Update set row; adjust session `volume_grams` by new − old |
| `SessionCompleted` | Set status `completed`, `ended_at`, `notes` |
| `SessionAbandoned` | Set status `abandoned`, `ended_at` |

```sql
CREATE TABLE session_history (
    session_id   UUID PRIMARY KEY,
    athlete_id   UUID NOT NULL,
    plan_id      UUID,
    status       TEXT NOT NULL CHECK (status IN ('started', 'completed', 'abandoned')),
    started_at   TIMESTAMPTZ NOT NULL,
    ended_at     TIMESTAMPTZ,
    notes        TEXT,
    set_count    INT    NOT NULL DEFAULT 0,
    volume_grams BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX session_history_athlete ON session_history (athlete_id, started_at DESC);

CREATE TABLE session_sets (
    set_id      UUID PRIMARY KEY,
    session_id  UUID NOT NULL REFERENCES session_history (session_id),
    athlete_id  UUID NOT NULL,
    exercise_id UUID NOT NULL,
    set_number  SMALLINT NOT NULL,
    reps        SMALLINT NOT NULL,
    load_grams  INT NOT NULL,
    rpe         SMALLINT,
    logged_at   TIMESTAMPTZ NOT NULL
);
CREATE INDEX session_sets_athlete_exercise ON session_sets (athlete_id, exercise_id);
```

`SetLogged` has no `athlete_id`. The projection looks it up from `session_history`. The session row always exists first, because events in one stream arrive in order.

`volume_grams` is `reps × load_grams`. It can grow large, so use `BIGINT` (`i64`).

## 4. Personal records

Answers: "What is my best e1RM for each exercise?"

| Event | Effect |
|---|---|
| `SetLogged` | Compute e1RM. If it beats the stored record, replace it |
| `SetCorrected` | If the corrected set holds the record, recompute from all sets. Otherwise treat like `SetLogged` |
| `SessionStarted` | Needed only to know the athlete of the session |

```sql
CREATE TABLE personal_records (
    athlete_id  UUID NOT NULL,
    exercise_id UUID NOT NULL,
    e1rm_kg     NUMERIC(8, 2) NOT NULL,
    load_grams  INT NOT NULL,
    reps        SMALLINT NOT NULL,
    set_id      UUID NOT NULL,
    session_id  UUID NOT NULL,
    achieved_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (athlete_id, exercise_id)
);
```

A correction can make a set *worse*. Then the old record is wrong, and the new best may be another set. You cannot fix that from the record row alone. Recompute from `session_sets`:

```sql
SELECT set_id, session_id, reps, load_grams, logged_at,
       CASE WHEN reps = 1 THEN load_grams / 1000.0
            ELSE load_grams / 1000.0 * (1 + reps / 30.0)
       END AS e1rm_kg
FROM session_sets
WHERE athlete_id = $1 AND exercise_id = $2 AND load_grams > 0 AND reps > 0
ORDER BY e1rm_kg DESC, logged_at ASC
LIMIT 1;
```

In M3 and M4 the in-memory version keeps a `HashMap<SetId, SetRow>` for the same reason.

Ties: the earlier set keeps the record.

## 5. Weekly volume

Answers: "How much did I lift each week?"

| Event | Effect |
|---|---|
| `SetLogged` | Add `reps × load_grams` to the row for (athlete, ISO week). Add 1 to `set_count` |
| `SetCorrected` | Add `new − old` to the same week (the week of the original `logged_at`) |
| `SessionStarted` | Needed only to know the athlete |

```sql
CREATE TABLE weekly_volume (
    athlete_id   UUID NOT NULL,
    iso_year     INT NOT NULL,
    iso_week     SMALLINT NOT NULL,
    volume_grams BIGINT NOT NULL DEFAULT 0,
    set_count    INT NOT NULL DEFAULT 0,
    PRIMARY KEY (athlete_id, iso_year, iso_week)
);
```

Use `iso_year`, not the calendar year. 2026-12-31 is in ISO week 53 of 2026, and 2027-01-01 is too.

## Checkpoints and idempotency

Projections get events **at least once**. After a crash, some events arrive again. Two defences:

1. **Transactional checkpoint (M5).** Update the read model and the checkpoint in the same Postgres transaction. Either both commit or neither does.
2. **Idempotent handlers.** Insert with `ON CONFLICT DO NOTHING` where you can. Use deltas only inside the same transaction as the checkpoint.

```sql
CREATE TABLE projection_checkpoints (
    projection_name  TEXT PRIMARY KEY,
    commit_position  BIGINT NOT NULL,
    prepare_position BIGINT NOT NULL,
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

The checkpoint is the `$all` position of the last handled event. On start, subscribe to `$all` from that position. With no row, start from the beginning.

KurrentDB positions are unsigned 64-bit. Postgres has no unsigned type. Store them as `BIGINT` and convert with `i64::try_from`. Real positions fit.

## Rebuilding

A read model is disposable. To rebuild one: drop its tables, delete its checkpoint row, and restart. It replays from the first event. You can also run a new version beside the old one under a new projection name, then switch queries over.

## Key points

- e1RM = `load × (1 + reps / 30)` for 2+ reps, and `load` for 1 rep. Weekly volume = Σ `reps × load_grams` per ISO week, shown in kg.
- Sets from abandoned sessions count everywhere.
- Each read model lists the events it consumes. It ignores the rest.
- Corrections can lower a value. Keep set rows so you can recompute.
- Update the read model and its checkpoint in one transaction.
- Read models are disposable. Events are the source of truth.
