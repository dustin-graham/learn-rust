# Week 5 — Building production services

**What you will learn**

- How to build an HTTP API with `axum`: routers, extractors, state, and typed error responses.
- How to add cross-cutting behaviour with `tower` middleware and observe it with `tracing`.
- How to configure, start, and gracefully stop a service.
- How to store CQRS read models in Postgres with `sqlx`, migrations, and transactional checkpoints.
- How to make an event-sourced system correct under retries, redelivery, and eventual consistency.
- How to structure and test a service as a hexagonal Cargo workspace.

Until now Liftlog has been a library with a CLI. This week it becomes a service: commands over HTTP, read models in Postgres, logs you can follow from a request into the event store and back out of a projection. The Rust is less new than in earlier weeks; the engineering is the point. These are the questions senior interviews ask: what happens on retry, on crash, under load, during deploy.

## Objectives

By the end of the week you can:

1. Build an axum router with path, query, JSON, and state extractors, and test it in-process with `oneshot`.
2. Design an error type that maps domain and application errors to HTTP statuses and RFC 9457 problem JSON.
3. Write middleware with `from_fn` and by implementing `tower::Service`, and order layers correctly.
4. Instrument a service with `tracing` spans and propagate correlation ids into event metadata.
5. Load typed configuration from the environment and shut down gracefully within a deadline.
6. Query and write Postgres with `sqlx`, run migrations, and explain compile-time checked queries and offline mode.
7. Build idempotent projections with checkpoints committed in the same transaction as the read model.
8. Offer read-your-writes over an eventually consistent read side.
9. Implement idempotency keys, jittered exponential backoff, and back-pressure, and explain when each applies.
10. Lay out a service as `liftlog-domain` / `liftlog-application` / `liftlog-infrastructure` / `liftlog-api` crates and test each layer appropriately.

## Materials

| File | Topic |
|---|---|
| [lessons/01-axum-routers-and-handlers.md](lessons/01-axum-routers-and-handlers.md) | Routers, handlers, extractors, state, in-process tests |
| [lessons/02-error-responses.md](lessons/02-error-responses.md) | `IntoResponse`, status mapping, problem JSON, rejections |
| [lessons/03-tower-middleware.md](lessons/03-tower-middleware.md) | `Service`, `Layer`, `from_fn`, ordering, `tower-http`, load shedding |
| [lessons/04-tracing-and-correlation.md](lessons/04-tracing-and-correlation.md) | Events, spans, subscribers, correlation and causation ids |
| [lessons/05-config-and-graceful-shutdown.md](lessons/05-config-and-graceful-shutdown.md) | Typed config, secrets, signals, draining, deadlines |
| [lessons/06-sqlx-and-postgres.md](lessons/06-sqlx-and-postgres.md) | Pools, `query_as`, transactions, migrations, `query!` and offline mode |
| [lessons/07-read-models-and-checkpoints.md](lessons/07-read-models-and-checkpoints.md) | At-least-once delivery, idempotent projections, rebuilds |
| [lessons/08-eventual-consistency-in-the-api.md](lessons/08-eventual-consistency-in-the-api.md) | Read-your-writes, position tokens, `ETag`/`If-Match`, 200 vs 202 |
| [lessons/09-hexagonal-workspace.md](lessons/09-hexagonal-workspace.md) | Ports and adapters, workspace crates, async ports, orphan rule |
| [lessons/10-testing-services.md](lessons/10-testing-services.md) | Given-when-then, fakes, contract tests, Compose vs testcontainers |
| [fundamentals.md](fundamentals.md) | Caching, idempotency keys, consistency models, CAP/PACELC, delivery guarantees, back-pressure, retries |
| [exercises/](exercises/README.md) | Crate `week05`: 38 exercises in 8 modules |
| [challenges.md](challenges.md) | Retry budgets, single-flight caches, circuit breakers, design katas |
| [capstone.md](capstone.md) | Milestone M5: Liftlog as a production service |
| [review.md](review.md) | Self-check and interview questions |

New crates this week: `axum`, `tower`, `tower-http`, `tracing-subscriber`, `sqlx`. You met `tokio`, `tracing`, `serde`, and `thiserror` before.

## Schedule

About 24 hours: 3.5 hours on each weekday and 6–8 hours at the weekend. Type every example by hand; do not paste.

| Day | Study (≈ 2 h) | Practice (≈ 1.5–2 h) |
|---|---|---|
| **1** | Lessons 01 and 02 | Exercises `api_errors`, `routing` |
| **2** | Lessons 03 and 04 | Exercises `middleware` |
| **3** | Lesson 05; `fundamentals.md` §1–2 (caching, idempotency keys) | Exercises `runtime`, `idempotency` |
| **4** | Lessons 06, 07, 08; `fundamentals.md` §3–5 (consistency, CAP, delivery) | Exercises `projections` |
| **5** | Lessons 09 and 10; `fundamentals.md` §6–7 (back-pressure, retries) | Exercises `architecture`, `resilience`; `review.md` part 1 |
| **Weekend** (≈ 6–8 h) | — | Capstone M5 core tasks; `review.md` part 2 out loud; one challenge if time remains |

The capstone is larger than in earlier weeks. `capstone.md` marks the core tasks; do them first (workspace, API, correlation ids, Postgres read models with checkpoints, fast tests). Then do Tasks 5 and 8. Items marked **(Stretch)**, and the challenges, are optional.

Before Day 4, start the infrastructure once so images are pulled: `cd capstone && docker compose up -d --wait`.

## Checklist

- [ ] I read all ten lessons and typed every example.
- [ ] `cargo test -p week05` passes for all eight modules.
- [ ] I can explain why a body extractor must be the last handler argument.
- [ ] I can draw the layer onion for my middleware stack and say which layer runs first.
- [ ] I can explain at-least-once delivery and how a transactional checkpoint makes a projection idempotent.
- [ ] I can explain idempotency keys, including what to do with 4xx versus 5xx outcomes.
- [ ] I can state CAP and PACELC precisely and place Liftlog's reads and writes in them.
- [ ] I can compute full-jitter backoff and explain retry amplification.
- [ ] Capstone M5 acceptance criteria are met.
- [ ] I answered every `review.md` question without opening the answer first.
