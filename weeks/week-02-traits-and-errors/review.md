# Week 2 review

## What you will learn

- Check that you can explain each Week 2 concept without notes.
- Practise senior-level answers: trade-offs, failure modes, and "why".
- Find the lessons to revisit before Week 3.

Answer out loud or on paper first. Then open the answer. If you miss more than three self-check questions, reread the linked lesson before moving on.

## Part 1: Self-check

**1. What is the difference between a required method and a default method in a trait?**

<details><summary>Answer</summary>

A required method has no body: every implementor must write it. A default method has a body in the trait, written in terms of other trait methods. Implementors get it for free and may override it. (Lesson 1)

</details>

**2. State the orphan rule. What is the usual workaround?**

<details><summary>Answer</summary>

You may implement a trait for a type only if your crate defines the trait or the type. It guarantees at most one impl per trait/type pair (coherence). Workaround: wrap the foreign type in a local newtype. (Lessons 1, 9)

</details>

**3. What does `fn f(x: impl Display)` mean? How does it differ from `fn f() -> impl Display`?**

<details><summary>Answer</summary>

In argument position it is an anonymous generic parameter: the caller chooses the type. In return position the *function* chooses one concrete type and hides it from the caller. (Lesson 1)

</details>

**4. What is monomorphization? Name one benefit and one cost.**

<details><summary>Answer</summary>

The compiler generates a specialized copy of generic code per concrete type. Benefit: static dispatch, inlining, no boxing. Cost: larger binaries and longer compile times. (Lesson 2)

</details>

**5. What does a `&dyn Trait` contain at runtime?**

<details><summary>Answer</summary>

Two pointers: one to the data, one to the vtable for that concrete type (size, alignment, drop, and one function pointer per method). (Lesson 2)

</details>

**6. Give two reasons a trait might not be dyn compatible.**

<details><summary>Answer</summary>

A method uses `Self` outside the receiver (for example returns `Self`); a method has generic type parameters; a function takes no `self`; a method returns `impl Trait` (this includes `async fn`); the trait has an associated constant or requires `Self: Sized`. A method can opt out with `where Self: Sized`. (Lesson 2)

</details>

**7. When do you choose an associated type over a generic trait parameter?**

<details><summary>Answer</summary>

When each implementing type should implement the trait only once, with one choice of the type (`Iterator::Item`). Use a generic parameter when one type implements the trait many times (`From<T>`). (Lesson 2)

</details>

**8. Why can a struct with an `f64` field not derive `Eq`?**

<details><summary>Answer</summary>

`Eq` promises reflexive equality, and `NaN != NaN`. `f64` is only `PartialEq`. (Lesson 3)

</details>

**9. You hand-wrote `PartialEq` to ignore case. What else must you hand-write, and why?**

<details><summary>Answer</summary>

`Hash` (and `Ord`/`PartialOrd` if present). Equal values must hash equally, or `HashMap`/`HashSet` silently misbehave. (Lesson 3)

</details>

**10. Why implement `From` and never `Into`?**

<details><summary>Answer</summary>

A blanket impl in std gives `Into` for free to every `From` impl. Implementing `From` gives both. `?` also uses `From` to convert errors. (Lesson 4)

</details>

**11. When should you use `TryFrom` instead of `as`?**

<details><summary>Answer</summary>

Whenever a conversion can lose information. `as` truncates or wraps integers silently (`300_i32 as u8 == 44`). `TryFrom` returns an error. (Lesson 4)

</details>

**12. `AsRef<str>` or `Into<String>` for a function argument: how do you choose?**

<details><summary>Answer</summary>

`AsRef<str>` if you only read the string: it borrows for free. `Into<String>` if you store it: owned `String` arguments move in without a copy. (Lesson 4)

</details>

**13. Why is `Deref` a poor tool for "inheritance"?**

<details><summary>Answer</summary>

It leaks the inner type's whole API, confuses readers, and does not help generic code (trait bounds do not auto-deref). The API Guidelines reserve `Deref` for smart pointers. (Lesson 4)

</details>

**14. What does `?` do on an `Err(e)`?**

<details><summary>Answer</summary>

It returns early from the function with `Err(From::from(e))`. On `None` in a function returning `Option`, it returns `None`. (Lesson 5)

</details>

**15. What does `#[from]` generate in `thiserror`? What does it not give you?**

<details><summary>Answer</summary>

A `From<Inner>` impl and a `source()` that returns the inner error. It gives no context: you cannot tell *which* parse failed. Add context with `map_err` into a variant with fields. (Lesson 5)

</details>

**16. Name the three closure traits. Which one does a closure implement if it moves a captured `String` out?**

<details><summary>Answer</summary>

`Fn`, `FnMut`, `FnOnce`. Moving a capture out makes it `FnOnce` only. (Lesson 6)

</details>

**17. Does `move` make a closure `FnOnce`?**

<details><summary>Answer</summary>

No. `move` decides how captures are taken (by value). The body decides which traits it implements. A `move` closure that only reads is still `Fn`. (Lesson 6)

</details>

**18. Why does `vec.iter().map(f);` with no consumer do nothing?**

<details><summary>Answer</summary>

Iterator adapters are lazy. They build a struct describing the work. Only a consumer (`collect`, `sum`, `for`, `next`) pulls items. (Lesson 7)

</details>

**19. What does `collect::<Result<Vec<T>, E>>()` do on an iterator of `Result<T, E>`?**

<details><summary>Answer</summary>

It returns `Ok(vec)` if every item is `Ok`, or the first `Err`, stopping there. (Lesson 7)

</details>

**20. State the three lifetime elision rules.**

<details><summary>Answer</summary>

1) Each reference parameter gets its own lifetime. 2) If there is exactly one input lifetime, outputs get it. 3) If there is `&self` or `&mut self`, outputs get its lifetime. (Lesson 8)

</details>

**21. Does `T: 'static` mean values of `T` live forever?**

<details><summary>Answer</summary>

No. It means `T` contains no non-`'static` references, so it *could* live forever. `String` satisfies `T: 'static`, yet a `String` value is dropped like any other. (Lesson 8)

</details>

**22. In edition 2024, what does `-> impl Iterator<Item = u8>` capture, and how do you capture less?**

<details><summary>Answer</summary>

All in-scope generic parameters, including all lifetimes. Write `+ use<..>` to list exactly what to capture, for example `+ use<>` for nothing. (Lesson 8)

</details>

**23. What is "parse, don't validate" in one sentence?**

<details><summary>Answer</summary>

Check untrusted data once, at the edge, and return a new type that proves the check, so inner code cannot receive unchecked data. (Lesson 9)

</details>

**24. Why does the capstone not use typestate for aggregate lifecycles?**

<details><summary>Answer</summary>

An aggregate's state comes from replaying events at runtime. The compiler cannot know it, so a runtime enum plus `Err` for invalid transitions is the right model. (Lesson 9)

</details>

**25. What does proptest do when a property fails?**

<details><summary>Answer</summary>

It shrinks the input to a minimal failing case, prints it, and records the seed in `proptest-regressions/` so it reruns every time. (Lesson 10)

</details>

## Part 2: Interview questions

These are senior and staff level. A strong answer names trade-offs, failure modes, and when the opposite choice would be right.

**1. When would you use generics, `dyn Trait`, or an enum to model "one of several kinds of thing"?**

<details><summary>What a strong answer contains</summary>

- Enum: closed set known to you, exhaustive `match`, no allocation, adding a variant breaks callers (sometimes desirable). Good for domain events and commands.
- Generics: open set, chosen at compile time, zero-cost, one type per instantiation; cannot mix types in one collection; code size grows.
- `dyn Trait`: open set, chosen at runtime, heterogeneous collections, plugins; costs an indirect call, lost inlining, usually a heap allocation, and dyn-compatibility limits.
- Mentions the expression problem: enums make adding operations easy; traits make adding types easy.
- Mentions compile-time and binary-size effects in large codebases; `dyn` at boundaries to stop monomorphization blow-up.

</details>

**2. Explain dyn compatibility. How would you make a trait with a generic method usable as a trait object?**

<details><summary>What a strong answer contains</summary>

- The vtable needs one concrete function pointer per method. Generic methods and `Self`-returning methods have no single one.
- Options: add `where Self: Sized` to exclude the method from the vtable; replace the generic parameter with a `&dyn` argument; split the trait into a dyn-compatible core plus an extension trait with a blanket impl (the `Iterator` / `erased-serde` pattern).
- Knows that `Clone` is not dyn compatible and how `dyn-clone`-style crates work around it (a `clone_box(&self) -> Box<dyn Trait>` method).

</details>

**3. Design the error types for a library crate used by three services. What do you expose?**

<details><summary>What a strong answer contains</summary>

- Typed enums per operation or module, not one god enum. Variants that callers can act on.
- `#[non_exhaustive]` so new variants are not breaking; awareness that it forces a wildcard arm on callers.
- Errors are `Send + Sync + 'static` so they cross threads and box into `anyhow`.
- `Display` describes one level; `source()` carries the chain; no duplicated messages.
- Does not expose dependency error types in the public API unless intended (a semver coupling): wrap them, or expose them only via `source()`.
- Contrast with applications: `anyhow` with context, report at the top.

</details>

**4. `thiserror` vs `anyhow`: when does each belong? Can a crate use both?**

<details><summary>What a strong answer contains</summary>

- `thiserror` is for types callers match on; it is a derive with no runtime presence. `anyhow` is a type-erased error with context and backtraces for reporting.
- Yes: a binary crate with internal modules may define `thiserror` enums and convert to `anyhow` at the top. A library should not return `anyhow::Error` from public APIs: callers cannot match it, and it couples them to `anyhow`.
- Mentions `downcast_ref` as an escape hatch and why relying on it is fragile.

</details>

**5. Walk me through what the borrow checker needs from this signature: `fn get(&self, key: &str) -> Option<&str>` on a struct that holds `&'a str` data.**

<details><summary>What a strong answer contains</summary>

- Elision ties the output to `&self` (rule 3), so returned values cannot outlive the struct, even though they actually borrow from `'a` data.
- Fix: return `Option<&'a str>`. This gives callers a longer, correct lifetime.
- Explains why it matters for API ergonomics (temporaries, builders, views dropped early).
- Mentions that over-tight lifetimes are a common cause of "fighting the borrow checker" that is really an API bug.

</details>

**6. Why does `Iterator` use an associated type `Item` and not a generic parameter? What would break if it were generic?**

<details><summary>What a strong answer contains</summary>

- An iterator yields exactly one item type; with `Iterator<T>`, one type could implement `Iterator<u8>` and `Iterator<char>`, and every call to `next()` or `map` would need annotations to pick one.
- Inference: `for x in it` must know the item type from the iterator type alone.
- Contrast with `FromIterator<A>` and `Extend<A>`, which are generic because a collection can be built from several item types.

</details>

**7. How do Rust iterators achieve zero-cost abstraction? When are they *not* zero-cost?**

<details><summary>What a strong answer contains</summary>

- Each adapter is a concrete generic struct; closures are concrete types; monomorphization plus inlining fuses the chain into one loop. Bounds checks are often eliminated.
- Not zero-cost when boxed (`Box<dyn Iterator>`): dynamic dispatch per `next` blocks inlining. Also `collect` in the middle of a chain allocates; `chain` and `flat_map` can defeat vectorization; debug builds are much slower.
- Mentions measuring with benchmarks (week 6), not guessing.

</details>

**8. You need to store callbacks registered at runtime and call them from several places. What type do you use, and what bounds?**

<details><summary>What a strong answer contains</summary>

- `Vec<Box<dyn Fn(&Event) + Send + Sync + 'static>>` or `Arc<dyn Fn(..) + Send + Sync>` if shared.
- `Fn` (not `FnMut`) because callers invoke it through a shared reference, possibly concurrently; if mutation is needed, the closure owns a `Mutex` internally.
- `'static` because the registry outlives the registration call; `Send + Sync` for threads.
- Discusses unregistration (return a handle/id), ordering, and re-entrancy (a callback that registers another callback while iterating).

</details>

**9. "Parse, don't validate" sounds like more types and more boilerplate. When is it worth it, and when not?**

<details><summary>What a strong answer contains</summary>

- Worth it for values that cross many functions or persist (ids, money, weights, emails): the check lives in one place; invalid states are unrepresentable; signatures document intent; refactors are safer.
- Costs: conversion boilerplate, serde attributes, more types to learn; can over-engineer internal one-off values.
- Notes the boundary: parse at the edge (HTTP, CLI, deserialization); also notes deserialization must go through the constructor (`try_from`) or the guarantee is void.
- Mentions zero runtime cost of newtypes and niche optimizations (`NonZeroU32`).

</details>

**10. Your event JSON uses Rust variant names as event types. A teammate renames `SetLogged` to `SetRecorded`. What happens, and how do you prevent it?**

<details><summary>What a strong answer contains</summary>

- New writes use the new name; old stored events fail to deserialize (unknown variant), so streams cannot be replayed: aggregates and projections break in production, possibly long after deploy.
- Prevention: explicit `#[serde(rename = "SetLogged")]`, golden JSON tests, a stable `event_type()` mapping, code review rules for the events module.
- If a real rename is needed: keep the stored name, or introduce a new event type and upcast old events (week 6), or `#[serde(alias)]` for reading both.

</details>

**11. What properties would you test for an event-sourced aggregate, and why are they more valuable than example tests alone?**

<details><summary>What a strong answer contains</summary>

- Determinism of replay; replay composes over prefixes (enables snapshots); terminal states reject all commands; invariants hold for every reachable state; serialization round trip of every emitted event.
- Why: generated command sequences explore interleavings nobody writes by hand; shrinking produces a minimal reproduction that becomes a regression test.
- Notes limits: generators must produce plausible commands (shared id pools) or coverage is shallow; properties can be tautological if they re-implement the logic.

</details>

**12. Implement `Ord` for a type whose natural order is not field order. What can go wrong?**

<details><summary>What a strong answer contains</summary>

- Hand-written `Ord` must be a total order consistent with `Eq`; `PartialOrd` should delegate (`Some(self.cmp(other))`).
- Inconsistent `Ord` and `Eq` breaks `BTreeMap` (lookups miss) and can make sorting panic or produce nonsense (Rust's sort may panic on detecting a non-total order since 1.81).
- Alternatives: `sort_by_key` with a key function or `Reverse` for one-off orders, rather than changing the type's natural order.

</details>

**13. Why is `Box` needed for a recursive enum, and what are alternatives for large trees?**

<details><summary>What a strong answer contains</summary>

- A type containing itself inline has infinite size; `Box` adds one pointer of indirection with a known size; `Option<Box<T>>` uses the null-pointer niche.
- Costs: one heap allocation per node, pointer chasing, poor cache locality; recursive drop can overflow the stack for deep trees (custom iterative `Drop`).
- Alternatives: arena / `Vec<Node>` with indices (week 3), `Rc`/`Weak` for parent links, B-trees for cache-friendliness.

</details>

**14. A client retries `PublishPlan` after a timeout. The plan is already published. Should `decide` return an error or `Ok(vec![])`? Defend your choice.**

<details><summary>What a strong answer contains</summary>

- `Ok(vec![])`: the goal is already true. The retry is safe and the caller sees success. This is what at-least-once delivery and client retries need.
- An error (`AlreadyPublished`) forces every caller to treat one specific error as success. Callers get that wrong, and retries then surface as user-visible failures.
- Separates the cases: "already done" (no-op), "impossible from this state" (`Archived` → error), and "invalid input" (rejected at parse time, before `decide`).
- Knows the limit: `Ok(vec![])` hides *who* did the work. If the API must tell "you did it" from "someone else did", use idempotency keys at the application layer (week 5), not a domain error.
- Maps errors to transport: invalid input → 400, rule violation → 409/422, no-op → 200 with no new events.

</details>

**15. Your published library has `impl<T: Display> Describe for T`. A user asks you to add a custom `impl Describe for Uuid` too. What happens, and how would you have designed it differently?**

<details><summary>What a strong answer contains</summary>

- The new impl overlaps with the blanket impl (`Uuid: Display`), so coherence rejects it (E0119). Stable Rust has no specialization.
- Removing or narrowing the blanket impl is a breaking change. Adding a blanket impl to an existing trait is breaking too: downstream crates may already implement the trait for a type that now overlaps.
- Alternatives: no blanket impl, plus a newtype or a macro to implement it for many types; a sealed trait if outsiders should never implement it; a separate extension trait (`DescribeExt`) whose blanket impl is the only impl.
- Ties it to semver: trait impls are part of the public API, and `cargo-semver-checks` can catch some of these changes.

</details>

## Key points

- Revisit Lesson 2 if questions 4 to 7 or interview question 1 felt shaky.
- Revisit Lesson 5 if you could not design the error types in interview questions 3 and 14.
- Strong interview answers always include a trade-off and a failure mode.
