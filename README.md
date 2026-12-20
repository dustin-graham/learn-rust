# Learn Rust: Six Weeks to Senior

A six-week, hand-coding course in Rust. It is written for a developer who already knows Dart, Java, Kotlin, and Swift.

At the end of the course you can:

- Write idiomatic, safe, and fast Rust without help.
- Design crates and services that other Rust engineers want to use.
- Explain *why* Rust works the way it does: ownership, traits, lifetimes, async, and `unsafe`.
- Build and defend an event-sourced system in production style.
- Interview with confidence for a senior or staff Rust engineering role.

## The one rule

**Type every line yourself. Do not use AI assistance.** The struggle with the compiler is how you learn. When you are stuck, use the approach in [docs/study-guide.md](docs/study-guide.md).

## Read it as a web app

The course also runs as a local web app with navigation and progress tracking. You can tick off lessons, exercises and checklist items, and your progress is saved in your browser.

```bash
cd site && npm install && npm run dev
```

Then open http://localhost:5173. Use **Export progress** in the sidebar to back up your progress or move it to another browser. Edits to the markdown appear live.

The live copy is at https://learn-rust.dustingraham.dev, served by a Cloudflare Worker (`learn-rust`) that holds only static files. Every push to `main` deploys it: see `.github/workflows/deploy-site.yml`. The workflow needs a repository secret `CLOUDFLARE_API_TOKEN` (a Cloudflare API token from the "Edit Cloudflare Workers" template). To deploy by hand instead, run this from `site/` (you must be logged in with `npx wrangler login`):

```bash
npm run deploy
```

The site also has **Play**: short practice games for idle moments (Borrow Court, Error Decoder, Interview Round). Cards come from the lessons and reviews, and a week's cards open when you start that week. On a phone, use "Add to Home Screen": the site installs as an app and works offline. The build checks every game snippet with a real `rustc` in Docker (`rust:1`), so keep Docker running when you run `npm run dev` or `npm run build`. Results are cached in `site/.generated/`. Without Docker, the build warns and uses only the cached snippets.

Progress is saved per browser and per site, so progress on localhost and on the live site are kept apart. Use Export and Import to move it.

## Start here

1. Set up your machine: [docs/setup.md](docs/setup.md).
2. Read how to study: [docs/study-guide.md](docs/study-guide.md).
3. Skim the capstone: [capstone/README.md](capstone/README.md).
4. Start [Week 1](weeks/week-01-foundations/README.md).

## The six weeks

Each week takes about 20–25 hours: five study days of 3–4 hours and a weekend capstone block.

| Week | Theme | Fundamentals track | Capstone milestone |
|---|---|---|---|
| [1](weeks/week-01-foundations/README.md) | Foundations and ownership | Big-O, arrays, strings, hash maps, two pointers | **M1** Domain model as pure types: `decide` and `evolve` |
| [2](weeks/week-02-traits-and-errors/README.md) | Traits, generics, errors, iterators, lifetimes | Stacks, queues, sorting, binary search, trees | **M2** Generic `Aggregate` trait, typed errors, `serde`, property tests |
| [3](weeks/week-03-memory-and-design/README.md) | Memory, smart pointers, modules, API design | Graphs, heaps, tries, arenas | **M3** `EventStore` trait, in-memory store, projections, `clap` CLI |
| [4](weeks/week-04-concurrency-and-async/README.md) | Concurrency and async | LRU cache, rate limiting, producer/consumer, deadlocks | **M4** Async event store on KurrentDB, catch-up subscriptions |
| [5](weeks/week-05-production-services/README.md) | Production services | Caching, idempotency, consistency, retries, back-pressure | **M5** `axum` API, `tracing`, Postgres read models, hexagonal workspace |
| [6](weeks/week-06-performance-and-mastery/README.md) | Performance, `unsafe`, macros, the senior bar | Profiling, memory layout, system design | **M6** Upcasting, snapshots, benchmarks, CI, architecture review |

Interview preparation lives in [weeks/week-06-performance-and-mastery/interview-prep/](weeks/week-06-performance-and-mastery/interview-prep/README.md). You can browse it from week 3 onward.

## What is in each week

| File | Purpose |
|---|---|
| `README.md` | Objectives, a day-by-day schedule, and an end-of-week checklist |
| `lessons/` | One topic per file. Read, then type the examples |
| `fundamentals.md` | Data structures, algorithms, and engineering principles, taught in Rust |
| `exercises/` | A Cargo crate of stubs (`todo!()`) with tests. Make the tests pass |
| `challenges.md` | Harder, open problems with no starter code |
| `capstone.md` | This week's Liftlog milestone, with acceptance criteria |
| `review.md` | A self-check quiz and senior-level interview questions |

## Running the exercises

All exercise crates are members of one Cargo workspace at the repo root.

```bash
cargo test -p week01
```

Run one module by name (the module name is the test filter):

```bash
cargo test -p week01 ownership
```

Every test fails at first because the stubs call `todo!()`. Your job is to make them pass. Keep `cargo clippy -p week01 -- -D warnings` clean too.

## The capstone: Liftlog

Liftlog helps people plan gym workouts and record results. It is an event-sourced system stored in **KurrentDB**. You build it from an empty folder in [capstone/](capstone/README.md), one milestone per week. The spec is in [capstone/docs/](capstone/docs/). The services run with `docker compose up -d` from `capstone/`.

## Reference

- [docs/glossary.md](docs/glossary.md): Rust and event sourcing terms.
- [docs/resources.md](docs/resources.md): books, docs, and talks, mapped to weeks.
- [docs/blueprint.md](docs/blueprint.md): how this course is built.
