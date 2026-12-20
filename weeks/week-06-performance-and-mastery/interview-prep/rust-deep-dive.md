# Rust Deep-Dive Questions

## What you will learn

- To answer the language questions senior and staff interviews actually ask.
- To structure an answer: definition, mechanism, example, trade-off, failure mode.
- To find gaps in your understanding before an interviewer does.

## How to use this file

Answer each question **out loud** in about two minutes before opening the outline. A strong answer usually has five parts:

1. **What it is**, in one sentence.
2. **How it works** underneath.
3. **A small example**, often from your own code.
4. **The trade-off**, or when you would choose something else.
5. **A failure mode** you have seen or can imagine.

Outlines are bullet points, not scripts. Say it in your own words.

---

## Ownership, borrowing, and lifetimes

**1.** Explain ownership and borrowing to an experienced Java engineer in two minutes.

<details><summary>Strong answer outline</summary>

- Every value has one owner; when the owner goes out of scope, the value is dropped (deterministic destruction, RAII). No GC.
- Moves transfer ownership; the old binding is unusable. `Copy` types are duplicated bitwise instead.
- Borrowing: many `&T` or one `&mut T` at a time, never both. Checked at compile time.
- Consequence: no data races, no use-after-free, no iterator invalidation, without runtime cost.
- Contrast: Java shares references freely and relies on GC for memory and discipline (or locks) for races.

</details>

**2.** Why does Rust forbid aliasing mutable references, even in single-threaded code?

<details><summary>Strong answer outline</summary>

- Iterator invalidation: pushing to a `Vec` while iterating it can reallocate and leave dangling pointers.
- Enum invalidation: changing a variant while holding a reference into the old variant's data.
- Optimization: `&mut T` means "no one else can observe this", so the compiler can keep values in registers and reorder writes (like C's `restrict`).
- Interior mutability (`Cell`, `RefCell`) is the opt-out, with its own rules.

</details>

**3.** What are the lifetime elision rules, and when must you write lifetimes?

<details><summary>Strong answer outline</summary>

- Each elided input reference gets its own lifetime.
- If there is exactly one input lifetime, it is assigned to all output lifetimes.
- If there is `&self` or `&mut self`, its lifetime is assigned to outputs.
- Otherwise you must annotate: e.g. `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`.
- Also needed on structs holding references and on trait objects (`Box<dyn Trait + 'a>`).

</details>

**4.** What does `T: 'static` mean? Is it the same as `&'static T`?

<details><summary>Strong answer outline</summary>

- `T: 'static` means `T` contains no non-`'static` borrows; it may live as long as needed. `String` is `'static`; `&'a str` with a short `'a` is not.
- It does not mean "lives forever". A `String` dropped after one line still satisfies `'static`.
- `&'static T` is a reference valid for the whole program (string literals, leaked boxes, statics).
- `tokio::spawn` and `std::thread::spawn` require `'static` because the task may outlive the caller.

</details>

**5.** Explain variance. Why is `&mut T` invariant in `T`?

<details><summary>Strong answer outline</summary>

- Variance says when `F<Sub>` can be used as `F<Super>`; for lifetimes, `'long` is a subtype of `'short`.
- `&'a T` is covariant in `'a` and `T`: a longer-lived reference can be used where a shorter one is expected.
- `&mut T` is invariant in `T`: if `&mut &'static str` could be treated as `&mut &'short str`, you could write a short-lived reference into a slot that promises `'static`, then read it after it dies.
- `Cell<T>`, `UnsafeCell<T>` are invariant for the same reason. `fn(T)` is contravariant in `T`.
- `PhantomData` lets you choose variance for types with raw pointers.

</details>

**6.** What is the difference between `Copy` and `Clone`? Why can't a type with `Drop` be `Copy`?

<details><summary>Strong answer outline</summary>

- `Copy`: implicit bitwise duplication on move; marker trait; requires `Clone`.
- `Clone`: explicit `.clone()`, may run arbitrary code (allocate, increment a refcount).
- A `Drop` type owns a resource. Bitwise copies would cause two drops: double free. So the compiler forbids `Copy + Drop`.
- Design: make small, plain-data types `Copy` (ids, small enums); be careful about adding `Copy` to public types since removing it later is breaking.

</details>

**7.** What does non-lexical lifetimes (NLL) change? Give an example the old checker rejected.

<details><summary>Strong answer outline</summary>

- Borrows end at their last use, not at the end of the lexical scope.
- Example: `let first = &v[0]; println!("{first}"); v.push(1);` compiles now: `first` is dead before `push`.
- Remaining limitation: conditional returns of borrows (the "problem case #3", e.g. get-or-insert in a map) still fail; Polonius aims to fix it. Workarounds: `entry` API, re-lookup.

</details>

## Traits, generics, and types

**8.** Static vs dynamic dispatch: how do generics and `dyn Trait` differ at runtime and compile time?

<details><summary>Strong answer outline</summary>

- Generics are monomorphized: one copy per concrete type; calls are direct and inlinable. Cost: compile time and binary size.
- `dyn Trait` uses a fat pointer (data + vtable); calls are indirect; no inlining across the call. Benefit: one copy of code, heterogeneous collections, smaller binaries, stable plugin-like boundaries.
- In practice the vtable holds `drop_in_place`, size, alignment, then one pointer per method (the exact layout is unspecified). `&dyn A` to `&dyn B` upcasting (where `A: B`) is stable since Rust 1.86.
- Choose generics for hot paths and libraries; `dyn` for heterogeneous collections, reducing compile time, or runtime-selected strategies. Enums when the set of variants is closed.
- Liftlog example: the async `EventStore` port returns `impl Future + Send`, so it is not dyn compatible. Week 4's ADR 0003 picks enum dispatch (`AnyStore`) over `Box<dyn ...>`.

</details>

**9.** What makes a trait dyn-compatible (object safe)?

<details><summary>Strong answer outline</summary>

- No methods returning `Self` or taking `Self` by value without `where Self: Sized`.
- No generic methods (they cannot go in a vtable), unless `where Self: Sized`.
- No associated consts; supertraits must also be dyn compatible; not `Sized` as a supertrait.
- Methods returning `impl Trait` (including `async fn`) are not dyn compatible; workarounds: boxed futures (`Pin<Box<dyn Future + Send + '_>>`), the `async-trait` crate, or generics.

</details>

**10.** Associated types vs generic type parameters on a trait: when do you use each?

<details><summary>Strong answer outline</summary>

- Associated type: one implementation per type, the output is determined by the implementor (`Iterator::Item`). Simpler call sites.
- Generic parameter: many implementations per type (`From<T>`, `Add<Rhs>`).
- Rule of thumb: if a type could sensibly implement the trait several ways, use a parameter.

</details>

**11.** Explain the orphan rule. How do you work around it?

<details><summary>Strong answer outline</summary>

- You may implement a trait for a type only if the trait or the type is local to your crate (with some generic nuances).
- Ensures coherence: two crates cannot provide conflicting impls.
- Workarounds: newtype wrapper (`struct Json(serde_json::Value)`), extension traits, or contributing the impl upstream.

</details>

**12.** What are blanket implementations, and what risk do they bring for library authors?

<details><summary>Strong answer outline</summary>

- `impl<T: Display> ToString for T`: implements a trait for every type meeting a bound.
- Risk: adding a blanket impl later is a breaking change, since it may overlap with users' impls. Coherence prevents overlapping impls (specialization is unstable).
- Plan them at the start; use sealed traits to keep control.

</details>

**13.** When should a type implement `Deref`? When is it a smell?

<details><summary>Strong answer outline</summary>

- For smart pointers (`Box`, `Arc`, `String` → `str`, `Vec` → slice).
- Smell: using `Deref` to emulate inheritance ("my newtype derefs to the inner type to get all its methods"). It breaks encapsulation of the newtype's invariants and confuses method resolution.
- Prefer explicit methods, `AsRef`, or delegation.

</details>

**14.** Explain `Sized`, `?Sized`, and dynamically sized types.

<details><summary>Strong answer outline</summary>

- `Sized`: size known at compile time; implicit bound on all generics.
- DSTs: `str`, `[T]`, `dyn Trait`. Only usable behind pointers, which become fat (pointer + length or vtable).
- `T: ?Sized` relaxes the bound, so `fn f<T: ?Sized + Debug>(x: &T)` accepts `&str` and `&dyn Debug`.

</details>

**15.** What are GATs (generic associated types) good for?

<details><summary>Strong answer outline</summary>

- Associated types with their own generic parameters, usually lifetimes: `type Item<'a> where Self: 'a;`.
- Enable lending iterators (items borrow from the iterator itself), and traits for collections that return borrowed views.
- Trade-off: complex signatures and error messages; use when the borrowing relationship is essential.

</details>

## Error handling and API design

**16.** How do you design errors for a library vs an application?

<details><summary>Strong answer outline</summary>

- Library: typed enums (`thiserror`), `#[non_exhaustive]`, preserve sources, no `anyhow` in public APIs. Callers must be able to match on what they handle.
- Application: `anyhow` (or similar) at the edges for context and reports; map to user-facing responses at one boundary.
- Domain errors (business rule violations) are values, not exceptions; infrastructure errors are a separate type.
- Avoid stringly-typed errors and giant "everything" enums shared across layers.

</details>

**17.** When is `panic!` the right choice?

<details><summary>Strong answer outline</summary>

- Bugs: broken invariants that indicate a programmer error (`unreachable!`, failed internal asserts).
- Not for expected failures (I/O, user input, network): use `Result`.
- In services, a panic in a task is caught by the runtime (`JoinError`) but may leave state inconsistent (poisoned mutexes). Document `# Panics` in public APIs.
- `panic = "abort"` trade-offs: smaller binaries, no unwinding, no `catch_unwind`.

</details>

**18.** What does "parse, don't validate" mean in Rust?

<details><summary>Strong answer outline</summary>

- Convert unstructured input into types that can only hold valid values (Liftlog's `Load::try_from(grams)`, `Reps`, `NonZeroU32`).
- Downstream code takes the typed value and never re-validates.
- Use `TryFrom`, private fields, and `serde(try_from = ...)` so deserialization also goes through validation.

</details>

**19.** List five changes that break semver in a Rust library, including two non-obvious ones.

<details><summary>Strong answer outline</summary>

- Removing/renaming public items; changing signatures.
- Adding a variant to an exhaustive enum; adding a field to an all-public struct.
- Non-obvious: losing `Send`/`Sync` via a private field; a returned `impl Trait` (or `async fn` future) that stops being `Send` (auto traits leak through opaque types); adding a blanket impl; tightening a generic bound; bumping a public dependency's major version; adding a defaulted trait method whose name collides with a method of *another* trait the user also has in scope (calls become ambiguous; inherent methods still win, so they are safe).
- Tools: `cargo-semver-checks`; defences: `#[non_exhaustive]`, private fields, sealed traits.

</details>

## Smart pointers and memory

**20.** Compare `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `Mutex`, and `RwLock` in one table.

<details><summary>Strong answer outline</summary>

- `Box<T>`: single owner, heap, zero overhead beyond allocation.
- `Rc<T>`: shared ownership, non-atomic count, `!Send`. `Arc<T>`: atomic count, thread-safe.
- `Cell<T>`: copy in/out, no references, `!Sync`. `RefCell<T>`: runtime borrow checking, panics on conflict, `!Sync`.
- `Mutex<T>`: exclusive lock, `Sync`; `RwLock<T>`: many readers or one writer; can starve writers depending on platform.
- Typical combos: `Rc<RefCell<T>>` single-threaded shared mutable; `Arc<Mutex<T>>` multi-threaded. Prefer message passing or ownership restructuring when possible.

</details>

**21.** How do you create a reference cycle with `Rc`, and how do you avoid leaks?

<details><summary>Strong answer outline</summary>

- Parent holds `Rc<Child>`, child holds `Rc<Parent>`: counts never reach zero; memory leaks (safe, but a leak).
- Use `Weak` for back-references (child → parent). Upgrade with `upgrade()` returning `Option`.
- Alternatives: arenas with indices, or a single owner.

</details>

**22.** Explain niche optimization and give three examples.

<details><summary>Strong answer outline</summary>

- The compiler stores an enum's tag in invalid bit patterns of a field.
- `Option<&T>`, `Option<Box<T>>`, `Option<NonNull<T>>` use null; `Option<NonZeroU32>` uses 0; `Option<bool>` uses 2; `Option<String>` uses the non-null pointer (or the capacity's `> isize::MAX` range) and is 24 bytes, like `String`.
- Use `NonZero*` for ids to make `Option<Id>` free.

</details>

**23.** What is `Pin`, and why does async Rust need it?

<details><summary>Strong answer outline</summary>

- `async fn` compiles to a state machine that may hold references into its own fields across `.await` (self-referential).
- Moving such a value would invalidate those internal pointers. `Pin<P>` guarantees the pointee will not move again (unless it is `Unpin`).
- `Future::poll` takes `Pin<&mut Self>`. Most types are `Unpin`; the compiler-generated futures generally are not.
- `Unpin` is an auto trait meaning "moving is fine even when pinned". `Pin::new` needs `T: Unpin`; for `!Unpin` types use `Box::pin`, `std::pin::pin!`, or `unsafe Pin::new_unchecked`.
- Opt out of `Unpin` by hand with `PhantomPinned`.
- In practice: `Box::pin`, `tokio::pin!`/`std::pin::pin!` for polling a future by reference in `select!` loops.
- Follow-up: see question 52 on structural pinning.

</details>

## Concurrency and async

**24.** What do `Send` and `Sync` mean precisely? Give a type that is `Send` but not `Sync`, and one that is `Sync` but not `Send`.

<details><summary>Strong answer outline</summary>

- `Send`: safe to move ownership to another thread. `Sync`: safe to share `&T` across threads (`T: Sync` iff `&T: Send`).
- `Send + !Sync`: `Cell<T>`, `RefCell<T>`.
- `Sync + !Send`: `MutexGuard<T>` (must be unlocked on the locking thread on some platforms).
- Neither: `Rc<T>`, raw pointers.
- Auto traits: derived from fields; `unsafe impl` to override, with a safety argument.

</details>

**25.** Explain the memory orderings `Relaxed`, `Acquire`, `Release`, and `SeqCst`. When is `Relaxed` enough?

<details><summary>Strong answer outline</summary>

- `Relaxed`: atomicity only, no ordering with other memory operations. Enough for counters and statistics.
- `Release` store / `Acquire` load: everything written before the release is visible after the acquire that reads it. Used for publishing data (flags, queues, locks).
- `SeqCst`: a single total order across all SeqCst operations; easiest to reason about, sometimes slower.
- Failure mode: using `Relaxed` for a "data ready" flag lets readers see the flag before the data.

</details>

**26.** How does an async executor like tokio work, at a high level?

<details><summary>Strong answer outline</summary>

- Futures are lazy state machines; the executor calls `poll`. `Pending` means "wake me later" via a `Waker`.
- The poll contract: before returning `Pending`, a future must arrange for the *current* `cx.waker()` to be woken. Otherwise the task hangs forever. Spurious polls are allowed. Polling after `Ready` may panic (use `fuse` if you must).
- I/O resources register interest with the reactor (epoll/kqueue/io_uring); readiness events call wakers, which reschedule tasks.
- Multi-threaded runtime: worker threads with local run queues and work stealing.
- Cooperative scheduling: a task that never yields (CPU loop, blocking call) starves others on that worker. Tokio adds a cooperative budget to mitigate some cases.

</details>

**27.** What does "blocking in async" mean, and how do you fix it?

<details><summary>Strong answer outline</summary>

- Any call that blocks the OS thread (sync I/O, `std::thread::sleep`, long CPU work, a contended `std::sync::Mutex`) stalls every task on that worker.
- Symptoms: latency spikes, timeouts elsewhere, low CPU but slow service.
- Fixes: async equivalents (`tokio::fs`, `tokio::time::sleep`), `spawn_blocking` for blocking or CPU-heavy work, `rayon` for parallel CPU work, keeping sync lock sections short and never across `.await`.
- Detection: tokio-console, task poll-time metrics, Clippy's `await_holding_lock`.

</details>

**28.** What is cancellation safety? Give an example of a cancellation-unsafe operation in `select!`.

<details><summary>Strong answer outline</summary>

- Dropping a future cancels it at its last `.await`. If it had partially done work, that work may be lost.
- In `tokio::select!`, unselected branches are dropped. `read_exact` into a buffer may have read part of the data, which is lost if dropped. `mpsc::Receiver::recv` is cancellation-safe.
- Fixes: keep the future alive across loop iterations (pin it outside the loop), use cancellation-safe APIs, or move work into a spawned task.
- Liftlog example: a projection worker applies an event and its checkpoint in one `sqlx` transaction. If the future is dropped mid-transaction, the `Transaction` drops and rolls back, so the event is simply redelivered. Code that writes the read model and the checkpoint in two separate statements is *not* cancellation safe.

</details>

**29.** `std::sync::Mutex` or `tokio::sync::Mutex` in async code?

<details><summary>Strong answer outline</summary>

- Default to `std::sync::Mutex` (or `parking_lot`) for short critical sections that do not cross `.await`: it is faster.
- Use `tokio::sync::Mutex` only when you must hold the lock across `.await` (e.g. serializing access to an async resource).
- Often better: an actor (a task owning the state, receiving messages over a channel).

</details>

**30.** How do you apply back-pressure in an async pipeline?

<details><summary>Strong answer outline</summary>

- Bounded channels: `send().await` waits when full; producers slow down.
- Semaphores to limit concurrency (`tokio::sync::Semaphore`); `buffer_unordered(n)` on streams.
- Load shedding at the edge (tower `ConcurrencyLimit`, `LoadShed`), timeouts.
- Unbounded channels hide overload until memory runs out.

</details>

**31.** Why is `async fn` in a trait harder than a normal method, and what are the options today?

<details><summary>Strong answer outline</summary>

- Each implementation returns a different anonymous future type; the trait needs an associated type per method.
- Stable since 1.75 for static dispatch. Not dyn compatible.
- `Send` bounds on the returned future are a common problem for spawned tasks. Plain `async fn` in a trait gives callers no way to require `Send`. So public traits write `fn load(&self) -> impl Future<Output = T> + Send` (Liftlog's M4 port does this).
- Return-type notation (`where S: Store<load(..): Send>`) would let callers add the bound instead. It is still unstable; check before you claim otherwise.
- Options for `dyn`: boxed futures, `async-trait` crate.

</details>

## Unsafe, layout, and FFI

**32.** What is undefined behaviour, and why is "it passes the tests" not evidence of absence?

<details><summary>Strong answer outline</summary>

- Operations the language does not define; the compiler assumes they never occur and optimizes on that.
- UB can appear to work and break with a new compiler version, a different optimization level, or a different target.
- Tools: Miri, sanitizers (ASan, TSan), careful review against documented invariants.

</details>

**33.** What is soundness, and who is responsible for it?

<details><summary>Strong answer outline</summary>

- A safe API is sound if no safe code can cause UB through it.
- The author of the `unsafe` block is responsible; but the unit of safety is the module, because safe code there can break invariants.
- Practices: private fields, `# Safety` docs, `// SAFETY:` comments, Miri, minimal unsafe surface.

</details>

**34.** Walk me through implementing `Vec<T>`. What are the tricky parts?

<details><summary>Strong answer outline</summary>

- Fields: `NonNull<T>`, `cap`, `len`, `PhantomData<T>`.
- Allocation with `Layout::array`, growth by doubling with `realloc`, handling allocation failure and capacity overflow.
- `push` with `ptr::write`, `pop` with `ptr::read` after decrementing `len`.
- `Drop`: drop initialized elements, then deallocate.
- Tricky: zero-sized types (no allocation, `cap = usize::MAX`), panic safety (e.g. in `insert` or `extend` with a panicking iterator), `Send`/`Sync` impls, variance (covariance via `NonNull`), drop check.

</details>

**35.** When would you use `MaybeUninit`?

<details><summary>Strong answer outline</summary>

- Buffers that are filled incrementally (ring buffers, arrays built element by element), FFI out-parameters, avoiding zeroing cost.
- Track which elements are initialized; read with `assume_init_read`, never twice; drop only initialized elements.
- Never use `mem::uninitialized`; `mem::zeroed` only for types where all-zero is valid.

</details>

**36.** What are the risks at an FFI boundary?

<details><summary>Strong answer outline</summary>

- Layout mismatches (`repr(C)` missing), wrong signatures (you vouch for them), integer size differences (`c_long`).
- Ownership: who allocates and frees, lifetimes of pointers, null handling.
- Strings: NUL termination, encoding, temporaries dropped early.
- Panics crossing the boundary (abort since 1.81 with `extern "C"`), C++ exceptions.
- Thread safety of the C library vs your `Send`/`Sync` impls.

</details>

## Macros

**37.** Declarative vs procedural macros: when do you use each, and what do they cost?

<details><summary>Strong answer outline</summary>

- `macro_rules!`: pattern-based, no separate crate, quick to write, limited.
- Procedural: arbitrary Rust at compile time, needs a `proc-macro` crate, `syn`/`quote`; powers derives and attributes.
- Costs: compile time (especially `syn`), opaque generated code, weaker error messages, build-time code execution (supply chain).
- Prefer functions and generics; then `macro_rules!`; then derives.

</details>

**38.** What is macro hygiene in Rust, and where does it stop?

<details><summary>Strong answer outline</summary>

- Local variables and labels introduced by a `macro_rules!` macro do not collide with the caller's.
- Items, types, and paths resolve at the call site: use `$crate::` and absolute paths (`::std::...`).
- Procedural macros choose hygiene per token via spans (`Span::call_site`, `mixed_site`).

</details>

## Performance

**39.** How do you approach a performance problem in a Rust service?

<details><summary>Strong answer outline</summary>

- Define the goal (metric, percentile, workload). Use production metrics and traces to locate the bottleneck category (CPU, I/O, contention, allocation).
- Reproduce with a benchmark or load test; profile release builds with symbols (flamegraph, samply, perf).
- One change at a time with baselines; check Amdahl's ceiling first.
- Common Rust wins: removing clones and allocation, buffer reuse, better data layout, avoiding `dyn` in hot loops, avoiding lock contention, batching I/O.

</details>

**40.** Why can `Vec<T>` beat a `HashMap` or `BTreeMap` even for lookups?

<details><summary>Strong answer outline</summary>

- For small n, linear scan over contiguous memory is a few cache lines, no hashing, predictable branches.
- Sorted `Vec` + binary search has good locality and low memory overhead.
- Hash maps pay for hashing (SipHash by default, DoS-resistant but slower) and cache misses on large tables.
- Measure; crossovers depend on key size and n.

</details>

**41.** What does `#[inline]` do, and when should you use it?

<details><summary>Strong answer outline</summary>

- It is a hint; it also makes the function body available for inlining across crates. Without it (or LTO), only generic functions and very small leaf functions (automatic since Rust 1.75) are inlinable cross-crate.
- Generic functions are already instantiated in the caller's crate.
- Overuse increases compile time and code size, which can hurt instruction cache. Use for small, hot, cross-crate functions, guided by profiles. Consider LTO and `codegen-units = 1` for release builds.

</details>

**42.** How do you reduce compile times in a large workspace?

<details><summary>Strong answer outline</summary>

- Measure: `cargo build --timings`, `-Zself-profile` (nightly tool use).
- Split large crates so changes rebuild less; avoid deep dependency chains on a slow crate.
- Reduce heavy proc macros and generic-heavy code in hot crates; use `dyn` at boundaries.
- Feature unification checks; `cargo-hakari` style workspace hacks; faster linkers (mold, lld); `debug = "line-tables-only"`.
- Caching in CI (`sccache`, `rust-cache`).

</details>

## Ecosystem and engineering practice

**43.** What belongs in a Rust service's CI pipeline, and why each step?

<details><summary>Strong answer outline</summary>

- `fmt --check` (no style debates), `clippy -D warnings` (bug-prone patterns), tests including integration with real dependencies, doc build with warnings denied, `cargo-deny`/`cargo-audit` (vulnerabilities, licences, sources), Miri for unsafe crates, `cargo-semver-checks` for published libraries.
- Pinned toolchain, caching, parallel jobs, under 10 minutes, required checks on `main`.

</details>

**44.** You join a team whose Rust service has frequent production panics from `unwrap()`. What do you do?

<details><summary>Strong answer outline</summary>

- Short term: find the panicking sites from logs; fix the worst; make panics observable (panic hook with tracing, metrics).
- Medium term: Clippy lints (`unwrap_used`, `expect_used`) at warn level in non-test code; review guidelines; typed errors with context.
- Long term: understand why invariants are violated (missing validation at boundaries, "parse, don't validate").
- Staff angle: change the system (lints, templates, review culture), not just the lines; measure the reduction.

</details>

**45.** How would you introduce Rust to a team that writes Kotlin services?

<details><summary>Strong answer outline</summary>

- Start with a problem where Rust's strengths matter (latency, memory, safety-critical parsing), not a rewrite for its own sake.
- Pilot with a small, well-bounded service; measure outcomes.
- Invest in onboarding: pairing, a style guide, shared templates (CI, error handling, tracing).
- Plan for hiring, on-call, and the learning curve; define exit criteria if it does not work.
- Interop options: gRPC/HTTP boundaries, JNI/FFI only if necessary.

</details>

## Staff-level follow-ups

Interviewers use these to probe past the first answer. Each one starts where an earlier question stops.

**46.** Why does `v.push(v.len())` compile? `push` needs `&mut v`, and `v.len()` needs `&v`.

<details><summary>Strong answer outline</summary>

- **Two-phase borrows.** The `&mut v` for the method receiver is first *reserved*, and only *activated* when the call starts. Shared uses (`v.len()`) are allowed while it is only reserved.
- It applies to autoref method receivers and compound assignment, not to an explicit `let r = &mut v;` followed by `v.len()`.
- Why it exists: without it, very common code needed a temporary (`let n = v.len(); v.push(n);`).

</details>

**47.** What is a reborrow? Why can you pass the same `x: &mut i32` to two calls in a row?

<details><summary>Strong answer outline</summary>

- `&mut T` is not `Copy`. Passing it would move it, so the second call would fail.
- The compiler inserts an implicit reborrow, `&mut *x`, with a shorter lifetime. The original is usable again when the reborrow ends.
- Pitfall: implicit reborrows happen only when the parameter type is known to be `&mut _`. A generic `fn f<T>(t: T)` receives the reference by move. Write `f(&mut *x)` to keep `x`.
- Same idea explains `Option<&mut T>::as_deref_mut()` and `Pin::as_mut()`: they reborrow so you can use the value again.

</details>

**48.** You have `&mut self` and need to take ownership of a field. How?

<details><summary>Strong answer outline</summary>

- You cannot move out of a `&mut`: the owner would see a hole. Leave a valid value behind instead.
- `std::mem::take(&mut self.buf)` (needs `Default`), `std::mem::replace(&mut self.state, State::Idle)`, `self.slot.take()` on an `Option`.
- Typical uses: state machines that consume the old state (`let old = mem::replace(&mut self.state, State::Poisoned); self.state = old.next();`), flushing a buffer, `Drop` impls that move fields out.
- Failure mode: if code between `replace` and the write-back panics, the placeholder stays. Choose a placeholder that is safe to observe.

</details>

**49.** This "get or insert" fails to compile, even with NLL. Why? What do you do in production code?

```rust,compile_fail
use std::collections::HashMap;

fn get_or_insert(map: &mut HashMap<u32, String>, key: u32) -> &String {
    if let Some(v) = map.get(&key) {
        return v;
    }
    map.insert(key, String::new()); // error[E0502]
    map.get(&key).unwrap()
}
```

<details><summary>Strong answer outline</summary>

- The returned borrow must live for the caller's lifetime. NLL then treats `map` as borrowed for that whole lifetime on *every* path, including the path that did not return.
- This is NLL "problem case #3". The Polonius borrow checker accepts it; it is not on stable yet.
- Fixes: `map.entry(key).or_default()` (one lookup, idiomatic); or check with `contains_key` first, then do a single borrowing lookup at the end (two lookups, but correct).
- Staff angle: recognize the pattern fast and do not reach for `unsafe` to silence a known checker limitation.

</details>

**50.** Why does this future fail to `tokio::spawn`, and how do you fix it?

```rust,compile_fail
use std::rc::Rc;

async fn save(_n: usize) {}

async fn work() {
    let shared = Rc::new(vec![1, 2, 3]);
    save(shared.len()).await;
    println!("{}", shared.len());
}

fn run() {
    tokio::spawn(work()); // error: future cannot be sent between threads safely
}
```

<details><summary>Strong answer outline</summary>

- Locals that are alive across an `.await` become fields of the future's state machine. `Rc` is `!Send`, so the future is `!Send`.
- `tokio::spawn` on the multi-threaded runtime needs `F: Future + Send + 'static`: the task may move between worker threads, and it may outlive the caller.
- Fixes: end the `!Send` value's scope before the `.await` (a block, or `drop`); use `Arc`; use `spawn_local` on a `LocalSet` if the work is truly single-threaded.
- Same mechanism with `std::sync::MutexGuard`, `RefCell` borrows, and raw pointers.
- The error points at the `.await`, not at the `Rc`. Read the "used across an await" note.

</details>

**51.** What happens, exactly, when a future is cancelled?

<details><summary>Strong answer outline</summary>

- Cancellation is `drop`. The state machine is dropped at its last suspension point. Locals alive there run their destructors. No code after the `.await` runs.
- There is no async `Drop`: cleanup that needs I/O cannot run in a destructor. Use guard types whose `Drop` is synchronous, or spawn a cleanup task.
- Callers cancel implicitly: `select!` losers, `timeout`, a dropped `JoinHandle` does *not* cancel (the task keeps running; use `abort()`), axum drops the handler future when the client disconnects.
- Design rule: make each `.await` a point where stopping is safe. Liftlog's transactions roll back on drop; idempotency keys let a client retry safely.

</details>

**52.** What is structural pinning, and why do crates use `pin-project`?

<details><summary>Strong answer outline</summary>

- A future that wraps other futures (a timeout, a join) must poll its fields. From `Pin<&mut Self>` it needs `Pin<&mut Field>`: a *pin projection*.
- Projecting is `unsafe` because you must uphold rules: never move the field out, never offer `&mut Field` elsewhere, do not implement `Unpin` for the wrapper unless the field is `Unpin`, and drop the field in place.
- `pin-project` (or `pin-project-lite`) generates sound projections and enforces those rules at compile time.
- Fields you never pin (a counter, a `Duration`) are not structural; you can get `&mut` to them freely.
- Most application code never needs this. Writing a `tower::Service` or a custom combinator does.

</details>

**53.** How do you design errors that callers can handle and operators can debug?

<details><summary>Strong answer outline</summary>

- Each layer has its own enum. Wrap the lower error as `#[source]` (or `#[from]`) instead of formatting it into a string. Callers walk the chain with `Error::source()`.
- `Display` describes *this* layer only. Do not repeat the source's message; reporters (`anyhow`'s `{:#}`, `tracing`) print the chain.
- Type-erased boundaries use `Box<dyn Error + Send + Sync + 'static>`. `Send + Sync` lets it cross threads and tasks; `'static` allows `downcast_ref`.
- `#[non_exhaustive]` on public error enums lets you add variants in a minor release; callers must keep a wildcard arm.
- Keep `Err` small. A 200-byte error makes every `Result` 200 bytes; Clippy's `result_large_err` warns. Box large payloads.
- Liftlog: `SessionError` is matched exhaustively in the API mapping (no wildcard) because it is internal to the workspace. A *published* crate would make it `#[non_exhaustive]`. Know why the two choices differ.

</details>

**54.** What are Stacked Borrows and Tree Borrows? What can Miri not tell you?

<details><summary>Strong answer outline</summary>

- Rust has no finished aliasing model yet. Stacked Borrows and Tree Borrows are two candidate models that define when raw-pointer and reference use is UB. Miri implements both (Stacked by default, `-Zmiri-tree-borrows` for Tree).
- Classic violation: create `&mut` to an element, then use an older raw pointer to the same memory, then use the `&mut` again. Code that is fine under Tree Borrows can fail under Stacked Borrows, which is stricter.
- Safe habit: derive all raw pointers from one base pointer (`as_mut_ptr()` once), and do not create references in the middle of raw-pointer work.
- Miri limits: it checks only the paths your tests execute; it cannot run most FFI or inline assembly; it is 10–100× slower or worse; it does not explore all thread interleavings (it samples some). "Passes Miri" means "no UB found on these inputs".
- Complement with fuzzing, `loom` for concurrency, sanitizers, and a small, reviewed `unsafe` surface.

</details>

**55.** Your release binary is 80 MB and the build takes 12 minutes. Generics are everywhere. What do you do?

<details><summary>Strong answer outline</summary>

- Measure first: `cargo build --timings`, `cargo llvm-lines` (which generic functions are instantiated most), `cargo bloat` (what is in the binary).
- The inner-function trick: keep the generic shell thin and move the body into a non-generic function.

```rust
use std::path::Path;

pub fn open<P: AsRef<Path>>(path: P) -> std::io::Result<String> {
    fn inner(path: &Path) -> std::io::Result<String> {
        std::fs::read_to_string(path)
    }
    inner(path.as_ref())
}
```

- Use `dyn` at boundaries that are not hot. Avoid generic parameters that only exist for convenience (`impl Into<String>` on every argument).
- Trade-off: each step can cost runtime speed on hot paths. Benchmark the hot ones, and accept `dyn` everywhere else.

</details>

**56.** How do you evolve a published crate's API without breaking users?

<details><summary>Strong answer outline</summary>

- Make room in 1.0: `#[non_exhaustive]` on enums and on structs others should not build (they lose struct-literal syntax), private fields with constructors or builders, sealed traits for traits users should call but not implement.
- Sealed trait: `pub trait Store: private::Sealed`, where `private` is a private module. You can then add methods freely.
- Watch hidden contracts: auto traits (`Send`, `Sync`, `Unpin`) leak through `impl Trait` returns and `async fn`; type sizes leak if users transmute (they should not); a public dependency's types make its major version part of your API.
- State an MSRV and treat raising it as at least a minor change, announced. Test it in CI.
- Deprecate before you remove: `#[deprecated(since, note)]` for one minor release, then remove in the next major.
- Tools: `cargo-semver-checks` in CI. Staff angle: write the policy down so every crate in the organization follows it.

</details>

## Key points

- Structure every answer: what, how, example, trade-off, failure mode.
- Senior answers explain mechanisms; staff answers add when the mechanism is the wrong choice.
- Connect answers to Liftlog whenever you can. Real examples beat textbook ones.
- Practise aloud; revisit any question you could not answer in two minutes.
