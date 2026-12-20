# 10 — Event sourcing in depth

**What you will learn**

- Use the vocabulary precisely: stream, revision, position, `$all`, category.
- Explain expected revision and optimistic concurrency, and the retry loop around it.
- Compare catch-up and persistent subscriptions, and say which to use for projections.
- Make appends idempotent with client-chosen event ids.
- Carry correlation and causation ids through a chain of events.

## Streams and revisions

An event-sourced system stores facts, not current state. In KurrentDB, events live in **streams**. A stream is an append-only, ordered list of events with a name.

Liftlog uses **one stream per aggregate instance**:

```text
exercise-6f1c...      ExerciseCreated, ExerciseRenamed
workoutplan-9a2e...   PlanDrafted, PlannedExerciseAdded, PlannedExerciseAdded, PlanPublished
session-d41b...       SessionStarted, SetLogged, SetLogged, SetCorrected, SessionCompleted
```

Each event in a stream has a **revision** (also called *event number* or *version*): 0 for the first event, 1 for the second, and so on. Revisions are dense and per stream. The stream's current revision is the revision of its last event. A stream with no events has no revision; KurrentDB calls that state `NoStream`.

The stream is the **consistency boundary**. KurrentDB guarantees order and atomic multi-event appends *within one stream*. There are no transactions across streams. That is why the aggregate — the unit that enforces invariants — maps to exactly one stream. If a rule spans two aggregates ("an athlete cannot have two sessions in progress"), you either redesign the boundary, or you enforce it eventually with a process manager, or you accept the rare violation and compensate.

## The `$all` stream and positions

KurrentDB writes every event, in every stream, to one global log. You can read that log as the system stream **`$all`**. Each event has a **position** in `$all`: a pair `(commit, prepare)` of byte offsets in the transaction log.

| | Revision | Position |
|---|---|---|
| Scope | one stream | the whole database |
| Values | 0, 1, 2, ... dense | large, increasing, **with gaps** |
| Used for | concurrency checks, loading an aggregate | subscriptions and projection checkpoints |

Never do arithmetic on positions. Only compare them and store them. In the exercises' in-memory store, positions are dense (0, 1, 2) for simplicity. In KurrentDB they are not.

## Categories

By convention, a stream name is `<category>-<id>`. Everything before the first `-` is the **category**. KurrentDB's optional system projections use this:

- `$ce-workoutplan` — a stream of links to every event in every `workoutplan-*` stream.
- `$et-SetLogged` — links to every event of type `SetLogged`.
- `$streams`, `$by_correlation_id`, and others.

System projections must be enabled on the server (`KURRENTDB_RUN_PROJECTIONS=All` and `KURRENTDB_START_STANDARD_PROJECTIONS=true`). The capstone's `docker-compose.yml` sets both. An alternative that needs no server projections is a **filtered subscription to `$all`** with a stream-name prefix such as `session-`. The capstone uses that.

## Expected revision and optimistic concurrency

Two requests load the same session at revision 4. Both decide to log a set. Without a check, both appends succeed, and the second request decided on stale state. That can break an invariant (for example, "no sets after `SessionCompleted`").

The fix is **optimistic concurrency**. Each append says what revision the writer expects. The server rejects the append if the stream moved.

| Expected | Append succeeds when | Use for |
|---|---|---|
| `NoStream` | the stream does not exist | creating an aggregate (`ExerciseCreated`, `PlanDrafted`, `SessionStarted`) |
| `StreamRevision(n)` | the last event's revision is exactly `n` | every command on an existing aggregate |
| `StreamExists` | the stream has at least one event | rare; "append if it exists" |
| `Any` | always | streams with no invariants (logs, audit) |

In the `kurrentdb` crate these are the variants of `kurrentdb::StreamState`. A failed check returns `kurrentdb::Error::WrongExpectedVersion { expected, current }`.

The imperative shell around the pure `decide`/`evolve` core is a retry loop:

```text
loop (up to N attempts):
    events   = read_stream(stream)                 // may be empty
    state    = events.fold(initial, evolve)
    expected = last revision, or NoStream
    new      = decide(state, command)?             // domain error → stop, no retry
    match append(stream, expected, new):
        Ok            → done
        WrongExpected → retry (someone else wrote first)
        other error   → stop
```

Retrying is safe because `decide` is pure: it re-runs on fresh state. A conflict is not an error to show the user; it is a normal outcome under contention. Only after several conflicts in a row should you give up, which usually means a hot aggregate. Exercise `event_store::execute` implements this loop; the capstone maps the KurrentDB error to its own `StoreError::WrongExpectedRevision` (from M3).

> **Pitfall:** Do not retry domain errors. If `decide` says "session already completed", re-reading will not change that. Retry only `WrongExpectedVersion`, and transient network errors with backoff.

## Idempotent appends

Networks fail in the worst place: the server writes your events, and the acknowledgement is lost. The client times out and retries. Did the first append succeed?

KurrentDB solves this with **client-chosen event ids**. Every `EventData` has a UUID. If you resend the same events (same ids) with the same expected revision, the server recognizes them and returns success without writing duplicates. The crate's docs put it this way: idempotency is assured for all `StreamState` values except `Any`, where the server only tries its best.

Two rules follow:

1. **Generate the event id before the first attempt** and reuse it on network retries. (`EventData::json(...)` makes a random id if you do not call `.id(...)`. A fresh id per retry defeats deduplication.)
2. **A concurrency retry is different.** After `WrongExpectedVersion`, you re-run `decide` on new state. Those are new events and get new ids.

For end-to-end idempotency (a user double-clicks "Log set"), derive the event id from a command id the client sends — for example a UUID v5 of `command_id + index`. Week 5 covers idempotency keys at the HTTP layer.

## Subscriptions

Projections need to see new events. KurrentDB offers two kinds of subscription.

### Catch-up subscriptions

The client says "send me everything from position P, then keep going". The server replays history from P, sends a **caught up** signal when it reaches the end, then pushes live events.

- The **client** owns the checkpoint. It stores the last position it processed and passes it on restart. The start position is **exclusive**: you receive the events *after* it.
- Order is preserved: within a stream, and across `$all`.
- Delivery is **at-least-once** in practice: if the process crashes after projecting an event but before saving the checkpoint, that event comes again. Projections must be **idempotent** (skip events at or below the checkpoint, or make updates naturally idempotent).
- One subscriber per subscription. To scale, partition the work yourself.

### Persistent subscriptions

The **server** owns the checkpoint, per named *consumer group*. Many clients join the group. The server hands each event to one of them (round robin, or pinned by stream hash) and waits for an `ack`. A `nack` can retry, skip, or **park** the event (a dead-letter queue).

- Built for competing consumers: work queues, sending emails, calling external APIs.
- **Ordering is not guaranteed** across consumers, and retries can reorder events even with one consumer.

| | Catch-up | Persistent |
|---|---|---|
| Checkpoint stored by | client | server |
| Ordering | guaranteed | not guaranteed |
| Consumers | one | many, competing |
| Good for | read models, projections | side effects, task queues |

> **Idiom:** Read models use catch-up subscriptions with client-side checkpoints. Store the checkpoint **in the same transaction** as the read-model update (week 5, Postgres) and you get effectively-once projection.

## Event metadata: correlation and causation

Each event has a payload (the domain fact) and **metadata** (facts about the fact). KurrentDB stores user metadata as a separate JSON document next to the data. Common fields:

- **Correlation id** — the id of the whole conversation. Usually the id of the original command or HTTP request. Every event that results, directly or indirectly, carries it.
- **Causation id** — the id of the *immediate* cause: the command id for events a command produced, or the **event id** of the event that triggered a reaction.
- Others: who acted, the payload's schema version, when the command was handled.

Liftlog's metadata schema (see `capstone/docs/event-catalog.md`) has five keys: `$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at`. The two ids use KurrentDB's own spelling. Its `$by_correlation_id` system projection reads `$correlationId` and links every event of one conversation into a `$bc-<id>` stream. You get "show me everything this request caused" for free in the UI. The other keys are Liftlog's own, so they stay snake_case like the payloads.

In Rust, keep the fields snake_case and rename only on the wire:

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventMetadata {
    #[serde(rename = "$correlationId")]
    pub correlation_id: Uuid,
    #[serde(rename = "$causationId")]
    pub causation_id: Uuid,
    pub actor: String,
    pub schema_version: u32,
    pub occurred_at: DateTime<Utc>,
}

fn main() {
    let id = Uuid::nil();
    let meta = EventMetadata {
        correlation_id: id,
        causation_id: id,
        actor: "system:cli".to_string(),
        schema_version: 1,
        occurred_at: DateTime::<Utc>::UNIX_EPOCH,
    };
    let json = serde_json::to_value(&meta).unwrap();
    assert!(json.get("$correlationId").is_some());
    assert!(json.get("correlation_id").is_none());
}
```

> **Pitfall:** `#[serde(rename_all = "camelCase")]` gives `correlationId`, without the `$`. The `$by_correlation_id` projection then finds nothing, and no error tells you. Pin the exact key in a golden test.

```text
Command LogSet               id=C1
 └─ SetLogged                id=E1  correlation=C1  causation=C1
     └─ PersonalRecordSet    id=E2  correlation=C1  causation=E1   (a reaction; hypothetical, not in the catalog)
```

With these two ids you can rebuild the causal tree of any request across services, and you can debug "why did this event happen?" months later. Exercise `event_store::Metadata` implements both rules.

## Consistency, briefly

- **Write side:** strongly consistent per stream. A command sees all prior events of its aggregate.
- **Read side:** **eventually consistent**. A projection lags behind the write by milliseconds (or longer under load). A UI that writes then immediately reads a projection may not see its own write. Week 5 covers strategies: return the new revision and wait for the projection to reach it, or read from the aggregate for the user's own data.

## Liftlog mapping

| Concept | Liftlog |
|---|---|
| Aggregate stream | `session-<uuid>` holds one workout session |
| Creating append | `SessionStarted` with `NoStream` |
| Command append | `SetLogged` with `StreamRevision(n)` |
| Conflict | two devices log a set at once; one retries |
| Catch-up subscription | personal-records projection reads `$all` filtered to `session-` |
| Correlation | the HTTP request id (week 5); for now the CLI command id |

Further reading: [KurrentDB docs: event streams](https://docs.kurrent.io/server/v25.0/features/streams), [system projections](https://docs.kurrent.io/server/v25.0/features/projections/system), [Rust client: catch-up subscriptions](https://docs.kurrent.io/clients/rust/v1.2/subscriptions), [Rust client: persistent subscriptions](https://docs.kurrent.io/clients/rust/v1.0/persistent-subscriptions), Greg Young, *Versioning in an Event Sourced System* (free online).

## Key points

- A stream is an ordered, append-only event list; revisions are dense per stream; `$all` positions are global and gappy.
- The stream is the consistency boundary. One aggregate instance = one stream.
- Expected revision gives optimistic concurrency. Retry `WrongExpectedVersion` by re-reading and re-deciding; never retry domain errors.
- Client-chosen event ids make network retries idempotent (except with `Any`).
- Catch-up subscriptions: client checkpoint, ordered, for projections. Persistent: server checkpoint, competing consumers, unordered.
- Correlation id = the whole conversation; causation id = the immediate cause. Liftlog writes them as `$correlationId` and `$causationId`.
