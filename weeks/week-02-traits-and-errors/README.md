# Week 2: Traits, generics, errors, iterators, and lifetimes

## What you will learn

- Design with traits and generics, and choose between static and dynamic dispatch.
- Implement the standard traits and conversion traits the way the ecosystem expects.
- Design error types for libraries (`thiserror`) and applications (`anyhow`).
- Write closures and iterators fluently, including your own `Iterator` types.
- Read and write lifetime annotations, including structs that hold references.
- Model a domain with newtypes, "parse, don't validate", and typestate; serialize it with `serde` and test it with `proptest`.

Week 1 taught you to write Rust that compiles. This week teaches you to write Rust that other Rust developers want to use. The capstone gets the same upgrade: a generic, typed, serializable domain.

## Materials

| File | Content |
|---|---|
| [lessons/01-traits.md](lessons/01-traits.md) | Defining and implementing traits, default methods, bounds, `impl Trait`, orphan rule |
| [lessons/02-generics-and-dispatch.md](lessons/02-generics-and-dispatch.md) | Generics, monomorphization, `dyn Trait`, dyn compatibility, associated types |
| [lessons/03-standard-traits.md](lessons/03-standard-traits.md) | `Debug`, `Display`, `Clone`, `Copy`, `PartialEq`/`Eq`, `Hash`, `Ord`, `Default` |
| [lessons/04-conversions.md](lessons/04-conversions.md) | `From`/`Into`, `TryFrom`, `FromStr`, `AsRef`, `Deref` and when not to use it |
| [lessons/05-error-handling.md](lessons/05-error-handling.md) | The `Error` trait, `?`, `thiserror`, `anyhow`, library vs application errors |
| [lessons/06-closures.md](lessons/06-closures.md) | Captures, `Fn`/`FnMut`/`FnOnce`, `move`, returning and storing closures |
| [lessons/07-iterators.md](lessons/07-iterators.md) | Adapters, consumers, `collect`, implementing `Iterator`, extension traits |
| [lessons/08-lifetimes.md](lessons/08-lifetimes.md) | Elision, annotations, structs with references, `'static`, edition 2024 capture rules |
| [lessons/09-type-driven-design.md](lessons/09-type-driven-design.md) | Newtypes, parse don't validate, typestate |
| [lessons/10-serde-and-proptest.md](lessons/10-serde-and-proptest.md) | `serde` attributes and enum tagging, validated deserialization, property tests |
| [fundamentals.md](fundamentals.md) | Stacks, queues, sorting, binary search, recursion, trees with `Box` |
| [exercises/](exercises/README.md) | Crate `week02`: 40 exercises in 8 modules |
| [challenges.md](challenges.md) | Harder algorithm problems and design katas |
| [capstone.md](capstone.md) | Milestone M2: `Aggregate` trait, value objects, typed errors, serde, property tests |
| [review.md](review.md) | Self-check quiz and interview questions |

## Schedule

About 20 to 25 hours. Each day: read the lessons, type every example by hand, then do the exercises. Run one module's tests with `cargo test -p week02 <module>`.

Items marked **Stretch** (exercises 4.4, 7.4, 8.8, and all but one challenge) are outside that budget. Skip them if you are behind. Week 6 interview prep is a good time to return to them.

### Day 1: Traits and generics (about 4 h)

- Read lessons 1 and 2.
- Exercises: module `generics` (1.1 to 1.4).
- Fundamentals: stacks and queues sections. Exercises 8.1 to 8.3.

### Day 2: Standard traits and conversions (about 4 h)

- Read lessons 3 and 4.
- Exercises: module `std_traits` (2.1 to 2.6).
- Fundamentals: recursion and sorting sections. Exercises 8.4 and 8.5.

### Day 3: Errors and closures (about 4 h)

- Read lessons 5 and 6.
- Exercises: modules `errors` (3.1 to 3.4) and `closures` (4.1 to 4.3; 4.4 is Stretch).
- Fundamentals: binary search section. Exercise 8.6.

### Day 4: Iterators and lifetimes (about 4 h)

- Read lessons 7 and 8.
- Exercises: modules `iterators` (5.1 to 5.5) and `lifetimes` (6.1 to 6.4).
- Fundamentals: trees section. Exercise 8.7 (8.8 is Stretch).

### Day 5: Type-driven design, serde, proptest (about 4 h)

- Read lessons 9 and 10.
- Exercises: module `modeling` (7.1 to 7.3 and 7.5; 7.4 is Stretch).
- Do at least one challenge from `challenges.md`.
- Answer `review.md` Part 1 without notes.

### Weekend: Capstone M2 (6 to 8 h)

- Work through `capstone.md` tasks 1 to 5 in order.
- Answer `review.md` Part 2 out loud, as if in an interview. Record yourself once.

## Checklist

You are done with Week 2 when you can tick every box.

- [ ] I can define a trait with default methods and implement it for my own and foreign types (Lesson 1, ex. 1.1, 5.5).
- [ ] I can write trait bounds and `where` clauses, and use `impl Trait` in both positions (Lessons 1, 7, ex. 1.3, 4.1, 5.4).
- [ ] I can explain monomorphization, vtables, and dyn compatibility, and choose generics or `dyn` (Lesson 2, ex. 1.2, 4.2).
- [ ] I can choose between associated types and generic parameters (Lesson 2, ex. 1.4, capstone task 2).
- [ ] I can implement `Display`, `Ord`, `Hash`, and `Default` correctly by hand (Lesson 3, ex. 2.1 to 2.3).
- [ ] I can use `From`, `TryFrom`, `FromStr`, `AsRef`, and `Deref` appropriately (Lesson 4, ex. 2.1, 2.4 to 2.6).
- [ ] I can design error enums with `thiserror`, add context, and explain when to use `anyhow` (Lesson 5, ex. 3.1 to 3.4, capstone task 3).
- [ ] I can pick `Fn`, `FnMut`, or `FnOnce` and store closures as trait objects (Lesson 6, ex. 4.1 to 4.3).
- [ ] I can write iterator pipelines and implement `Iterator` and iterator adapters (Lesson 7, ex. 5.1 to 5.5).
- [ ] I can annotate lifetimes, including structs and iterators that borrow input (Lesson 8, ex. 6.1 to 6.4).
- [ ] I can apply newtypes, "parse, don't validate", and typestate (Lesson 9, ex. 7.1, 7.3, capstone task 1).
- [ ] I can shape JSON with `serde` attributes and validate on deserialize (Lesson 10, ex. 7.2, 7.5, capstone task 4).
- [ ] I can write property tests with custom strategies (Lesson 10, ex. 7.5, 8.3 to 8.7, capstone task 5).
- [ ] I can implement stacks, a two-stack queue, merge sort, quicksort, binary search, and a BST (fundamentals, ex. 8.1 to 8.7).
- [ ] Capstone M2 meets every acceptance criterion.
- [ ] I scored at least 22 of 25 on the self-check.

## Key points

- Traits and generics are the core of Rust API design. Most of this week builds on lessons 1 and 2.
- Typed errors, newtypes, and stable serialization turn the capstone domain into a real library.
- Lifetimes describe relationships between borrows. They never change how long data lives.
