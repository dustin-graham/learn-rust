# 0001. Store Liftlog state as events

- Status: Accepted
- Date: 2026-01-05
- Deciders: Liftlog course authors

## Context

Liftlog records gym training. Users plan workouts and log sets. They often fix mistakes after the fact: a wrong weight, a missed rep.

The questions users ask are about history:

- "What is my best squat, and when did I set it?"
- "How did my weekly volume change over three months?"
- "What did I log before I corrected it?"

We expect new questions later that we cannot predict today. For example, fatigue trends or plan adherence.

The course also has a teaching goal. The capstone must exercise ownership, traits, async, concurrency, and production service skills in one coherent system.

## Decision

We will store the state of every aggregate as an append-only stream of domain events. Current state is a fold of `evolve` over the stream. Commands are handled by a pure `decide` function. Queries are served by projections (CQRS).

- One stream per aggregate instance: `exercise-<uuid>`, `workoutplan-<uuid>`, `session-<uuid>`.
- Events are immutable. Corrections are new events (`SetCorrected`).
- Read models are disposable and can be rebuilt from events.

## Options considered

### Event sourcing with CQRS (chosen)

- Good: full history for free. Corrections keep an audit trail.
- Good: new read models can be built later from old events.
- Good: `decide` and `evolve` are pure, so most tests need no infrastructure.
- Good: maps well to Rust enums and exhaustive `match`.
- Bad: eventual consistency between writes and reads.
- Bad: event schemas are a public contract. Changing them needs versioning and upcasters.
- Bad: more moving parts: subscriptions, checkpoints, projection rebuilds.

### CRUD tables in Postgres

- Good: simple, familiar, strongly consistent reads.
- Bad: updates overwrite history. Corrections lose the original value unless we add audit tables.
- Bad: each new question about the past may be impossible to answer.

### CRUD plus an audit log table

- Good: keeps some history with familiar tools.
- Bad: two sources of truth that can drift. The audit log is not used to rebuild state, so nobody notices when it is wrong.

## Consequences

- Every event type in `docs/event-catalog.md` is a contract. Names never change.
- We need an upcasting step before M6 changes any event shape.
- The API must tell clients that reads can lag writes.
- We must handle cross-aggregate rules (unique exercise names) outside `decide`, with read models. Small races are accepted.
- Revisit if a feature needs strong consistency across many aggregates. That would push us toward a different aggregate design, not away from events.
