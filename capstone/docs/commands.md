# Liftlog Commands

## What you will learn

- Every command, the aggregate that handles it, and its fields.
- The preconditions `decide` checks.
- The events each command emits and the errors it returns.
- Which checks live in the application layer, not in `decide`.
- The suggested CLI (M3) and HTTP (M5) mapping.

## How to read this file

A command is a request in the imperative: `PublishPlan`. It may fail. An event is a fact: `PlanPublished`. It cannot fail.

Each aggregate has one function:

```rust
fn decide(state: &State, command: Command) -> Result<Vec<Event>, DomainError>
```

- `Ok(events)` with one or more events: the command changed something.
- `Ok(vec![])`: the goal is already true. Nothing to do. This is **not** an error.
- `Err(e)`: the command breaks a rule.

Every command carries the time it needs (for example `at: DateTime<Utc>`). `decide` never reads a clock. Ids for new things (`set_id`, `planned_exercise_id`) also come in the command. `decide` stays pure and deterministic.

Error names below are suggestions. Use one error enum per aggregate, built with `thiserror` from M2.

## Exercise commands

Stream `exercise-<uuid>`. Error enum `ExerciseError`.

### CreateExercise

Fields: `exercise_id`, `name`, `category`, `equipment`, `primary_muscles`.

| Precondition | Error if broken |
|---|---|
| Stream is empty | `AlreadyExists` |
| Name trimmed is 1–80 chars | `InvalidName` |
| At least one muscle group | `NoMuscleGroups` |
| No duplicate muscle groups | `DuplicateMuscleGroup` |

Emits: `ExerciseCreated`.
Application layer: warn or reject when the name is already in the exercise catalog read model.

### RenameExercise

Fields: `exercise_id`, `name`.

| Precondition | Error if broken |
|---|---|
| Exercise exists | `NotFound` |
| Exercise not retired | `Retired` |
| Name trimmed is 1–80 chars | `InvalidName` |

Emits: `ExerciseRenamed`. Same name as now: no events.

### RetireExercise

Fields: `exercise_id`, `reason` (optional).

| Precondition | Error if broken |
|---|---|
| Exercise exists | `NotFound` |

Emits: `ExerciseRetired`. Already retired: no events.

## WorkoutPlan commands

Stream `workoutplan-<uuid>`. Error enum `PlanError`.

### DraftPlan

Fields: `plan_id`, `name`, `description` (optional), `author_id`, `at`.

| Precondition | Error if broken |
|---|---|
| Stream is empty | `AlreadyExists` |
| Name trimmed is 1–100 chars | `InvalidName` |

Emits: `PlanDrafted`.

### AddPlannedExercise

Fields: `plan_id`, `planned_exercise_id`, `exercise_id`, `exercise_name`, `target`.

| Precondition | Error if broken |
|---|---|
| Plan exists | `NotFound` |
| Plan is `Draft` | `NotEditable` |
| Fewer than 30 entries | `TooManyExercises` |
| `planned_exercise_id` is new | `DuplicatePlannedExercise` |
| Target in range | `InvalidTarget` |

Emits: `PlannedExerciseAdded`.
Application layer: load the exercise (or read the catalog). Reject if it does not exist or is retired. Copy its current name into `exercise_name`.

### RemovePlannedExercise

Fields: `plan_id`, `planned_exercise_id`.

| Precondition | Error if broken |
|---|---|
| Plan exists | `NotFound` |
| Plan is `Draft` | `NotEditable` |
| Entry exists | `PlannedExerciseNotFound` |

Emits: `PlannedExerciseRemoved`.

### ReorderPlannedExercises

Fields: `plan_id`, `order: Vec<PlannedExerciseId>`.

| Precondition | Error if broken |
|---|---|
| Plan exists | `NotFound` |
| Plan is `Draft` | `NotEditable` |
| `order` is a permutation of current ids | `InvalidOrder` |

Emits: `PlannedExercisesReordered`. Same order as now: no events.

### PublishPlan

Fields: `plan_id`, `at`.

| Precondition | Error if broken |
|---|---|
| Plan exists | `NotFound` |
| Plan is not `Archived` | `Archived` |
| At least one entry | `EmptyPlan` |

Emits: `PlanPublished`. Already published: no events.

### ArchivePlan

Fields: `plan_id`, `reason` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Plan exists | `NotFound` |

Emits: `PlanArchived`. Already archived: no events.

## WorkoutSession commands

Stream `session-<uuid>`. Error enum `SessionError`.

### StartSession

Fields: `session_id`, `athlete_id`, `plan_id` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Stream is empty | `AlreadyStarted` |

Emits: `SessionStarted`.
Application layer: if `plan_id` is set, check the plan is `Published`. Reject drafts and archived plans.

### LogSet

Fields: `session_id`, `set_id`, `exercise_id`, `reps`, `load_grams` (a `Load`), `rpe` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Session exists | `NotFound` |
| Session is `Started` | `NotInProgress` |
| `set_id` is new | `DuplicateSet` |
| Fewer than 200 sets | `TooManySets` |
| Reps 1–100 | `InvalidReps` |
| Load ≤ 1,000,000 g | `InvalidLoad` |
| RPE 1–10 if present | `InvalidRpe` |

Emits: `SetLogged`. `decide` computes `set_number` as "sets already logged for this exercise + 1".

> **Idiom:** Validate `reps`, `load`, and `rpe` when you build the newtypes (`Reps::try_from(5)`), not inside `decide`. "Parse, don't validate." Then `decide` only checks state rules. The error variants still exist, but they come from `TryFrom`.

### CorrectSet

Fields: `session_id`, `set_id`, `reps`, `load_grams`, `rpe` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Session exists | `NotFound` |
| Session is not `Abandoned` | `NotInProgress` |
| `set_id` exists | `SetNotFound` |
| New values in range | `InvalidReps` / `InvalidLoad` / `InvalidRpe` |

Emits: `SetCorrected`. Values equal to current: no events.

### CompleteSession

Fields: `session_id`, `notes` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Session exists | `NotFound` |
| Session is not `Abandoned` | `NotInProgress` |
| At least one set | `NoSetsLogged` |

Emits: `SessionCompleted`. Already completed: no events.

### AbandonSession

Fields: `session_id`, `reason` (optional), `at`.

| Precondition | Error if broken |
|---|---|
| Session exists | `NotFound` |
| Session is not `Completed` | `AlreadyCompleted` |

Emits: `SessionAbandoned`. Already abandoned: no events.

## Errors outside the domain

The imperative shell adds its own errors. Keep them out of the domain enums.

| Error | Cause | Handling |
|---|---|---|
| `Conflict` (wrong expected revision) | Another writer appended first | Reload, decide again, retry up to 3 times |
| `Store` | KurrentDB or I/O failure | Return to caller; do not retry blindly |
| `Serialization` | Bad JSON in a stored event | Bug or missing upcaster; fail loudly |

## CLI mapping (M3, suggested)

```text
liftlog exercise create --name "Back Squat" --category squat --equipment barbell --muscle quads --muscle glutes
liftlog exercise rename <exercise-id> --name "High-Bar Back Squat"
liftlog plan draft --name "Strength A" --author <athlete-id>
liftlog plan add <plan-id> --exercise <exercise-id> --sets 5 --reps 5 --load-kg 100 --rest 180
liftlog plan publish <plan-id>
liftlog session start --athlete <athlete-id> [--plan <plan-id>]
liftlog session log <session-id> --exercise <exercise-id> --reps 5 --load-kg 100 [--rpe 8]
liftlog session complete <session-id>
liftlog records <athlete-id>
```

The CLI accepts kilograms and converts to grams. The domain never sees kg.

## HTTP mapping (M5, suggested)

| Method and path | Command or query |
|---|---|
| `POST /exercises` | `CreateExercise` |
| `POST /exercises/{id}/rename` | `RenameExercise` |
| `POST /exercises/{id}/retire` | `RetireExercise` |
| `POST /plans` | `DraftPlan` |
| `POST /plans/{id}/exercises` | `AddPlannedExercise` |
| `DELETE /plans/{id}/exercises/{planned_id}` | `RemovePlannedExercise` |
| `PUT /plans/{id}/order` | `ReorderPlannedExercises` |
| `POST /plans/{id}/publish` | `PublishPlan` |
| `POST /plans/{id}/archive` | `ArchivePlan` |
| `POST /sessions` | `StartSession` |
| `POST /sessions/{id}/sets` | `LogSet` |
| `PUT /sessions/{id}/sets/{set_id}` | `CorrectSet` |
| `POST /sessions/{id}/complete` | `CompleteSession` |
| `POST /sessions/{id}/abandon` | `AbandonSession` |
| `GET /plans` | plan catalog |
| `GET /athletes/{id}/sessions` | workout history |
| `GET /athletes/{id}/records` | personal records |
| `GET /athletes/{id}/volume?weeks=8` | weekly volume |

Status codes: validation error → `422`, `NotFound` → `404`, state rule or `Conflict` after retries → `409`, store failure → `503`. A command that emits no events still returns `200`.

## Key points

- `decide` returns events, an empty list, or a domain error. Nothing else.
- An empty list means "already done". It makes retries safe.
- Time and new ids come in through the command. `decide` stays pure.
- Range checks live in newtype constructors. `decide` checks state rules.
- Cross-aggregate checks live in the application layer.
