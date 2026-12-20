# Lesson 11 — Event versioning, upcasting, and snapshots

## What you will learn

- Why events are an immutable, forever API and what kinds of change they face.
- Five strategies for evolving event schemas, and when to use each.
- How to implement upcasting in Rust so the domain only sees the latest version.
- How snapshots speed up rehydration, how to version them, and when not to use them.
- How to roll out schema changes safely across a running system.

## Events are forever

In a CRUD system, you migrate the table and move on. In an event-sourced system, the old events stay in the store. A `SetLogged` written in week 1 of production must still load in year 5. You cannot edit it in place: KurrentDB streams are append-only, and the history is the point.

So every change to an event type is a change to a **public, persisted API** with readers you cannot update: old events, other services subscribed to `$all`, analytics pipelines, and your own projections.

> **Coming from Kotlin/Java:** Think of each event type as a protobuf or Avro schema with a registry, but without the registry doing the work for you. You choose and implement the compatibility rules.

## Kinds of change

| Change | Example | Difficulty |
|---|---|---|
| Add an optional field | `SetLogged` gains `tempo: Option<String>` | Easy |
| Add a required field with a safe default | `SetLogged` v2 gains `kind`; old sets were `working` (Liftlog's M6 change) | Easy to medium |
| Rename a field | `rpe` → `effort` | Medium |
| Change a field's type | `load_grams: u32` → `load: { value, unit }` | Medium |
| Split or merge events | `SetLogged` → `SetLogged` + `SetRated` | Hard |
| Change what an event means | "a set" now means "a working set" | Hard: usually a new event type |

## Five strategies

**1. Tolerant reader (weak schema).** Deserialize permissively. `serde` ignores unknown fields by default, and `#[serde(default)]` fills missing ones. This handles additive changes with zero code. It is your first line of defence.

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct SetLogged {
    pub reps: u16,
    pub load_grams: u32,
    #[serde(default)]
    pub tempo: Option<String>, // absent in old events -> None
}

fn main() {
    let old = r#"{"reps":5,"load_grams":100000}"#;
    let new = r#"{"reps":5,"load_grams":100000,"tempo":"3-1-1","band":"red"}"#;
    let a: SetLogged = serde_json::from_str(old).unwrap();
    let b: SetLogged = serde_json::from_str(new).unwrap(); // unknown "band" ignored
    assert_eq!(a.tempo, None);
    assert_eq!(b.tempo.as_deref(), Some("3-1-1"));
}
```

> **Pitfall:** `#[serde(deny_unknown_fields)]` on an event type turns every additive change into a crash for old readers. During a rolling deploy, an old pod meets a new field and its projection stops. Never put it on events.

A tolerant reader could even handle Liftlog's `kind` change: `#[serde(default)]` on a `kind` field whose `Default` is `Working`. Liftlog still bumps the version and writes an upcaster, for two reasons. Other consumers read the raw JSON and need the version to know what they hold. And "old sets were working sets" is a domain decision. It belongs in one named, tested function, not in a serde attribute.

**2. Upcasting.** Keep one current type in the domain. On read, transform older payloads step by step (v1 → v2 → v3) into the current shape. This handles renames and type changes. It is the main technique of this lesson.

**3. Versioned event types.** Make `SetLoggedV2` a separate variant in the domain's event enum and handle both in `evolve`. This is explicit but spreads history into the domain, which grows forever. Use it when the meaning changed, so the domain really must treat old and new differently.

**4. New event type.** When semantics change, do not reuse the name. Introduce `SetRecorded` and stop emitting `SetLogged`. Old events keep their old meaning.

**5. Copy and replace (stream migration).** Read an old stream, transform every event, write a new stream, and switch readers over. It is expensive, risky, and breaks the "history is immutable" audit property. Reserve it for legal requirements (such as GDPR erasure) or for fixing a truly broken model. Prefer crypto-shredding for personal data: encrypt it with a per-user key and delete the key.

## Where the version lives

You need to know which version you are reading. Two common choices:

- **In metadata:** `{"schema_version": 2, "$correlationId": "...", "$causationId": "..."}`. The event type stays `SetLogged`. Projections filtering on event type need no change. This course uses this option.
- **In the event type name:** `SetLogged.v2`. Easy to see in the KurrentDB UI, but every subscriber's type filter must know all names.

Liftlog has written `schema_version: 1` on every event since M4. Other systems often add versioning late. Then old events have no `schema_version`, and you treat a missing version as 1. Do that defensively in Liftlog too.

## Upcasting in Rust

Upcasting belongs in the **infrastructure** layer, between the raw bytes from KurrentDB and the domain's event type. The domain crate only knows the current version. It never learns that v1 existed.

```text
KurrentDB ── bytes + metadata ──▶ upcaster chain (JSON v1→v2→...) ──▶ serde ──▶ domain event
```

Two ways to write the steps:

- **On typed structs:** keep `SetLoggedV1` and write `impl From<SetLoggedV1> for SetLoggedV2`. Type-safe, but you keep every old struct forever.
- **On JSON values:** each step is `fn(serde_json::Value) -> Result<Value, UpcastError>`. Old versions exist only as small transforms. This is what most production systems do.

Here is a JSON step for a *different* change, so the exercise stays yours: a hypothetical v3 that renames `rpe` to `effort`.

```rust
use serde_json::Value;

#[derive(Debug)]
pub enum UpcastError {
    Field(&'static str),
}

/// Hypothetical SetLogged v2 -> v3: the field `rpe` is renamed to `effort`.
pub fn set_logged_v2_to_v3(mut data: Value) -> Result<Value, UpcastError> {
    let obj = data.as_object_mut().ok_or(UpcastError::Field("<root>"))?;
    let rpe = obj.remove("rpe").unwrap_or(Value::Null);
    obj.insert("effort".into(), rpe);
    Ok(data)
}

fn main() {
    let v2 = serde_json::json!({ "reps": 5, "load_grams": 100000, "rpe": 8, "kind": "working" });
    let v3 = set_logged_v2_to_v3(v2).unwrap();
    assert_eq!(v3["effort"], 8);
    assert!(v3.get("rpe").is_none());
}
```

Liftlog's real step, v1 → v2, adds `"kind": "working"`. Exercise E3 has you write it.

Chain steps per event type in a registry keyed by `(event_type, from_version)`. Exercises E3–E5 build this.

Rules for upcasters:

- **Pure and deterministic.** No I/O, no clock, no random ids. The same input must always give the same output, or replays diverge.
- **Total over real data.** Test every step against real historical payloads, not only hand-written ones. Save a fixture file of real v1 events from your store.
- **Never lossy without a decision.** If v2 cannot represent something v1 had, write an ADR.
- **Fail loudly on unknown future versions.** An old reader that meets a v3 event during a rolling deploy must stop, not guess (exercise E4's `FromTheFuture`).

### Writers always write the latest version

After the change, every new `SetLogged` is written as v2 with `schema_version: 2` in its metadata. Upcasters run only on read. The schema version is per event type: `SetLogged` is at 2, every other Liftlog event stays at 1.

### Projections need upcasting too

Your Postgres projections read the same events through a subscription. They must go through the same decoding path. Put the decoder in `liftlog-infrastructure` and use it from both the event store adapter and the projection runners. Then the personal records projection can skip `kind = "warmup"` sets, and every v1 set arrives as `working`.

## Rolling out a schema change

Deploying writers before readers breaks things. The safe order:

1. **Deploy readers that understand v2** (upcasters, new decoder) while writers still produce v1. Nothing changes yet.
2. **Deploy writers that produce v2.**
3. **Leave the upcaster in place** for as long as v1 events exist, which is forever, unless you migrate the stream.

For a single service that both reads and writes, steps 1 and 2 are one deploy, but other subscribers (analytics, another team's service) still need step 1 first. This is the "expand, then contract" pattern from database migrations.

## Snapshots

Rehydration loads all events of a stream and folds them with `evolve`. Cost is O(n) in stream length: one network read plus deserialization and folding per event. For long streams, that dominates command latency.

A **snapshot** stores the folded state at a revision. Loading becomes: read the latest snapshot, then read only the events after its revision.

```text
session-42:           e0 e1 e2 ... e998 e999 e1000 e1001
session_snapshot-42:                  [state @ 999]
load = snapshot(999) + fold(e1000, e1001)
```

### Implementation choices

- **Where to store it.** A separate KurrentDB stream per aggregate with stream metadata `$maxCount: 1`, so only the latest is kept. Liftlog uses `session_snapshot-<uuid>`. The category comes first, and it has no dash, so the snapshot lands in its own `$ce-session_snapshot` category. A name like `session-<uuid>-snapshot` would join `$ce-session` and match your projections' `session-` prefix filter: they would try to decode snapshots as events. Other options are a Postgres table keyed by stream id, or a key-value cache. The snapshot is a **cache**: losing it must never lose data.
- **When to take one.** Every N events (for example, when `revision % 100 == 0` after an append), asynchronously, off the command path. Snapshot failures are logged, never returned to the user.
- **What it contains.** The serialized state, the stream revision it reflects, and a **snapshot schema version**.

### Snapshot versioning

A snapshot captures the output of today's `evolve`. If you change `evolve` (fix a bug in volume calculation) or the state struct, old snapshots are wrong. Give the snapshot format its own version constant. On load, discard any snapshot whose version differs, and replay from the start. Exercise E6 implements this rule. The test "snapshot plus tail equals full replay" is the property that must always hold.

### When not to snapshot

Snapshots add a second write path, a cache invalidation problem, and a versioning concern. Do not add them by default.

- **Short streams do not need them.** A workout session has maybe 20–80 events, and at most about 200 (Liftlog caps a session at 200 sets). Folding 200 events takes microseconds. The network round trip dominates. Benchmark first (capstone M6 does).
- **A long stream is often a modelling smell.** If an aggregate accumulates events forever, look for a natural end: a session completes, a training week closes. "Closing the books" (starting a new stream per period, carrying over a summary) keeps streams short and is simpler than snapshots.
- **Snapshots do not help projections.** Read models fold events into their own tables; they keep a checkpoint, not a snapshot.
- **Snapshots tempt you to skip the event history.** Never make a snapshot the source of truth.

> **Idiom:** Measure rehydration time against stream length. Add snapshots only when a real aggregate's p99 load time exceeds your budget and no model change would shorten the stream.

## Exercises

E1–E6 in `exercises/src/versioning.rs` cover the `SetKind` type, typed and JSON upcasters for `SetLogged` v1 → v2, an upcaster chain, decoding by metadata version, and snapshot-aware rehydration. Capstone M6 applies all of it to Liftlog.

Further reading: Greg Young, [Versioning in an Event Sourced System](https://leanpub.com/esversioning) (free online), the [KurrentDB documentation](https://docs.kurrent.io/) on stream metadata (`$maxCount`), Martin Fowler on [Tolerant Reader](https://martinfowler.com/bliki/TolerantReader.html).

## Key points

- Events are a persisted public API. Old versions live forever.
- Use a tolerant reader for additive changes and upcasting for shape changes.
- Upcast in the infrastructure layer so the domain sees only the latest version.
- Store the schema version in metadata, treat "missing" as 1, and fail loudly on future versions.
- Deploy readers before writers.
- Snapshots are a versioned cache. Use them only when measurements demand it and the model cannot shorten the stream.
