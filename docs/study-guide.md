# Study Guide

## What you will learn

- A daily routine that fits 20–25 hours a week.
- How to read compiler errors so they teach you.
- How to find answers in docs.rs, `cargo doc --open`, and the Book.
- A step-by-step method to get unstuck without AI.
- How to keep a learning log and use spaced repetition.
- How to review your own code like a senior reviewer would.

## The hand-coding rule

You type every line. No AI chat, no AI completion, no copy and paste from the web. Read examples, close them, then type them from memory.

Why: the interview tests what is in your head. Typing builds the memory of syntax, and the compiler's feedback builds intuition for ownership. Both need repetition that you do yourself.

Copying a pattern is fine once you understand it. Type it anyway.

## Daily routine

Five study days, about 3.5 hours each. The weekend block (6–8 hours) is for the capstone. Each week's README marks optional work as **Stretch**. Skip it when you are behind.

| Block | Time | Do |
|---|---|---|
| Warm-up | 15 min | Review yesterday's log entries and your spaced-repetition cards. |
| Learn | 60 min | Read the day's lesson. Type every example. Break each one on purpose and read the error. |
| Practise | 75 min | Do the day's exercises. Run `cargo test -p week0N <module>`. |
| Fundamentals | 45 min | One DSA problem from `fundamentals.md` or `challenges.md`. Time-box it. |
| Wrap-up | 15 min | Write the log entry. Add 2–5 cards. Commit your work. |

Take a 5-minute break every 50 minutes. Stand up. Look at something far away.

If a day goes badly, cut the fundamentals block, not the practice block.

## Reading compiler errors

The Rust compiler is the best teacher in this course. Read every error in full.

```text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:5:20
  |
2 |     let name = String::from("Squat");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
3 |     let moved = name;
  |                 ---- value moved here
4 |
5 |     println!("{}", name);
  |                    ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let moved = name.clone();
  |                     ++++++++
```

Read it in this order:

1. **The first line.** The code (`E0382`) and a one-line summary.
2. **The labels.** Each `-` or `^` underline tells part of a story: where the value was created, where it moved, where you used it.
3. **The `help:` lines.** A suggested fix. Often right, sometimes not the best fix. `clone()` here works, but borrowing (`let moved = &name;`) may be what you meant.
4. **The full explanation.** Run `rustc --explain E0382`. It gives a long example.

Rules:

- **Fix the first error first.** Later errors are often caused by the first one.
- **Run `cargo check`**, not `cargo build`, while you code. It is faster.
- **Do not fight the borrow checker blindly.** Ask: who owns this value, and how long must the borrow live? Draw it on paper.

> **Pitfall:** Adding `.clone()` until it compiles hides design problems. Clone on purpose, not to silence the compiler.

## Using the docs

### docs.rs

Every crate on crates.io has docs at `https://docs.rs/<crate>`. Read in this order:

1. The crate's front page. It usually has a short example.
2. The search bar (press `S`). Search a type or function name.
3. A type's page: the methods, then **Trait Implementations**. Many useful methods come from traits.
4. The `[src]` link. Reading the source is normal in Rust. The std source is readable.

### `cargo doc --open`

```bash
cargo doc --open
```

This builds docs for your crate and **every dependency at the exact version you use**. It works offline. Your own doc comments show up too, so you see your API as a user would.

### The standard library docs

`rustup doc --std` opens the std docs offline. Learn the pages for `Option`, `Result`, `Vec`, `HashMap`, `String`, `str`, and `Iterator`. You will use them every day.

## Getting unstuck

Use this ladder. Climb one step at a time. Set a timer for each.

1. **Re-read the error (5 min).** Run `rustc --explain`. Read every label.
2. **Rubber duck (5 min).** Explain the problem out loud, line by line, to a duck or an empty chair. Say what each value owns and borrows. Half the time you find the bug while you talk.
3. **Make a minimal repro (15 min).** Copy the failing code into a new scratch project or the [Rust Playground](https://play.rust-lang.org/). Delete everything that does not matter until the error still happens with the least code. The answer often appears while you cut.
4. **Read the docs (15 min).** The relevant chapter of the Book, the std page of the type, or the crate docs.
5. **Search (10 min).** Search the exact error code plus a keyword, for example `E0502 HashMap entry`. Read the Rust users forum or Stack Overflow. Read the explanation. Do not paste the code.
6. **Park it.** Write the problem in your log. Move on. Come back tomorrow. Sleep fixes a surprising number of borrow-checker problems.

The Playground has **Tools → Clippy**, **Rustfmt**, and **Miri**, and you can pick stable or nightly. Use the share link to save a repro in your log.

## Keeping a learning log

Keep one Markdown file per week, for example `log/week-01.md`. Keep it outside the course folders or in a `log/` folder of your own.

Each day, write:

```markdown
## 2026-01-06 (Tue) — Borrowing

Learned:
- A `&mut` borrow must be the only borrow while it is alive.

Struggled with:
- E0502 when pushing to a Vec while holding a reference to an element.
  Fix: take the index, not the reference. Repro: <playground link>

Question for later:
- Why does `iter_mut()` not have the same problem?
```

Rules: write in your own words. Keep each entry under 10 minutes. The "struggled with" part is the most valuable. Read it before interviews.

## Spaced repetition

Use Anki, Mochi, or paper cards in boxes (the Leitner system). Make cards from your log, not from the lessons.

Good cards are small and specific:

| Front | Back |
|---|---|
| What does `E0499` mean? | Two mutable borrows of the same value at once. |
| `Fn` vs `FnMut` vs `FnOnce`? | Borrows captures / mutably borrows / consumes them. Every closure is `FnOnce`. |
| What does `?` do to an error? | Returns early, converting the error with `From::from`. |
| Why expected revision on append? | Detect concurrent writers. Reject the append if the stream moved. |

Make code cards too: "Write the signature of `Iterator::map`." Answer on paper, then check.

Review cards every day in the warm-up block. 10–15 minutes is enough.

## Self-review checklist

Before you call an exercise or milestone done, review it like a senior reviewer.

### Tools first

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

All three must pass. Treat a clippy warning as a question: "why does the lint think this is wrong?" Read the lint's page in the [Clippy lint list](https://rust-lang.github.io/rust-clippy/master/). Do not `#[allow]` a lint unless you can write one sentence on why.

From week 3, also try `cargo clippy -- -W clippy::pedantic` once a week. Do not fix everything. Read it and learn.

### Then read your code

Check against the [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html). The parts that matter most early on:

- **Naming:** `snake_case` functions, `CamelCase` types, `as_`/`to_`/`into_` conversions follow the cost rules.
- **Common traits:** public types derive `Debug`, and `Clone`, `PartialEq`, `Eq`, `Hash`, `Default` where they make sense.
- **Errors:** error types implement `std::error::Error` and `Display`. No `unwrap()` in library code without a comment that proves it cannot fail.
- **Types over booleans:** an enum instead of `bool` parameters. Newtypes for ids and units.
- **Borrow in arguments:** take `&str` not `&String`, `&[T]` not `&Vec<T>`.
- **Docs:** every public item has a doc comment. Examples in doc comments compile (`cargo test` runs them).

Finally, ask three questions:

1. Can a caller misuse this API? Can the type system prevent it?
2. What happens on the error path? Is every `Result` handled on purpose?
3. Would I understand this code in six months?

## Key points

- Type everything by hand. The compiler is your teacher. Read every error in full.
- Fix the first error first. Use `rustc --explain` and `cargo check`.
- Get unstuck with a ladder: re-read, rubber duck, minimal repro, docs, search, park it.
- Keep a daily log. Turn the hard parts into spaced-repetition cards.
- Self-review with fmt, clippy `-D warnings`, tests, and the API Guidelines checklist.
