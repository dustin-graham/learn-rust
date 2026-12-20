# Lesson 03 — tower middleware

**What you will learn**

- The `tower::Service` and `Layer` traits, and why axum is built on them.
- How to write middleware with `axum::middleware::from_fn`.
- How to write a `Service` by hand, and when it is worth it.
- Layer ordering: why `Router::layer` and `ServiceBuilder` read in opposite directions.
- The production layers from `tower-http` and `tower`: tracing, timeouts, body limits, concurrency limits, load shedding.

## The `Service` trait

Everything in tower is a `Service`: a function from a request to a future of a response, with a readiness check.

```rust
use std::future::Future;
use std::task::{Context, Poll};

pub trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```

That is a copy of the real trait, for reading. Two methods:

- `poll_ready` asks "can you take a request now?". A service at capacity returns `Poll::Pending`. This is **back-pressure** built into the type system.
- `call` handles one request. It returns a future, so the work can be async.

An axum `Router` is a `Service<Request>`. So is a handler, after axum wraps it. That is why `oneshot` works on a router: `oneshot` is `poll_ready` followed by `call`.

A `Layer` wraps one service in another:

```rust
pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}
```

Middleware is a layer that produces a service which does something before and/or after calling `inner`.

> **Coming from Spring:** a layer is a servlet `Filter` or a `HandlerInterceptor`. The difference: it is a value you compose, not a bean the container discovers. Order is explicit in code.

## The easy way: `from_fn`

For most middleware, write an async function and let axum turn it into a layer:

```rust
use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

async fn require_api_key(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get("x-api-key") {
        Some(key) if key == "dev-key" => Ok(next.run(req).await),
        _ => Err(StatusCode::UNAUTHORIZED),
    }
}

async fn server_header(req: Request, next: Next) -> Response {
    let mut response = next.run(req).await;
    response
        .headers_mut()
        .insert("server", HeaderValue::from_static("liftlog"));
    response
}

pub fn app() -> Router {
    Router::new()
        .route("/plans", get(|| async { "plans" }))
        .route_layer(middleware::from_fn(require_api_key))
        .route("/health", get(|| async { "ok" }))
        .layer(middleware::from_fn(server_header))
}
```

The function takes the request and `Next`. Code before `next.run(req).await` runs on the way in. Code after runs on the way out. Returning early (the `Err` arm) short-circuits: inner layers and the handler never run.

`from_fn` functions can also take extractors before `req`, such as `HeaderMap`. Use `from_fn_with_state` when the middleware needs `State`.

`route_layer` versus `layer`:

- `layer` wraps **all** routes added so far, and the fallback. A 404 still passes through it.
- `route_layer` wraps only routes that **matched**. Use it for auth, so unknown paths give 404, not 401.

In the example, `/health` is added after `route_layer`, so it needs no API key.

## Layer ordering

Layers form an onion. A request passes through the outer layers first, and the response leaves through them last.

```text
request  →  [ correlation id  →  [ timeout  →  [ counter  →  handler ] ] ]
response ←  [ correlation id  ←  [ timeout  ←  [ counter  ←  handler ] ] ]
```

How you write the order depends on the API:

- `Router::layer(a).layer(b)` — each call wraps everything before it. The **last** call is **outermost**. Here `b` runs first.
- `ServiceBuilder::new().layer(a).layer(b)` — reads top to bottom. The **first** is **outermost**. Here `a` runs first.

```rust
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use tower::ServiceBuilder;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

pub fn app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http()) // outermost: sees everything
                .layer(TimeoutLayer::with_status_code(
                    StatusCode::SERVICE_UNAVAILABLE,
                    Duration::from_secs(10),
                )),
        )
}
```

> **Idiom:** Group cross-cutting layers in one `ServiceBuilder` and apply it with a single `Router::layer`. Then the order reads top to bottom like a list.

Why order matters, with examples you will meet:

- Tracing outside timeout: the trace records the 503 that the timeout produced. Inside, it would never see it.
- Correlation id outside timeout: a timed-out response still carries the id. You test exactly this in exercise `middleware::with_standard_layers`.
- Body limit inside tracing, outside the handler: oversized requests are rejected and still traced.

## Production layers

Enable the `tower-http` features you use (`trace`, `timeout`, `limit`, `request-id`, `cors`, `compression-gzip`, ...).

| Layer | Crate | Purpose |
|---|---|---|
| `TraceLayer::new_for_http()` | tower-http | A span per request; logs start, finish, status, latency. Lesson 04. |
| `TimeoutLayer::with_status_code(status, d)` | tower-http | Ends slow requests with your chosen status. |
| `RequestBodyLimitLayer::new(bytes)` | tower-http | Rejects bodies over a size with 413. axum's `DefaultBodyLimit` is 2 MB. |
| `SetRequestIdLayer` / `PropagateRequestIdLayer` | tower-http | Generates and echoes `x-request-id`. |
| `CorsLayer` | tower-http | CORS for browser clients. |
| `ConcurrencyLimitLayer::new(n)` | tower (`limit`) | At most `n` requests in flight; the rest wait in `poll_ready`. |
| `LoadShedLayer::new()` | tower (`load-shed`) | If the inner service is not ready, fail **now** instead of waiting. |

> **Pitfall:** `TimeoutLayer::new` is deprecated in `tower-http` 0.6.7 and later. Use `with_status_code`. The old default, 408 Request Timeout, means "the client was too slow to send". A slow server is better described by 503 (or 504 behind a gateway).

### Back-pressure with tower

`ConcurrencyLimitLayer` makes extra requests wait. Under real overload, waiting just moves the queue into memory and into client timeouts. Add `LoadShedLayer` in front of it and excess requests fail fast instead.

tower layers like these return **errors**, not responses. axum requires every service to be infallible: errors must already be responses. `HandleErrorLayer` converts them:

```rust
use axum::error_handling::HandleErrorLayer;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{BoxError, Router};
use tower::ServiceBuilder;

async fn overloaded(err: BoxError) -> (StatusCode, String) {
    if err.is::<tower::load_shed::error::Overloaded>() {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "overloaded, retry later".into(),
        )
    } else {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("unhandled: {err}"),
        )
    }
}

pub fn app() -> Router {
    Router::new()
        .route("/sessions", get(|| async { "sessions" }))
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(overloaded))
                .load_shed()
                .concurrency_limit(64),
        )
}
```

Read it top to bottom: errors from inner layers are turned into responses; if the limiter is full, shed load; otherwise allow at most 64 concurrent requests. `fundamentals.md` explains why bounded queues and fast failure keep a system stable.

## Writing a `Service` by hand

`from_fn` covers most needs. Write a `Service` yourself when you publish reusable middleware, need `poll_ready` control, or want zero allocation per request.

This layer measures handler time and adds a header:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::response::Response;
use tower::{Layer, Service};

#[derive(Clone)]
pub struct ResponseTimeLayer;

impl<S> Layer<S> for ResponseTimeLayer {
    type Service = ResponseTime<S>;

    fn layer(&self, inner: S) -> Self::Service {
        ResponseTime { inner }
    }
}

#[derive(Clone)]
pub struct ResponseTime<S> {
    inner: S,
}

impl<S> Service<Request> for ResponseTime<S>
where
    S: Service<Request, Response = Response>,
    S::Future: Send + 'static,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request) -> Self::Future {
        let start = Instant::now();
        let future = self.inner.call(req);
        Box::pin(async move {
            let mut response = future.await?;
            let micros = start.elapsed().as_micros() as u64;
            response
                .headers_mut()
                .insert("x-response-time-us", HeaderValue::from(micros));
            Ok(response)
        })
    }
}
```

Why each part:

- `poll_ready` delegates. If the inner service is not ready, neither are we. Never return `Ready` without asking the inner service.
- `call` calls `inner.call(req)` **synchronously** and only moves the resulting future into the `async` block. It does not move `self` in. A future that borrows `self` cannot be `'static`.
- `Pin<Box<dyn Future + Send>>` is the easy future type. It costs one allocation per request. When you do no work after the inner future (like the counter in the exercises), use `type Future = S::Future` and skip the box.

> **Pitfall:** If you must call the inner service *inside* the async block (for example, after an async auth check), you need an owned service. Clone it, then swap: `let clone = self.inner.clone(); let mut inner = std::mem::replace(&mut self.inner, clone);`. The service that was made ready by `poll_ready` is the one you must call. See the [tower guide on this](https://docs.rs/tower/0.5/tower/trait.Service.html#be-careful-when-cloning-inner-services).

## Exercises

`exercises/src/middleware.rs` — exercise 2 (correlation id with `from_fn`), exercise 4 (a counting `Layer` and `Service`), and exercise 5 (layer ordering with a timeout).

**Key points**

- A `Service` is `poll_ready` + `call`; a `Layer` wraps one service in another. axum routers and handlers are services.
- Prefer `axum::middleware::from_fn` for application middleware; hand-write a `Service` for reusable or zero-cost middleware.
- `Router::layer`: last added is outermost. `ServiceBuilder`: first added is outermost.
- Use `route_layer` for auth so unmatched routes still return 404.
- tower layers that fail with errors need `HandleErrorLayer` to become responses.
- Combine `load_shed` with `concurrency_limit` to fail fast under overload instead of queueing.
