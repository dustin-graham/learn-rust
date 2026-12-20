# Week 1: Foundations and Ownership

**What you will learn**

- Set up and use the Rust toolchain: `cargo`, `rustfmt`, `clippy`, `rust-analyzer`.
- Write Rust with variables, scalar and compound types, functions, and expressions.
- Reason about ownership, moves, `Copy` vs `Clone`, borrowing, and slices, and read the borrow checker's errors.
- Model data with `String`/`&str`, structs, methods, and enums, and handle absence and failure with `Option`, `Result`, and `?`.
- Organize code in modules, test it with unit tests and doc tests, and use `Vec` and `HashMap`.
- Analyze complexity and solve array, string, and hash map problems with two pointers and sliding windows.
- Build capstone milestone M1: Liftlog's domain model as pure types, with `decide` and `evolve` and given-when-then tests.

Budget: about 20–25 hours. Five study days of 3–4 hours, plus a weekend capstone block of 6–8 hours.

Before you start, install the toolchain with [docs/setup.md](../../docs/setup.md) and read [docs/study-guide.md](../../docs/study-guide.md). Type every example by hand. Do not paste.

## Materials

| File | What it is |
|---|---|
| [lessons/01-toolchain-and-cargo.md](lessons/01-toolchain-and-cargo.md) | `rustup`, `cargo`, `rustfmt`, `clippy`, `rust-analyzer`, the feedback loop |
| [lessons/02-variables-types-functions.md](lessons/02-variables-types-functions.md) | `let`, `mut`, shadowing, types, conversions, overflow, expressions, control flow |
| [lessons/03-ownership-and-moves.md](lessons/03-ownership-and-moves.md) | Ownership rules, moves, `Clone`, `Copy` |
| [lessons/04-borrowing-and-slices.md](lessons/04-borrowing-and-slices.md) | `&`, `&mut`, the borrow rules, NLL, slices |
| [lessons/05-strings.md](lessons/05-strings.md) | `String` vs `&str`, UTF-8, the string API |
| [lessons/06-structs-and-methods.md](lessons/06-structs-and-methods.md) | Structs, `impl`, receivers, derives, private fields |
| [lessons/07-enums-and-pattern-matching.md](lessons/07-enums-and-pattern-matching.md) | Enums with data, `match`, patterns, `if let`, `let else`, `matches!` |
| [lessons/08-option-result-and-errors.md](lessons/08-option-result-and-errors.md) | `Option`, `Result`, `?`, error enums, panic vs `Result` |
| [lessons/09-modules-tests-and-collections.md](lessons/09-modules-tests-and-collections.md) | Modules and visibility, unit and doc tests, `Vec`, `HashMap` |
| [fundamentals.md](fundamentals.md) | Big-O, arrays, strings, hash maps, two pointers, sliding windows |
| [exercises/](exercises/README.md) | Crate `week01`: 39 exercises with tests, in 8 modules |
| [challenges.md](challenges.md) | Harder algorithm problems and design katas |
| [capstone.md](capstone.md) | Milestone M1: the Liftlog domain model |
| [review.md](review.md) | Self-check quiz and senior interview questions |

## Schedule

Each day: read the lessons, type the examples, then do the exercises. Run `cargo test -p week01 <module>` after each exercise and `cargo clippy -p week01 --all-targets -- -D warnings` after each module.

### Day 1: Toolchain and basics (3–4 h)

- Finish [docs/setup.md](../../docs/setup.md), week 1 section.
- Lesson 01. Create a throwaway project with `cargo new` and try every command in the table.
- Lesson 02.
- Exercises 1.1–1.4 (`basics`).

### Day 2: Ownership and borrowing (4 h)

- Lesson 03. Break each example on purpose and read the error. Run `rustc --explain E0382`.
- Exercises 2.1–2.2.
- Lesson 04.
- Exercises 2.3–2.5 (`ownership`).

This is the hardest day of the week. If it takes longer, take the time from day 3.

### Day 3: Strings and structs (4 h)

- Lesson 05. Exercises 3.1–3.5 (`strings`).
- Lesson 06. Exercises 4.1–4.5 (`structs`).

### Day 4: Enums and errors (4 h)

- Lesson 07. Exercises 5.1–5.3 (`enums`).
- Lesson 08. Exercises 6.1–6.5 (`errors`), then 5.4.
- Read the capstone spec files listed in [capstone.md](capstone.md), "Read first". Just read; do not code yet.

### Day 5: Modules, collections, fundamentals (4 h)

- Lesson 09. Exercises 7.1–7.4 (`collections`).
- [fundamentals.md](fundamentals.md). Exercises 8.1–8.7 (`algorithms`). Write the complexity above each solution.
- [review.md](review.md), part 1 (self-check).

### Weekend: Capstone M1 (6–8 h)

- [capstone.md](capstone.md), steps 1–7. Do the Exercise aggregate fully before you start the plan.
- [review.md](review.md), part 2. Answer each interview question aloud in under three minutes.
- At least two [challenges](challenges.md), if time remains. C1 and C3 are interview classics.

## Checklist

You are ready for week 2 when you can tick every box.

**Toolchain**

- [ ] I can create a library crate, add a dependency, and run `check`, `test`, `fmt`, and `clippy`.
- [ ] I read compiler errors top to bottom and use `rustc --explain`.

**Language**

- [ ] I can explain the difference between shadowing and mutation.
- [ ] I convert numbers with `From`/`TryFrom` and know why `as` is risky.
- [ ] I know which constructs are expressions, and why a trailing semicolon changes a return value.
- [ ] I can state the ownership rules and the borrow rules from memory.
- [ ] I can predict whether a line moves or copies a value.
- [ ] I can fix `E0382`, `E0499`, `E0502`, and `E0507` without adding `.clone()` by reflex.
- [ ] I choose `&str` and `&[T]` for read-only parameters, and `String` for owned fields.
- [ ] I can explain why `s[0]` does not compile and how to get the first character.
- [ ] I can pick the right receiver (`&self`, `&mut self`, `self`) for a method and explain it.
- [ ] I model alternatives with enums and handle every variant in a `match` with no `_` arm.
- [ ] I use `?`, `map_err`, and `ok_or` instead of nested `match` on results.
- [ ] I declare modules in files and control visibility with `pub`.
- [ ] I write unit tests and at least one doc test.
- [ ] I use the `HashMap` entry API.

**Fundamentals**

- [ ] All 39 exercises pass with no Clippy warnings.
- [ ] I can state the time and space complexity of every exercise solution in module 8.
- [ ] I can explain why the sliding-window solution is O(n) despite a nested loop.

**Capstone**

- [ ] Every acceptance criterion in [capstone.md](capstone.md) is met.
- [ ] Scenarios 1–10 pass as tests.

**Review**

- [ ] I answered at least 21 of 25 self-check questions correctly.
- [ ] I can answer each interview question aloud, including a trade-off.

## Key points

- Ownership and borrowing are the core of Rust. Days 2 and 3 deserve extra time.
- The compiler is a teacher. Read every error fully.
- Exercises build skill. The capstone builds judgment. Do both.
- Type everything by hand. The muscle memory matters in a live interview.
