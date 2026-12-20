# Week 6 Review

## What you will learn

- Whether you can recall this week's core facts without notes.
- Whether you can explain trade-offs at the depth a senior or staff interview expects.
- Which lessons to revisit before the interview prep day.

Answer out loud or on paper first. Then open the answer.

## Self-check

**1.** Why can a benchmark of `(0..n).sum()` report a few nanoseconds for any `n`?

<details><summary>Answer</summary>

LLVM replaces the loop with the closed form, or deletes it if the result is unused. Wrap inputs in `std::hint::black_box` and use a harness like Criterion that consumes results.

</details>

**2.** What does `iter_batched` give you that `iter` does not?

<details><summary>Answer</summary>

A setup closure whose cost is not measured. Use it when the routine consumes or mutates its input, so each iteration needs a fresh copy.

</details>

**3.** In a flamegraph, what does the x-axis mean?

<details><summary>Answer</summary>

Nothing about time. Frames are sorted and merged; width is the share of samples. The y-axis is stack depth.

</details>

**4.** Why does a sampling profiler barely show a handler that waits 200 ms for KurrentDB?

<details><summary>Answer</summary>

It samples CPU stacks. A task waiting on I/O is not running, so it is not sampled. Use tracing spans or off-CPU profiling for waiting time.

</details>

**5.** What is `size_of::<Option<Box<u64>>>()` on a 64-bit target, and why?

<details><summary>Answer</summary>

8. `Box` is never null, so `None` uses the null pattern (a niche). No separate tag is needed.

</details>

**6.** What is `size_of::<Option<u32>>()`, and why is it different?

<details><summary>Answer</summary>

8. Every `u32` bit pattern is valid, so there is no niche. The tag needs its own space, padded to alignment 4. `Option<NonZeroU32>` is 4.

</details>

**7.** What does `#[repr(C)]` guarantee that the default representation does not?

<details><summary>Answer</summary>

Fields in declaration order with C's padding rules, so the layout is stable and matches C. The default `repr(Rust)` may reorder fields and change between compiler versions.

</details>

**8.** Give two reasons a `Vec<T>` scan beats a `LinkedList<T>` scan with the same O(n).

<details><summary>Answer</summary>

Contiguous memory uses whole cache lines and the hardware prefetcher; each list node is a separate allocation and a likely cache miss. The `Vec` loop can also be vectorized.

</details>

**9.** Why is `Vec::push` amortized O(1), and what growth policy would make it O(n) amortized?

<details><summary>Answer</summary>

Geometric growth: total copies over n pushes are 1 + 2 + 4 + ... < n. Growing by a constant amount makes total copies quadratic, so each push is O(n) amortized.

</details>

**10.** List the five operations that require `unsafe`.

<details><summary>Answer</summary>

Dereference a raw pointer; call an `unsafe fn`; access a `static mut`; implement an `unsafe trait`; access a `union` field.

</details>

**11.** What is the difference between "this function uses `unsafe`" and "this function is unsound"?

<details><summary>Answer</summary>

Using `unsafe` is fine when the code upholds the rules. A function is unsound when some safe caller can trigger undefined behaviour through it. Unsound is always a bug.

</details>

**12.** Why is `*p = value` wrong for writing into uninitialized memory?

<details><summary>Answer</summary>

Assignment drops the old value first. Dropping uninitialized memory reads garbage: UB. Use `ptr::write` or `MaybeUninit::write`.

</details>

**13.** Why is `Cell<T>` `!Sync`?

<details><summary>Answer</summary>

It allows mutation through `&Cell<T>` without synchronization. If `&Cell<T>` crossed threads, two threads could write at once: a data race. `UnsafeCell` is `!Sync`, and `Cell` inherits that.

</details>

**14.** What does Miri detect, and what can it not do?

<details><summary>Answer</summary>

It detects UB on executed paths: out-of-bounds, use-after-free, uninitialized reads, invalid values, aliasing violations, leaks, some data races. It cannot run most FFI or I/O, and it only checks paths your tests execute.

</details>

**15.** What must be true of every struct passed by value or pointer to C?

<details><summary>Answer</summary>

It must be `#[repr(C)]` (or `repr(transparent)` over a C-compatible type), so field order and padding match C.

</details>

**16.** Why must panics not cross an `extern "C"` boundary, and what do you do instead?

<details><summary>Answer</summary>

C cannot unwind Rust frames. Since Rust 1.81 the process aborts if a panic tries to leave an `extern "C"` function. Use `std::panic::catch_unwind` at the boundary and return an error code.

</details>

**17.** What is wrong with `macro_rules! sq { ($x:expr) => { $x * $x } }`?

<details><summary>Answer</summary>

`$x` is evaluated twice. A side-effecting argument runs twice. Bind it once: `{{ let x = $x; x * x }}`.

</details>

**18.** Why use `$crate` and fully qualified paths in an exported macro?

<details><summary>Answer</summary>

Hygiene covers local variables only. Paths are resolved at the call site, where the caller may not have imported your items or may have shadowed names. `$crate` resolves to your crate wherever the macro is used.

</details>

**19.** What is the difference between a derive macro and an attribute macro?

<details><summary>Answer</summary>

A derive adds new items next to the type and cannot change it. An attribute macro receives the item and replaces it, so it can rewrite it (for example `#[tokio::main]`).

</details>

**20.** Name three semver-breaking changes that are easy to make by accident.

<details><summary>Answer</summary>

Adding a variant to an exhaustive public enum; adding a public field to an all-public struct; losing `Send`/`Sync` by adding an `Rc` or raw pointer field; tightening a generic bound; exposing a dependency's type and bumping its major version.

</details>

**21.** Why should `-D warnings` live in CI rather than `#![deny(warnings)]` in source?

<details><summary>Answer</summary>

A new compiler or Clippy release adds lints. A source-level deny breaks every downstream build and every local build on upgrade. In CI, you control when to upgrade and fix.

</details>

**22.** What does `SQLX_OFFLINE=true` do?

<details><summary>Answer</summary>

`sqlx::query!` reads cached query metadata from `.sqlx/` instead of connecting to a database at compile time. CI can build without a database for compilation.

</details>

**23.** A v1 event has no `schema_version` in metadata. What do you do?

<details><summary>Answer</summary>

Treat it as version 1 and run it through the upcaster chain to the current version.

</details>

**24.** Why must an old reader fail on a `schema_version` newer than it knows?

<details><summary>Answer</summary>

It cannot know what changed. Guessing may misread fields and corrupt state or projections silently. Failing loudly stops the damage; deploying readers before writers prevents it.

</details>

**25.** When should you not add snapshots?

<details><summary>Answer</summary>

When streams are short (folding is microseconds and the network dominates), when the model could be changed to keep streams short (closing the books), or when no measurement shows load time over budget.

</details>

## Interview questions

**1.** A teammate says their change made a function 30% faster. What do you ask before approving?

<details><summary>What a strong answer contains</summary>

The benchmark and its input (realistic sizes, not sorted or all-zero data). Confidence intervals and whether the change exceeds run-to-run noise. Release build, same machine, saved baseline. Whether the function matters: what fraction of end-to-end time it represents (Amdahl). Whether the change adds complexity or `unsafe`, and if the win holds under production-like load.

</details>

**2.** Walk me through how you would find out why p99 latency of an axum endpoint doubled after a release.

<details><summary>What a strong answer contains</summary>

Start from metrics and traces, not a profiler: which span grew? Compare releases (diff, dependency bumps). Separate CPU from waiting: pool saturation, lock contention, downstream latency, blocking in async. Reproduce with a load test. If CPU, profile a release build (flamegraph/samply). If waiting, check `tokio` task metrics, connection pool wait times, and `spawn_blocking` use. One hypothesis at a time; confirm the fix with the same load test. Mention Little's law if a pool is involved.

</details>

**3.** When would you choose a struct-of-arrays layout, and what does it cost?

<details><summary>What a strong answer contains</summary>

Hot loops that scan many elements but read few fields: analytics, physics, columnar processing. Benefits: less memory traffic, better vectorization. Costs: insert/remove touches every column; invariants (equal lengths) to maintain; worse ergonomics; random access to a whole record is slower. Choose with a benchmark and a profile, and encapsulate the layout behind an API.

</details>

**4.** Define soundness. Show me an unsound safe function and how you would fix it.

<details><summary>What a strong answer contains</summary>

A safe API is sound if no safe code can cause UB through it, for any input. Example: `fn first(v: &[u32]) -> u32 { unsafe { *v.get_unchecked(0) } }` is UB for an empty slice. Fixes: check and return `Option`, or mark it `unsafe fn` with a `# Safety` section. Mentions that the module is the unit of safety and that safe code in the module can break invariants.

</details>

**5.** You are reviewing a PR that adds `unsafe impl<T> Send for Handle<T> {}`. What do you check?

<details><summary>What a strong answer contains</summary>

Whether `T: Send` (and maybe `Sync`) bounds are needed: without them, an `Rc` could move across threads. What the raw pointer points to and who owns it. Whether the pointee is accessed from multiple threads and how it is synchronized. Whether the underlying resource (a C handle) is thread-safe. A SAFETY comment that argues all of this. Prefer removing the need: use `Arc`, `Mutex`, or a safe abstraction.

</details>

**6.** How do `UnsafeCell`, `Cell`, `RefCell`, and `Mutex` relate?

<details><summary>What a strong answer contains</summary>

`UnsafeCell` is the only primitive that permits mutation through `&T`; the others are safe wrappers. `Cell` never exposes references (copy/move in and out), `!Sync`. `RefCell` tracks borrows at run time and panics on conflict, `!Sync`. `Mutex` uses locking to provide `Sync`. Knows the costs: `RefCell` borrow flag, `Mutex` atomics and potential contention, poisoning.

</details>

**7.** How would you wrap a C library that returns a handle and requires `lib_free(handle)`?

<details><summary>What a strong answer contains</summary>

A `-sys` crate with raw declarations (`bindgen`), and a safe crate with an RAII struct holding `NonNull<RawHandle>`, freed in `Drop`. Constructors convert null to an error. Strings converted with `CString`/`CStr` and lifetimes respected. Thread-safety decided from the C library's docs, expressed via `Send`/`Sync` impls (or their absence). Panics caught in any callbacks. Tests, ideally with sanitizers.

</details>

**8.** When is a macro the right tool, and when is it a smell?

<details><summary>What a strong answer contains</summary>

Right: variadic syntax, generating repetitive items that must stay in sync, early-return control flow, compile-time string generation. Smell: a function or generic would work; logic hidden in transcribers; poor error messages; heavy procedural macros adding compile time for small savings. Prefers thin macros that delegate to real functions.

</details>

**9.** How do you evolve a public library's error enum without breaking users?

<details><summary>What a strong answer contains</summary>

`#[non_exhaustive]` from the first release, so adding variants is minor. Keep fields private or the variants `non_exhaustive` too. Provide accessor methods (`is_retryable()`). Use `cargo-semver-checks` in CI. Deprecate before removal. Knows that `non_exhaustive` has no effect within the defining crate.

</details>

**10.** Design the CI for a 15-crate Rust workspace that currently takes 35 minutes.

<details><summary>What a strong answer contains</summary>

Measure where time goes first (`cargo build --timings`, job durations). Cheap gates first, in parallel. Dependency and target caching. `cargo nextest` and test partitioning. Split integration tests that need services into their own job. Only run Miri/benches on relevant crates. Reduce compile time: fewer proc macros, feature unification, splitting large crates, `debug = "line-tables-only"`. Track flaky tests with owners. Target under 10 minutes for PRs.

</details>

**11.** Production holds 50 million `SetLogged` v1 events. Product now wants warm-up sets excluded from personal records, so `SetLogged` needs a `kind` field. Walk me through the change.

<details><summary>What a strong answer contains</summary>

Do not rewrite history: events are immutable facts. Add `SetLogged` v2 with `kind` (`warmup`, `working`, `drop`, `failure`) and bump `schema_version` in metadata (missing means 1). Write a pure, tested JSON upcaster v1 → v2 in the infrastructure layer that adds `"kind": "working"`, because that is the only safe assumption about old sets; the domain only sees v2. Fixture tests with real v1 payloads. Deploy readers (every subscriber and projection) before writers; old readers fail loudly on an unknown version. The PR projection now skips warm-ups; old sets default to working, so existing records stay valid and no rebuild is strictly needed. Add `kind` to the API as optional with a default, so old clients keep working. Record an ADR. Bonus: explains why changing a field's *meaning* would need a new event type instead.

</details>

**12.** When would you add snapshots, and how do you make them safe?

<details><summary>What a strong answer contains</summary>

Only when measured load time exceeds budget and the model cannot shorten the stream (closing the books). Snapshots are a cache: separate stream or table, `$maxCount: 1`, written asynchronously after append, failures non-fatal. Versioned by state schema; mismatch means full replay. Property test: snapshot + tail equals full replay. Never the source of truth. Mentions that projections use checkpoints, not snapshots.

</details>

**13.** What makes a code review comment from a staff engineer different from one by a mid-level engineer?

<details><summary>What a strong answer contains</summary>

Prioritizes by risk (soundness, data loss, security, operability) over style. Explains *why* and offers an alternative. Distinguishes blocking from non-blocking. Looks at the change in system context: failure modes, evolution, observability. Teaches patterns rather than fixing lines. Knows when to move a discussion to a design doc rather than a PR thread.

</details>
