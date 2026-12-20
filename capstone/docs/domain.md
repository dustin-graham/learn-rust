# Liftlog Domain Model

## What you will learn

- The ubiquitous language of Liftlog: the words you use in code, tests, and docs.
- The two bounded contexts, Planning and Training, and how they relate.
- The three aggregates: `Exercise`, `WorkoutPlan`, and `WorkoutSession`.
- The invariants each aggregate protects.
- The lifecycle of each aggregate as a state diagram.

## Ubiquitous language

Use these words exactly. Type names in Rust match them.

| Term | Meaning |
|---|---|
| Athlete | A person who trains. Identified by an `AthleteId` (UUID). Liftlog has no user accounts. |
| Exercise | A movement in the catalog, for example "Back Squat". |
| Category | The movement pattern of an exercise: squat, hinge, push, pull, lunge, carry, core, conditioning. |
| Equipment | What the exercise uses: barbell, dumbbell, kettlebell, machine, cable, bodyweight, band, other. |
| Muscle group | A primary muscle an exercise trains: chest, back, shoulders, biceps, triceps, forearms, quads, hamstrings, glutes, calves, core. |
| Workout plan | A reusable template. An ordered list of planned exercises. |
| Planned exercise | One entry in a plan. It points to an exercise and has a target. The same exercise can appear twice. |
| Target | What the plan asks for: sets, reps, optional load, rest. |
| Draft / Published / Archived | The plan lifecycle states. Only a draft can change. |
| Workout session | One real workout by one athlete. It follows a plan or is ad hoc. |
| Set | One continuous effort: a number of reps at a load. |
| Rep | One repetition of a movement. |
| Load | The weight lifted. Stored in grams as an integer. Zero means bodyweight. |
| RPE | Rate of perceived exertion, 1 to 10. Optional. |
| Correction | A change to a logged set after the fact. It is a new event. History is never edited. |
| e1RM | Estimated one-rep max. Liftlog uses Epley: `load × (1 + reps / 30)` for 2+ reps; a single (1 rep) counts as `load` exactly. See read-models.md. |
| Personal record (PR) | The best e1RM an athlete has for an exercise. |
| Volume | `reps × load` summed over sets. Weekly volume sums one ISO week. |

> **Pitfall:** Do not use "workout" alone in code. Say `WorkoutPlan` (the template) or `WorkoutSession` (the real thing). Mixing them up is the most common modelling bug in fitness apps.

## Bounded contexts

Liftlog has two bounded contexts. Each owns its own aggregates and language.

- **Planning** owns the exercise catalog and workout plans. It answers "what should I do?"
- **Training** owns workout sessions and logged sets. It answers "what did I do?"

Training depends on Planning only by id. A session stores `plan_id` and `exercise_id`. It never holds a `WorkoutPlan` value.

```mermaid
flowchart LR
    subgraph Planning
        EX[Exercise]
        WP[WorkoutPlan]
    end
    subgraph Training
        WS[WorkoutSession]
    end
    WP -- "exercise_id" --> EX
    WS -- "plan_id (optional)" --> WP
    WS -- "exercise_id per set" --> EX
    subgraph Read side
        RM[(Read models)]
    end
    EX -. events .-> RM
    WP -. events .-> RM
    WS -. events .-> RM
```

### Rules across aggregates

An aggregate only checks rules on its own state. `decide` never reads another aggregate. Some rules span aggregates. The application layer checks those before it calls `decide`:

- A planned exercise must point to an existing, non-retired exercise.
- A session started from a plan must point to a published plan.
- Exercise names should be unique in the catalog.

These checks read the read models, which are eventually consistent. A small race is possible. Liftlog accepts it. The cost of a duplicate exercise name is low. Week 4 and week 6 discuss stronger options, such as a reservation stream.

## Aggregate: Exercise

Stream: `exercise-<uuid>`. Context: Planning.

State holds: id, name, category, equipment, primary muscles, retired flag.

### Invariants

1. The name is trimmed and has 1 to 80 characters.
2. The exercise has at least one primary muscle group, with no duplicates.
3. A retired exercise cannot be renamed.
4. An exercise is created once. A second create fails.

### Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Active: ExerciseCreated
    Active --> Active: ExerciseRenamed
    Active --> Retired: ExerciseRetired
    Retired --> [*]
```

Retiring hides the exercise from new plans. Old plans and sessions still point to it. You never delete history.

## Aggregate: WorkoutPlan

Stream: `workoutplan-<uuid>`. Context: Planning.

State holds: id, name, description, author id, status, ordered list of planned exercises.

Each planned exercise has its own `planned_exercise_id`. That lets the same exercise appear twice. For example, a heavy squat and a light squat in one plan.

### Invariants

1. The plan name is trimmed and has 1 to 100 characters.
2. Only a `Draft` plan can add, remove, or reorder planned exercises.
3. A plan has at most 30 planned exercises.
4. Target values are in range: sets 1–20, reps 1–100, rest 0–600 seconds, load 0–1,000,000 grams (optional).
5. A reorder must be a permutation of the current planned exercise ids. No missing ids, no extra ids, no duplicates.
6. Publishing needs at least one planned exercise.
7. A published plan is immutable. To change it, draft a new plan.
8. `Archived` is terminal. You can archive from `Draft` or `Published`.

### Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Draft: PlanDrafted
    Draft --> Draft: PlannedExerciseAdded
    Draft --> Draft: PlannedExerciseRemoved
    Draft --> Draft: PlannedExercisesReordered
    Draft --> Published: PlanPublished
    Draft --> Archived: PlanArchived
    Published --> Archived: PlanArchived
    Archived --> [*]
```

> **Idiom:** Model the status as an enum, not a pair of booleans. `is_published && is_archived` is a state that should not exist. An enum makes it impossible.

## Aggregate: WorkoutSession

Stream: `session-<uuid>`. Context: Training.

State holds: id, athlete id, optional plan id, status, logged sets (keyed by `set_id`), start and end times.

### Invariants

1. A session is started once.
2. Sets can be logged only while the session is `Started`.
3. A set has reps 1–100, load 0–1,000,000 grams, and optional RPE 1–10.
4. Each `set_id` is unique in the session.
5. `set_number` counts sets per exercise in this session, starting at 1. `decide` assigns it.
6. A session has at most 200 sets.
7. Completing needs at least one logged set. A session with no sets is abandoned, not completed.
8. `Completed` and `Abandoned` are terminal for new sets.
9. A set can be corrected while `Started` or after `Completed`. Not after `Abandoned`.

Logged sets do not need to match the plan. Athletes swap exercises all the time. The plan is guidance, not a rule.

### Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Started: SessionStarted
    Started --> Started: SetLogged
    Started --> Started: SetCorrected
    Started --> Completed: SessionCompleted (needs 1+ set)
    Started --> Abandoned: SessionAbandoned
    Completed --> Completed: SetCorrected
    Completed --> [*]
    Abandoned --> [*]
```

### An open design question

Should an athlete have only one `Started` session at a time? That rule spans many session streams. One aggregate cannot enforce it. Liftlog does not enforce it. In week 6 you write an ADR that argues for or against a fix.

## Idempotent commands

A command whose goal is already true returns `Ok(vec![])`. It does not fail. Examples: rename to the current name, archive an archived plan, complete a completed session. This makes retries safe. [commands.md](commands.md) lists each case.

## Key points

- Two bounded contexts: Planning (what to do) and Training (what was done).
- Three aggregates, one stream each: `exercise-<uuid>`, `workoutplan-<uuid>`, `session-<uuid>`.
- `decide` checks only its own aggregate. The application layer checks cross-aggregate rules with read models.
- Status is an enum. Terminal states stay terminal.
- History is never edited. A correction is a new event.
