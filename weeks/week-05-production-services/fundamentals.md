# Week 5 Fundamentals — Distributed-systems principles for services

**What you will learn**

- Caching strategies, invalidation, and stampede protection.
- Idempotency keys: how to make unsafe HTTP methods safe to retry.
- Consistency models, from linearizable to eventual, and the session guarantees in between.
- CAP and PACELC, stated precisely enough to use in an interview.
- At-most-once, at-least-once, and why "exactly-once" really means "effectively-once".
- Back-pressure, bounded queues, and load shedding.
- Retries with exponential backoff and jitter, retry budgets, and deadlines.

These topics come up in every senior backend interview. They also explain *why* the capstone is built the way it is. Read this file before the `idempotency` and `resilience` exercises.

---

## 1. Caching

A cache stores the result of expensive work so the next request is cheap. Every cache trades **freshness** for **speed**. The design questions are always the same: who fills it, who invalidates it, and what happens when it is wrong.

### Strategies

| Strategy | Read path | Write path | Use when |
|---|---|---|---|
| **Cache-aside** (lazy) | App reads cache; on miss, loads from DB and fills cache | App writes DB, then deletes the cache entry | Default choice. Simple, tolerant of cache failure. |
| **Read-through** | Cache loads from DB itself on miss | As cache-aside | A library owns loading (e.g. a loader closure). |
| **Write-through** | Reads hit cache | App writes cache, cache writes DB synchronously | Reads must see the latest write; writes can be slower. |
| **Write-behind** | Reads hit cache | Cache writes DB later, in batches | High write rates; can lose writes on crash. |
| **Refresh-ahead** | Reads hit cache | Entries refreshed before they expire | Hot keys with predictable access. |

> **Pitfall:** In cache-aside, *delete* the entry after a write; do not *update* it. Two concurrent writers updating the cache can leave it with the older value forever. A delete only causes one extra miss.

### Invalidation and TTL

"There are only two hard things in computer science: cache invalidation and naming things." Two tools make it tractable:

- **TTL (time to live).** Every entry expires. TTL bounds how stale data can be, even if an invalidation is lost. Always set one.
- **Event-driven invalidation.** In an event-sourced system, events tell you exactly when data changes. A projection that sees `ExerciseRenamed` can evict `exercise:<id>`.

### Stampedes

A hot key expires. A thousand requests miss at once, and all of them hit the database. This is a **cache stampede** (or thundering herd). Defences:

- **Single-flight**: only one request loads a key; the others wait for its result.
- **Jittered TTLs**: `ttl = base ± random`, so keys do not expire together.
- **Stale-while-revalidate**: serve the old value while one task refreshes it.

A single-flight cache-aside sketch with tokio. Each key gets its own `OnceCell`, so concurrent misses share one load:

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::OnceCell;

type Slot = Arc<OnceCell<(String, Instant)>>;

pub struct SingleFlightCache {
    ttl: Duration,
    slots: Mutex<HashMap<String, Slot>>,
}

impl SingleFlightCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            slots: Mutex::new(HashMap::new()),
        }
    }

    pub async fn get<F, Fut>(&self, key: &str, load: F) -> String
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = String>,
    {
        let slot = {
            let mut slots = self.slots.lock().expect("poisoned");
            let expired = slots
                .get(key)
                .and_then(|s| s.get())
                .is_some_and(|(_, at)| at.elapsed() >= self.ttl);
            if expired {
                slots.remove(key);
            }
            slots.entry(key.to_owned()).or_default().clone()
        }; // std Mutex released before any .await
        let (value, _) = slot
            .get_or_init(|| async { (load().await, Instant::now()) })
            .await;
        value.clone()
    }
}
```

`OnceCell::get_or_init` runs the loader once; concurrent callers await the same initialisation. The `std::sync::Mutex` guards only the map and is released before the `.await`.

### Caching in CQRS

A read model **is** a cache: a precomputed view of the event log, refreshed by events instead of TTLs. That is why Liftlog needs no Redis. Before adding a cache in front of a read model, ask whether a better read model (a new table shaped for the query) solves it.

At the HTTP layer, `ETag` + `If-None-Match` → `304 Not Modified` lets clients and proxies cache responses safely. The stream revision or projection position is a natural ETag.

---

## 2. Idempotency keys

An operation is **idempotent** if doing it twice has the same effect as doing it once. `GET`, `PUT`, and `DELETE` are idempotent by HTTP's definition. `POST` is not: "log a set" twice logs two sets.

Clients must retry: the network drops responses, load balancers time out, phones lose signal. The client cannot tell "the server never got it" from "the server did it, but I never heard back". Retrying a non-idempotent request may do the work twice.

An **idempotency key** fixes this. The client generates a unique key (a UUID) per *logical operation* and sends it as `Idempotency-Key: <key>`. Retries reuse the same key. The server remembers each key's outcome and replays it.

### The server algorithm

```text
on POST with Idempotency-Key K and request fingerprint F:
  look up K
    absent or expired  → store (K, F, InProgress); run the command
                          success or 4xx → store (K, F, Done(response)); return it
                          5xx             → delete K (let the client retry); return it
    present, F differs → 422: same key, different request — a client bug
    present, InProgress → 409: the first attempt is still running
    present, Done(r)   → return r, with header Idempotent-Replayed: true
```

The details that separate a correct implementation from a naive one:

- **Fingerprint the request** (method, path, body). A key reused for a different request is an error, not a replay. Use a stable hash (FNV, SHA-256), never one whose algorithm may change between releases.
- **Claim the key atomically.** Two concurrent retries must not both see "absent". In Postgres: `INSERT ... ON CONFLICT (key) DO NOTHING` and check `rows_affected()`. Only the inserter runs the command.
- **Cache client errors, not server errors.** A 422 will be a 422 again; replay it. A 503 might succeed next time; forget the key so the retry runs.
- **Expire keys.** Keep them 24 hours or so. Expire `InProgress` entries too, or a crash leaves a key stuck forever.
- **Scope keys** to the caller (athlete or API client), so two clients cannot collide.

### Idempotency all the way down

The key protects the HTTP layer. In an event-sourced system you can push it further:

- **Deterministic event ids.** Derive each event's UUID from the idempotency key (UUID v5 of key + index). KurrentDB treats a repeated append of the same event ids with the same expected revision as a no-op (idempotent appends, week 4). So even if the key store lost an entry, the retried append would not duplicate the events.
- **Natural keys in commands.** Liftlog's `LogSet` carries a client-chosen `set_id`, and `decide` rejects a known `set_id` with `DuplicateSet`. A retried command cannot log the set twice. Prefer this when the domain allows it.

---

## 3. Consistency models

A consistency model is a contract: which values may a read return, given the writes that happened?

From strongest to weakest:

| Model | Promise | Example |
|---|---|---|
| **Linearizable** (strong) | Every read sees the latest completed write, as if there were one copy. | A single Postgres primary; KurrentDB appends to one stream. |
| **Sequential** | All nodes see operations in the same order, though maybe late. | |
| **Causal** | If A caused B, everyone sees A before B. Unrelated writes may be seen in any order. | Comment replies never appear before the comment. |
| **Eventual** | If writes stop, all replicas converge. No promise about when. | Liftlog read models; DNS. |

Between causal and eventual sit the **session guarantees**, defined per client:

- **Read your writes**: after I write, my reads reflect my write. (Lesson 08's `min_position`.)
- **Monotonic reads**: I never see data go back in time. (Breaks when a load balancer sends my second read to a replica that is further behind.)
- **Monotonic writes**: my writes apply in the order I made them.
- **Writes follow reads**: a write I make after reading X is ordered after X.

Liftlog's write side is linearizable per stream: optimistic concurrency on one stream gives a total order of that aggregate's events. Its read side is eventual, upgraded to read-your-writes with position tokens. The position token also gives monotonic reads: a client that always sends the highest position it has seen never sees older data.

> **Idiom:** In interviews, never say "eventually consistent" alone. Say *how* stale (milliseconds? minutes?), *what* the client sees during the gap, and *which* session guarantees you add.

---

## 4. CAP and PACELC

**CAP** (Brewer, proved by Gilbert and Lynch): when a **network partition** happens, a distributed system must choose between **consistency** (linearizability) and **availability** (every request to a non-failed node gets a non-error response).

Common misreadings to avoid:

- It is not "pick two of three". Partitions are not optional; they happen. The choice is what to do **during** one.
- "C" in CAP means linearizability, not the "C" in ACID.
- A CP system is not "unavailable" in general; it refuses some requests during a partition.

**PACELC** (Abadi) adds the case CAP ignores: **if Partition**, choose **A** or **C**; **Else** (normal operation), choose **Latency** or **Consistency**. Even without failures, synchronous replication costs latency.

| System | P: A or C | E: L or C |
|---|---|---|
| Postgres, single primary, sync replica | C | C |
| Postgres, async replicas for reads | C (primary) | L (replica reads are stale) |
| KurrentDB cluster (leader + quorum writes) | C | C |
| DynamoDB / Cassandra, default settings | A | L |
| Liftlog read models | A (serve stale) | L (async projection) |

Liftlog is a mix, which is typical: **writes are PC/EC** (KurrentDB quorum, expected revisions), **reads are PA/EL** (projections can lag; queries still answer). CQRS lets you make this choice per side instead of once for the whole system.

---

## 5. Delivery guarantees

When system A sends a message to B over an unreliable network, there are three possible guarantees:

- **At-most-once**: send once, never retry. Messages can be lost, never duplicated. Fine for metrics.
- **At-least-once**: retry until acknowledged. Messages are never lost, but can be duplicated (the ack was lost, not the message).
- **Exactly-once delivery**: impossible in general. This is the Two Generals problem: no finite exchange of messages over a lossy channel lets both sides be sure the other knows.

What systems sell as "exactly-once" is **effectively-once processing**:

> at-least-once delivery + idempotent processing = effectively-once

KurrentDB catch-up subscriptions deliver at least once. Your projection makes it effectively-once with the transactional checkpoint (lesson 07). HTTP clients retry at least once. Your API makes it effectively-once with idempotency keys.

### The dual-write problem and the outbox

A related trap: a handler that writes to Postgres **and** publishes to a message broker. Whichever happens second can fail after the first succeeded. You cannot commit two systems atomically without distributed transactions.

The **transactional outbox** fixes it: write the message into an `outbox` table in the same database transaction as the state change; a separate relay reads the outbox and publishes at least once. Event sourcing gets this for free: the event store append *is* the single write, and subscriptions are the relay.

---

## 6. Back-pressure

A system under more load than it can handle has three options: buffer, drop, or slow the producer. **Back-pressure** is the third: signal upstream to slow down.

Unbounded buffers are the classic failure. A queue that grows without limit turns overload into memory exhaustion, and every queued request waits longer than its client's timeout. The system does work no one is waiting for.

**Little's law** gives the intuition: `L = λ × W`. Items in the system equal arrival rate times time in the system. If arrivals exceed throughput, `L` grows without bound, and so does `W`, the latency.

Rules for services:

1. **Bound every queue.** `tokio::sync::mpsc::channel(n)`, never `unbounded_channel()` on a request path.
2. **Decide what full means.** `send().await` waits (propagates back-pressure to the caller). `try_send()` fails fast (sheds load). On an HTTP path, prefer fail-fast: return `503` with `Retry-After`, or `429` if a specific client exceeds its quota.
3. **Limit concurrency at the edge.** tower's `ConcurrencyLimitLayer` plus `LoadShedLayer` (lesson 03).
4. **Let back-pressure flow end to end.** A KurrentDB subscription consumer that writes to Postgres slower than events arrive should slow its reads, not buffer in memory. Pull-based streams do this by design: you only `next().await` when ready.

`503` versus `429`: `503 Service Unavailable` says "I am overloaded". `429 Too Many Requests` says "*you* are sending too much". Both should carry `Retry-After`.

---

## 7. Retries with exponential backoff and jitter

Retries turn transient failures into successes. Done carelessly, they turn a small outage into a big one.

### What to retry

Retry only when **all** are true:

- The error is **transient**: timeout, connection reset, `503`, `429`, a concurrency conflict.
- The operation is **idempotent**, or protected by an idempotency key.
- The **deadline** has not passed.

Never retry `400`, `401`, `403`, `404`, `422`: the same request will fail the same way.

### Exponential backoff

Wait longer after each failure: `delay = min(cap, base × 2^attempt)`. With base 100 ms and cap 5 s: 100, 200, 400, 800, 1600, 3200, 5000, 5000 ms. This gives a struggling dependency room to recover.

### Jitter

Backoff alone is not enough. If a thousand clients fail at the same moment, they all retry at 100 ms, then all at 200 ms: synchronized waves that knock the dependency over again. **Jitter** spreads them out. Three common variants (from the AWS Architecture Blog, "Exponential Backoff and Jitter"):

| Variant | Formula | Notes |
|---|---|---|
| Full jitter | `random(0, min(cap, base × 2^n))` | Best spread; simplest. Recommended default. |
| Equal jitter | `d = min(cap, base × 2^n); d/2 + random(0, d/2)` | Keeps a minimum wait. |
| Decorrelated jitter | `min(cap, random(base, prev × 3))` | Depends on the previous delay, not the attempt. |

Keep the random source **injectable**. Your backoff function takes a number in `[0, 1)` as a parameter; production passes a random value, tests pass `0.5`. Pure functions are testable functions.

### Retry amplification and budgets

If each of three layers retries 3 times, one user request can become 3 × 3 × 3 = 27 calls to the database. Under an outage, retries multiply load exactly when capacity is lowest.

Defences:

- **Retry at one layer**, usually the one closest to the failing dependency. Other layers fail fast.
- **Cap attempts** (3 total is typical) and **cap delay**.
- **Retry budgets**: allow retries only while they are under, say, 10% of recent requests. When the dependency is truly down, retries stop automatically. tower has `tower::retry::budget` for this.
- **Circuit breakers**: after N consecutive failures, stop calling for a cool-down period and fail immediately.

### Deadlines, not just timeouts

A timeout bounds one attempt. A **deadline** bounds the whole operation, retries included. If the client gives up after 2 s, retrying at 2.5 s is wasted work. Compute the remaining time before each attempt and stop when it runs out. Propagate the deadline downstream where you can.

### Concurrency conflicts are retries too

Optimistic concurrency in the command handler (load → decide → append with expected revision) is a retry loop. A wrong-expected-revision conflict is transient: reload and decide again. It is also cheap and local, so it needs few attempts and little or no backoff. Only when the attempts run out does it become a `409` for the client.

---

## Practice

- Exercises: `idempotency` (fingerprint, key parsing, the store, the HTTP handler), `resilience` (backoff, jitter, retry policy, async retry, bounded ingress).
- Challenges: the single-flight cache and the retry budget in `challenges.md`.

**Key points**

- Cache-aside with TTLs and delete-on-write is the safe default; protect hot keys from stampedes. In CQRS, a read model is already a cache.
- Idempotency keys make `POST` retry-safe: fingerprint the request, claim the key atomically, cache 2xx and 4xx, forget 5xx, expire entries.
- Say which consistency model and which session guarantees you provide; "eventual" alone is not an answer.
- CAP is about behaviour during partitions; PACELC adds the latency/consistency trade-off in normal operation. CQRS lets reads and writes choose differently.
- Exactly-once is effectively-once: at-least-once delivery plus idempotent processing.
- Bound every queue and fail fast under overload; retry only transient errors on idempotent operations, with jittered exponential backoff, a small attempt cap, and an overall deadline.
