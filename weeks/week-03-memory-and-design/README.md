# Week 3 — Memory, smart pointers, modules, and API design

**What you will learn**

- How Rust lays out values in memory, and how `Sized`, `?Sized`, and fat pointers work.
- When to use `Box`, `Rc`, `Weak`, `Cell`, `RefCell`, `OnceCell`, `Arc`, `Mutex`, and `RwLock`.
- How `Drop`, RAII, `mem::take`, and `Cow` let you manage resources and avoid clones.
- How variance and `'static` explain the lifetime errors that week 2 left unexplained.
- How to structure crates and workspaces, and how to design public APIs that follow the Rust API Guidelines.
- How to choose between enums, generics, and trait objects; how to build CLIs with `clap`; and what `unsafe` means.

Fundamentals track: graphs (BFS, DFS, topological sort), binary heaps and
priority queues, tries, and arena/index-based structures.

Capstone: **M3** — an `EventStore` trait with optimistic concurrency, an
in-memory implementation, a generic command handler, projections, and a
`clap` CLI.

## Objectives

By the end of the week you can:

1. Predict the size of common types and explain padding, niches, and fat pointers.
2. Pick the right smart pointer for an ownership shape and justify it.
3. Explain interior mutability, its run-time costs, and its thread-safe counterparts.
4. State Rust's drop order and write RAII guards that clean up on every exit path.
5. Move values out of `&mut` places without cloning, and return `Cow` when it saves allocations.
6. Explain covariance, contravariance, and invariance, and fix "borrowed forever" errors.
7. Explain the two meanings of `'static`.
8. Organise code with modules, visibility levels, re-exports, workspaces, and additive features.
9. Review an API against the Rust API Guidelines; write builders and typestate builders.
10. Choose between enums, generics, and trait objects for a given design.
11. Build a subcommand CLI with `clap` derive and test its parsing.
12. Explain what `unsafe` allows, what undefined behaviour is, and what a sound abstraction is.
13. Implement BFS, DFS, topological sort, Dijkstra, a binary heap, a trie, and a generational arena.

## Materials

| File | What |
|---|---|
| [lessons/01-stack-heap-and-sizes.md](lessons/01-stack-heap-and-sizes.md) | Stack vs heap, layout, `Sized`, `?Sized`, fat pointers |
| [lessons/02-box-rc-weak.md](lessons/02-box-rc-weak.md) | `Box`, `Rc`, `Weak`, cycles |
| [lessons/03-interior-mutability.md](lessons/03-interior-mutability.md) | `Cell`, `RefCell`, `OnceCell`, `Arc`, `Mutex`, `RwLock` |
| [lessons/04-drop-raii-and-cow.md](lessons/04-drop-raii-and-cow.md) | `Drop`, RAII, `mem::take`/`replace`, `Cow` |
| [lessons/05-lifetimes-variance-static.md](lessons/05-lifetimes-variance-static.md) | Subtyping, variance, `'static` |
| [lessons/06-modules-crates-workspaces.md](lessons/06-modules-crates-workspaces.md) | Modules, visibility, workspaces, features |
| [lessons/07-api-design-and-builders.md](lessons/07-api-design-and-builders.md) | API Guidelines, builders |
| [lessons/08-enums-traits-generics.md](lessons/08-enums-traits-generics.md) | Enums vs generics vs trait objects |
| [lessons/09-clap-clis.md](lessons/09-clap-clis.md) | CLIs with `clap` |
| [lessons/10-unsafe-intro.md](lessons/10-unsafe-intro.md) | `unsafe` basics |
| [fundamentals.md](fundamentals.md) | Graphs, heaps, tries, arenas |
| [exercises/](exercises/README.md) | Crate `week03`: 39 exercises |
| [challenges.md](challenges.md) | Harder open problems |
| [capstone.md](capstone.md) | Milestone M3 |
| [review.md](review.md) | Self-check and interview questions |

## Schedule

About 4 hours per study day, plus the weekend capstone block. Type every
example by hand; do not paste.

### Day 1 — Memory layout and owning pointers

- Read lessons 1 and 2. Type and run every example.
- Exercises: `memory` 3.14–3.15, then `pointers` 3.1–3.3.
- Fundamentals: none today. If you finish early, try the stretch `Drop` in 3.3.

### Day 2 — Interior mutability and resources

- Read lessons 3 and 4.
- Exercises: `pointers` 3.4, `interior` 3.5–3.9, `memory` 3.10–3.13.
- Fundamentals: read section 1 (graphs, BFS, DFS). Exercises 3.24–3.26.

### Day 3 — Lifetimes in depth and code organisation

- Read lessons 5 and 6.
- Write three `compile_fail` experiments of your own about variance; read each error until you can explain it.
- Fundamentals: section 2 (cycles, topological sort). Exercises 3.27–3.29.
- Capstone prep: create the three new crates (task T1) and the store types (T2).

### Day 4 — API design and dispatch

- Read lessons 7 and 8.
- Exercises: `api_design` 3.16–3.19, `dispatch` 3.20–3.23.
- Fundamentals: section 3 (heaps, Dijkstra). Exercises 3.30–3.34.
- Capstone: write the `EventStore` trait and its tests (T3).

### Day 5 — CLIs, `unsafe`, tries, arenas

- Read lessons 9 and 10.
- Fundamentals: sections 4 and 5. Exercises 3.35–3.39.
- Do the self-check in `review.md`. Re-read any lesson where you missed two or more questions.
- Pick one challenge from `challenges.md` and design it on paper.

### Weekend — Capstone M3

- Tasks T4–T8 in `capstone.md`: the memory store, the command handler, projections, the CLI, and a decision record.
- Practise interview questions 1, 5, and 6 from `review.md` out loud.

## Checklist

- [ ] Read all 10 lessons and typed every example.
- [ ] Read `fundamentals.md`.
- [ ] `cargo test -p week03` passes (all 39 exercises).
- [ ] `cargo clippy -p week03 --all-targets -- -D warnings` is clean.
- [ ] Ran the ignored stretch test: `cargo test -p week03 -- --ignored`.
- [ ] Completed at least three challenges.
- [ ] Capstone M3 meets every acceptance criterion in `capstone.md`.
- [ ] Answered every self-check question in `review.md` without notes.
- [ ] Answered at least six interview questions out loud in under four minutes each.

## Key points

- This week is about *ownership design*: choosing who owns what, and paying only for the sharing you need.
- Prefer plain ownership, then `Cell`/`OnceCell`, then `RefCell`; prefer indices over `Rc<RefCell<T>>` for graphs.
- Good APIs borrow what they read, own what they store, validate at construction, and keep fields private.
- The capstone store is synchronous now on purpose; week 4 makes it async.
