# Week 1 Review

**What you will learn**

- Whether you can explain ownership, borrowing, and the type system without notes.
- Where your understanding has gaps, before week 2 builds on it.
- How senior-level interview questions on Rust foundations sound, and what a strong answer contains.

Answer each question aloud or on paper **before** you open the answer. If you miss more than four self-check questions, reread the lessons they point to.

## Part 1: Self-check

**1.** What is the difference between `cargo check`, `cargo build`, and `cargo clippy`?

<details><summary>Answer</summary>

`cargo check` type-checks without generating code: fastest feedback. `cargo build` compiles to a binary in `target/debug/`. `cargo clippy` runs the compiler's checks plus several hundred lints about idioms, performance, and likely bugs. (Lesson 01)
</details>

**2.** Should you commit `Cargo.lock`? Should you commit `target/`?

<details><summary>Answer</summary>

Commit `Cargo.lock` for all projects; it makes builds reproducible. Never commit `target/`; it is build output and can be gigabytes. (Lesson 01)
</details>

**3.** What does this print, and why?

```rust
fn main() {
    let x = 5;
    let x = x * 2;
    {
        let x = "inner";
        println!("{x}");
    }
    println!("{x}");
}
```

<details><summary>Answer</summary>

`inner`, then `10`. Each `let` creates a new variable that shadows the previous one. The inner shadow ends at the closing brace, so the outer `x` (10) is visible again. Shadowing is not mutation. (Lesson 02)
</details>

**4.** Why does `let total: f64 = weight * reps;` fail when `reps: u32`? How do you fix it?

<details><summary>Answer</summary>

Rust never converts numeric types implicitly. There is no `f64 * u32` implementation. Convert explicitly: `weight * f64::from(reps)`. `From` exists because the conversion is lossless. (Lesson 02)
</details>

**5.** What happens when a `u8` overflows in a debug build? In a release build? How do you make the behaviour explicit?

<details><summary>Answer</summary>

Debug builds panic. Release builds wrap by default. Use `checked_add` (returns `Option`), `wrapping_add`, `saturating_add`, or `overflowing_add` to state the intent. (Lesson 02)
</details>

**6.** Why does this function fail to compile?

```rust,compile_fail
fn double(x: i32) -> i32 {
    x * 2;
}

fn main() {
    println!("{}", double(2));
}
```

<details><summary>Answer</summary>

The semicolon turns `x * 2` into a statement. The body then has no tail expression, so it evaluates to `()`, which does not match `i32` (`E0308`). Remove the semicolon. (Lesson 02)
</details>

**7.** State the three ownership rules.

<details><summary>Answer</summary>

Each value has one owner. There is only one owner at a time. When the owner goes out of scope, the value is dropped. (Lesson 03)
</details>

**8.** After `let b = a;` where `a: String`, why can't you use `a`? What was copied in memory?

<details><summary>Answer</summary>

Ownership moved to `b`. Only the stack header (pointer, length, capacity) was copied; the heap bytes were not. If both stayed valid, both would free the same buffer: a double free. So the compiler marks `a` as moved (`E0382` if you use it). (Lesson 03)
</details>

**9.** What is the difference between `Copy` and `Clone`? Can a struct with a `String` field be `Copy`?

<details><summary>Answer</summary>

`Copy` is an implicit, cheap bitwise duplicate on assignment; the source stays valid. `Clone` is an explicit `.clone()` call that can do anything, often a heap allocation. A struct with a `String` cannot be `Copy`, because a bitwise copy would create two owners of one heap buffer. (Lesson 03)
</details>

**10.** State the borrow rules.

<details><summary>Answer</summary>

At any point, a value may have any number of shared references (`&T`) or exactly one mutable reference (`&mut T`), never both. References must never outlive the value they point to. (Lesson 04)
</details>

**11.** Why does this fail, and what are two fixes?

```rust,compile_fail
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

<details><summary>Answer</summary>

`first` is a shared borrow of `v` that is still used after `v.push(4)` needs a mutable borrow (`E0502`). `push` may reallocate and leave `first` dangling. Fixes: copy the value (`let first = v[0];`), or move the `println!` before the `push` so the borrow ends earlier. (Lesson 04)
</details>

**12.** Why is `&[T]` a better parameter type than `&Vec<T>`?

<details><summary>Answer</summary>

`&[T]` accepts arrays, vectors, and sub-slices. `&Vec<T>` accepts only whole vectors and adds an extra indirection. A function that only reads elements should not care how they are stored. Clippy's `ptr_arg` lint flags `&Vec<T>`. (Lesson 04)
</details>

**13.** What is a slice in memory?

<details><summary>Answer</summary>

A fat pointer: a pointer to the first element plus a length. It borrows a contiguous run of elements owned by something else. (Lesson 04)
</details>

**14.** Why can't you write `s[0]` on a `String`? What does `s.len()` return?

<details><summary>Answer</summary>

Strings are UTF-8. A character can be 1–4 bytes, so "position 0" is ambiguous and finding the nth character is O(n). Rust refuses to hide that behind `[]`. `len()` returns the number of bytes, not characters. Use `chars()`, `char_indices()`, or byte ranges on character boundaries. (Lesson 05)
</details>

**15.** A function only reads text. Should it take `String`, `&String`, or `&str`? A struct stores a name. Which type should the field be?

<details><summary>Answer</summary>

Take `&str`: it accepts literals, `String`s (through deref coercion), and slices. The struct field should usually be `String`, so the struct owns its data and has no lifetime parameter. (Lesson 05)
</details>

**16.** What do `&self`, `&mut self`, and `self` mean as method receivers?

<details><summary>Answer</summary>

`&self` borrows to read. `&mut self` borrows to change, and requires the caller's binding to be `mut`. `self` takes ownership: the caller's value is moved and gone after the call (used for `into_*` conversions and builders). (Lesson 06)
</details>

**17.** Why can't you `#[derive(Eq, Hash)]` on a struct with an `f64` field?

<details><summary>Answer</summary>

`f64` is not `Eq`, because `NaN != NaN` breaks reflexivity. It is not `Hash` either. Derives require every field to implement the trait. Use integers (grams instead of kilograms) or a newtype with explicit rules. (Lesson 06)
</details>

**18.** Why should you avoid a `_ =>` arm when matching on your own enum?

<details><summary>Answer</summary>

The wildcard turns off exhaustiveness checking for that `match`. When a variant is added later, it falls silently into the default branch instead of producing a compile error at every place that must handle it. (Lesson 07)
</details>

**19.** When do you use `if let`, `let else`, and `matches!`?

<details><summary>Answer</summary>

`if let`: run code for one pattern, ignore the rest. `let else`: bind a value from a pattern or leave the block (`return`, `continue`, `break`, `panic!`). `matches!`: turn a pattern test into a `bool`. (Lesson 07)
</details>

**20.** What does `?` do on a `Result`? On an `Option`? Can you mix them?

<details><summary>Answer</summary>

On `Ok(v)` / `Some(v)` it evaluates to `v`. On `Err(e)` it returns `Err(From::from(e))` from the function; on `None` it returns `None`. You cannot apply `?` to an `Option` in a function returning `Result` (or the reverse); convert with `ok_or(...)` or `.ok()` first. (Lesson 08)
</details>

**21.** When should code panic instead of returning `Result`?

<details><summary>Answer</summary>

Panic for bugs: a broken invariant that your own code should guarantee. Return `Result` when the caller can cause or handle the failure (bad input, missing data, I/O). `unwrap` and `expect` are fine in tests and prototypes. (Lesson 08)
</details>

**22.** You created `src/plan.rs` but the compiler ignores it. Why?

<details><summary>Answer</summary>

A file joins the crate only when a parent module declares it with `mod plan;` (for example in `lib.rs`). `use` does not load files. (Lesson 09)
</details>

**23.** How do you insert-or-update a `HashMap` entry with one lookup?

<details><summary>Answer</summary>

The entry API: `*map.entry(key).or_insert(0) += 1;`, or `map.entry(key).or_default().push(x);`, or `.and_modify(|v| ...).or_insert(v)`. (Lesson 09)
</details>

**24.** What is the amortized cost of `Vec::push`, and why?

<details><summary>Answer</summary>

O(1) amortized. When capacity runs out, the `Vec` allocates a buffer about twice as large and copies elements. Doubling makes reallocations rare enough that n pushes copy at most about 2n elements in total. (Fundamentals)
</details>

**25.** A sliding window solution has a `while` loop inside a `for` loop. Why can it still be O(n)?

<details><summary>Answer</summary>

The inner loop advances `start`, which only moves forward and never exceeds `n`. Across the whole run, the inner loop body executes at most n times. Total work is O(n) amortized. (Fundamentals)
</details>

## Part 2: Interview questions

These are the foundation questions a senior or staff Rust interview uses to probe depth. A strong answer explains *why*, names trade-offs, and connects to real failure modes.

**1.** Explain Rust's ownership model to an engineer who has only used Java or Kotlin. What problems does it solve, and what does it cost?

<details><summary>What a strong answer contains</summary>

- Single owner per value; drop at end of scope; moves transfer ownership; borrows grant temporary access under "many readers or one writer".
- Solves at compile time: use-after-free, double free, dangling pointers, iterator invalidation, and data races. No GC pauses; deterministic resource cleanup (files, locks, sockets: RAII).
- Costs: a learning curve; some correct programs are rejected; designs with shared mutable graphs (doubly linked lists, observer patterns) need different structure or explicit tools (`Rc<RefCell<_>>`, arenas, indexes), which have their own costs.
- Senior signal: names the trade-off explicitly, and mentions that the same rules underpin `Send`/`Sync` and fearless concurrency.
</details>

**2.** Why does Rust forbid a shared reference and a mutable reference to the same data at the same time, even in single-threaded code?

<details><summary>What a strong answer contains</summary>

- Aliasing plus mutation is the root of iterator invalidation and dangling pointers: `push` can reallocate a `Vec` under an existing reference.
- The rule also lets the compiler optimize: `&mut T` is guaranteed unique (like C's `restrict`), and `&T` data does not change behind your back.
- It makes local reasoning possible: a function receiving `&T` knows nobody changes the value during the call.
- Mentions the escape hatch (interior mutability: `Cell`, `RefCell`, `Mutex`) moves the check to runtime or makes it safe by design. Week 3.
</details>

**3.** What happens in memory when you move a `Vec<String>` into a function? When you clone it?

<details><summary>What a strong answer contains</summary>

- Move: copies the 24-byte header (pointer, length, capacity) into the callee's parameter. No heap traffic. The caller's binding becomes unusable; no drop runs for it.
- Clone: allocates a new buffer for the `Vec`, then clones every `String`, which allocates for each one: n + 1 allocations and copies of every byte.
- The compiler may optimize moves further (even avoid the header copy), but the semantics are a shallow copy.
- Senior signal: discusses when cloning is acceptable (cold paths, small data, simplifying ownership at boundaries) versus a smell (hot loops, cloning to silence the borrow checker), and mentions `Rc`/`Arc` for cheap shared ownership.
</details>

**4.** When would you choose `Copy` for a type you define? When would you avoid it even though the compiler allows it?

<details><summary>What a strong answer contains</summary>

- Choose `Copy` for small, plain-data value types: ids, coordinates, units, field-less enums. It makes APIs ergonomic.
- Avoid it for large structs (implicit copies are silent costs), for types that may later gain a non-`Copy` field (removing `Copy` is a breaking change for users), and for types where copying has meaning (handles, tokens) that should be explicit.
- Notes that `Copy` cannot coexist with `Drop`.
</details>

**5.** Design the function signature for "find the longest word in a text". Discuss `String` vs `&str` in the parameter and the return type.

<details><summary>What a strong answer contains</summary>

- `fn longest_word(text: &str) -> &str` (or `Option<&str>` for empty input). Borrowing in and out: zero allocations; the result is a slice of the input, tied to its lifetime by elision.
- Returning `String` forces an allocation and a copy; only needed if the result must outlive the input or be modified.
- Taking `String` forces callers to give up or clone their text.
- Mentions Unicode: "longest" by bytes or by `char`s? And what counts as a word separator?
- Senior signal: discusses `Option` versus an empty string for "no word", and naming ties.
</details>

**6.** Rust has no exceptions. How does error handling work, and what are the trade-offs versus checked and unchecked exceptions?

<details><summary>What a strong answer contains</summary>

- Recoverable errors are values: `Result<T, E>`, propagated explicitly with `?`, which also converts error types via `From`. Unrecoverable errors are panics.
- Pros: failure is visible in the signature; control flow is explicit; `#[must_use]` warns on ignored results; zero-cost when no error; errors compose as enums.
- Cons: more types to design; error conversion boilerplate (reduced by `thiserror`/`anyhow`, week 2); no stack trace by default (backtraces are opt-in).
- Compared to Java checked exceptions: similar explicitness, but `?` makes propagation cheap and errors are first-class data. Compared to Kotlin's unchecked exceptions: no hidden control flow.
- Senior signal: distinguishes library errors (precise enums callers can match) from application errors (context-rich, reported to humans).
</details>

**7.** When is it acceptable to call `unwrap()` in production code?

<details><summary>What a strong answer contains</summary>

- When `None`/`Err` would be a bug: an invariant your code guarantees, ideally local and obvious (a regex literal that is known valid, a lock that cannot be poisoned in your design).
- Prefer `expect("why this cannot fail")` to document the invariant.
- Not acceptable on input, I/O, parsing, or anything a user or network can influence.
- Mentions that a panic in a library takes the decision away from every caller, and that panics in a server task can bring down work for other users. Some teams lint against `unwrap` (`clippy::unwrap_used`) in non-test code.
</details>

**8.** You need to model a workout plan's lifecycle (Draft, Published, Archived). Compare an enum, a pair of booleans, and a string field.

<details><summary>What a strong answer contains</summary>

- Enum: only valid states are representable; `match` is exhaustive, so adding a state lists every place to update; data can live inside the variant that needs it.
- Booleans: four combinations for three states; `is_published && is_archived` is representable and must be guarded everywhere.
- String: typos compile; no exhaustiveness; parsing scattered through the code.
- Senior signal: "make illegal states unrepresentable"; mentions putting variant-specific data in variants (for example `published_at` only on `Published`), and the typestate pattern for compile-time transitions (week 2), with its trade-off when states come from a database at runtime.
</details>

**9.** In an event-sourced aggregate, why should `decide` take `&State` and `evolve` take `State` by value? What would go wrong if `evolve` returned `Result`?

<details><summary>What a strong answer contains</summary>

- `decide` only reads: a shared borrow documents that and lets the caller keep the state (for example, to retry or log).
- `evolve` consumes the old state and returns the new one, so the fold moves data through without cloning collections.
- Events are facts that already happened and are stored. If `evolve` could fail, a stored stream could become unloadable forever after a code change. Validation belongs in `decide`; `evolve` must be total.
- Mentions that a pure core is trivial to test (given-when-then with no mocks) and deterministic to replay.
- Follow-up an interviewer will ask: "What does `evolve` do with an event that makes no sense in the current state, such as `SetLogged` on a completed session?" Strong answers: it must not fail and must not silently corrupt. Options are to ignore it, to apply it anyway (the event is the truth), or to panic in debug builds only. Each choice has a cost, and the team should pick one deliberately and test it.
</details>

**10.** Explain the cost of `HashMap` operations. When would you pick `BTreeMap`, a sorted `Vec`, or a plain `Vec` with linear search instead?

<details><summary>What a strong answer contains</summary>

- `HashMap`: O(1) average insert/lookup, O(n) worst case with collisions; hashing cost scales with key size; default SipHash is DoS-resistant but slower than alternatives; no ordering.
- `BTreeMap`: O(log n), ordered iteration, range queries, deterministic output.
- Sorted `Vec` + binary search: O(log n) lookup, O(n) insert, excellent cache locality; great for build-once, read-many data.
- Plain `Vec` with linear scan: fastest for small n (tens of elements) because of cache locality and no hashing.
- Senior signal: says "measure", mentions that big-O hides constants and memory layout, and that iteration-order dependence on `HashMap` is a source of flaky tests.
</details>

**11.** Walk through how you would solve two-sum in an interview, including complexity, edge cases, and Rust-specific concerns.

<details><summary>What a strong answer contains</summary>

- Clarify: sorted? duplicates? exactly one answer? return indexes or values? what if none?
- Brute force O(n²) time, O(1) space. Sorted input: two pointers, O(n) time, O(1) space. Unsorted: one pass with `HashMap<value, index>`, O(n) time and space; look up the complement before inserting.
- Edge cases: empty, one element, same value twice, negatives.
- Rust specifics: `target - x` can overflow `i32` (use `checked_sub` or widen to `i64`); return `Option<(usize, usize)>` rather than `(-1, -1)`; take `&[i32]`.
</details>

**12.** How do Rust's module privacy rules help you protect invariants? Give an example from a domain model.

<details><summary>What a strong answer contains</summary>

- Items and fields are private by default. A `pub struct` with private fields cannot be built with a struct literal outside its module; callers must use constructors that validate.
- Example: a `WorkoutSession` whose `sets` field is private, so only `evolve` can add sets; or a `Reps` newtype whose only constructor rejects 0.
- `pub(crate)` exposes internals within a crate without making them part of the public API.
- Senior signal: connects privacy to semver (what is public is a promise), and to "parse, don't validate".
</details>

**13.** A teammate's code is full of `.clone()` calls added "to make the borrow checker happy". How do you review it?

<details><summary>What a strong answer contains</summary>

- Ask what each clone protects: often the fix is a borrowed parameter (`&str`, `&[T]`), ending a borrow earlier, restructuring into two phases (read, then write), or returning owned data from where it is created.
- Distinguish cheap clones (`Copy` types, `Rc`/`Arc` handles) from deep ones (`Vec<String>`).
- Accept clones that simplify code on cold paths; push back in hot loops.
- Knows the tooling limits: default Clippy catches only a few cases (`clone_on_copy`, `unnecessary_to_owned`); `redundant_clone` is an opt-in nursery lint. Profile before arguing about micro-costs.
- Senior signal: frames it as teaching, not gatekeeping, and proposes a pattern the team can reuse.
</details>

**14.** A training-volume report sums `weight_grams * reps` across a year of sets. It passes every test, but a customer reports a wildly wrong total. What happened, and how do you design so it cannot happen again?

<details><summary>What a strong answer contains</summary>

- Likely integer overflow. Release builds wrap silently by default, so tests in debug mode never saw it (or the test data was small). A `u32` of grams overflows at about 4,295 tonnes, which a heavy lifter's yearly volume can exceed.
- Other suspects in the same family: an `as` cast that truncated (`u64 as u32`), or floats that lost precision.
- Fixes, with trade-offs: a wider accumulator (`u64`) is cheap and enough here; `checked_*` makes overflow an explicit error path; `saturating_*` caps silently (wrong for money and reports); `overflow-checks = true` in the release profile catches it everywhere at a small cost.
- Design: integers for quantities (grams, not `f64` kilograms), types that name the unit, `TryFrom` instead of `as`, and a property test that feeds extreme values.
- Senior signal: asks how the bad number reached a customer (missing release-mode tests, no sanity bounds) and proposes a guard at the boundary, not just a local patch.
</details>

## Key points

- Self-check failures point to specific lessons. Reread them before week 2.
- Interview answers need the "why": costs, trade-offs, and failure modes.
- Ownership, borrowing, and enums are not syntax trivia. They are design tools. Explain them that way.
