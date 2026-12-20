# Week 4: Concurrency and Async

**What you will learn**

- Write multi-threaded code with `std::thread`, `move` closures, and scoped threads, and explain how `Send` and `Sync` rule out data races.
- Share state with `Arc<Mutex<T>>`, `RwLock`, `Condvar`, and atomics (with the right memory ordering), and pass messages with `mpsc` and `crossbeam`.
- Parallelize CPU-bound work with `rayon`.
- Explain futures, `poll`, wakers, executors, and `Pin`, and write async code on the tokio runtime: tasks, `JoinSet`, `spawn_blocking`, timeouts.
- Coordinate tasks with `tokio::sync` channels and `select!`, reason about cancellation safety, and shut down gracefully.
- Use `Stream`s, and design async traits with `Send` futures and a deliberate answer to dyn compatibility.
- Explain event sourcing in depth (streams, revisions, expected version, `$all`, catch-up vs persistent subscriptions, idempotent appends, correlation and causation ids) and use KurrentDB from Rust with the `kurrentdb` crate.
- Build concurrent data structures: an LRU cache, a sharded map, rate limiters, and a bounded producer/consumer queue, and prevent deadlocks with lock ordering.
- Build capstone milestone M4: an async `EventStore` on KurrentDB with projections fed by a catch-up subscription.

Budget: about 20–25 hours. Five study days of about 4 hours, plus a weekend capstone block of about 8 hours. This is the densest week of the course. Days 3 and 4 matter most; protect that time. Items marked **Stretch** (exercise 38, some fundamentals sections, some challenges, some capstone items) are optional this week. Come back to them before interviews.

From day 5 you need Docker for KurrentDB. Check [docs/setup.md](../../docs/setup.md) before then. Type every example by hand.

## Materials

| File | What it is |
|---|---|
| [lessons/01-threads-and-move.md](lessons/01-threads-and-move.md) | `thread::spawn`, `JoinHandle`, `move`, `'static`, scoped threads, threads vs async |
| [lessons/02-send-and-sync.md](lessons/02-send-and-sync.md) | `Send`, `Sync`, auto traits, the errors, `Send` futures |
| [lessons/03-shared-state-and-channels.md](lessons/03-shared-state-and-channels.md) | `Arc<Mutex<T>>`, `RwLock`, poisoning, `Condvar`, `std::sync::mpsc`, `crossbeam` |
| [lessons/04-atomics-and-memory-ordering.md](lessons/04-atomics-and-memory-ordering.md) | Atomics, CAS loops, `Relaxed`/`Acquire`/`Release`/`SeqCst` |
| [lessons/05-rayon.md](lessons/05-rayon.md) | `par_iter`, `fold`/`reduce`, `join`, parallel sorts, rayon vs async |
| [lessons/06-async-fundamentals.md](lessons/06-async-fundamentals.md) | `Future`, `poll`, wakers, laziness, state machines, `Pin`, `join!` |
| [lessons/07-tokio-runtime-and-tasks.md](lessons/07-tokio-runtime-and-tasks.md) | Runtime flavors, `spawn`, `JoinSet`, blocking, `spawn_blocking`, timeouts, testing |
| [lessons/08-tokio-sync-select-cancellation.md](lessons/08-tokio-sync-select-cancellation.md) | `mpsc`/`oneshot`/`broadcast`/`watch`, actors, async mutexes, `select!`, cancellation safety, graceful shutdown |
| [lessons/09-streams-and-async-traits.md](lessons/09-streams-and-async-traits.md) | `Stream`, `StreamExt`, `buffer_unordered`, `async fn` in traits, `Send` bounds, dyn compatibility |
| [lessons/10-event-sourcing-in-depth.md](lessons/10-event-sourcing-in-depth.md) | Streams, revisions, `$all`, expected version, idempotency, subscriptions, metadata |
| [lessons/11-kurrentdb-with-rust.md](lessons/11-kurrentdb-with-rust.md) | Docker, the `kurrentdb` 1.2 crate: append, read, errors, subscriptions |
| [fundamentals.md](fundamentals.md) | LRU cache, sharding, rate limiting, producer/consumer, deadlocks and lock ordering |
| [exercises/](exercises/README.md) | Crate `week04`: 40 exercises with tests, in 8 modules (exercise 38 is Stretch) |
| [challenges.md](challenges.md) | Open problems and design katas |
| [capstone.md](capstone.md) | Milestone M4: KurrentDB and async |
| [review.md](review.md) | Self-check quiz and senior interview questions |

## Schedule

Each day: read the lessons, type the examples, then do the exercises. Run `cargo test -p week04 <module>` after each exercise and `cargo clippy -p week04 --all-targets -- -D warnings` after each module. Exercise numbers refer to the table in [exercises/README.md](exercises/README.md).

### Day 1: Threads and thread safety (4 h)

- Lessons 01 and 02. For every `compile_fail` example, type it, read the full error, then fix it.
- Exercises 1–3 (`threads`).
- Lesson 03, first half (`Mutex`, `RwLock`, `Condvar`).
- Exercise 8 (`sync::CountDownLatch`).

### Day 2: Channels, atomics, rayon (4 h)

- Lesson 03, second half (channels). Exercises 4–5 (`threads`).
- Lesson 04. Exercises 6, 7, 10 (`sync`).
- Lesson 05. Exercises 11–13 (`parallel`).

### Day 3: Fundamentals (4 h)

- [fundamentals.md](fundamentals.md), sections 1–2. Exercises 14–15 (`LruCache`, `ShardedMap`). The LRU is the hardest exercise of the day: draw the pointers first.
- Sections 3–5. Exercises 16–19, then 9 (`Bank::transfer`).

### Day 4: Async foundations and tokio (4 h)

- Lessons 06 and 07. Exercises 20–25 (`async_basics`).
- Lesson 08. Exercises 26–30 (`channels`).

### Day 5: Streams, async traits, event sourcing, KurrentDB (4 h)

- Lesson 09. Exercises 31–33 (`streams`).
- Lesson 10. Exercises 34–37, 39, 40 (`event_store`). They rehearse the capstone without a server. Exercise 38 (`subscribe_all`) is Stretch.
- [review.md](review.md), part 1.

If day 5 runs over, finish the `event_store` exercises on the weekend before the capstone. They are the best preparation for it.

### Weekend: KurrentDB and capstone M4 (about 8 h)

- Lesson 11. Start KurrentDB (`cd capstone && docker compose up -d`), and run the lesson's first example in a scratch crate. Browse the stream in the UI at <http://localhost:2113>.
- [capstone.md](capstone.md), tasks 1–8. Do tasks 1–3 against the in-memory store first; only then add KurrentDB.
- [review.md](review.md), part 2. Answer each interview question aloud in under three minutes.
- If time remains, one [challenge](challenges.md). Challenge 7 (a bounded channel from scratch) is a common staff-level interview prompt.

## Checklist

You are ready for week 5 when you can tick every box.

**Threads and shared state**

- [ ] I can explain why `thread::spawn` needs `'static` and when to use `thread::scope` instead.
- [ ] I can define `Send` and `Sync` and read the compiler errors that mention them.
- [ ] I can choose between `Mutex`, `RwLock`, atomics, and channels for a given problem, and justify it.
- [ ] I can explain `Relaxed` vs `Acquire`/`Release` with an example.
- [ ] I use `rayon` for CPU-bound work and know why it must not run directly on an async worker.

**Async**

- [ ] I can explain how a future is polled and woken, and why futures are lazy.
- [ ] I can say what `Pin` is for and fix "cannot be unpinned" errors with `tokio::pin!` or `Box::pin`.
- [ ] I know the difference between `join!`, `spawn`, and `JoinSet`, and what dropping each one does.
- [ ] I never block a tokio worker; I know when to use `spawn_blocking`.
- [ ] I can pick the right `tokio::sync` channel and build an actor with `mpsc` + `oneshot`.
- [ ] I can explain cancellation safety and spot an unsafe `select!` branch.
- [ ] I can write an async trait with `Send` futures and explain the dyn-compatibility options.

**Event sourcing and KurrentDB**

- [ ] I can explain revision vs position, and each `StreamState`.
- [ ] I can describe the load–decide–append–retry loop and which errors it retries.
- [ ] I can explain how event ids make appends idempotent.
- [ ] I can compare catch-up and persistent subscriptions and pick one for a read model.
- [ ] I set correlation and causation ids correctly for command-caused and event-caused events.

**Fundamentals**

- [ ] I can implement an O(1) LRU cache in Rust from memory.
- [ ] I can compare token bucket, fixed window, and sliding window rate limiters.
- [ ] I can name the four deadlock conditions and prevent deadlock with lock ordering.

**Practice**

- [ ] All `week04` exercises pass, except the Stretch exercise 38 if you skipped it.
- [ ] Capstone M4 meets every acceptance criterion in [capstone.md](capstone.md).
- [ ] I answered every review question without opening the answer first, or I re-read the lesson.
