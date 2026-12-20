# Lesson 01 — axum: routers, handlers, extractors, and state

**What you will learn**

- How an axum service starts: a `Router`, a `TcpListener`, and `axum::serve`.
- How handlers are plain `async fn`s, and how extractors parse requests for them.
- Why the body extractor must come last.
- How to share state with `State<T>`, and what `Router<S>` means.
- How to test a router in-process with `tower::ServiceExt::oneshot`.

## Why axum

`axum` is the HTTP framework from the tokio team. It sits on `hyper` (HTTP) and `tower` (middleware). It has no macros on the hot path and no runtime reflection. Routing and extraction are checked by the type system.

> **Coming from Spring:** a handler is a `@RestController` method. Extractors replace `@PathVariable`, `@RequestParam`, and `@RequestBody`. `State` replaces constructor injection. There is no container: you build the object graph in `main` by hand.

Add these dependencies (they match the course's versions):

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## The smallest service

```rust
use axum::{Router, routing::get};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/health", get(|| async { "ok" }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await
}
```

Three parts. The `Router` maps paths and methods to handlers. The `TcpListener` owns the socket. `axum::serve` accepts connections and runs the router for each request.

Why bind the listener yourself? You control the address, and tests can bind port `0` to get a free port. You will use that in the shutdown lesson.

## Handlers and extractors

A handler is an `async fn`. Its arguments are **extractors**. Each extractor knows how to build itself from the request. Its return type implements `IntoResponse`.

```rust
use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Clone, Default)]
struct AppState {
    plans: Arc<RwLock<BTreeMap<u64, Plan>>>,
}

#[derive(Clone, Serialize)]
struct Plan {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct DraftPlan {
    name: String,
}

#[derive(Deserialize)]
struct ListParams {
    prefix: Option<String>,
}

async fn draft_plan(
    State(state): State<AppState>,
    Json(body): Json<DraftPlan>,
) -> (StatusCode, Json<Plan>) {
    let mut plans = state.plans.write().expect("lock poisoned");
    let id = plans.len() as u64 + 1;
    let plan = Plan {
        id,
        name: body.name,
    };
    plans.insert(id, plan.clone());
    (StatusCode::CREATED, Json(plan))
}

async fn get_plan(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Plan>, StatusCode> {
    let plans = state.plans.read().expect("lock poisoned");
    plans
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn list_plans(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Json<Vec<Plan>> {
    let plans = state.plans.read().expect("lock poisoned");
    let prefix = params.prefix.unwrap_or_default();
    Json(
        plans
            .values()
            .filter(|p| p.name.starts_with(&prefix))
            .cloned()
            .collect(),
    )
}

fn app(state: AppState) -> Router {
    Router::new()
        .route("/plans", post(draft_plan).get(list_plans))
        .route("/plans/{id}", get(get_plan))
        .with_state(state)
}
```

Read the extractors left to right:

- `State(state): State<AppState>` — a clone of the shared state. The pattern destructures the wrapper.
- `Path(id): Path<u64>` — the `{id}` segment, parsed as `u64`. A bad value gives `400 Bad Request` before your code runs.
- `Query(params)` — the query string, deserialized with `serde`.
- `Json(body)` — the body, deserialized with `serde`. Wrong content type gives `415`. Bad JSON syntax gives `400`. A missing field gives `422`.

Rejections are automatic. Your handler only runs with valid, typed input. This is "parse, don't validate" at the HTTP edge.

> **Pitfall:** axum 0.8 writes path parameters as `{id}`. The old `:id` syntax from 0.7 panics when the router is built. Wildcards are `{*rest}`.

### The body extractor goes last

The request body is a stream. Only one extractor may consume it. axum encodes this in two traits:

- `FromRequestParts` — reads headers, URI, extensions. `State`, `Path`, `Query`, `HeaderMap`, `Method` implement it. Any number of these, in any order.
- `FromRequest` — consumes the whole request, body included. `Json`, `String`, `Bytes`, `Form` implement it. At most one, and it must be the **last** argument.

```rust,compile_fail
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};

#[derive(Clone)]
struct AppState;

#[derive(serde::Deserialize)]
struct DraftPlan {
    name: String,
}

async fn draft(Json(body): Json<DraftPlan>, State(state): State<AppState>) -> String {
    body.name
}

fn app() -> Router {
    Router::new()
        .route("/plans", post(draft))
        .with_state(AppState)
}

```

The error does not say "put Json last". It says the function is not a handler:

```text
error[E0277]: the trait bound `fn(Json<DraftPlan>, State<AppState>) -> ... {draft}: Handler<_, _>` is not satisfied
```

When you see `Handler<_, _> is not satisfied`, check three things: the body extractor is last, every argument is an extractor, and the future is `Send`. The `axum` feature `macros` gives you `#[axum::debug_handler]`, which turns this into a precise message. Add it while you debug, then remove it.

### Handler futures must be `Send`

axum runs handlers on a multi-threaded runtime. The future must be `Send`. A `std::sync::MutexGuard` is not `Send`. If you hold one across an `.await`, the handler stops compiling:

```rust,compile_fail
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::routing::post;

async fn audit() {}

async fn bump(State(counter): State<Arc<Mutex<u64>>>) -> String {
    let mut n = counter.lock().unwrap();
    *n += 1;
    audit().await; // the guard is still alive here
    n.to_string()
}

fn app() -> Router {
    Router::new()
        .route("/bump", post(bump))
        .with_state(Arc::new(Mutex::new(0)))
}

```

```text
error[E0277]: the trait bound `fn(State<Arc<Mutex<u64>>>) -> ... {bump}: Handler<_, _>` is not satisfied
```

Fix: drop the guard before the `.await` (put the lock in its own block), or use `tokio::sync::Mutex` when you truly must hold a lock across an await. In `draft_plan` above, the guard never crosses an `.await`, so `std::sync::RwLock` is the right, faster choice.

## State

`with_state(state)` hands a value to every handler that asks for `State<T>`. axum clones it once per request. So state must be cheap to clone: wrap shared data in `Arc`. A `sqlx::PgPool` is already an `Arc` inside; clone it freely.

`Router<S>` reads as "a router that still **needs** an `S`". `Router::new()` infers `S` from your handlers. `with_state(state)` supplies it and returns `Router<()>`. Only a `Router<()>` can be served.

> **Idiom:** Build one `AppState` struct with everything handlers need: the command service, the read-model queries, the config. Implement `axum::extract::FromRef` if some handlers should extract only a part, such as `State<PgPool>`. See the [`FromRef` docs](https://docs.rs/axum/0.8/axum/extract/trait.FromRef.html).

## Responses

Anything that implements `IntoResponse` can be returned. The common building blocks:

| Return type                         | Response                                  |
|-------------------------------------|-------------------------------------------|
| `&'static str`, `String`            | `200`, `text/plain`                       |
| `Json<T>`                           | `200`, `application/json`                 |
| `StatusCode`                        | that status, empty body                   |
| `(StatusCode, Json<T>)`             | that status with a JSON body              |
| `(StatusCode, [(HeaderName, V); N], B)` | status, extra headers, body          |
| `Result<T, E>` (both `IntoResponse`) | `T` on `Ok`, `E` on `Err`                |
| `Response`                          | full control                              |

Return concrete types, not `impl IntoResponse`, from handlers you want to test or reuse. Concrete types make error mapping explicit. Lesson 02 builds a proper error type.

## Composing routers

Split routes by feature, then combine:

```rust
use axum::Router;
use axum::routing::get;

fn plan_routes() -> Router {
    Router::new().route("/plans", get(|| async { "plans" }))
}

fn session_routes() -> Router {
    Router::new().route("/sessions", get(|| async { "sessions" }))
}

fn app() -> Router {
    Router::new()
        .merge(plan_routes())
        .merge(session_routes())
        .nest(
            "/admin",
            Router::new().route("/health", get(|| async { "ok" })),
        )
        .fallback(|| async { (axum::http::StatusCode::NOT_FOUND, "no route") })
}
```

`merge` joins route tables. `nest` mounts a router under a prefix. `fallback` handles anything unmatched. Overlapping routes panic at build time, not at request time.

## Testing in-process

A `Router` is a `tower::Service`. You can call it without a socket. `tower::ServiceExt::oneshot` sends one request and returns the response. You need `tower` with the `util` feature.

```rust
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use tower::ServiceExt;

fn app() -> Router {
    Router::new().route("/health", get(|| async { "ok" }))
}

#[tokio::test]
async fn health_returns_ok() {
    let response = app()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&bytes[..], b"ok");
}
```

`oneshot` takes the router by value. To send several requests, clone it first: `app.clone().oneshot(req)`. Cloning a router is cheap.

These tests run in milliseconds. They exercise routing, extractors, and your handlers. Use them for every endpoint. Save Docker-backed tests for the adapters (lesson 10).

Further reading: [axum docs](https://docs.rs/axum/0.8/axum/), especially the "Extractors" and "Sharing state" sections.

**Key points**

- A handler is an `async fn` whose arguments are extractors and whose return type implements `IntoResponse`.
- `FromRequestParts` extractors can appear in any order; the single `FromRequest` (body) extractor must be last.
- `Handler<_, _> is not satisfied` usually means: body extractor not last, a non-extractor argument, or a non-`Send` future.
- State is cloned per request: keep it behind `Arc`. `Router<S>` means "still needs `S`".
- Paths use `{id}` in axum 0.8.
- Test routers in-process with `oneshot`; no socket, no port, fast.
