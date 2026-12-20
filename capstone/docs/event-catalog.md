# Liftlog Event Catalog

## What you will learn

- Every event in Liftlog: its type string, stream, fields, and when it is emitted.
- The JSON shape of event data and metadata.
- The rules for event names, ids, units, and time.
- How event versions work (used in M6).

## Rules for all events

1. **The event type string is stable.** It is the PascalCase name in this file, for example `SetLogged`. You never rename it. Rename the Rust variant if you must, but keep the string.
2. **Events are facts in the past tense.** `PlanPublished`, not `PublishPlan`.
3. **Payload fields are `snake_case` JSON.** Rust field names already are. Value enums such as `ExerciseCategory` serialize as lowercase strings: put `#[serde(rename_all = "snake_case")]` on them. Never put it on an event enum: it would rename the variants, and so the type strings.
4. **Every payload carries its aggregate id.** For example, `session_id`. Projections on `$all` then do not need to parse stream names.
5. **Ids are UUIDs.** Use UUID v7 for new ids. They sort by time.
6. **Load is an integer in grams.** Field name `load_grams`, Rust type `u32` inside a `Load` newtype. Floats in events cause rounding bugs and break `Eq`. Convert to kg only for display.
7. **Times are UTC, RFC 3339.** Rust type `chrono::DateTime<Utc>`. The command carries the time. `decide` never reads a clock.
8. **Content type is `application/json`** for both data and metadata.

## Metadata schema

Every event has the same metadata. It is stored next to the payload, not inside it.

| JSON key | Type | Meaning |
|---|---|---|
| `$correlationId` | UUID | The id of the original request. All events caused by one user action share it. |
| `$causationId` | UUID | The id of the command (or event) that directly caused this event. |
| `actor` | string | Who caused it. `athlete:<uuid>` or `system:<component>`, for example `system:cli`. |
| `schema_version` | integer | Version of this event type's payload. Starts at `1`. |
| `occurred_at` | RFC 3339 string | When the command was handled. |

Example:

```json
{
  "$correlationId": "01933b6e-8f5a-7c1e-9a51-2f1d3c4b5a60",
  "$causationId": "01933b6e-8f5a-7c1e-9a51-2f1d3c4b5a61",
  "actor": "athlete:01933b6e-0000-7000-8000-000000000001",
  "schema_version": 1,
  "occurred_at": "2026-03-02T07:15:00Z"
}
```

The two id keys use KurrentDB's own convention: `$correlationId` and `$causationId`. With these exact names, the server's `$by_correlation_id` system projection can link every event of one user action into a single stream. The other keys are plain `snake_case`.

In Rust, keep the struct fields `snake_case` and rename them for JSON:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMetadata {
    #[serde(rename = "$correlationId")]
    pub correlation_id: Uuid,
    #[serde(rename = "$causationId")]
    pub causation_id: Uuid,
    pub actor: String,
    pub schema_version: u32,
    pub occurred_at: DateTime<Utc>,
}
```

For the first command in a request, the causation id is the command id. The correlation id comes from the `X-Correlation-Id` header, or is the command id when there is no header.

The KurrentDB **event id** is separate from these fields. Generate a new UUID for each event. When you retry the *same* append after a network error, reuse the same event ids. KurrentDB then treats the retry as a duplicate.

## Shared value types

| Type | JSON | Rules |
|---|---|---|
| `ExerciseCategory` | `"squat"`, `"hinge"`, `"push"`, `"pull"`, `"lunge"`, `"carry"`, `"core"`, `"conditioning"` | enum |
| `Equipment` | `"barbell"`, `"dumbbell"`, `"kettlebell"`, `"machine"`, `"cable"`, `"bodyweight"`, `"band"`, `"other"` | enum |
| `MuscleGroup` | `"chest"`, `"back"`, `"shoulders"`, `"biceps"`, `"triceps"`, `"forearms"`, `"quads"`, `"hamstrings"`, `"glutes"`, `"calves"`, `"core"` | enum |
| `PlannedTarget` | `{ "sets": u8, "reps": u16, "load_grams": u32 \| null, "rest_seconds": u16 }` | sets 1–20, reps 1–100, load ≤ 1,000,000, rest ≤ 600 |
| `Rpe` | `u8` or `null` | 1–10 |

## Planning context

### ExerciseCreated

- **Stream:** `exercise-<uuid>`
- **Emitted when:** `CreateExercise` succeeds on an empty stream.
- **Invariants:** name 1–80 chars after trim; at least one muscle group; no duplicate muscle groups.

| Field | Type |
|---|---|
| `exercise_id` | UUID |
| `name` | string |
| `category` | `ExerciseCategory` |
| `equipment` | `Equipment` |
| `primary_muscles` | array of `MuscleGroup` |

```json
{
  "exercise_id": "01933b6e-1111-7000-8000-000000000001",
  "name": "Back Squat",
  "category": "squat",
  "equipment": "barbell",
  "primary_muscles": ["quads", "glutes"]
}
```

### ExerciseRenamed

- **Stream:** `exercise-<uuid>`
- **Emitted when:** `RenameExercise` gives a new, different name to an active exercise.
- **Invariants:** name 1–80 chars after trim; exercise not retired.

| Field | Type |
|---|---|
| `exercise_id` | UUID |
| `name` | string (the new name) |

### ExerciseRetired

- **Stream:** `exercise-<uuid>`
- **Emitted when:** `RetireExercise` on an active exercise.
- **Invariants:** none beyond "exists". Retiring twice emits nothing.

| Field | Type |
|---|---|
| `exercise_id` | UUID |
| `reason` | string or null |

### PlanDrafted

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `DraftPlan` succeeds on an empty stream.
- **Invariants:** name 1–100 chars after trim.

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `name` | string |
| `description` | string or null |
| `author_id` | UUID (an athlete) |
| `drafted_at` | timestamp |

### PlannedExerciseAdded

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `AddPlannedExercise` on a draft plan. The entry goes to the end of the list.
- **Invariants:** plan is `Draft`; fewer than 30 entries before the add; target in range; `planned_exercise_id` not already used.

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `planned_exercise_id` | UUID |
| `exercise_id` | UUID |
| `exercise_name` | string (a copy, taken when added) |
| `target` | `PlannedTarget` |

```json
{
  "plan_id": "01933b6e-2222-7000-8000-000000000001",
  "planned_exercise_id": "01933b6e-2222-7000-8000-0000000000a1",
  "exercise_id": "01933b6e-1111-7000-8000-000000000001",
  "exercise_name": "Back Squat",
  "target": { "sets": 5, "reps": 5, "load_grams": 100000, "rest_seconds": 180 }
}
```

`exercise_name` is a copy so the plan reads well even if the exercise is renamed later. This is deliberate denormalization.

### PlannedExerciseRemoved

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `RemovePlannedExercise` on a draft plan.
- **Invariants:** plan is `Draft`; the `planned_exercise_id` exists.

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `planned_exercise_id` | UUID |

### PlannedExercisesReordered

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `ReorderPlannedExercises` on a draft plan with a new order.
- **Invariants:** plan is `Draft`; `order` is a permutation of current ids. The same order as now emits nothing.

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `order` | array of UUID (all `planned_exercise_id`s, new order) |

### PlanPublished

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `PublishPlan` on a draft with at least one entry.
- **Invariants:** plan is `Draft`; at least one planned exercise.

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `published_at` | timestamp |

### PlanArchived

- **Stream:** `workoutplan-<uuid>`
- **Emitted when:** `ArchivePlan` on a draft or published plan.
- **Invariants:** plan is not already archived (if it is, nothing is emitted).

| Field | Type |
|---|---|
| `plan_id` | UUID |
| `archived_at` | timestamp |
| `reason` | string or null |

## Training context

### SessionStarted

- **Stream:** `session-<uuid>`
- **Emitted when:** `StartSession` on an empty stream.
- **Invariants:** stream is empty. The application layer checks that `plan_id`, if present, points to a published plan.

| Field | Type |
|---|---|
| `session_id` | UUID |
| `athlete_id` | UUID |
| `plan_id` | UUID or null (null = ad hoc) |
| `started_at` | timestamp |

### SetLogged

- **Stream:** `session-<uuid>`
- **Emitted when:** `LogSet` on a started session.
- **Invariants:** session is `Started`; reps 1–100; load ≤ 1,000,000 g; RPE 1–10 if present; `set_id` is new; fewer than 200 sets before this one.

| Field | Type |
|---|---|
| `session_id` | UUID |
| `set_id` | UUID |
| `exercise_id` | UUID |
| `set_number` | u16 (per exercise in this session, from 1; assigned by `decide`) |
| `reps` | u16 |
| `load_grams` | u32 |
| `rpe` | u8 or null |
| `logged_at` | timestamp |

```json
{
  "session_id": "01933b6e-3333-7000-8000-000000000001",
  "set_id": "01933b6e-3333-7000-8000-0000000000b1",
  "exercise_id": "01933b6e-1111-7000-8000-000000000001",
  "set_number": 1,
  "reps": 5,
  "load_grams": 100000,
  "rpe": 8,
  "logged_at": "2026-03-02T07:20:00Z"
}
```

### SetCorrected

- **Stream:** `session-<uuid>`
- **Emitted when:** `CorrectSet` changes at least one of reps, load, or RPE.
- **Invariants:** session is `Started` or `Completed`; `set_id` exists; new values in range. No change emits nothing.

| Field | Type |
|---|---|
| `session_id` | UUID |
| `set_id` | UUID |
| `exercise_id` | UUID (copied from the original set) |
| `reps` | u16 (new value) |
| `load_grams` | u32 (new value) |
| `rpe` | u8 or null (new value) |
| `corrected_at` | timestamp |

The event holds the full new values, not a diff. Consumers replace the old values.

### SessionCompleted

- **Stream:** `session-<uuid>`
- **Emitted when:** `CompleteSession` on a started session with at least one set.
- **Invariants:** session is `Started`; at least one set.

| Field | Type |
|---|---|
| `session_id` | UUID |
| `completed_at` | timestamp |
| `notes` | string or null |

### SessionAbandoned

- **Stream:** `session-<uuid>`
- **Emitted when:** `AbandonSession` on a started session.
- **Invariants:** session is `Started`.

| Field | Type |
|---|---|
| `session_id` | UUID |
| `abandoned_at` | timestamp |
| `reason` | string or null |

## Summary table

| Event type | Stream | Context |
|---|---|---|
| `ExerciseCreated` | `exercise-<uuid>` | Planning |
| `ExerciseRenamed` | `exercise-<uuid>` | Planning |
| `ExerciseRetired` | `exercise-<uuid>` | Planning |
| `PlanDrafted` | `workoutplan-<uuid>` | Planning |
| `PlannedExerciseAdded` | `workoutplan-<uuid>` | Planning |
| `PlannedExerciseRemoved` | `workoutplan-<uuid>` | Planning |
| `PlannedExercisesReordered` | `workoutplan-<uuid>` | Planning |
| `PlanPublished` | `workoutplan-<uuid>` | Planning |
| `PlanArchived` | `workoutplan-<uuid>` | Planning |
| `SessionStarted` | `session-<uuid>` | Training |
| `SetLogged` | `session-<uuid>` | Training |
| `SetCorrected` | `session-<uuid>` | Training |
| `SessionCompleted` | `session-<uuid>` | Training |
| `SessionAbandoned` | `session-<uuid>` | Training |

## Event versions (M6)

Every event starts at `schema_version: 1`. In M6 you change one event and write an upcaster.

The planned change is **`SetLogged` v2**. It adds a `kind` field:

| Field | Type |
|---|---|
| `kind` | `"warmup"`, `"working"`, `"drop"`, or `"failure"` |

Old v1 events have no `kind`. The upcaster reads v1 JSON and adds `"kind": "working"`. The domain code only ever sees v2. The personal records projection then ignores warm-up sets.

Rules for change:

- Adding an optional field, or a field with a safe default, is a new version plus an upcaster.
- Changing a field's meaning is a new event type. Never reuse a name with new meaning.
- Never rewrite old events in the store.

## Key points

- The type string is part of the contract. It never changes.
- Payloads carry the aggregate id, integer grams, and UTC times.
- Metadata JSON keys: `$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at`.
- A command that changes nothing emits no event.
- Versions change through upcasters, never by editing stored events.
