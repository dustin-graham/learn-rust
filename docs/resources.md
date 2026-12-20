# Resources

## What you will learn

- Which books, docs, and talks to use alongside the course.
- Why each one is worth your time.
- Which week each one fits best.

This list is short on purpose. The lessons link to specific chapters. Use this page when you want depth. Free resources are marked *(free)*.

## Core references

| Resource | Weeks | Why |
|---|---|---|
| [The Rust Programming Language](https://doc.rust-lang.org/book/) *(free)* | 1–4 | The official book. The lessons point to its chapters. Read the chapter after the lesson, not before. |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) *(free)* | 1–3 | Short runnable examples per feature. Good when the Book's prose is too long. |
| [Standard library docs](https://doc.rust-lang.org/std/) *(free)* | all | The real API. Learn to read type pages and trait impls. Offline: `rustup doc --std`. |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) *(free)* | 3, 6 | How idiomatic public APIs look. Use the checklist in self-review. |
| [Clippy lint list](https://rust-lang.github.io/rust-clippy/master/) *(free)* | all | Explains every lint. Read the page each time clippy warns you. |
| [Rust Playground](https://play.rust-lang.org/) *(free)* | all | Minimal repros, Miri, and quick experiments in the browser. |

## Practice

| Resource | Weeks | Why |
|---|---|---|
| [Rustlings](https://rustlings.rust-lang.org/) *(free)* | 1–2 (optional) | Small fix-the-code drills. Extra practice if the week's exercises feel hard. |
| [Rust Design Patterns](https://rust-unofficial.github.io/patterns/) *(free)* | 2–3 | Idioms, patterns, and anti-patterns. Good for newtype, builder, and RAII guards. |

## Books for depth

| Resource | Weeks | Why |
|---|---|---|
| [Rust for Rustaceans](https://rust-for-rustaceans.com/) — Jon Gjengset | 3–6 | The best book for the senior bar: types in memory, API design, unsafe, async internals. |
| [Rust Atomics and Locks](https://marabos.nl/atomics/) — Mara Bos *(free online)* | 4, 6 | Atomics, memory ordering, and how locks work. The reference for concurrency interview questions. |
| [Zero To Production in Rust](https://www.zero2prod.com/) — Luca Palmieri | 5 | A production web service end to end: config, `sqlx`, tracing, testing, CI. It uses `actix-web`, but the ideas map directly to `axum` and M5. |
| [The Rustonomicon](https://doc.rust-lang.org/nomicon/) *(free)* | 6 | The official guide to `unsafe`. Read the chapters the week 6 lessons link to. |

## Async

| Resource | Weeks | Why |
|---|---|---|
| [Tokio tutorial](https://tokio.rs/tokio/tutorial) *(free)* | 4 | Tasks, channels, `select!`, and shared state, built step by step. |

## Video

| Resource | Weeks | Why |
|---|---|---|
| [Crust of Rust](https://www.youtube.com/@jonhoo) — Jon Gjengset *(free)* | 2–6 | Long live-coding streams on one topic each: lifetimes, iterators, smart pointers, channels, atomics, async. Watch one per week. |

## Event sourcing and KurrentDB

| Resource | Weeks | Why |
|---|---|---|
| [CQRS and Event Sourcing](https://www.youtube.com/watch?v=JHGkaShoyNs) — Greg Young, Code on the Beach 2014 *(free)* | 1, 4 | The classic introduction from the person who named CQRS. Watch before M1. |
| [A Decade of DDD, CQRS, Event Sourcing](https://www.youtube.com/watch?v=LDW0QWie21s) — Greg Young, DDD Europe 2016 *(free)* | 4, 6 | Lessons and mistakes from ten years of practice. Good input for your ADRs. |
| [CQRS Documents](https://cqrs.files.wordpress.com/2010/11/cqrs_documents.pdf) — Greg Young *(free)* | 4 | The original long-form write-up. Read the event sourcing chapter. |
| [KurrentDB docs](https://docs.kurrent.io/) *(free)* | 4–6 | Streams, `$all`, subscriptions, projections, and operations. |
| [`kurrentdb` crate docs](https://docs.rs/kurrentdb) *(free)* | 4–5 | The Rust client API you code against. Also see the [Rust client guide](https://docs.kurrent.io/clients/rust/). |

## Key points

- The Book, std docs, and the API Guidelines are your daily references.
- Rust for Rustaceans and Rust Atomics and Locks carry you to the senior bar.
- Zero To Production pairs with week 5. The Rustonomicon pairs with week 6.
- Watch Greg Young's Code on the Beach talk before you start Liftlog.
