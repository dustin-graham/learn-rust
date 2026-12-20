# Week 5 Exercises — crate `week05`

**What you will learn**

- How to build and test axum routers, error types, and middleware without a running server.
- How to write the pure logic behind idempotency keys, retries, and back-pressure.
- How to build idempotent projections and read-your-writes waiting.
- How to put a pure domain behind ports, adapters, and an HTTP layer.

38 exercises in 8 modules. Every exercise is a `todo!()` with a doc comment that states the task, examples, and difficulty. The tests in each file define "done". No database or Docker is needed: HTTP tests run in-process with `tower::ServiceExt::oneshot`, and time-based tests use tokio's paused clock.

## How to run

From the repository root (the crate is a member of the root workspace):

```bash
cargo test -p week05 api_errors          # one module
cargo test -p week05 routing::tests::create   # tests whose path contains this filter
cargo test -p week05                     # everything
cargo clippy -p week05 --all-targets -- -D warnings
```

Inside `exercises/` you can drop `-p week05`: `cargo test api_errors`.

Each module starts with `#![allow(unused_variables, unused_mut, dead_code)]` so the stubs compile cleanly. Delete that line when you finish the module and fix any warnings it was hiding.

Work in the order below. Lessons are listed per module; read them first.

## Exercises

| # | Module | Exercise | Difficulty | Lesson |
|---|---|---|---|---|
| 1 | `api_errors` | `status_for` | ★☆☆ | 02 |
| 2 | `api_errors` | `From<CommandError> for ApiError` | ★★☆ | 02 |
| 3 | `api_errors` | `IntoResponse for ApiError` (problem JSON) | ★★☆ | 02 |
| 4 | `routing` | `Pagination::normalize` | ★☆☆ | 01 |
| 5 | `routing` | `create_exercise` | ★★☆ | 01 |
| 6 | `routing` | `get_exercise` | ★☆☆ | 01 |
| 7 | `routing` | `list_exercises` | ★☆☆ | 01 |
| 8 | `routing` | `app` (router, fallback) | ★★☆ | 01 |
| 9 | `middleware` | `resolve_correlation_id` | ★☆☆ | 04 |
| 10 | `middleware` | `correlation_id` (`from_fn` middleware) | ★★☆ | 03 |
| 11 | `middleware` | `request_span` + `record_status` | ★★☆ | 04 |
| 12 | `middleware` | `RequestCounterLayer` / `RequestCounter` | ★★☆ | 03 |
| 13 | `middleware` | `with_standard_layers` (ordering) | ★★★ | 03 |
| 14 | `runtime` | `Config::from_lookup` | ★★☆ | 05 |
| 15 | `runtime` | `redact_url` | ★☆☆ | 05 |
| 16 | `runtime` | `shutdown_signal` | ★☆☆ | 05 |
| 17 | `runtime` | `serve` (graceful) | ★★☆ | 05 |
| 18 | `runtime` | `run_worker` | ★★☆ | 05 |
| 19 | `idempotency` | `fingerprint` (FNV-1a) | ★☆☆ | fundamentals §2 |
| 20 | `idempotency` | `IdempotencyKey::parse` | ★☆☆ | fundamentals §2 |
| 21 | `idempotency` | `IdempotencyStore::begin` | ★★☆ | fundamentals §2 |
| 22 | `idempotency` | `complete`, `abandon`, `purge_expired` | ★☆☆ | fundamentals §2 |
| 23 | `idempotency` | `log_set` (idempotent handler) | ★★★ | fundamentals §2, 08 |
| 24 | `resilience` | `exponential_backoff` | ★☆☆ | fundamentals §7 |
| 25 | `resilience` | `full_jitter` | ★☆☆ | fundamentals §7 |
| 26 | `resilience` | `RetryPolicy::should_retry` | ★☆☆ | fundamentals §7 |
| 27 | `resilience` | `retry` (async) | ★★★ | fundamentals §7 |
| 28 | `resilience` | `Ingress::try_submit` | ★★☆ | fundamentals §6 |
| 29 | `projections` | `epley_1rm_kg` | ★☆☆ | 07 |
| 30 | `projections` | `PersonalRecords` | ★★☆ | 07 |
| 31 | `projections` | `WeeklyVolume` | ★★☆ | 07 |
| 32 | `projections` | `Checkpointed::handle` | ★☆☆ | 07 |
| 33 | `projections` | `ProjectionDb::apply_batch` | ★★★ | 07 |
| 34 | `projections` | `wait_for_position` | ★★☆ | 08 |
| 35 | `architecture` | `Scenario` (given-when-then) | ★☆☆ | 10 |
| 36 | `architecture` | `InMemoryPlans` adapter | ★★☆ | 09 |
| 37 | `architecture` | `PlanService::handle` (retry on conflict) | ★★★ | 09 |
| 38 | `architecture` | `ServiceError` → HTTP, `plan_routes` | ★★★ | 09 |

## Hints

Try for at least 20 minutes before opening a hint. Hints point the way; they are not solutions.

### `api_errors`

<details><summary>Hint — 2. From&lt;CommandError&gt;</summary>

Match on the `CommandError`. In the `Domain(e)` arm, compute `status_for(&e)` and then match on the `StatusCode` value: constants like `StatusCode::NOT_FOUND` can be used as patterns. `e.to_string()` gives the `thiserror` message.
</details>

<details><summary>Hint — 3. IntoResponse</summary>

First compute a `(StatusCode, Option<String>, Option<u64>)` triple from `self`. Build the `Problem`. `(status, Json(problem)).into_response()` gives you a `Response` with `application/json`; then overwrite the header with `response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON))`. `HeaderValue::from(secs)` converts a `u64`.
</details>

### `routing`

<details><summary>Hint — 5. create_exercise</summary>

`body.name.trim()` returns a `&str` borrowed from `body`. Check both fields, then call `state.insert`. A tuple `(StatusCode::CREATED, [(header::LOCATION, format!(...))], Json(exercise))` implements `IntoResponse`; call `.into_response()` on it to get a `Response`.
</details>

<details><summary>Hint — 8. app</summary>

`get(list_exercises).post(create_exercise)` puts two methods on one path. `.fallback(handler)` takes any handler; a closure `|| async { ApiError::NotFound("no route".into()) }` works because `ApiError` implements `IntoResponse`. Call `.with_state(state)` last.
</details>

### `middleware`

<details><summary>Hint — 1. resolve_correlation_id</summary>

`headers.get(CORRELATION_HEADER)` gives `Option<&HeaderValue>`. Chain `.and_then(|v| v.to_str().ok())`, then `.filter(...)` with the length and character checks (`u8::is_ascii_alphanumeric`). Finish with `.map(...).unwrap_or_else(|| CorrelationId(generate()))`. `generate` is `FnOnce`, so it may be called at most once; `unwrap_or_else` guarantees that.
</details>

<details><summary>Hint — 3. request_span</summary>

Lesson 04's `make_span` example has the same shape. Every field the span will ever hold must appear in the macro call; a field you fill later is declared with `tracing::field::Empty`. `%value` records with `Display`. `Span::record` takes the field name and the value.
</details>

<details><summary>Hint — 4. RequestCounter</summary>

The layer and the service must share one counter: clone the `Arc`, not the number. `poll_ready` adds nothing of its own. Which atomic ordering does a statistic need when no other memory depends on it? (Week 4, atomics.)
</details>

<details><summary>Hint — 5. with_standard_layers</summary>

Write the onion first: correlation (outermost) → timeout → counter → router. With `Router::layer`, add them innermost first: counter, then timeout, then correlation.
</details>

### `runtime`

<details><summary>Hint — 1. Config::from_lookup</summary>

Write a small closure `required(name) -> Result<String, ConfigError>` that treats `Some("")` as missing (`.filter(|v| !v.is_empty())`). For optional values, `lookup(name).unwrap_or_else(|| default.to_string())`, then `.parse::<T>()` and `.map_err(...)`. Check the URL prefixes with `starts_with` and the grace range with `(1..=300).contains(&n)`.
</details>

<details><summary>Hint — 2. redact_url</summary>

Find `"://"`. The authority is the text after it up to the next `/` (or the end). Look for `@` and `:` only inside the authority, and only redact when the `:` comes before the `@`. Rebuild the string from three slices.
</details>

<details><summary>Hint — 3. shutdown_signal</summary>

`rx.wait_for(|stop| *stop).await` returns `Err` when the sender is dropped. In both cases you are done, so ignore the result with `let _ = ...`.
</details>

<details><summary>Hint — 5. run_worker</summary>

At the top of the loop, check `*shutdown.borrow_and_update()`. Then `tokio::select! { biased; changed = shutdown.changed() => ..., event = events.recv() => ... }`. `changed()` returns `Err` once the sender is dropped, and it keeps returning `Err` immediately. If you just `continue`, the loop spins at 100% CPU. A dropped sender means "stop".
</details>

### `idempotency`

<details><summary>Hint — 1. fingerprint</summary>

Write a tiny inner closure or function `feed(hash, bytes)` and call it five times, or chain iterators: `method.bytes().chain([0]).chain(path.bytes())...`. Use `wrapping_mul`; plain `*` panics on overflow in debug builds.
</details>

<details><summary>Hint — 3. begin</summary>

First compute whether the existing entry is *live*: get its timestamp (`started_ms` or `completed_ms`) and compare `now_ms.saturating_sub(t) < ttl_ms`. Treat an expired entry exactly like no entry. Matching on `Some(Entry::InProgress { fingerprint: f, .. }) | Some(Entry::Done { fingerprint: f, .. }) if *f != fingerprint` handles the mismatch case for both variants in one arm.
</details>

<details><summary>Hint — 5. log_set</summary>

Use `let ... else` to turn a missing or invalid key into `StatusCode::BAD_REQUEST.into_response()`. Lock the store in a short expression: `let begin = state.store.lock().unwrap().begin(...);` drops the guard at the end of the statement. Lock again after `execute` to `complete` or `abandon`. `StatusCode::is_server_error()` tells you which.
</details>

### `resilience`

<details><summary>Hint — 1. exponential_backoff</summary>

`2u32.checked_pow(attempt)` is `None` on overflow; `base.checked_mul(factor)` is `None` on overflow. Both overflow cases mean "use the cap". `Option::map_or(cap, |d| d.min(cap))` finishes it.
</details>

<details><summary>Hint — 2. full_jitter</summary>

`f64::is_nan`, `f64::clamp`, and `Duration::mul_f64`.
</details>

<details><summary>Hint — 4. retry</summary>

A `loop` with a mutable `attempt` starting at 1. `match op(attempt).await` with three arms: `Ok`, `Err(e) if policy.should_retry(attempt, &e)`, and `Err(e)`. The delay for the first retry uses exponent 0.
</details>

<details><summary>Hint — 5. try_submit</summary>

`tokio::sync::mpsc::error::TrySendError` has two variants, each holding the item. `map_err` with a `match`.
</details>

### `projections`

<details><summary>Hint — 2. PersonalRecords</summary>

Look up the session's athlete first; an unknown session ends the work early. Keep every set by `set_id`: a correction needs the other sets to find the new best. `epley_1rm_kg` returns an `Option`, and `Iterator::filter_map` skips the `None`s. `f64` is not `Ord`, so `Iterator::max` does not work; think about `fold` and `f64::max`.
</details>

<details><summary>Hint — 3. WeeklyVolume</summary>

Keep each set's facts so a correction can find its old contribution and its original week. Unsigned subtraction can underflow: subtract the old value and add the new one in an order that never goes below zero. Widen to `u64` before you multiply: `100 × 1_000_000` fits in `u32`, but a week of such sets does not.
</details>

<details><summary>Hint — 5. apply_batch</summary>

Work on a copy. What happens to a local variable when `?` returns early? That is your rollback, for free. Assign the copy back only after the loop finishes.
</details>

<details><summary>Hint — 6. wait_for_position</summary>

The `Ref` returned by `wait_for` borrows `rx` mutably. If you try to call `rx.borrow()` while that `Ref` (or a `Result` containing it) is still alive, the borrow checker complains. Copy the value out first: `.map(|r| r.map(|v| *v))`, then match.
</details>

### `architecture`

<details><summary>Hint — 1. Scenario</summary>

You wrote this fold in week 2 for `given_when_then`. A function path like `D::evolve` can be passed where a closure is expected when its signature matches `(State, &Event) -> State`. In `then` and `then_error`, `assert_eq!` already panics with a helpful message; include the unexpected outcome in it.
</details>

<details><summary>Hint — 2. InMemoryPlans</summary>

Current revision: `stream.len().checked_sub(1).map(|r| r as u64)`. Compare with `expected` before mutating anything. Do not create an empty stream in the map on a failed append.
</details>

<details><summary>Hint — 3. PlanService::handle</summary>

A bounded `for` loop, with the give-up error after it. `?` on `decide` converts `PlanError` into `ServiceError` through the `#[from]`. Only one append error means "try again"; which one?
</details>

<details><summary>Hint — 4. plan_routes</summary>

Define the handlers as generic `async fn`s inside or next to `plan_routes`, each taking `State(svc): State<Arc<PlanService<R>>>` and `Path(id): Path<String>`. Return `Result<(StatusCode, Json<CommandAccepted>), ServiceError>` or `Result<Json<CommandAccepted>, ServiceError>`. Route with `post(draft::<R>)`. If axum rejects a generic handler, check that `R: PlanRepository` (which already implies `Send + Sync + 'static`).
</details>
