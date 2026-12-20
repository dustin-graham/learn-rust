# Week 5 Challenges

**What you will learn**

- How to turn the week's principles into working components without a template.
- How to design for failure: overload, crashes, races, and stale data.
- How to argue a design in system-design-interview style.

These are harder and more open than the exercises. There is no starter code. Create a scratch crate (`cargo new --lib week05-challenges`) or work inside your capstone. Each challenge lists what "done" means. Pick at least three; do challenge 1 or 2 and one design kata.

Difficulty: ★★☆ solid, ★★★ hard, ★★★★ stretch.

---

## 1. A retry budget as a tower layer ★★★

Retries multiply load during outages (`fundamentals.md` §7). Build a `RetryBudget`:

- Every request **deposits** 0.1 tokens; every retry **withdraws** 1 token. A retry is allowed only if a token is available. So retries stay under about 10% of traffic.
- Deposits expire after a window (10 s), so an old burst of successes does not fund a new outage.
- Wrap it in a `tower::Layer` around an outbound client `Service` whose errors implement your `Transient` trait. Use decorrelated jitter for delays: `min(cap, random(base, prev * 3))`.

**Done when:** tests with paused time show (a) transient failures are retried with growing, jittered delays; (b) under 100% failure, total calls stay under 1.1× the request count; (c) permanent errors are never retried.

## 2. Single-flight cache with stale-while-revalidate ★★★

Extend the cache sketch in `fundamentals.md` §1:

- Concurrent misses for one key run the loader once.
- After `soft_ttl`, return the stale value immediately and refresh in a background task (only one refresh per key).
- After `hard_ttl`, block on a fresh load.
- If a refresh fails, keep serving the stale value until `hard_ttl` and log a warning.

**Done when:** tests prove one loader call for 100 concurrent misses, one background refresh for 100 concurrent stale reads, and correct behaviour at each TTL boundary (use paused time).

## 3. Postgres idempotency store ★★★

Turn `idempotency::IdempotencyStore` into SQL.

- Write the migration: key, scope (athlete or client id), fingerprint, status, response status, response body (`JSONB`), timestamps.
- `begin` is a single statement using `INSERT ... ON CONFLICT DO NOTHING RETURNING`, plus a `SELECT` when the insert did not happen. Explain why the insert must come first.
- Handle the expiry case without a race: two requests for an expired key must not both proceed. (Hint: `UPDATE ... WHERE completed_at < now() - ttl RETURNING`.)
- A cleanup job deletes expired rows in batches of 1,000 without long locks.

**Done when:** an `#[ignore]` integration test fires 20 concurrent requests with the same key at the real handler and the command runs exactly once.

## 4. Per-client rate limiting ★★☆

Write a tower layer that limits each client (by `x-api-key` header) with a token bucket: capacity 20, refill 5 per second. Over-limit requests get `429 Too Many Requests` with a `Retry-After` header computed from the refill rate. Buckets for idle clients are evicted so memory stays bounded.

**Done when:** tests with paused time show bursts of 20 pass, the 21st fails with the right `Retry-After`, and refill works.

## 5. Circuit breaker ★★★

Model a circuit breaker as a pure state machine first:

```text
Closed --(N consecutive failures)--> Open --(cool-down elapsed)--> HalfOpen
HalfOpen --(probe succeeds)--> Closed
HalfOpen --(probe fails)-----> Open
```

Write `fn on_result(&mut self, ok: bool, now: Instant)` and `fn allow(&mut self, now: Instant) -> bool` with no I/O. Property-test the invariants (only one probe in `HalfOpen`; `Open` rejects until the cool-down). Then wrap it in a tower layer around the KurrentDB adapter and map "open" to `503`.

## 6. Partitioned projections ★★★★

One worker cannot keep up with a replay of 50 million events. Run N workers for one read model:

- Each worker subscribes to `$all` and handles only events whose aggregate id hashes to its partition.
- Each partition has its own checkpoint row (`weekly_volume#0` ... `weekly_volume#3`).
- Explain in writing which ordering guarantees remain and which are lost, and why `weekly_volume` is still correct.
- What happens when you change N from 4 to 8? Design the migration.

**Done when:** a replay with 4 partitions produces a read model identical to the single-worker result (compare with a SQL `EXCEPT` query).

## 7. Zero-downtime read-model migration ★★★

You need to add `best_set_reps` to `personal_records` and change how ties are broken. Plan and execute a blue/green rebuild:

1. Create `personal_records_v2` and a new projection name with its own checkpoint.
2. Run both projections in parallel until v2 catches up.
3. Switch the query handler with a config flag; then drop v1.

**Done when:** you can describe each step's failure mode (crash mid-rebuild, deploy rollback) and the system serves correct records throughout.

## 8. ISO week without a date library ★★☆

`weekly_volume` groups by ISO week (`2026-W14`). Implement `fn iso_week(year: i32, month: u32, day: u32) -> (i32, u32)` from scratch, then compare against `chrono`'s `IsoWeek` for every day from 1970 to 2100.

Hint: compute the day of the year and the weekday (Sakamoto's or Zeller's algorithm). Week 1 is the week with the year's first Thursday. Days near New Year can belong to the previous or next ISO year.

---

## Design katas

Write one page per kata: a diagram, the data model, the consistency choice, and failure modes. Then explain it out loud in 10 minutes, as in an interview.

### Kata A — Global leaderboard ★★★

"Show the top 100 athletes by estimated squat 1RM, worldwide, updated within a minute." 10 million athletes, 50,000 sets logged per minute at peak.

Address: the read model (a sorted structure? a materialized table with an index? Redis sorted set?), how corrections that *lower* a record are handled, caching and HTTP cache headers, what PACELC choice you make and why, and how you rebuild it.

### Kata B — Coach notifications ★★★

"When an athlete sets a new personal record, notify their coach by push notification. Never notify twice. Never miss one."

Address: where the "new PR" decision is made (projection? process manager?), at-least-once delivery to a push provider that is *not* idempotent, the outbox pattern, deduplication keys, and what "never miss" costs you.

### Kata C — Offline-first mobile logging ★★★★

"Athletes log sets in a basement gym with no signal. The app syncs later." Two devices may log for the same session.

Address: client-generated ids and idempotency keys, ordering of `SetLogged` from two devices, conflicts (`SetCorrected` on a set the other device deleted), what `decide` must accept or reject, and how the server reports partial failures of a batch upload.
