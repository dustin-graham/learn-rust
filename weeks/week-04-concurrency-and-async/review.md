# Week 4 review

**What you will learn**

- Check that you can explain this week's concepts without notes.
- Find the gaps to revisit before week 5.
- Practise senior-level answers on concurrency, async, and event sourcing.

Answer aloud or on paper first. Then open the answer.

## Part 1 — Self-check

**1.** What do `Send` and `Sync` mean? How are they related?

<details><summary>Answer</summary>

`T: Send` — a value of `T` can be moved to another thread. `T: Sync` — `&T` can be shared between threads. `T: Sync` exactly when `&T: Send`. Both are auto traits the compiler derives from the fields.
</details>

**2.** Why does `thread::spawn` require `F: 'static`, and how does `move` help?

<details><summary>Answer</summary>

The thread may outlive the caller's stack frame, so the closure may not borrow locals. `move` makes the closure own what it captures, so it holds no borrows.
</details>

**3.** What does `std::thread::scope` allow that `spawn` does not?

<details><summary>Answer</summary>

Borrowing non-`'static` data, including disjoint `&mut` pieces. All scoped threads are joined before `scope` returns, so the borrows provably outlive them.
</details>

**4.** Why is `Rc<T>` not `Send`? What replaces it?

<details><summary>Answer</summary>

Its reference count is a plain integer. Two threads cloning or dropping at once would corrupt it. `Arc<T>` uses an atomic count.
</details>

**5.** `Arc<RefCell<T>>` does not compile across threads. Why, and what do you use?

<details><summary>Answer</summary>

`Arc<T>` is `Send` only if `T: Sync`, and `RefCell` is not `Sync`. Use `Arc<Mutex<T>>` or `Arc<RwLock<T>>` (or atomics for single numbers).
</details>

**6.** What is lock poisoning?

<details><summary>Answer</summary>

If a thread panics while holding a `MutexGuard`, the mutex is marked poisoned and later `lock()` calls return `Err`. It signals that the data may be half-updated. `into_inner()` on the error recovers the guard if you can repair the data.
</details>

**7.** When does an `mpsc` receiver's `for msg in rx` loop end?

<details><summary>Answer</summary>

When every `Sender` (including clones) has been dropped and the queue is empty.
</details>

**8.** Which memory ordering do you use for a statistics counter, and which for a "data is ready" flag?

<details><summary>Answer</summary>

Counter: `Relaxed`. Flag: `Release` on the store and `Acquire` on the load, so the data written before the flag is visible after reading it.
</details>

**9.** What does rayon's `fold` return, and why do you need `reduce` after it?

<details><summary>Answer</summary>

A parallel iterator of partial accumulators, one per split of the work. `reduce` merges them into one result.
</details>

**10.** What happens when you call an `async fn` without `.await`?

<details><summary>Answer</summary>

Nothing runs. You get a future, and the compiler warns that futures do nothing unless awaited or polled.
</details>

**11.** What must a future do before returning `Poll::Pending`?

<details><summary>Answer</summary>

Arrange for `cx.waker()` to be woken when progress is possible. Otherwise it is never polled again.
</details>

**12.** What problem does `Pin` solve?

<details><summary>Answer</summary>

Async state machines can hold references into themselves. Moving them after the first poll would invalidate those references. `Pin` guarantees the value will not move (unless it is `Unpin`).
</details>

**13.** What is the difference between `tokio::join!` and `tokio::spawn`?

<details><summary>Answer</summary>

`join!` polls several futures concurrently inside the current task (never in parallel). `spawn` creates independent tasks the runtime can run in parallel on different workers; they need `Send + 'static`.
</details>

**14.** What happens to a task when you drop its `JoinHandle`? When you drop a `JoinSet`?

<details><summary>Answer</summary>

Dropping a `JoinHandle` detaches the task; it keeps running. Dropping a `JoinSet` aborts all its remaining tasks.
</details>

**15.** Name three things that block a tokio worker, and the fix for each.

<details><summary>Answer</summary>

`std::thread::sleep` → `tokio::time::sleep`. `std::fs` → `tokio::fs`. A long CPU loop or rayon call → `spawn_blocking`.
</details>

**16.** When is `std::sync::Mutex` fine in async code?

<details><summary>Answer</summary>

When the guard is never held across an `.await` and the critical section is short. Then it is faster than `tokio::sync::Mutex`.
</details>

**17.** Match each channel to a use: `mpsc`, `oneshot`, `broadcast`, `watch`.

<details><summary>Answer</summary>

`mpsc` — work queue or actor mailbox. `oneshot` — one reply. `broadcast` — every subscriber gets every event (lossy when lagging). `watch` — latest value, such as config or a shutdown flag.
</details>

**18.** What does "cancellation safe" mean? Give one safe and one unsafe example.

<details><summary>Answer</summary>

Dropping the future before it completes loses no data. Safe: `mpsc::Receiver::recv`. Unsafe: `AsyncReadExt::read_exact` (partially read bytes are lost).
</details>

**19.** Why can't you write `Box<dyn EventStore>` when the trait has `async fn`?

<details><summary>Answer</summary>

Each impl returns a different anonymous future type, so there is no single return type for the vtable. The trait is not dyn compatible.
</details>

**20.** What does `buffer_unordered(16)` do?

<details><summary>Answer</summary>

Polls up to 16 futures from a stream of futures at once, yielding results as they complete.
</details>

**21.** What is the difference between a stream revision and a `$all` position?

<details><summary>Answer</summary>

Revision: dense, 0-based index within one stream; used for concurrency checks. Position: a global (commit, prepare) location in the log, increasing with gaps; used for subscriptions and checkpoints.
</details>

**22.** Which `StreamState` do you use to create an aggregate, and which for later commands?

<details><summary>Answer</summary>

`NoStream` to create. `StreamRevision(n)`, where `n` is the last revision you read, for every later command.
</details>

**23.** How does KurrentDB make a retried append idempotent?

<details><summary>Answer</summary>

By event id. Resending the same event ids with the same expected state returns success without writing duplicates. Guaranteed for every `StreamState` except `Any`.
</details>

**24.** Catch-up or persistent subscription for a read model? Why?

<details><summary>Answer</summary>

Catch-up. It preserves order and the client owns the checkpoint, which can be stored with the read model. Persistent subscriptions do not guarantee order.
</details>

**25.** An event is caused by another event. What are its correlation and causation ids?

<details><summary>Answer</summary>

Correlation id: copied from the parent. Causation id: the parent's event id. In KurrentDB metadata these go under the keys `$correlationId` and `$causationId`. That spelling lets the server's `$by_correlation_id` system projection group a whole conversation.
</details>

## Part 2 — Interview questions

**1.** "Rust promises fearless concurrency. What exactly does the compiler guarantee, and what does it not?"

<details><summary>What a strong answer contains</summary>

- Safe Rust has no **data races**: `Send`/`Sync` plus the borrow rules make unsynchronized shared mutation a compile error.
- Not prevented: deadlocks, livelocks, starvation, logic race conditions (check-then-act across two lock acquisitions), and memory leaks (`Arc` cycles).
- The mechanism is zero-cost: marker traits, auto-derived and checked at compile time.
- `unsafe impl Send/Sync` moves the proof to the programmer.
- Bonus: atomic orderings are still the programmer's responsibility; `Relaxed` misuse compiles fine.
</details>

**2.** "Explain how `async`/`await` works in Rust, compared with Kotlin coroutines or Go goroutines."

<details><summary>What a strong answer contains</summary>

- `async fn` compiles to a state machine implementing `Future`. Stackless: locals that live across `.await` are stored in the future.
- Poll-based and lazy; an executor polls, wakers signal readiness; a reactor (epoll/kqueue) fires wakers.
- No built-in runtime; tokio is a library. Cooperative scheduling: only `.await` yields.
- Go: stackful goroutines, preemptive scheduler in the language runtime. Kotlin: also stackless state machines (CPS), but with a runtime-provided dispatcher and structured concurrency by default.
- Trade-offs: Rust gets zero-cost, allocation-free futures and works without an OS; it pays with `Pin`, `Send` bounds on futures, and the "coloured functions" problem.
</details>

**3.** "Your tokio service's p99 latency spikes under load, but CPU is at 30%. What do you suspect and how do you find it?"

<details><summary>What a strong answer contains</summary>

- Prime suspect: something blocking a worker thread — sync I/O, a sync database driver, `std::thread::sleep`, a contended `std::sync::Mutex`, or a long CPU loop between `.await`s.
- Also: a `tokio::sync::Mutex` held across slow I/O serializing requests; unbounded queues; too few connections in a pool.
- Tools: `tokio-console` (task poll times, busy tasks), `tracing` spans with timing, flamegraphs that show blocking calls on runtime threads, tokio's runtime metrics.
- Fixes: `spawn_blocking`, async drivers, shorter critical sections, actors, bounded concurrency with semaphores.
</details>

**4.** "What is cancellation safety? Show me a bug it causes and how you would fix it."

<details><summary>What a strong answer contains</summary>

- Cancellation in Rust is dropping a future; any `.await` is a potential cancellation point.
- Bug: `select!` in a loop between `read_exact(&mut buf)` and a timer; the timer wins mid-read; the partial bytes are lost and the protocol desyncs. Or `mpsc::Sender::send` in a `select!` whose message is silently dropped.
- Fixes: use only cancel-safe operations in `select!` branches; create the future once outside the loop and `select!` on `&mut fut`; move the work into its own task and receive results on a channel.
- Mentions that tokio documents cancel safety per method, and that `JoinHandle::abort`, `timeout`, and dropping a `JoinSet` cancel the same way.
</details>

**5.** "Should a shared cache in an async web service use `std::sync::Mutex`, `tokio::sync::Mutex`, `RwLock`, or something else?"

<details><summary>What a strong answer contains</summary>

- Never hold a lock across `.await`; with that rule, `std::sync::Mutex` is faster and fine for short sections.
- `tokio::sync::Mutex` only when the critical section must await (and then consider an actor instead).
- `RwLock` does not help an LRU, because `get` mutates recency; it helps true read-mostly data.
- Under contention: sharding, or a concurrent cache crate (`moka`), or `RwLock<Arc<T>>` / arc-swap for rarely changing config.
- Measure contention before choosing.
</details>

**6.** "Walk me through what happens when two requests log a set on the same workout session at the same time."

<details><summary>What a strong answer contains</summary>

- Both read `session-<id>` at revision n, fold, decide, and append with `StreamRevision(n)`.
- KurrentDB accepts the first; the second gets `WrongExpectedVersion` with current n+1.
- The handler maps it to a conflict, re-reads, re-folds, re-decides on fresh state (the session may now be completed), and appends with n+1.
- Bounded retries (3), no retry on domain errors.
- Why it is safe: `decide` is pure. Why it scales: the stream is the consistency boundary; conflicts only arise per aggregate.
- Hot aggregate discussion: if conflicts are frequent, the aggregate is too big or the command rate too high.
</details>

**7.** "How do you guarantee a projection never double-counts an event?"

<details><summary>What a strong answer contains</summary>

- Delivery from a catch-up subscription is at-least-once in practice (crash between applying and checkpointing).
- Store the checkpoint atomically with the read-model update (same database transaction) — effectively-once.
- Or make updates idempotent: upserts keyed by event id or by (stream, revision), `max()` instead of `+=`.
- Skip events at or below the checkpoint on restart.
- Exactly-once delivery across a network is not achievable; exactly-once *effect* is.
</details>

**8.** "When would you use a persistent subscription instead of a catch-up subscription?"

<details><summary>What a strong answer contains</summary>

- Persistent: server-side checkpoint, competing consumers, ack/nack, retries, parking (dead-letter). Good for side effects and work distribution (emails, webhooks, external calls).
- Not for ordered read models: ordering is not guaranteed with several consumers or retries.
- Catch-up: client owns position, strict order, one consumer; scale by partitioning.
- Mentions consumer strategies (round robin, pinned by stream) and that pinned partially restores per-stream order.
</details>

**9.** "Design the async `EventStore` port for a hexagonal application. How do you handle `dyn`?"

<details><summary>What a strong answer contains</summary>

- Port in the application layer, own types (`ExpectedRevision`, `StoreError`), no adapter types leaking.
- Methods are written `fn x(&self, ..) -> impl Future<Output = ..> + Send`; impls may still use `async fn`.
- Why not plain `async fn` in the trait: callers cannot require the returned future to be `Send`, so generic code that `tokio::spawn`s fails to compile. And either form makes the trait not dyn compatible: each impl returns a different, unnamed future type, so there is no single vtable signature.
- Prefer generics/static dispatch. For runtime choice: enum dispatch over a closed set, or boxed futures (`async-trait` or hand-written) when the set is open (plugins, tests injecting mocks across crate boundaries).
- Cost of boxing: one allocation per call; negligible next to network I/O.
- Errors mapped at the adapter edge: `WrongExpectedVersion` → the port's `WrongExpectedRevision` (retryable); `ResourceNotFound` → empty history; serialization failures kept apart from outages so they are never retried blindly.
- Records the choice in an ADR, because it is expensive to reverse once many call sites exist.
</details>

**10.** "Your projection is falling behind the write rate. What are your options?"

<details><summary>What a strong answer contains</summary>

- Measure first: lag in positions/time, time per event, where time goes (DB writes?).
- Batch: apply N events and commit once with one checkpoint.
- Partition: split by stream id hash into N workers, each preserving per-stream order; checkpoint per partition, or a low-water mark.
- Filter on the server so irrelevant events never arrive.
- Back-pressure is good: bounded channels stop memory blow-up; the subscription simply lags.
- Accept eventual consistency in the UI; expose lag as a metric and alert on it.
</details>

**11.** "How would you shut down a service with an HTTP server, a subscription, and several projection workers, without losing work?"

<details><summary>What a strong answer contains</summary>

- Catch SIGTERM/Ctrl-C; broadcast intent via `watch` or a cancellation token.
- Stop accepting new requests first (axum's graceful shutdown), let in-flight requests finish.
- Stop the subscription; let channels drain; projections finish the current batch and save checkpoints.
- Join with a deadline; abort stragglers after it.
- Correctness does not depend on clean shutdown: at-least-once plus idempotent projections tolerate a hard kill.
</details>

**12.** "Explain memory ordering to a colleague who has only used `SeqCst`."

<details><summary>What a strong answer contains</summary>

- CPUs and compilers reorder independent memory operations; orderings forbid specific reorderings.
- `Relaxed`: atomicity only. `Release`/`Acquire`: everything before the release store is visible after an acquire load that reads it (happens-before). `SeqCst`: additionally one global total order.
- Example: publishing data with a flag; why `Relaxed` on the flag breaks on ARM.
- `SeqCst` is a reasonable default when unsure, but it is not a cure: an algorithm that is wrong with `Acquire`/`Release` is usually still wrong with `SeqCst`. It also hides intent, and it costs real cycles on x86 stores (a full barrier) while being cheap on ARM64.
- x86 hardware rarely reorders, so tests on x86 hide `Relaxed` bugs; the compiler and ARM do not. Correctness is defined by the Rust memory model, not by the CPU you test on.
- Multi-variable invariants need locks, not stronger orderings.
- Mentions `loom` for testing, and Mara Bos's *Rust Atomics and Locks* for depth.
</details>

**13.** "Implement an LRU cache in Rust. What is your design and why?"

<details><summary>What a strong answer contains</summary>

- HashMap + doubly linked list for O(1) get/put; explains why the list must be doubly linked.
- Rust specifics: an index-based (arena) list in a `Vec` instead of `Rc<RefCell<..>>`; reuse the evicted slot; keys stored in nodes for map removal.
- Thread safety: `get` mutates, so a `Mutex` (not `RwLock`); shard for contention; mentions approximate LRU per shard.
- Edge cases: capacity 1, updating an existing key, `peek` without promotion.
- Alternatives: `LinkedHashMap`-style crates, `moka` (TinyLFU) in production.
</details>

**14.** "A colleague wants to use `tokio::spawn` for every incoming event in the projector to make it faster. Review that idea."

<details><summary>What a strong answer contains</summary>

- Breaks ordering: tasks for the same stream can run out of order, so `SetCorrected` may apply before `SetLogged`.
- Unbounded concurrency: no back-pressure; memory grows with lag.
- Checkpointing becomes hard: which position is "done" when events finish out of order? Needs a low-water mark.
- Better: partition by stream id to N ordered workers over bounded channels, or batch writes; measure where the time goes first.
- Use `buffer_unordered`/semaphores only for independent work.
</details>

**15.** "This async request handler compiles on its own, but `tokio::spawn(handle(req))` fails with 'future cannot be sent between threads safely'. Walk me through the diagnosis and your options."

<details><summary>What a strong answer contains</summary>

- An `async fn` is a state machine. It is `Send` only if every value alive across an `.await` is `Send`. The error's "used across an await" note names the culprit.
- Usual culprits: a `std::sync::MutexGuard` or `RwLock` guard, an `Rc`, a `RefCell` borrow, or a non-`Send` future from a trait method with plain `async fn`.
- Fixes, in order of preference: shrink the scope so the value drops before the `.await` (an inner block, or copy the data out); replace `Rc`/`RefCell` with `Arc`/`Mutex`; for a trait, declare `-> impl Future<Output = T> + Send`.
- Only if the lock must span the `.await`: `tokio::sync::Mutex`, or better, an actor that owns the state.
- Last resort, with trade-offs: `spawn_local` on a `LocalSet` or a current-thread runtime. It removes the `Send` requirement but gives up multi-core scheduling for that task.
</details>
