# Lesson 02 — Error responses with `IntoResponse`

**What you will learn**

- How errors flow through the layers: domain → application → HTTP.
- How to implement `IntoResponse` for your own error type.
- How to map domain errors to status codes, including `409 Conflict` for concurrency.
- How to return RFC 9457 problem details without leaking internals.
- How to replace axum's default rejections with your own format.

## Three error types, three owners

Liftlog has three layers that can fail. Each owns its error type.

| Layer       | Type           | Knows about                    | Example                        |
|-------------|----------------|--------------------------------|--------------------------------|
| Domain      | `DomainError` (in Liftlog: `SessionError`, `PlanError`, ...) | business rules only | `SessionAlreadyCompleted` |
| Application | `CommandError` | domain + ports (store, clock)  | `Concurrency { expected, actual }` |
| HTTP        | `ApiError`     | status codes, headers, JSON    | `Conflict("...")`              |

The domain must not know HTTP exists. So `DomainError` never carries a status code. The HTTP layer translates. This keeps the functional core reusable from a CLI, a message consumer, or a test.

> **Coming from Spring:** this replaces `@ControllerAdvice` with `@ExceptionHandler` methods. The difference: Rust has no exceptions. Every error is a value in a `Result`, and the compiler makes you handle each variant.

## `IntoResponse` for your error

A handler may return `Result<T, E>` when both `T` and `E` implement `IntoResponse`. So you implement it for your error type once, and every handler uses `?`.

```rust
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("session not found")]
    NotFound,
    #[error("the session is already completed")]
    SessionAlreadyCompleted,
    #[error("reps must be greater than zero")]
    ZeroReps,
}

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("wrong expected revision")]
    Concurrency,
    #[error("event store: {0}")]
    Store(String),
}

#[derive(Serialize)]
struct Problem {
    #[serde(rename = "type")]
    kind: &'static str,
    title: &'static str,
    status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

pub struct ApiError(CommandError);

impl From<CommandError> for ApiError {
    fn from(err: CommandError) -> Self {
        ApiError(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, detail) = match &self.0 {
            CommandError::Domain(DomainError::NotFound) => {
                (StatusCode::NOT_FOUND, Some(self.0.to_string()))
            }
            CommandError::Domain(DomainError::SessionAlreadyCompleted) => {
                (StatusCode::CONFLICT, Some(self.0.to_string()))
            }
            CommandError::Domain(DomainError::ZeroReps) => {
                (StatusCode::UNPROCESSABLE_ENTITY, Some(self.0.to_string()))
            }
            CommandError::Concurrency => (
                StatusCode::CONFLICT,
                Some("modified concurrently; reload and retry".to_owned()),
            ),
            CommandError::Store(msg) => {
                tracing::error!(error = %msg, "event store failure");
                (StatusCode::SERVICE_UNAVAILABLE, None)
            }
        };
        let problem = Problem {
            kind: "about:blank",
            title: status.canonical_reason().unwrap_or("Error"),
            status: status.as_u16(),
            detail,
        };
        let mut response = (status, Json(problem)).into_response();
        response.headers_mut().insert(
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}

async fn log_set(reps: u32) -> Result<u64, CommandError> {
    if reps == 0 {
        return Err(DomainError::ZeroReps.into());
    }
    Ok(7)
}

pub async fn handler() -> Result<Json<u64>, ApiError> {
    let revision = log_set(5).await?; // CommandError -> ApiError via From
    Ok(Json(revision))
}
```

Why this shape:

- **Exhaustive `match`, no `_` arm.** Add a domain variant and the compiler points at this function. You must decide its status. A wildcard would silently send it to 500.
- **`?` does the conversion.** `?` calls `From::from` on the error. One `impl From<CommandError> for ApiError` serves every handler.
- **Internal detail goes to logs, not to clients.** The store error is logged with `tracing::error!` and the client sees a bare 503. Database messages can contain table names, SQL, or user data.

## Choosing status codes

| Situation                                        | Status | Why                                                   |
|--------------------------------------------------|--------|-------------------------------------------------------|
| Aggregate does not exist                         | 404    | The resource is missing.                              |
| Malformed JSON, bad path parameter               | 400    | The request is not well-formed.                       |
| Well-formed, but violates a business rule        | 422    | The server understood it and refuses the content.     |
| Command not allowed in the current state         | 409    | It conflicts with the resource's state.               |
| Optimistic concurrency failure after retries     | 409    | Another writer won. The client should reload.         |
| Idempotency key reused with a different body     | 422    | The client has a bug.                                 |
| Store or database unreachable                    | 503    | Temporary. Add `Retry-After`.                         |
| A bug                                            | 500    | Never on purpose.                                     |

422 versus 409 is a judgement call. A useful rule: if the same command could succeed **later** without changing the command (because the state changes), use 409. If the command itself is wrong, use 422. Publishing an empty plan is 422. Logging a set on a completed session is 409.

> **Pitfall:** Do not return 409 for a concurrency conflict the server could have resolved. Your command handler retries on `StoreError::WrongExpectedRevision` (weeks 3 and 4). Only when retries run out does the conflict reach the client. Most conflicts never do.

## Problem details

[RFC 9457](https://www.rfc-editor.org/rfc/rfc9457) defines a standard JSON error body with content type `application/problem+json`:

```json
{
  "type": "about:blank",
  "title": "Conflict",
  "status": 409,
  "detail": "the session is already completed"
}
```

`type` is a URI that names the error kind. `about:blank` means "the status says it all". You may later add your own URIs, such as `https://liftlog.dev/problems/plan-not-draft`, and extension members like `"plan_id"`. Clients can then switch on `type` instead of parsing `detail`.

## Rejections: errors axum raises for you

Extractors fail before your handler runs. By default axum answers with plain text, such as `Failed to parse the request body as JSON`. That breaks your "every error is problem JSON" contract.

You can accept the rejection as a value. `Result<Json<T>, JsonRejection>` is itself an extractor:

```rust
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct LogSet {
    pub reps: u32,
    pub load_grams: u32,
}

pub async fn log_set(
    payload: Result<Json<LogSet>, JsonRejection>,
) -> Result<StatusCode, (StatusCode, String)> {
    let Json(cmd) = payload.map_err(|rejection| {
        // `status()` keeps axum's choice: 400, 415, or 422.
        (rejection.status(), rejection.body_text())
    })?;
    if cmd.reps == 0 {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "reps must be > 0".into()));
    }
    Ok(StatusCode::CREATED)
}
```

For a whole service, write your own extractor once: a newtype `ApiJson<T>` that implements `FromRequest` by delegating to `Json<T>` and mapping the rejection into `ApiError`. The [axum `customize-extractor-error` example](https://github.com/tokio-rs/axum/tree/main/examples/customize-extractor-error) shows three ways to do it.

## Why not `anyhow` in handlers?

`anyhow::Error` is great in `main` and in scripts. In a handler, it erases the variant. You can no longer tell "not found" from "database down", so everything becomes 500. Use `anyhow` (or `Box<dyn Error>`) only for truly unexpected failures, and wrap it in one `ApiError::Internal` variant. Keep expected failures typed.

> **Idiom:** Library and domain crates use `thiserror` enums. The binary (`main`, startup code) uses `anyhow` for "print and exit" errors. Handlers sit in between: typed errors in, one HTTP error type out.

## Fallbacks and 404s

Unmatched routes also need your format. Give the router a fallback that returns your error:

```rust
use axum::Router;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "no route")
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .fallback(not_found)
}
```

In the exercises you return `ApiError::NotFound(..)` from the fallback instead, so even a typo in a URL produces problem JSON.

## Exercises

`exercises/src/api_errors.rs` — map `DomainError` to a status, convert `CommandError` to `ApiError`, and render problem JSON with `Retry-After`.

**Key points**

- Each layer owns its error type. Only the HTTP layer knows status codes.
- Implement `IntoResponse` for one API error type; `From` impls let `?` convert in every handler.
- Use exhaustive matches so new variants force a status decision.
- 422 for "the command is wrong", 409 for "the state does not allow it now", 503 with `Retry-After` for temporary failures.
- Log internal detail; never send it to the client.
- Take extractor rejections as values (`Result<Json<T>, JsonRejection>`) or a custom extractor to keep one error format.
