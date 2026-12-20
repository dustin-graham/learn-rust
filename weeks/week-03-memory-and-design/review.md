# Week 3 Review

**What you will learn**

- Whether you can explain this week's memory model without notes.
- Where your understanding of interior mutability, variance, and API design has gaps.
- How to answer senior-level questions about ownership design and trade-offs.

Answer each question out loud or on paper *before* you open the answer.

## Part 1 — Self-check

1. What is the size of `String` on a 64-bit target, and what are its parts?
   <details><summary>Answer</summary>24 bytes: a pointer to the heap buffer, the capacity, and the length. The text itself is on the heap and is not counted by `size_of`.</details>

2. Why is `Option<Box<T>>` the same size as `Box<T>`, but `Option<u32>` bigger than `u32`?
   <details><summary>Answer</summary>A `Box` is never null, so the compiler uses null as the `None` value (a niche). Every bit pattern of `u32` is valid, so `Option<u32>` needs a separate tag, plus padding for alignment: 8 bytes.</details>

3. Name the three kinds of dynamically sized types, and what a pointer to each carries.
   <details><summary>Answer</summary>`str` and `[T]` (pointer + length) and `dyn Trait` (pointer + vtable pointer). These are fat pointers, 16 bytes on 64-bit.</details>

4. What does `T: ?Sized` mean, and when do you need it?
   <details><summary>Answer</summary>It removes the implicit `Sized` bound, so `T` may be a DST. You need it when you only use `T` behind a pointer and want callers to pass `str`, slices, or trait objects, for example `fn f<T: Debug + ?Sized>(x: &T)` or blanket impls `impl<T: Trait + ?Sized> Trait for &T`.</details>

5. Why does `enum List { Cons(i32, List), Nil }` fail to compile, and what are two fixes?
   <details><summary>Answer</summary>The type would contain itself, so its size is infinite (E0072). Add indirection: `Cons(i32, Box<List>)`, or store children in a collection such as `Vec<List>` that keeps them on the heap.</details>

6. What does `Rc::clone(&a)` copy? What does it not copy?
   <details><summary>Answer</summary>It copies the pointer and increments the strong count. It does not clone the value inside.</details>

7. Why can't you get `&mut T` from an `Rc<T>` directly?
   <details><summary>Answer</summary>Other `Rc` handles may exist and could read the value at the same time. A `&mut` would break aliasing XOR mutation. Use `Rc::get_mut` (only when unique), `Rc::make_mut` (clone on write), or put a `Cell`/`RefCell` inside.</details>

8. How does a `Weak<T>` differ from an `Rc<T>`, and how do you use one?
   <details><summary>Answer</summary>A `Weak` does not keep the value alive (it bumps the weak count only). Call `upgrade()` to get `Option<Rc<T>>`: `None` if the value was dropped. Use it for back-pointers and caches to avoid cycles.</details>

9. What happens at run time if you call `borrow_mut()` on a `RefCell` that is already borrowed?
   <details><summary>Answer</summary>It panics ("RefCell already borrowed"). `try_borrow_mut()` returns an `Err` instead.</details>

10. When is `Cell<T>` enough, and why is it cheaper than `RefCell<T>`?
    <details><summary>Answer</summary>When you only need to get, set, or swap whole values, typically `Copy` types like counters and flags. `Cell` never lends a reference, so it needs no borrow counter and no checks.</details>

11. Why can `OnceCell::get_or_init` return `&T`, while a `RefCell` getter must return a `Ref<T>` guard?
    <details><summary>Answer</summary>A `OnceCell` value never changes after it is set, so plain shared references are safe for as long as the cell lives. A `RefCell` value can change later, so it must track live borrows with a guard.</details>

12. What is the thread-safe counterpart of `Rc<RefCell<T>>`? What happens if you lock a `Mutex` twice on one thread?
    <details><summary>Answer</summary>`Arc<Mutex<T>>` (or `Arc<RwLock<T>>`). Locking a `std::sync::Mutex` twice on the same thread deadlocks (or may panic; it is unspecified), where `RefCell` would panic.</details>

13. In which order are local variables dropped? Struct fields? `Vec` elements?
    <details><summary>Answer</summary>Locals: reverse declaration order. Fields: declaration order. `Vec` and array elements: front to back.</details>

14. What is the difference between `let _ = guard();` and `let _g = guard();`?
    <details><summary>Answer</summary>`_` does not bind, so the new value returned by `guard()` is dropped at the end of the statement. `_g` binds a variable that lives until the end of the scope. Careful: `let _ = existing_var;` moves nothing and drops nothing, because `existing_var` is a place, not a new value.</details>

15. Why is `std::mem::forget` a safe function?
    <details><summary>Answer</summary>Leaking memory does not break memory safety, and leaks are possible in safe code anyway (for example `Rc` cycles). So `unsafe` code must never rely on `Drop` running for soundness.</details>

16. How do you move a `String` field out of an enum you only have `&mut` access to?
    <details><summary>Answer</summary>Use `std::mem::replace(&mut self.state, placeholder)` (or `mem::take` if the type has a cheap `Default`), then match on the returned owned value.</details>

17. When should a function return `Cow<'_, str>`?
    <details><summary>Answer</summary>When it usually returns its input unchanged (borrow, no allocation) but sometimes must build a new string. Callers use it as `&str` either way.</details>

18. Which of these are invariant in `T`: `&T`, `&mut T`, `Box<T>`, `Cell<T>`, `fn(T)`?
    <details><summary>Answer</summary>`&mut T` and `Cell<T>` are invariant. `&T` and `Box<T>` are covariant. `fn(T)` is contravariant in `T`: a `fn(&'a str)` can be used where a `fn(&'static str)` is expected, not the other way round.</details>

19. Does `T: 'static` mean values of `T` live for the whole program?
    <details><summary>Answer</summary>No. It means `T` contains no borrows shorter than `'static`, so a value of `T` *could* be kept forever. Owned types like `String` satisfy it and are dropped normally.</details>

20. What does `Box<dyn Error>` mean, written out in full?
    <details><summary>Answer</summary>`Box<dyn Error + 'static>`. The default object lifetime bound for `Box<dyn Trait>` is `'static`.</details>

21. What is the difference between `pub(crate)` and `pub`? Why is `pub` on an item inside a private module not enough to export it?
    <details><summary>Answer</summary>`pub(crate)` is visible anywhere in the current crate but not to other crates. Visibility is checked along the whole path, so an item in a private module is unreachable from outside unless you re-export it with `pub use`.</details>

22. Why must cargo features be additive?
    <details><summary>Answer</summary>Cargo compiles each crate once per build, with the union of the features any dependent requests. If one crate enables a feature, every user in that build gets it. A feature that removes or changes behaviour would break some other user in the same build. (Resolver 2/3 keep build-dependency, dev-dependency, and other-platform features separate, but normal dependencies are still unified.)</details>

23. What do the method prefixes `as_`, `to_`, and `into_` signal?
    <details><summary>Answer</summary>`as_`: free, borrowed to borrowed. `to_`: expensive, usually allocates, borrowed to owned. `into_`: consumes `self`, owned to owned.</details>

24. What are the five things `unsafe` allows?
    <details><summary>Answer</summary>Dereference raw pointers; call `unsafe` functions (including FFI items not declared `safe`); access or modify mutable (or `extern`) statics; implement `unsafe` traits; read union fields. Edition 2024 also requires the `unsafe` keyword on `extern` blocks and on attributes such as `#[unsafe(no_mangle)]`, but those are promises, not extra powers.</details>

25. Why is a `BinaryHeap<f64>` a compile error, and what do you do instead?
    <details><summary>Answer</summary>`f64` is not `Ord` because NaN is unordered. Use integer units, or a wrapper type whose `Ord` uses `f64::total_cmp`.</details>

## Part 2 — Interview questions

Each answer lists what a strong candidate says. Aim for two to four minutes per answer.

1. **"Walk me through how you'd model a graph with cycles in Rust. Why not just use references?"**
   <details><summary>What a strong answer contains</summary>

   - References cannot express shared, mutable, cyclic ownership: a `&mut` must be unique and a `&T` must not outlive its target.
   - Option A: `Rc<RefCell<Node>>` with `Weak` for back edges. Works, but every access pays a borrow check, mistakes are run-time panics or leaks, and each node is a separate allocation.
   - Option B (usually preferred): an arena, `Vec<Node>` with `NodeId(u32)` links. One owner, plain `&`/`&mut` on the graph, cache-friendly, serialisable, cycles are free.
   - Trade-offs of indices: no protection against using an id with the wrong arena; removal causes ABA, fixed with generational indices. Branded/lifetime-tagged ids can catch the wrong-arena bug at compile time.
   - Mentions real-world use: ECS engines, compilers (rustc uses arenas and interned ids), `petgraph`/`slotmap`-style designs.
   </details>

2. **"When would you use `RefCell` in production code? When would you push back on it in a review?"**
   <details><summary>What a strong answer contains</summary>

   - Legit uses: memoisation behind `&self`, observer lists, test doubles that record calls, graph-like UI trees, single-threaded caches.
   - Costs: borrow errors move from compile time to run time; guards held across callbacks cause re-entrancy panics; it makes the type `!Sync`.
   - Push back when `&mut self` would work with a small restructure, when the data crosses threads (needs `Mutex`/`RwLock`/atomics), or when `RefCell` appears in public signatures.
   - Mitigations: keep borrows short, never call out while holding a guard, prefer `Cell`/`OnceCell` when they fit, encapsulate the cell behind a clean API.
   </details>

3. **"Explain variance. Give an example of a bug invariance prevents."**
   <details><summary>What a strong answer contains</summary>

   - Lifetimes form a subtyping relation (`'long: 'short`); variance says how a type constructor propagates it.
   - `&'a T` covariant; `&'a mut T` covariant in `'a`, invariant in `T`; `Cell`/`RefCell`/`UnsafeCell` invariant; `fn(T)` contravariant.
   - Bug example: if `&mut &'static str` could be used as `&mut &'short str`, you could store a short-lived `&str` into a `'static` slot and read it after it is freed.
   - Practical symptom: `&'a mut Vec<&'a str>` makes the vector mutably borrowed for its whole life. Fix by separating lifetimes.
   - Contravariance: a `fn(&'a str)` can stand in for a `fn(&'static str)`, because it accepts every string the slot will ever receive.
   - Failure mode in unsafe code: a hand-written type holding a `*const T` or `PhantomData<T>` gets the wrong variance, and safe code can then shrink or extend a lifetime it should not. Choosing the right `PhantomData` is part of soundness.
   - Bonus: `PhantomData<fn(T) -> T>` or an invariant lifetime brand is used to *force* invariance on purpose (generativity, branded indices).
   </details>

4. **"`thread::spawn` requires `F: 'static`. A junior asks why their closure that borrows a local doesn't compile. What do you tell them?"**
   <details><summary>What a strong answer contains</summary>

   - The spawned thread may outlive the current stack frame, so it cannot borrow locals. `'static` here means "owns everything it uses", not "lives forever".
   - Fixes: `move` owned data in; clone it; share with `Arc`; or use `std::thread::scope`, which guarantees the threads join before the scope ends and therefore allows borrowing.
   - Same rule for `tokio::spawn` (plus `Send`), and for `Box<dyn Trait>` which defaults to `+ 'static`.
   </details>

5. **"Design the in-memory event store for our tests. It must behave like KurrentDB for optimistic concurrency. What lock do you choose and why?"**
   <details><summary>What a strong answer contains</summary>

   - API: `&self` methods (a store is a shared handle); `append(stream, expected_revision, events)`, `read_stream`, `read_all`; owned return values.
   - Semantics: per-stream revisions from 0; `Any` / `NoStream` / `StreamExists` / `Exact(n)`; atomic multi-event append; a global order for `$all`.
   - The check and the write must happen under one lock acquisition, otherwise two writers both pass the check (TOCTOU).
   - `Mutex` is simplest; `RwLock` lets readers (projections, queries) proceed concurrently. `RefCell` would make it `!Sync` and block the async migration.
   - Guards never escape methods; nothing held across `.await` later. Mentions lock poisoning handling and a `Send + Sync` compile-time test.
   </details>

6. **"Enum, generic, or trait object? Pick one for: domain events, the event store used by the command handler, and a list of projections. Justify each."**
   <details><summary>What a strong answer contains</summary>

   - Domain events: an enum per aggregate. Closed set owned by the domain; exhaustive `match` in `evolve` forces updates when an event is added; easy serde.
   - Store in the handler: a generic parameter `CommandHandler<S: EventStore>`. Static dispatch, testable with doubles, no allocation; `dyn` only at the application edge if the backend is chosen at run time. Notes async traits are not straightforwardly dyn compatible.
   - Projections: `Vec<Box<dyn Projection>>` or `&mut [&mut dyn Projection]`. Heterogeneous set iterated together; dispatch cost is irrelevant next to I/O.
   - Frames the choice as "who adds new kinds, and must the compiler find all handlers?" before performance.
   </details>

7. **"Your command handler retries on a concurrency conflict. Is that always safe? What can go wrong?"**
   <details><summary>What a strong answer contains</summary>

   - Safe when `decide` is pure and re-run on freshly loaded state each attempt; the retry may legitimately reject the command.
   - Unsafe if side effects happened before the append (emails sent, external calls) or if the command was computed from stale state outside the handler.
   - Bound retries; add jitter/backoff under contention; surface `Conflict` to the caller after the limit.
   - Idempotency: if the append succeeded but the response was lost (network), a client retry may duplicate events. Use deterministic event ids or idempotency keys (KurrentDB deduplicates by event id in some cases; week 4).
   - Hot streams: frequent conflicts suggest the aggregate boundary is too big.
   </details>

8. **"What's the difference between `Rc` and `Arc`, and why does Rust have both?"**
   <details><summary>What a strong answer contains</summary>

   - Both count owners. `Rc` uses plain integer increments; `Arc` uses atomic operations, which cost more (cache-line traffic, memory fences).
   - `Rc` is `!Send`/`!Sync`, so the compiler stops it from crossing threads. You pay for atomics only when you need them.
   - Contrast with Swift (every class reference is atomically counted) and Java (tracing GC).
   - Neither collects cycles; use `Weak`.
   </details>

9. **"Review this signature: `pub fn add_exercise(&mut self, name: &String, tags: &Vec<String>) -> Result<(), Box<dyn std::error::Error>>`. What would you change?"**
   <details><summary>What a strong answer contains</summary>

   - `&String` → `&str` (or `impl Into<String>` if stored); `&Vec<String>` → `&[String]` or `impl IntoIterator<Item = impl Into<String>>`.
   - If the method stores the name, take ownership so the caller decides whether to clone.
   - A library should return a typed error enum (`thiserror`), `Send + Sync + 'static`, so callers can match on it; `Box<dyn Error>` is for applications.
   - Consider `#[must_use]`, and whether `()` should return the new id.
   - Cites API Guidelines: C-CALLER-CONTROL, C-GOOD-ERR, C-CONV.
   </details>

10. **"How do you keep a library's public API stable while the internals change a lot?"**
    <details><summary>What a strong answer contains</summary>

    - Private modules plus `pub use` re-exports: public paths are decoupled from the file layout.
    - Private fields with constructors and getters; `#[non_exhaustive]` on enums and structs that may grow.
    - Sealed traits when users should call but not implement a trait.
    - Additive cargo features only; heavy integrations behind features or separate crates.
    - Implement common traits early (orphan rule prevents users adding them).
    - Semver discipline and tooling (`cargo-semver-checks`), covered in week 6.
    </details>

11. **"What does `unsafe` actually promise? How would you review a PR that adds an `unsafe` block?"**
    <details><summary>What a strong answer contains</summary>

    - `unsafe` unlocks five operations; the borrow and type checkers still run. The author promises the language's invariants hold.
    - Review checklist: is it necessary (safe alternative in std)? Is there a `// SAFETY:` comment proving each precondition? Is the enclosing safe API sound for *every* safe caller (bounds checks, aliasing, lifetimes, panics mid-update)? Are invariants documented on the type? Is it tested under Miri?
    - Keep `unsafe` small and encapsulated; `#![forbid(unsafe_code)]` in crates that do not need it.
    - Knows that soundness bugs are often in the *safe* code around the block (a missing check).
    </details>

12. **"Explain Rust's drop order and give a case where it matters."**
    <details><summary>What a strong answer contains</summary>

    - Locals in reverse declaration order; fields in declaration order; elements front to back; temporaries at end of statement; `let _ = make_guard();` drops the new value immediately (but `let _ = existing;` drops nothing).
    - Edition 2024 detail: temporaries in a block's tail expression now drop before the block's locals, which fixes classic "borrowed value does not live long enough" errors with `RefCell::borrow()` in tail position.
    - Cases: a `MutexGuard` that must drop before a later lock to avoid deadlock; a transaction guard that must drop (roll back) before the connection it borrows; `let _ = lock()` releasing immediately by mistake; field order in a struct where one field borrows or depends on another (for example a handle that must close before its runtime).
    - Tools: explicit `drop(x)`, inner scopes, `ManuallyDrop` in advanced cases.
    </details>

13. **"Find the k most frequent events in a stream of 100 million events with limited memory. Walk me through it."**
    <details><summary>What a strong answer contains</summary>

    - If the number of distinct keys fits in memory: count with a `HashMap`, then a size-k min-heap over counts: O(n + d log k).
    - If it does not fit: approximate with Count-Min Sketch + heap, or Misra–Gries / Space-Saving for heavy hitters, with stated error bounds; or exact via partitioning by hash to disk and merging.
    - Rust specifics: `BinaryHeap<Reverse<(count, key)>>`, borrowing keys (`&str`) from a buffer vs owning `String`s, interning keys to `u32` to cut memory.
    - Mentions tie-breaking and stating complexity before coding.
    </details>

14. **"Your library builds and passes tests alone. Inside the company workspace, a sibling crate enables one of its features and your tests start failing. What is going on, and how do you prevent it?"**
    <details><summary>What a strong answer contains</summary>

    - Feature unification: the workspace builds your crate once, with the union of features all members ask for. Your crate now compiles with a feature you never test.
    - Root cause: a non-additive feature. It changes behaviour, removes an item, or two features are mutually exclusive (`backend-a` vs `backend-b`).
    - Fixes: make features strictly additive; replace "either/or" features with separate crates or run-time configuration; never gate a public API change on a feature.
    - Prevention: test the feature matrix in CI (`--no-default-features`, each feature alone, `--all-features`; tools like `cargo hack --feature-powerset`).
    - Knows resolver details: resolver 2/3 keep dev-, build-, and target-specific dependency features separate, so the bug appears only in some builds. `cargo tree -e features -i <crate>` shows who enabled what.
    </details>

## Key points

- If you missed more than five self-check questions, re-read lessons 1–5 before starting week 4.
- Interview answers should name the trade-off, the failure mode, and how you would test it.
- Week 4 builds directly on lesson 3 (`Arc`, `Mutex`, `Send`, `Sync`) and on your M3 store.
