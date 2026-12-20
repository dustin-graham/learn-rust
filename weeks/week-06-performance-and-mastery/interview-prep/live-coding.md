# Live Coding Practice

## What you will learn

- To solve interview-sized Rust problems under time pressure while explaining your thinking.
- To choose types and signatures first, then fill in logic.
- To test as you go and handle edge cases without being prompted.
- To judge your own performance against an interviewer's rubric.

## How to practise

- Use a plain editor and a terminal. No completion, no search engine, no notes. `cargo check` and `cargo test` are allowed; most interviews allow a compiler.
- Start a timer. Talk out loud the whole time, even alone. Interviewers grade your reasoning, not only the result.
- Spend the first 3–5 minutes on clarifying questions and the API. Write the signatures and one test before any logic.
- When the timer ends, stop. Write down what is missing and how you would finish. Then finish it untimed and compare.
- No solutions are provided. Your tests are the judge. Re-do a problem a week later from scratch.

## The rubric interviewers use

Score yourself 1–4 on each line after every problem.

| Dimension | 1 (no hire) | 2 (weak) | 3 (senior hire) | 4 (staff/strong) |
|---|---|---|---|---|
| **Problem solving** | Starts coding blind | Needs hints for the approach | Clarifies, picks a sound approach, states complexity | Compares approaches, picks with a reason, anticipates follow-ups |
| **Rust fluency** | Fights the borrow checker, `clone`s everywhere | Works but unidiomatic | Idiomatic ownership, iterators, `Option`/`Result`, good signatures | Clean API design (borrowing vs owning, traits), no needless allocation, explains choices |
| **Correctness** | Does not run | Happy path only | Edge cases handled and tested | Proactively tests edge cases and invariants; property-style thinking |
| **Communication** | Silent | Explains when asked | Narrates decisions, checks in | Drives the session, manages time, summarizes trade-offs at the end |
| **Code quality** | One long function | Some structure | Small functions, clear names, no `unwrap` on fallible input | Production-ready: typed errors, docs on public items, easy to extend |

A "senior hire" is mostly 3s. A staff hire has several 4s, particularly in problem solving and communication.

---

## Problem 1 — Personal records from a set log (25 minutes) ★☆☆

Given a slice of logged sets `(athlete_id: u32, exercise_id: u32, reps: u16, load_grams: u32)`, return for each `(athlete, exercise)` the best estimated one-rep max in kilograms. Use Liftlog's Epley rule: `w × (1 + reps / 30)` for 2 or more reps, and exactly `w` for one rep.

**Constraints:**
- Ignore sets with `reps == 0` or `load_grams == 0`.
- Ties: the earlier set keeps the record.
- Output sorted by athlete, then exercise, for deterministic tests.
- O(n log n) or better.

**Follow-ups:** return the set index that produced each record; stream input from an iterator instead of a slice; handle 10⁹ sets that do not fit in memory; a later set is corrected to a lower load: what must you have kept?

## Problem 2 — In-memory event store with optimistic concurrency (40 minutes) ★★☆

Start from these signatures (they compile; the bodies are yours):

```rust
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedRevision {
    Any,
    NoStream,
    StreamExists,
    Exact(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: Uuid,
    pub event_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AppendError {
    WrongExpectedRevision {
        stream: String,
        expected: ExpectedRevision,
        actual: Option<u64>,
    },
}

#[derive(Default)]
pub struct MemoryStore {
    streams: HashMap<String, Vec<Event>>,
}

impl MemoryStore {
    /// Returns the revision of the last event in the stream after the append
    /// (`None` if the stream is still empty).
    pub fn append(
        &mut self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<Event>,
    ) -> Result<Option<u64>, AppendError> {
        todo!()
    }

    pub fn read(&self, stream: &str, from: u64) -> impl Iterator<Item = &Event> {
        // Replace this body too, if you like. It shows the lifetime works.
        self.streams
            .get(stream)
            .into_iter()
            .flat_map(move |events| events.iter().skip(from as usize))
    }
}
```

These are the same shapes as Liftlog's M3 store. Revisions start at 0.

**Constraints:**
- Wrong expected revision returns an error with expected and actual values.
- Appending an empty batch is a no-op that still checks the revision.
- Event ids are unique per stream: appending an event whose id is already present (a retry) must be idempotent, not a duplicate.

**Follow-ups:** make it thread-safe for concurrent appends to different streams with minimal contention; add a global `$all` position; add a subscription; what does `from as usize` do on a 32-bit target, and how would you fix it?

## Problem 3 — LRU cache (35 minutes) ★★☆

Implement `LruCache<K, V>` with `new(capacity: usize)`, `get(&mut self, key: &K) -> Option<&V>`, and `put(&mut self, key: K, value: V) -> Option<(K, V)>` (returns the evicted entry). Bound the impl with `K: Hash + Eq + Clone`. Both operations O(1) average.

**Constraints:**
- No `unsafe`. No external crates.
- `capacity == 0` must be handled.

**Hint for structure (not the solution):** consider a `HashMap` plus an index-based doubly linked list in a `Vec`.

**Follow-ups:** make `get` take `&self` (what changes?); make it thread-safe and discuss sharding; add TTLs.

## Problem 4 — Token bucket rate limiter (30 minutes) ★★☆

Implement `TokenBucket::new(capacity: u32, refill_per_sec: u32, now: Instant) -> Self` and `try_acquire(&mut self, now: Instant) -> bool`.

**Constraints:**
- Time is passed in, so tests are deterministic. No `sleep` in tests.
- No floating-point drift over long runs: think about how you store fractional tokens.
- Handle `now` going backwards (clock skew) without panicking.

**Follow-ups:** per-key limiter with bounded memory; a version shared across tokio tasks; how you would do it across many server instances.

## Problem 5 — Merge workout intervals (25 minutes) ★☆☆

Each session has `(start_minute, end_minute)`. Given a list, return total distinct training minutes per day and the merged intervals. Intervals may overlap or touch.

**Constraints:**
- Inputs are unsorted. `start <= end` is not guaranteed: reject invalid intervals with an error, do not panic.
- O(n log n).

**Follow-ups:** intervals crossing midnight; a streaming version for sorted input with O(1) memory.

## Problem 6 — Plan ordering with prerequisites (35 minutes) ★★☆

A workout plan lists exercises with "must come after" constraints (for example, mobility before squats). Return a valid order, or an error naming one cycle.

**Constraints:**
- Deterministic output: when several exercises are available, pick the smallest id first.
- Report the cycle as a list of ids, not just "cycle exists".
- O(V + E log V) or better.

**Follow-ups:** constraints change incrementally; how would you detect a new cycle without recomputing everything?

## Problem 7 — Bounded concurrent fetcher (40 minutes) ★★★

Write this function. Results must be in the input order.

```rust
use uuid::Uuid;

pub struct Data;

#[derive(Debug)]
pub enum FetchError {
    Timeout,
    Failed(String),
}

pub async fn fetch_all<F, Fut>(
    ids: Vec<Uuid>,
    max_in_flight: usize,
    fetch: F,
) -> Vec<Result<Data, FetchError>>
where
    F: Fn(Uuid) -> Fut,
    Fut: Future<Output = Result<Data, FetchError>>,
{
    todo!()
}
```

**Constraints:**
- Never more than `max_in_flight` fetches at once.
- One slow fetch must not block the others from starting.
- Each fetch has a 2-second timeout that produces `FetchError::Timeout`.
- Use `tokio` (and `futures` if you like). No unbounded spawning.

**Follow-ups:** cancel everything when the caller drops the future; retries with backoff; what changes if `fetch` is CPU-heavy? What bounds must you add to use `tokio::spawn` instead of `buffered`, and why (`Send + 'static`)? What happens if `max_in_flight == 0`?

## Problem 8 — Exercise name autocomplete (30 minutes) ★★☆

Build an index from exercise names. `suggest(prefix, k)` returns up to `k` names with that prefix, most popular first (each name has a popularity count).

**Constraints:**
- Case-insensitive prefix match on ASCII names.
- `suggest` must not scan all names: target O(len(prefix) + output) using precomputed data.
- Memory matters: discuss what you store per node.

**Follow-ups:** Unicode names; typo tolerance; updates to popularity while serving queries.

## Problem 9 — Streaming parser for a line protocol (35 minutes) ★★☆

Parse a byte stream of lines `SET <session> <exercise> <reps> <load_grams>\n` into events. Input arrives in arbitrary chunks (a line may be split across chunks).

**Constraints:**
- API: `push(&mut self, chunk: &[u8])` and `next_event(&mut self) -> Option<Result<SetLine, ParseError>>`, where `ParseError` carries the line number.
- Invalid lines produce errors with the line number; parsing continues after them.
- Avoid allocating per line where you can.

**Follow-ups:** make events borrow from the buffer instead of owning strings (what lifetime problem appears?); add back-pressure if the consumer is slow.

## Problem 10 — Aggregate with a typestate API (40 minutes) ★★★

Model a `WorkoutSession` so that invalid transitions do not compile:

- `Session<NotStarted>::start(...) -> Session<InProgress>`
- `Session<InProgress>::log_set(...) -> Result<Session<InProgress>, DomainError>`
- `Session<InProgress>::complete() -> Session<Completed>`
- `Session<Completed>` has no `log_set`.

Then write a `decide(state, command) -> Result<Vec<Event>, DomainError>` version for the same rules and compare.

**Constraints:**
- Rules (Liftlog's): fewer than 200 sets per session, reps 1..=100.
- Show one test per rule, and one `compile_fail` doc test proving `log_set` is unavailable after completion.

**Follow-ups:** which approach fits event sourcing better when the state is rebuilt from events at run time, and why? (This is the real question.)

---

## After each problem

Write three lines in a practice log:

1. What took longest, and why?
2. Which edge case did you miss until late (or entirely)?
3. One thing you will do differently next time.

## Key points

- Clarify, design signatures, write a test, then code. Out loud.
- Handle edge cases and errors without being asked; avoid `unwrap` on input.
- Score yourself with the rubric honestly; repeat weak problems from scratch.
- Follow-ups are where staff candidates separate themselves: practise them too.
