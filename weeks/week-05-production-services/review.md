# Week 5 Review

**What you will learn**

- Whether you can explain this week's material without looking it up.
- Which topics to revisit before moving on.
- How to answer senior-level interview questions on services, CQRS, and reliability.

Answer each question out loud or on paper first. Then open the answer.

## Part 1 — Self-check

**1.** What is the difference between `FromRequestParts` and `FromRequest`, and what rule follows from it?

<details><summary>Answer</summary>

`FromRequestParts` extractors read only the request head (method, URI, headers, extensions): `State`, `Path`, `Query`, `HeaderMap`. `FromRequest` extractors consume the whole request including the body: `Json`, `Bytes`, `String`. The body can be consumed once, so a handler may have at most one `FromRequest` extractor and it must be the last argument.
</details>

**2.** A handler fails with ``the trait bound `fn(...) {handler}: Handler<_, _>` is not satisfied``. Name three likely causes.

<details><summary>Answer</summary>

The body extractor is not last; an argument is not an extractor; the future is not `Send` (for example a `std::sync::MutexGuard` held across `.await`, or a port method whose future is not `Send`). `#[axum::debug_handler]` pinpoints which.
</details>

**3.** What does the type `Router<AppState>` mean, and when does it become `Router<()>`?

<details><summary>Answer</summary>

It is a router that still needs an `AppState` to run its handlers. `.with_state(state)` supplies it and returns `Router<()>`, which is the only kind you can serve or `oneshot`.
</details>

**4.** Why must application state be cheap to clone?

<details><summary>Answer</summary>

axum clones the state for every request that extracts `State<T>`. Wrap shared data in `Arc`. `PgPool` is already an `Arc` inside.
</details>

**5.** How do you test an axum router without opening a socket?

<details><summary>Answer</summary>

A `Router` is a `tower::Service`. Call `router.oneshot(request).await` from `tower::ServiceExt` (feature `util`), then read the body with `axum::body::to_bytes`.
</details>

**6.** Why can the `api` crate not write `impl IntoResponse for DomainError` when `DomainError` lives in `liftlog-domain`?

<details><summary>Answer</summary>

The orphan rule: you may implement a trait only if your crate owns the trait or the type. axum owns `IntoResponse`; the domain crate owns `DomainError`. The fix is an `ApiError` type in the api crate with `From<CommandError>`.
</details>

**7.** When do you return 422 and when 409 for a rejected command?

<details><summary>Answer</summary>

422 when the command itself is invalid (zero reps, publishing an empty plan): repeating it unchanged will always fail. 409 when the command is valid but the current state does not allow it (logging a set on a completed session), or when an optimistic concurrency conflict survives the server's retries.
</details>

**8.** With `Router::layer(a).layer(b)`, which layer sees the request first? With `ServiceBuilder::new().layer(a).layer(b)`?

<details><summary>Answer</summary>

`Router::layer`: `b`, because the last added is outermost. `ServiceBuilder`: `a`, because the first added is outermost.
</details>

**9.** What is the difference between `layer` and `route_layer` on a `Router`?

<details><summary>Answer</summary>

`layer` wraps all routes and the fallback. `route_layer` wraps only routes that matched, so unknown paths still get 404 instead of, for example, 401 from an auth layer.
</details>

**10.** Why does axum need `HandleErrorLayer` around tower's `load_shed` or `timeout`?

<details><summary>Answer</summary>

axum services must be infallible (`Error = Infallible`): every failure must already be a response. Those tower layers return errors. `HandleErrorLayer` converts the error into a response.
</details>

**11.** In a hand-written `Service`, why should `call` invoke `self.inner.call(req)` before entering the `async move` block?

<details><summary>Answer</summary>

The returned future must usually be `'static` and must not borrow `self`. Calling the inner service synchronously and moving only its future into the async block avoids borrowing `self`. It also calls the exact service instance that `poll_ready` prepared.
</details>

**12.** Why is `let _g = span.enter();` followed by `.await` a bug?

<details><summary>Answer</summary>

The guard keeps the span entered on the current thread while the task is suspended. Other tasks running on that thread then log inside the wrong span. `Entered` is also `!Send`. Use `.instrument(span)` or `#[instrument]`.
</details>

**13.** You call `span.record("status", 201)` and nothing appears. Why?

<details><summary>Answer</summary>

The field was not declared when the span was created. Declare it with `status = tracing::field::Empty`; only declared fields can be recorded later.
</details>

**14.** What are the KurrentDB metadata keys for correlation and causation ids, and what does each mean?

<details><summary>Answer</summary>

`$correlationId`: the id shared by everything caused by one original request. `$causationId`: the id of the message (command or event) that directly caused this event.
</details>

**15.** Why load configuration through `from_lookup(impl Fn(&str) -> Option<String>)` instead of calling `std::env::var` inside?

<details><summary>Answer</summary>

The environment is global process state shared by parallel test threads; `set_var` is even `unsafe` in edition 2024. Injecting the lookup lets tests pass a map, keeps parsing pure, and keeps all env access in one place.
</details>

**16.** What does `axum::serve(..).with_graceful_shutdown(signal)` do, and what does it not do?

<details><summary>Answer</summary>

When `signal` completes, it stops accepting new connections and waits for in-flight ones to finish. It does not time out: a stuck connection blocks forever. Bound it with `tokio::time::timeout` and the grace period. It also does not stop your background tasks; signal them yourself.
</details>

**17.** What happens to a `sqlx::Transaction` you never commit?

<details><summary>Answer</summary>

When it is dropped (including on an early `?` return) it rolls back. This is RAII.
</details>

**18.** Why use `fetch_optional` rather than `fetch_one` for "get by id"?

<details><summary>Answer</summary>

`fetch_one` returns `Err(RowNotFound)` when there is no row, mixing "missing" with real errors. `fetch_optional` returns `Ok(None)`, which maps cleanly to 404.
</details>

**19.** What does `cargo sqlx prepare` produce and why commit it?

<details><summary>Answer</summary>

A `.sqlx/` directory with metadata for every `query!`-family macro. With it, the macros compile without a live database (offline mode, `SQLX_OFFLINE=true`), so CI and teammates can build. `--check` verifies it is current.
</details>

**20.** Why may you never edit an applied migration?

<details><summary>Answer</summary>

`sqlx` stores each migration's checksum in `_sqlx_migrations`. An edited file no longer matches, and `migrate!().run()` refuses to proceed. Add a new migration instead.
</details>

**21.** Why does a catch-up subscription deliver events at least once?

<details><summary>Answer</summary>

The consumer can crash or disconnect after applying an event but before recording its checkpoint. On restart it resumes from the last recorded checkpoint and receives that event again.
</details>

**22.** How does storing the checkpoint in the same Postgres transaction as the read-model update make a projection idempotent?

<details><summary>Answer</summary>

Either both the read-model change and the new checkpoint commit, or neither does. A redelivered event has a position at or below the stored checkpoint, so the guarded checkpoint update affects zero rows and the event is skipped.
</details>

**23.** Is `UPDATE weekly_volume SET volume_grams = volume_grams + $1` idempotent? Is `UPDATE session_history SET status = 'completed'`?

<details><summary>Answer</summary>

The increment is not: applying it twice doubles the contribution. Setting an absolute value is idempotent.
</details>

**24.** What is a contract test, and why is it valuable for an `EventStore` port?

<details><summary>Answer</summary>

One generic test suite that every adapter of a port must pass. Running it against both the in-memory and KurrentDB stores proves the fast fake behaves like the real thing, so tests that use the fake are trustworthy.
</details>

**25.** What does `#[tokio::test(start_paused = true)]` do?

<details><summary>Answer</summary>

It starts the test with tokio's clock paused (feature `test-util`). When all tasks are waiting on timers, the clock jumps to the next timer. Backoff and timeout tests run instantly and can assert exact durations.
</details>

## Part 2 — Interview questions

**1.** Walk me through what happens, end to end, when a client `POST`s a set to your event-sourced API and then immediately `GET`s the athlete's history.

<details><summary>What a strong answer contains</summary>

- Middleware: correlation id resolved, request span opened, timeout and body limits applied.
- Idempotency key claimed atomically; replay if seen.
- Handler builds a `CommandContext`, converts the DTO to a domain command.
- Application: read stream, fold `evolve`, `decide`, append with expected revision, metadata with correlation/causation ids; retry on `StoreError::WrongExpectedRevision` (the adapter maps `kurrentdb::Error::WrongExpectedVersion` to it).
- Response: 200 with revision and commit position.
- Projection: subscription delivers the event; one transaction applies it and advances the checkpoint; worker publishes the new position.
- Query with `min_position`: waits on the checkpoint (bounded), then reads Postgres, or returns 503 + `Retry-After`.
- Names the consistency model at each step: linearizable per stream on write, eventual on read, upgraded to read-your-writes.
</details>

**2.** Your projection crashed and replayed 10,000 events. How do you know the read model is not double-counted? What if the checkpoint lived in a KurrentDB stream instead?

<details><summary>What a strong answer contains</summary>

- At-least-once delivery is assumed, not avoided.
- Checkpoint in the same database transaction as the read-model change; guarded update (`WHERE old < new`) skips duplicates.
- With the checkpoint elsewhere, two commits are not atomic: a crash between them either loses progress (re-applies, double-counts increments) or skips events. Fixing that needs idempotent writes or a processed-events table.
- Mentions testing it: simulate a crash by resetting the checkpoint and redelivering; assert identical rows.
- Bonus: the guarded update also fences two concurrent workers during a deploy.
</details>

**3.** Design idempotency for a `POST` endpoint. What do you store, when do you replay, and what are the race conditions?

<details><summary>What a strong answer contains</summary>

- Client-generated key per logical operation; server stores key, scope, request fingerprint, status, response.
- Atomic claim (`INSERT ... ON CONFLICT DO NOTHING`); only the claimant runs the command.
- Same key + different fingerprint → 422; in progress → 409; done → replay with a marker header.
- Cache 2xx and 4xx; forget 5xx; TTL including stuck in-progress entries.
- Races: two concurrent first requests; expiry racing with a retry; the command succeeding but the response not being stored (deterministic event ids make the append itself idempotent).
- Why a stable hash (not `DefaultHasher`) for fingerprints.
</details>

**4.** Explain CAP and PACELC using a system you built. Where did you choose consistency, and where latency?

<details><summary>What a strong answer contains</summary>

- CAP is about behaviour during a partition; C is linearizability; it is not "pick two".
- PACELC adds the normal-operation trade-off between latency and consistency.
- Liftlog: writes are PC/EC (KurrentDB leader/quorum, expected revisions); reads are PA/EL (projections lag, queries still answer).
- CQRS allows choosing per side; session guarantees (read-your-writes via positions, monotonic reads) mitigate the read side.
</details>

**5.** "We need exactly-once processing." How do you respond?

<details><summary>What a strong answer contains</summary>

- Exactly-once delivery over an unreliable network is impossible (Two Generals).
- Effectively-once = at-least-once delivery + idempotent processing (dedup by position, idempotency key, or natural key).
- Dual-write problem; transactional outbox; in event sourcing the append is the single write and subscriptions are the relay.
- Where exactly-once claims come from (Kafka transactions) and their scope: within one system, not across side effects like emails.
</details>

**6.** A dependency is flaky. Design the retry strategy, and tell me how retries can make an outage worse.

<details><summary>What a strong answer contains</summary>

- Retry only transient errors on idempotent operations, within a deadline.
- Exponential backoff with a cap, plus jitter (full jitter by default) to break synchronization.
- Retry amplification across layers (3×3×3); retry at one layer; retry budgets; circuit breakers.
- Deadlines versus per-attempt timeouts; propagate remaining time.
- Testability: inject randomness and time; paused-time tests.
</details>

**7.** Your service falls over under a traffic spike. Memory grows, then latency explodes, then it is OOM-killed. What happened and how do you fix it?

<details><summary>What a strong answer contains</summary>

- Unbounded queuing: arrivals exceeded throughput; Little's law; queued requests outlive client timeouts (wasted work).
- Bound every queue; concurrency limits at the edge; load shedding with fast 503 + `Retry-After`; 429 for per-client quotas.
- tower's `poll_ready` as the back-pressure mechanism; `ConcurrencyLimitLayer` + `LoadShedLayer` + `HandleErrorLayer`.
- Back-pressure through the pipeline (pull-based subscriptions, bounded channels, `try_send` on request paths).
- Observability: queue depth and saturation metrics.
</details>

**8.** How do you structure a Rust service so that business logic never depends on axum, sqlx, or KurrentDB? What does that cost?

<details><summary>What a strong answer contains</summary>

- Hexagonal: domain / application / infrastructure / api crates; ports as traits in application; adapters in infrastructure; composition root in `main`.
- Cargo enforces direction (no cycles, deps listed per crate); orphan rule pushes HTTP mapping into the api crate.
- Async port design: `-> impl Future + Send`, generics vs `dyn` with boxed futures, and the trade-offs (monomorphization and generic spread vs one allocation per call).
- Costs: more crates and boilerplate, conversion code (DTO ↔ command), `pub` surface. Benefits: fast tests with in-memory adapters, swappable infrastructure, faster incremental builds.
</details>

**9.** How would you roll out a change to a read model's schema with zero downtime?

<details><summary>What a strong answer contains</summary>

- Read models are disposable; events are the truth.
- Blue/green: new table, new projection name and checkpoint, replay from zero alongside the old one, switch reads when caught up, drop the old table.
- Migrations must be backward compatible during rolling deploys (expand, migrate, contract).
- Replay throughput: batching, partitioning; monitoring lag.
- Failure modes: crash mid-rebuild (checkpoint resumes), rollback (old table still live).
</details>

**10.** A user says "I logged a set and it disappeared". There is no bug in the domain. What are the possible causes, and how do you design the API so it does not happen?

<details><summary>What a strong answer contains</summary>

- Eventual consistency: the query ran before the projection caught up.
- Monotonic-read violation: a second request hit a replica or read model further behind.
- Fixes: return the result from the command; position tokens and `min_position`; read the write model for single-aggregate views; push updates; show freshness.
- A stalled projection serving 200s with stale data: lag metrics, alerts, readiness.
- 503 + `Retry-After` over silently stale data when the client asked for a position.
</details>

**11.** How do you test a service like this? Where do you draw the line between unit and integration tests?

<details><summary>What a strong answer contains</summary>

- Pyramid: pure given-when-then for deciders and projection logic; in-process HTTP with in-memory adapters; contract tests run against real and fake adapters; a few end-to-end tests against Compose.
- Fakes over mocks; deterministic fixtures; unique ids per test instead of truncation.
- Time: paused tokio clock; `eventually` polling instead of sleeps.
- Idempotency and crash-recovery tests as explicit cases.
- Compose vs testcontainers trade-offs; keeping `cargo test` Docker-free.
</details>

**12.** Walk me through graceful shutdown of a service that serves HTTP and runs projection workers in Kubernetes.

<details><summary>What a strong answer contains</summary>

- `SIGTERM` → readiness fails first so the load balancer drains; liveness stays green.
- Stop accepting; drain in-flight requests; signal workers (`watch` / cancellation token); workers stop at a transaction boundary.
- Close pools and clients; flush telemetry.
- One overall deadline below `terminationGracePeriodSeconds`; abort and log stragglers.
- Why it matters even with idempotent projections: lost in-flight requests, noisy errors, connection storms on the database.
</details>

**13.** Where do correlation ids come from, how do they travel, and why not just use a thread-local like MDC?

<details><summary>What a strong answer contains</summary>

- Accept a validated incoming header or generate one at the edge; echo it in responses.
- Store in request extensions; pass explicitly in a `CommandContext`; write into event metadata (`$correlationId`, `$causationId`); restore in projection spans.
- Async tasks migrate between threads, so thread-locals leak or lose context; `tracing` spans attach to futures. Task-locals exist but explicit passing survives process boundaries (the event store).
- Validation: bounded length, safe characters, since the id lands in logs.
- Relation to distributed tracing (OpenTelemetry) and why both can coexist.
</details>

**14.** Compare `sqlx` compile-time checked queries with runtime queries. Which would you pick for a team, and how do you make it work in CI?

<details><summary>What a strong answer contains</summary>

- `query!` prepares SQL against a real database at compile time: catches typos, type and nullability mismatches early.
- Costs: a database or `.sqlx/` metadata needed to build; nullability inference limits (`"col!"`, `"col?"` overrides); macro compile time.
- Offline mode: `cargo sqlx prepare --workspace`, commit `.sqlx/`, `SQLX_OFFLINE=true`, `--check` in CI.
- Runtime `query_as` is simpler and fine with good integration tests; dynamic SQL needs it (or `QueryBuilder`).
- A reasoned choice, not dogma.
</details>
