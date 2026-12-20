# Week 6 Fundamentals — Performance reasoning and system design

## What you will learn

- A repeatable profiling method, with Amdahl's law and percentiles to keep you honest.
- How the memory hierarchy changes which algorithm is "fast".
- Amortized analysis: aggregate and accounting methods, applied to `Vec`, `HashMap`, and `VecDeque`.
- A system design interview framework, applied end to end to an event-sourced system.

---

## Part 1 — A profiling method

Lesson 02 covered the tools. This part covers the reasoning that tells you where to point them.

### Start from a number

"Make it faster" is not a goal. "p99 latency of `POST /sessions/{id}/sets` under 20 ms at 200 requests per second on one 2-vCPU instance" is. A goal needs:

- **A metric.** Latency at a percentile, throughput, memory, or cost.
- **A workload.** Which requests, what data sizes, what concurrency.
- **An environment.** Release build, realistic hardware, warm caches or cold.

### Percentiles, not averages

Latency distributions have long tails. An average hides them. If 99 requests take 5 ms and one takes 2 s, the mean is 25 ms. That describes no request. Report p50 (typical), p99 (bad), and max (worst seen).

Tail latency compounds. A page that calls 10 services, each with a 1% chance of being slow, is slow about 10% of the time (1 − 0.99¹⁰ ≈ 0.096).

### Amdahl's law: know the ceiling before you start

If a part of the work takes fraction `p` of the total and you make it `s` times faster, the overall speedup is:

```text
speedup = 1 / ((1 - p) + p / s)
```

If deserialization is 30% of rehydration time and you make it infinitely fast, the best overall speedup is 1 / 0.7 ≈ 1.43×. That is the ceiling. Before optimizing, check that the ceiling is worth the effort.

### Little's law: concurrency, throughput, latency

For a stable system: `L = λ × W`. Items in the system (L) equal arrival rate (λ) times time in the system (W). At 200 requests per second and 50 ms each, 10 requests are in flight on average. If your connection pool has 5 connections, requests queue. Little's law sizes pools, channels, and worker counts.

### The loop

1. **Observe** with metrics and traces. Is the time CPU, I/O, or waiting on locks or pools?
2. **Hypothesize** from the data, not from intuition.
3. **Experiment.** Change one thing. Use a benchmark with a saved baseline.
4. **Verify** in the realistic environment. A micro-benchmark win can vanish under real load.
5. **Record** the result, including failed experiments. They save the next engineer a week.

> **Pitfall:** Optimizing what you can measure easily instead of what matters. A 3× faster `evolve` does nothing when 95% of the request is a KurrentDB round trip.

---

## Part 2 — Memory hierarchy and locality

### Big-O ignores constants. Hardware does not.

Big-O counts operations as if each costs the same. On real hardware, a cache hit costs about 1 ns and a main-memory access about 100 ns. That factor of 100 often decides which data structure wins.

Two kinds of locality make caches work:

- **Spatial locality:** after you touch address `a`, you will soon touch `a + 8`. Caches load 64-byte lines, and the prefetcher streams sequential lines ahead.
- **Temporal locality:** after you touch `a`, you will touch it again soon. It is still in cache.

### Consequences you can use

**Linear search beats binary search on small arrays.** For under ~64 small elements, a linear scan over a contiguous array often wins. It has no unpredictable branches and stays in one or two cache lines.

**A `Vec` beats a linked list for nearly everything.** Even "insert in the middle" is often faster on a `Vec` for thousands of elements: the shift is one sequential `memmove`, while finding the position in a list costs a cache miss per node. Rust's standard library documentation says this directly. Use `VecDeque` for queues.

**B-trees beat binary trees.** `BTreeMap` stores many keys per node (B = 6 in std, so up to 11 keys). One node fetch brings several keys into cache. A red-black tree fetches one key per cache miss. This is why Rust's ordered map is a B-tree.

**Hash maps have a locality cost too.** A lookup is O(1), but each lookup is likely a cache miss on a large table. For a few dozen entries, a sorted `Vec` with binary search, or even linear search, may be faster.

**Struct size matters.** Smaller elements mean more per cache line. Shrinking a hot struct from 48 to 32 bytes can speed up a scan by a third. Boxing rare large variants and using niches (lesson 03) help.

### A worked comparison

Count how many sets exceed a load (in grams, as Liftlog stores it):

```rust
use std::collections::LinkedList;

fn count_heavy_vec(loads_grams: &[u32], threshold: u32) -> usize {
    loads_grams.iter().filter(|&&g| g > threshold).count()
}

fn count_heavy_list(loads_grams: &LinkedList<u32>, threshold: u32) -> usize {
    loads_grams.iter().filter(|&&g| g > threshold).count()
}

fn main() {
    let v: Vec<u32> = (0..1_000).map(|i| i * 250).collect();
    let l: LinkedList<u32> = v.iter().copied().collect();
    assert_eq!(count_heavy_vec(&v, 100_000), count_heavy_list(&l, 100_000));
}
```

Both are O(n). On a million elements the `Vec` version is typically 5–20× faster: 16 `u32`s per cache line and a vectorized loop, versus one node allocation per element scattered across the heap. Write the benchmark and check on your machine (challenge 1).

---

## Part 3 — Amortized analysis

Some operations are usually cheap and occasionally expensive. `Vec::push` is O(1) most of the time, but O(n) when it must reallocate and copy. Amortized analysis bounds the **total** cost of a sequence of operations, then divides by the count.

### Aggregate method: `Vec` doubling

Start with capacity 1. Double when full. Push `n` elements, with `n` a power of two. Copies happen when the vector grows from 1 to 2, 2 to 4, ..., n/2 to n:

```text
total copies = 1 + 2 + 4 + ... + n/2 = n - 1 < n
```

So `n` pushes cost at most `n` writes plus fewer than `n` copies: O(n) total, **O(1) amortized** per push.

What if you grow by a constant amount instead, say +10 each time? Copies are `10 + 20 + 30 + ... + n`, about n²/20. That is O(n) amortized per push: quadratic overall. **Geometric growth is what makes amortized O(1) possible.** The factor does not need to be 2; any factor above 1 works. Rust's `Vec` currently doubles. Some allocators prefer 1.5 so freed blocks can be reused.

You can count reallocations directly (exercise V1 asserts exactly 9 allocations for 1,000 pushes from capacity 4):

```rust
fn main() {
    let mut v: Vec<u64> = Vec::new();
    let mut reallocations = 0;
    let mut last_capacity = v.capacity();
    for i in 0..1_000 {
        v.push(i);
        if v.capacity() != last_capacity {
            reallocations += 1;
            last_capacity = v.capacity();
        }
    }
    println!("{reallocations} reallocations for 1000 pushes");
}
```

### Accounting method: pay in advance

Charge each push 3 "coins". One pays for the write. Two are saved with the element. When the vector doubles from `k` to `2k`, the `k/2` elements pushed since the last growth have saved `k` coins. That pays for copying all `k` elements. The bank never goes negative, so 3 coins per push, O(1), covers everything.

The accounting method is useful in interviews because you can explain it in two sentences.

### Amortized is not worst-case

Amortized O(1) means the **average over a sequence** is constant. A single push can still take O(n). For a latency-sensitive service, that spike matters: a `Vec` of 10 million events reallocating copies 80 MB in one call.

Mitigations:

- `Vec::with_capacity` or `reserve` when you know the size.
- Bounded structures (a ring buffer) when the size has a natural cap.
- Incremental resizing (some hash maps move a few buckets per operation instead of all at once).

### Other amortized structures you use

| Structure | Operation | Amortized | Worst case | Why |
|---|---|---|---|---|
| `Vec` | `push` | O(1) | O(n) | Doubling |
| `VecDeque` | `push_back`, `push_front` | O(1) | O(n) | Ring buffer that doubles |
| `HashMap` | `insert` | O(1) expected | O(n) | Rehash on growth (load factor 7/8 in hashbrown) |
| `String` | `push_str` | O(len) amortized | O(n) | Same as `Vec<u8>` |
| `BinaryHeap` | `push` | O(log n) | O(n) | Backed by a `Vec` |

> **Coming from Java/Kotlin:** `ArrayList` grows by 1.5× and `HashMap` rehashes at load factor 0.75. Same ideas, same analysis.

### Amortization in event sourcing

Snapshots are an amortization decision. Taking a snapshot every `k` events costs one snapshot write per `k` appends. It bounds rehydration to at most `k` events plus one snapshot read. Pick `k` from measurements: the cost of folding `k` events versus the cost of writing a snapshot.

---

## Part 4 — System design interviews, applied to event sourcing

Senior and staff Rust interviews almost always include a design round. Interviewers test whether you can turn a vague problem into a sound design, make trade-offs explicit, and go deep where it matters.

### A seven-step framework

Spend roughly these proportions of a 45–60 minute session:

1. **Clarify requirements (5–8 min).** Functional: what must it do? Non-functional: scale, latency, consistency, durability, availability, cost, compliance. Write them down where the interviewer can see them.
2. **Estimate (3–5 min).** Users, requests per second (peak, not average), data per event, storage per year, read/write ratio. Round aggressively. The goal is orders of magnitude.
3. **Define the API (3–5 min).** Commands and queries. Idempotency keys. Error cases.
4. **Model the data (5–8 min).** Entities, aggregates, consistency boundaries. In event sourcing: streams, events, and read models.
5. **Sketch the high-level architecture (5–8 min).** Boxes and arrows. Write path and read path separately.
6. **Deep dive (15–20 min).** Pick the two or three hardest parts. Usually the interviewer steers. Discuss alternatives and choose.
7. **Failure modes and evolution (5 min).** What breaks? How do you detect it? How does the design change at 10× scale, or when requirements change?

### Applying it: "Design Liftlog for a million athletes"

**1. Requirements.**
Functional: athletes start sessions, log sets, complete sessions. They see history, personal records, and weekly volume. Coaches publish plans.
Non-functional: logging a set must feel instant (p99 < 200 ms end to end); records may lag a few seconds; no logged set may ever be lost; full audit history; mobile clients retry on flaky networks.

**2. Estimates.**
1 M registered athletes, 100 k daily active. Each logs about 20 sets per session. That is 2 M `SetLogged` events per day, about 25 per second on average. Peaks after work hours are perhaps 10× the average: 250 per second. Each event is about 300 bytes with metadata, so 600 MB per day, roughly 220 GB per year. This is modest. One well-provisioned KurrentDB cluster handles it. Say so: it shows you can tell when scale is not the hard part.

**3. API.**
`POST /sessions` (start), `POST /sessions/{id}/sets` (log), `POST /sessions/{id}/complete`. Every command accepts a client-generated `Idempotency-Key` header, as in M5. Queries: `GET /athletes/{id}/sessions`, `GET /athletes/{id}/records`, `GET /athletes/{id}/volume?from=2026-W10&to=2026-W14`.

**4. Data model.**
Aggregates and streams: `session-<uuid>`, `workoutplan-<uuid>`, `exercise-<uuid>`. The consistency boundary is one session: rules like "no sets after completion" need only that stream. Personal records span sessions, so they are a **read model**, not an invariant enforced at write time. That choice avoids cross-aggregate transactions.

**5. Architecture.**

```text
client ──HTTP──▶ api (axum) ──▶ application (decide) ──append(expected rev)──▶ KurrentDB
                                                                                 │
                         catch-up subscription ($all, filtered) ◀────────────────┘
                                    │
                         projection workers ──▶ Postgres read models (+ checkpoints)
                                    ▲
client ──HTTP── GET ──▶ api ── query ──┘
```

Write path: load stream, fold, `decide`, append with expected revision, retry on conflict. Read path: queries hit Postgres only.

**6. Deep dives** (pick what the interviewer cares about):

- **Idempotency.** A retried `POST /sets` must not log the set twice. Options: store the key and the response (M5 does this in Postgres); derive the event id deterministically from the key (KurrentDB deduplicates an append whose event ids it has just seen, but only within a recent window); or record processed command ids in the aggregate state. Discuss the window limits of each.
- **Concurrency.** Two devices log to the same session. Expected revision detects the conflict. The handler reloads, re-runs `decide`, and appends again. Contention on one session is tiny, so optimistic concurrency fits.
- **Projection lag and read-your-writes.** The client logs a set, then reads history; the projection may lag. Options: return the new state in the command response; return the commit position and let the query wait until the projection checkpoint passes it; or have the UI update optimistically.
- **Projection correctness.** At-least-once delivery means projections see duplicates. Make them idempotent: store the last processed position per projection in the same Postgres transaction as the read-model update.
- **Rebuilds.** A new read model replays `$all` from the start. At 220 GB per year this takes time. Run the rebuild into a new table, then switch.
- **Schema evolution.** Upcasting in the infrastructure layer; readers deploy before writers (lesson 11).
- **Hot paths.** Rehydration of a session is short (at most about 200 sets, plus a few corrections). Snapshots probably do not pay off; M6 asks you to prove that with a benchmark. If plans grow to thousands of events, consider snapshots or closing the books.

**7. Failure modes and evolution.**

| Failure | Effect | Mitigation |
|---|---|---|
| KurrentDB leader fails | Writes fail for seconds | 3-node cluster, client retries with backoff, idempotent commands |
| Projection worker crashes | Read models go stale | Checkpointing; restart resumes; alert on lag |
| Poison event (cannot deserialize) | Projection stops | Fail loudly, alert, fix the upcaster; never silently skip |
| Postgres down | Queries fail, writes still succeed | Degrade reads; writes stay available because the source of truth is KurrentDB |
| Traffic 10× | Command latency rises | Stateless API scales horizontally; partition projections by stream category |

### What interviewers listen for

- You **ask** before you design. You write down requirements and numbers.
- You separate the **write model** from **read models** and explain why.
- You name **consistency boundaries** and avoid distributed transactions.
- You discuss **idempotency, ordering, and at-least-once delivery** without being prompted.
- You make **trade-offs explicit**: "I chose X because of requirement Y; if Y changes, I would switch to Z."
- You know when event sourcing is the **wrong** choice: simple CRUD with no audit or temporal queries, or teams without the operational experience.

The interview prep folder (`interview-prep/system-design.md`) has three full prompts to practise with.

## Key points

- Start performance work from a number, a workload, and an environment. Report percentiles.
- Amdahl's law sets the ceiling; Little's law sizes pools and queues.
- Cache behaviour often dominates Big-O for in-memory work. Prefer contiguous data.
- Geometric growth gives amortized O(1) appends; amortized is not worst-case.
- In design interviews: requirements, estimates, API, data model, architecture, deep dives, failure modes.
- In event-sourced designs, talk about streams as consistency boundaries, idempotency, projection lag, and schema evolution.
