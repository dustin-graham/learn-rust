# Lesson 08 — Eventual consistency in the API

**What you will learn**

- Why a CQRS API can return stale data right after a successful command.
- Five ways to handle that, and when to use each.
- How to implement "read your writes" with a position token and a bounded wait.
- How to expose optimistic concurrency over HTTP with `ETag` and `If-Match`.
- When `201`, `200`, and `202` are the honest status for a command.

## The gap

A user logs a set. The command handler appends `SetLogged` to KurrentDB and returns `200`. The app immediately fetches the workout history. The projection has not processed the event yet. The new set is missing.

Nothing is broken. The read side is **eventually consistent**: it converges, usually within milliseconds, but not instantly. The API must make that gap invisible or explicit. It must never make it confusing.

> **Coming from Spring + JPA:** in a classic CRUD app, the same transaction writes and reads one table, so you never see this. CQRS trades that for independent read models and scaling. The price is this lesson.

## Five strategies

| Strategy | How | Good for |
|---|---|---|
| 1. Return the result | The command response contains what the client needs (new id, revision, computed values). | Most UIs. The client updates its own view. |
| 2. Read your writes | The command returns a **position**. The query takes `min_position` and waits briefly until the read model reaches it. | Screens that must show the user's own change. |
| 3. Read the write model | For a single aggregate, load its stream and fold. Always current. | "Show me this session" right after editing it. |
| 4. Push | Notify the client (SSE, WebSocket) when the projection passes the position. | Live dashboards. |
| 5. Accept staleness | Show "updated a few seconds ago". | Reports, leaderboards, weekly volume. |

They combine. Liftlog uses 1 for all commands, 2 for the history and records queries, and 5 for everything else.

## Read your writes with a position token

The command handler gets the commit position from KurrentDB's `WriteResult` (`result.position.commit`) and returns it:

```text
POST /sessions/9f1c.../sets
200 OK
Liftlog-Position: 48211
{"id":"9f1c...","revision":7,"position":48211}
```

The client passes it back on the next query:

```text
GET /athletes/a7e2.../sessions?min_position=48211
```

The query handler waits until the projection's checkpoint is at least `48211`, for a bounded time, then answers. If the projection is still behind at the deadline, it says so instead of returning stale data as if it were fresh.

The projection worker publishes its checkpoint on a `tokio::sync::watch` channel after each commit. The handler waits on a receiver:

```rust
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::{HeaderName, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tokio::sync::watch;

#[derive(Clone)]
struct AppState {
    history_position: watch::Receiver<u64>,
}

#[derive(Deserialize)]
struct HistoryQuery {
    min_position: Option<u64>,
}

const POSITION_HEADER: HeaderName = HeaderName::from_static("liftlog-position");

async fn history(State(state): State<AppState>, Query(q): Query<HistoryQuery>) -> Response {
    let mut rx = state.history_position.clone();
    if let Some(target) = q.min_position {
        let waited = tokio::time::timeout(
            Duration::from_secs(1),
            rx.wait_for(|position| *position >= target),
        )
        .await;
        if !matches!(waited, Ok(Ok(_))) {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                [(axum::http::header::RETRY_AFTER, "1")],
                "read model is catching up",
            )
                .into_response();
        }
    }
    let position = *rx.borrow();
    let rows: Vec<String> = vec![]; // real code: SELECT ... FROM session_history
    ([(POSITION_HEADER, position.to_string())], Json(rows)).into_response()
}

fn app(history_position: watch::Receiver<u64>) -> Router {
    Router::new()
        .route("/athletes/{athlete_id}/sessions", get(history))
        .with_state(AppState { history_position })
}
```

Design choices to notice:

- **Bounded wait.** One second, not forever. A stalled projection must not hold every request open.
- **Honest failure.** `503` with `Retry-After` tells the client the data is not ready. Returning `200` with stale data would show the user a lie.
- **The response carries the position it reflects**, so a client can tell how fresh the data is.
- **The receiver is cloned per request.** `wait_for` needs `&mut`, and the shared state is behind `&`.

> **Pitfall:** A `watch` channel only works when the projection runs in the same process as the API. If projections run in a separate deployment, or you run several API replicas, read the checkpoint from `projection_checkpoints` instead: poll it every 50 ms until it passes the target or the deadline expires. Postgres `LISTEN/NOTIFY` can replace the polling.

## Read the write model for one aggregate

"Show this session" can skip the read side entirely: load `session-<id>`, fold with `evolve`, and render the state. This is always current. It costs a stream read per request, which is cheap for short streams. Long streams need snapshots (week 6). Use this for single-aggregate detail views; use read models for lists, searches, and aggregates across streams.

## Optimistic concurrency over HTTP

Your command handler uses an expected revision when appending. HTTP has standard headers for the same idea:

- A `GET` of an aggregate's state returns `ETag: "7"` (the stream revision).
- The client sends `If-Match: "7"` with its next command.
- The handler appends with `ExpectedRevision::Exact(7)` (your M3 type) and skips the retry loop. If the stream moved on, the client edited stale data: respond `412 Precondition Failed`.

Without `If-Match`, the server loads the current state, decides, and retries on conflict, as before. With it, the **client** opts into "fail if someone else changed this". Two coaches editing one plan is the case where that matters: silently applying the second edit on top of the first may be wrong.

Status codes for concurrency, side by side:

| Situation | Status |
|---|---|
| Server retried and still conflicted (no `If-Match`) | `409 Conflict` |
| Client's `If-Match` revision is stale | `412 Precondition Failed` |
| `If-Match` required but missing (if you enforce it) | `428 Precondition Required` |

## Which status for a command?

- **`201 Created`** — the command created an aggregate and the events are durably stored. Add `Location: /plans/<id>`.
- **`200 OK`** — the command changed an existing aggregate; the events are stored. Return the new revision and position.
- **`202 Accepted`** — the command was **queued**, not yet decided. Use this only when commands go through a queue or a background worker. Return a URL where the client can check the outcome.

Liftlog decides and appends synchronously, so it returns `201` or `200`. "Eventually consistent" describes the **read** side. The write is strongly consistent: once you return `200`, the event is in KurrentDB.

## Idempotency keys belong here too

Clients retry commands after timeouts. A retried `POST /sessions/{id}/sets` must not log the set twice. The `Idempotency-Key` header and its server-side store are covered in `fundamentals.md` and built in `exercises/src/idempotency.rs`. In the capstone, the stored response includes the position, so a replayed response still works for read-your-writes.

## Exercises

`exercises/src/projections.rs` exercise 6 — `wait_for_position`, the core of read-your-writes.

**Key points**

- The write side is strongly consistent; the read side converges. Design the API for the gap.
- Return enough from commands that most clients never need to re-query immediately.
- Read-your-writes: commands return a position; queries take `min_position`, wait briefly, and fail honestly with `503` + `Retry-After`.
- Single-aggregate views can read the write model directly.
- `ETag` / `If-Match` expose expected revisions over HTTP; a stale `If-Match` is `412`.
- Use `202` only when the command is queued, not merely because projections are asynchronous.
