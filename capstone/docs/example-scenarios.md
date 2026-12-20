# Liftlog Example Scenarios

## What you will learn

- How to read a given-when-then scenario.
- Twelve scenarios that define correct behaviour for Liftlog.
- How to turn each one into a test by hand.

## How to use this file

Each scenario has three parts:

- **Given**: events already in the stream. Fold them with `evolve` to get the state.
- **When**: one command passed to `decide`.
- **Then**: the exact events returned, an empty list, or an error.

Some scenarios list several When/Then pairs. Each pair starts from the same Given.

Turn each one into a test. A small helper keeps tests short:

```rust
fn given_when_then(given: &[Event], when: Command) -> Result<Vec<Event>, DomainError> {
    let state = given.iter().fold(State::default(), evolve);
    decide(&state, when)
}
```

Ids in scenarios are short names like `S1` or `E1`. In tests, create fixed UUIDs (for example `Uuid::from_u128(1)`). Times are written as `T0`, `T1`, and so on. Use fixed `DateTime<Utc>` values.

Scenarios 1–10 test the domain (M1 onward). Scenario 11 tests the shell (M3 onward). Scenarios 12–14 test projections and upcasting.

## Exercise

### 1. Renaming to the same name does nothing

```text
Given  ExerciseCreated { exercise_id: E1, name: "Back Squat", category: squat,
                         equipment: barbell, primary_muscles: [quads, glutes] }
When   RenameExercise { exercise_id: E1, name: "  Back Squat " }
Then   no events
```

The name is trimmed before comparison.

### 2. A retired exercise cannot be renamed

```text
Given  ExerciseCreated { exercise_id: E1, name: "Good Morning", ... }
       ExerciseRetired { exercise_id: E1, reason: null }
When   RenameExercise { exercise_id: E1, name: "Barbell Good Morning" }
Then   error ExerciseError::Retired
```

## WorkoutPlan

### 3. Publishing a plan with exercises

```text
Given  PlanDrafted { plan_id: P1, name: "Strength A", description: null,
                     author_id: A1, drafted_at: T0 }
       PlannedExerciseAdded { plan_id: P1, planned_exercise_id: PE1, exercise_id: E1,
                              exercise_name: "Back Squat",
                              target: { sets: 5, reps: 5, load_grams: 100000, rest_seconds: 180 } }
When   PublishPlan { plan_id: P1, at: T1 }
Then   PlanPublished { plan_id: P1, published_at: T1 }
```

### 4. Publishing an empty plan fails

```text
Given  PlanDrafted { plan_id: P1, name: "Empty", ... }
When   PublishPlan { plan_id: P1, at: T1 }
Then   error PlanError::EmptyPlan
```

### 5. A published plan cannot change

```text
Given  PlanDrafted { plan_id: P1, ... }
       PlannedExerciseAdded { plan_id: P1, planned_exercise_id: PE1, ... }
       PlanPublished { plan_id: P1, published_at: T1 }
When   AddPlannedExercise { plan_id: P1, planned_exercise_id: PE2, exercise_id: E2, ... }
Then   error PlanError::NotEditable
```

### 6. A reorder must be a full permutation

```text
Given  PlanDrafted { plan_id: P1, ... }
       PlannedExerciseAdded { plan_id: P1, planned_exercise_id: PE1, ... }
       PlannedExerciseAdded { plan_id: P1, planned_exercise_id: PE2, ... }
       PlannedExerciseAdded { plan_id: P1, planned_exercise_id: PE3, ... }
When   ReorderPlannedExercises { plan_id: P1, order: [PE3, PE1] }
Then   error PlanError::InvalidOrder

When   ReorderPlannedExercises { plan_id: P1, order: [PE3, PE1, PE1] }
Then   error PlanError::InvalidOrder

When   ReorderPlannedExercises { plan_id: P1, order: [PE3, PE1, PE2] }
Then   PlannedExercisesReordered { plan_id: P1, order: [PE3, PE1, PE2] }
```

### 7. Archiving twice does nothing the second time

```text
Given  PlanDrafted { plan_id: P1, ... }
       PlanArchived { plan_id: P1, archived_at: T1, reason: null }
When   ArchivePlan { plan_id: P1, reason: null, at: T2 }
Then   no events
```

## WorkoutSession

### 8. Set numbers count per exercise

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, plan_id: null, started_at: T0 }
       SetLogged { session_id: S1, set_id: X1, exercise_id: E1, set_number: 1,
                   reps: 5, load_grams: 100000, rpe: 7, logged_at: T1 }
       SetLogged { session_id: S1, set_id: X2, exercise_id: E2, set_number: 1,
                   reps: 8, load_grams: 60000, rpe: null, logged_at: T2 }
When   LogSet { session_id: S1, set_id: X3, exercise_id: E1,
                reps: 5, load_grams: 100000, rpe: 8, at: T3 }
Then   SetLogged { session_id: S1, set_id: X3, exercise_id: E1, set_number: 2,
                   reps: 5, load_grams: 100000, rpe: 8, logged_at: T3 }
```

### 9. A session with no sets cannot complete

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, plan_id: P1, started_at: T0 }
When   CompleteSession { session_id: S1, notes: null, at: T1 }
Then   error SessionError::NoSetsLogged
```

### 10. No new sets after the session ends; corrections still allowed

```text
Given  SessionStarted { session_id: S1, ... }
       SetLogged { session_id: S1, set_id: X1, exercise_id: E1, set_number: 1,
                   reps: 5, load_grams: 100000, rpe: null, logged_at: T1 }
       SessionCompleted { session_id: S1, completed_at: T2, notes: null }
When   LogSet { session_id: S1, set_id: X2, exercise_id: E1, reps: 5, load_grams: 100000, ... }
Then   error SessionError::NotInProgress

When   CorrectSet { session_id: S1, set_id: X1, reps: 4, load_grams: 100000, rpe: null, at: T3 }
Then   SetCorrected { session_id: S1, set_id: X1, exercise_id: E1,
                      reps: 4, load_grams: 100000, rpe: null, corrected_at: T3 }

When   CorrectSet { session_id: S1, set_id: X1, reps: 5, load_grams: 100000, rpe: null, at: T3 }
Then   no events
```

## Shell

### 11. Two writers race on one session (M3+)

```text
Given  stream session-S1 holds SessionStarted (revision 0)
       Writer A and writer B both load the stream and see revision 0
When   Writer A appends SetLogged(X1) expecting revision 0   -> succeeds, stream at revision 1
       Writer B appends SetLogged(X2) expecting revision 0   -> wrong expected version
Then   Writer B's handler reloads (revision 1), decides again,
       and appends SetLogged(X2) with set_number 2 expecting revision 1  -> succeeds
       The stream holds 3 events. X1 has set_number 1. X2 has set_number 2.
```

Test this against the in-memory store first. In M4, run the same test against KurrentDB.

## Projections

### 12. A correction can lower a personal record (M3+)

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, ... }
       SetLogged { set_id: X1, exercise_id: E1, reps: 5, load_grams: 100000, ... }   e1RM 116.67
       SetLogged { set_id: X2, exercise_id: E1, reps: 3, load_grams: 105000, ... }   e1RM 115.50
When   the personal records projection handles
       SetCorrected { set_id: X1, exercise_id: E1, reps: 2, load_grams: 100000, ... } e1RM 106.67
Then   the record for (A1, E1) is set X2 with e1RM 115.50
```

### 13. Weekly volume across an ISO year boundary (M3+)

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, ... }
       SetLogged { reps: 5, load_grams: 100000, logged_at: 2026-12-31T18:00:00Z }
       SetLogged { reps: 5, load_grams: 100000, logged_at: 2027-01-01T09:00:00Z }
When   the weekly volume projection handles both
Then   one row: athlete A1, iso_year 2026, iso_week 53,
       volume_grams 1_000_000, set_count 2
```

### 14. Upcasting SetLogged v1 (M6)

```text
Given  a stored event, type "SetLogged", metadata schema_version 1, data without "kind"
When   the event is read through the upcaster
Then   the domain receives SetLogged with kind = working
       and the stored event is unchanged
```

### 15. A single is its own e1RM (M3+)

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, ... }
       SetLogged { set_id: X1, exercise_id: E1, reps: 1, load_grams: 140000, ... }   e1RM 140.00
       SetLogged { set_id: X2, exercise_id: E1, reps: 0, load_grams: 0, ... }        (bodyweight, ignored)
When   the personal records projection handles
       SetLogged { set_id: X3, exercise_id: E1, reps: 2, load_grams: 131000, ... }   e1RM 139.73
Then   the record for (A1, E1) is still set X1 with e1RM 140.00
```

The reps-0 set cannot come from `decide` (reps must be 1–100). It shows the projection is defensive: a reps-0 or load-0 set never sets a record. Build it straight as an event in the test.

### 16. Abandoned sessions still count (M3+)

```text
Given  SessionStarted { session_id: S1, athlete_id: A1, ... }
       SetLogged { set_id: X1, exercise_id: E1, reps: 5, load_grams: 100000,
                   logged_at: 2026-03-02T07:20:00Z }
When   the projections handle SessionAbandoned { session_id: S1, ... }
Then   workout history shows S1 with status abandoned, set_count 1
       personal records still hold X1 for (A1, E1) with e1RM 116.67
       weekly volume for (A1, 2026, week 10) is still volume_grams 500_000
```

## Key points

- Given = past events. When = one command. Then = events, nothing, or an error.
- Fold the given events with `evolve`. Never build state by hand in a test.
- Empty results ("no events") are a real outcome. Test them.
- Shell and projection scenarios use the same style at a higher level.
