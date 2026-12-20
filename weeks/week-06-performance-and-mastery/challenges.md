# Week 6 Challenges

## What you will learn

- To run performance experiments end to end and defend the conclusions.
- To design and verify larger unsafe abstractions.
- To build tooling (macros, CI checks) that a team would actually use.
- To practise staff-level design writing.

These are optional, open-ended problems. No starter code. Each one is a good story for an interview ("tell me about a time you made something faster"). Write a short `NOTES.md` for each challenge you do: question, method, numbers, conclusion.

---

## 1. Vec vs LinkedList vs VecDeque, honestly ★★☆

Benchmark three operations at sizes 10, 1,000, 100,000, and 10,000,000: sequential sum, insert in the middle, and pop from the front. Use `Vec`, `VecDeque`, and `LinkedList`.

- Plot or tabulate the results. Where does each structure win?
- For "insert in the middle", include the cost of *finding* the middle.
- Explain each result in terms of cache lines, prefetching, and allocation.

## 2. The cost of `Arc` and `clone` ★★☆

Liftlog handlers often clone `Arc<AppState>`. Write benchmarks for: cloning an `Arc` on one thread; cloning the same `Arc` from 8 threads at once; cloning a `String` of 32 bytes; and passing `&AppState` instead.

- Explain why contended `Arc::clone` is slower than uncontended (hint: one cache line, atomic increments, cache-coherence traffic).
- When does it matter in an axum service? When does it not?

## 3. A lock-free single-producer single-consumer queue ★★★

Build `SpscQueue<T>` with a fixed capacity, using `AtomicUsize` head and tail indices over a `Box<[UnsafeCell<MaybeUninit<T>>]>`.

- Split it into `Producer<T>` and `Consumer<T>` handles so the type system enforces one of each.
- Choose memory orderings and justify each one in a comment (`Acquire`/`Release` pairs).
- Pad head and tail to separate cache lines and measure the difference (false sharing).
- Test under Miri, which checks some data races. Then compare throughput with `std::sync::mpsc` and `crossbeam::channel`.

## 4. An arena allocator for parsing ★★★

Write a bump arena: `Arena::alloc<T>(&self, value: T) -> &mut T`. Allocate chunks of 64 KiB; never move existing values.

- Why can `alloc` take `&self` and return `&mut T`? What makes that sound?
- What happens to `Drop` types? Either forbid them (`T: Copy`) or record drop functions and run them when the arena drops.
- Use it to parse 100,000 events into a borrowed AST and compare with a `Box`-per-node version.

## 5. A `#[derive(EventName)]` procedural macro ★★★

This challenge needs the `syn`, `quote`, and `proc-macro2` crates, which are outside the course's approved list. Do it in a separate scratch repository, not the capstone.

- For an enum, generate `fn event_type(&self) -> &'static str` per variant.
- Support `#[event(rename = "SetLogged.v2")]` on variants.
- Emit a spanned compile error for structs with no variants.
- Compare compile times of the capstone with and without the derive (`cargo build --timings`).

Then write a one-page recommendation: should Liftlog use it? (A good answer may be "no".)

## 6. Zero-copy event decoding ★★☆

Deserialize `SetLogged` from a `&[u8]` into a struct that borrows: `exercise_id: &'a str`. Use `#[serde(borrow)]`.

- Measure allocations and time against the owned version.
- What happens when a string contains an escape sequence (`\"`)? Look at `Cow<'a, str>` with `#[serde(borrow)]`.
- Where in Liftlog would this help, and where would the lifetime spread too far?

## 7. Snapshot policy experiment ★★☆

In the capstone, build a synthetic `session-<uuid>` stream of 10,000 events (200 `SetLogged`, the rest `SetCorrected`). Measure load time with no snapshot, and with snapshots in `session_snapshot-<uuid>` every 50, 200, and 1,000 events. Include the network round trips to KurrentDB (one read for the snapshot, one for the tail).

- Find the snapshot interval that keeps p99 load time under 5 ms.
- Compare with "closing the books": what would a model change look like?
- Write the result as an ADR in `capstone/docs/adr/`.

## 8. CI that catches performance regressions ★★★

Add a CI job that runs one Criterion benchmark on every pull request and fails if it regresses by more than 10% against `main`.

- How do you deal with noisy shared CI runners? Research instruction-count benchmarking (for example, `iai-callgrind`) as an alternative to wall-clock time.
- What threshold avoids false alarms while catching real regressions?

## 9. Staff design document ★★★

Write a 2–3 page design document: "Multi-tenant Liftlog for gyms". Gyms have coaches and athletes; data must be isolated per gym; a few gyms have 10,000 members.

Cover: stream naming and tenancy, read-model isolation (schema per tenant vs row-level security), noisy neighbours, data export and deletion (GDPR), and a migration plan from the single-tenant M6 system. End with open questions and a recommendation.
