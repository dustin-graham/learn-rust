# Lesson 04 — `tracing`, request spans, and correlation ids

**What you will learn**

- The difference between logs and `tracing`: events, spans, and structured fields.
- How to set up `tracing-subscriber` with an `EnvFilter` and JSON output.
- How to create spans with `info_span!` and `#[instrument]`, and record fields later.
- Why `span.enter()` across an `.await` is a bug, and what to use instead.
- How a correlation id travels from an HTTP header into KurrentDB event metadata and back into projection logs.

## Events and spans

`log` gives you lines of text. `tracing` gives you **structure**:

- An **event** is a moment: `tracing::info!(reps = 5, "set logged")`.
- A **span** is a period of time with fields: "handling request `POST /sessions/42/sets`, correlation id `abc`".

Events inside a span inherit its context. One request produces one span; every log line inside it carries the span's fields. In async code this matters even more: thousands of requests interleave on a few threads, so thread-based context (Java's MDC) does not work. Spans follow the future, not the thread.

> **Coming from Kotlin/Java:** `tracing` replaces SLF4J + MDC. Fields are typed key-values, not string interpolation. A span is like an MDC scope that also measures duration and follows coroutines correctly.

## Emitting events

```rust
use tracing::{debug, error, info, warn};

pub fn log_examples(session_id: &str, reps: u16, load_grams: u32) {
    info!(session_id, reps, load_grams, "set logged");
    debug!(%session_id, "display formatting with %");
    warn!(?reps, "debug formatting with ?");
    error!(
        error = "connection reset",
        retry_in_ms = 200,
        "event store failed"
    );
}
```

- `name = value` records a field. A bare identifier (`session_id`) is shorthand for `session_id = session_id`.
- `%x` records with `Display`; `?x` records with `Debug`.
- The final string is the message. Keep it constant; put variables in fields. Constant messages are searchable.

> **Pitfall:** Never log secrets or personal data. Connection strings, tokens, and request bodies end up in log storage you do not control. Log ids, not payloads.

## Installing a subscriber

Libraries emit; only the binary decides where output goes. Do this once, at the top of `main`:

```rust
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

pub fn init_tracing(filter: &str, json: bool) {
    let filter = EnvFilter::try_new(filter).unwrap_or_else(|_| EnvFilter::new("info"));
    let registry = tracing_subscriber::registry().with(filter);
    if json {
        registry
            .with(fmt::layer().json().with_current_span(true))
            .init();
    } else {
        registry.with(fmt::layer()).init();
    }
}
```

Cargo features: `tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }`.

- `EnvFilter` parses directives like `info,liftlog=debug,tower_http=info,sqlx=warn`. You read the string from `RUST_LOG` in your config.
- Pretty output for local development. JSON in production, so your log platform can index fields.
- `init()` panics if called twice. In tests, use `tracing::subscriber::with_default` or `try_init()`.

## Spans

```rust
use tracing::{Instrument, field, info, info_span, instrument};

pub async fn append_events(stream: &str, count: usize) -> Result<u64, String> {
    let span = info_span!("append", stream, count, revision = field::Empty);
    async {
        let revision = 41 + count as u64; // pretend we appended
        tracing::Span::current().record("revision", revision);
        info!("appended");
        Ok(revision)
    }
    .instrument(span)
    .await
}

#[instrument(skip(payload), fields(session_id = %session_id, payload_len = payload.len()), err)]
pub async fn log_set(session_id: &str, payload: &[u8]) -> Result<u64, String> {
    append_events(&format!("session-{session_id}"), 1).await
}
```

Two ways to make a span:

- `info_span!(name, fields...)` plus `.instrument(span)` on a future.
- `#[instrument]` on a function. It records all arguments with `Debug` unless you `skip` them. `err` records an `Err` return as an error event.

**Fields must be declared when the span is created.** `field::Empty` reserves a slot; `span.record("revision", value)` fills it later. Recording a field that was not declared does nothing, silently.

> **Pitfall:** `let _guard = span.enter();` followed by `.await` is a bug. While the task is suspended, the guard stays "entered" on that thread, and other tasks' logs get your span. `Entered` is also `!Send`, so in an axum handler this fails to compile. In async code, always use `.instrument(span)` or `#[instrument]`.

> **Idiom:** `#[instrument(skip_all, fields(...))]` and list the fields you want. Skipping everything by default avoids logging large or sensitive arguments by accident.

## The request span

`tower_http::trace::TraceLayer` creates one span per request. Customize it to include your correlation id:

```rust
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use tower_http::trace::TraceLayer;
use tracing::{Span, field, info_span};

#[derive(Clone)]
pub struct CorrelationId(pub String);

async fn correlation(mut req: Request, next: Next) -> Response {
    let id = req
        .headers()
        .get("x-correlation-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .unwrap_or_else(|| uuid::Uuid::now_v7().to_string());
    req.extensions_mut().insert(CorrelationId(id.clone()));
    let mut res = next.run(req).await;
    if let Ok(value) = HeaderValue::from_str(&id) {
        res.headers_mut().insert("x-correlation-id", value);
    }
    res
}

fn make_span(req: &axum::http::Request<Body>) -> Span {
    let correlation_id = req
        .extensions()
        .get::<CorrelationId>()
        .map(|c| c.0.as_str())
        .unwrap_or("-");
    info_span!(
        "http_request",
        method = %req.method(),
        path = %req.uri().path(),
        correlation_id,
        status = field::Empty,
    )
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(make_span)
                .on_response(|res: &Response, latency: Duration, span: &Span| {
                    span.record("status", res.status().as_u16());
                    tracing::info!(latency_ms = latency.as_millis() as u64, "finished");
                }),
        )
        .layer(middleware::from_fn(correlation)) // outermost: runs before make_span
}
```

The order is the point. `make_span` reads the `CorrelationId` from request extensions, so the correlation middleware must run first. With `Router::layer`, the last layer added is the outermost, so it goes last.

Note that `make_span` records `path`, not the full URI. Query strings can contain personal data.

## Correlation and causation ids

Two ids answer two questions:

- **Correlation id**: "which user action does this belong to?" It is the same for every message caused by one request, across services.
- **Causation id**: "what directly caused this?" For an event, it is the id of the command (or event) that produced it.

KurrentDB has a convention for these in event metadata: the keys `$correlationId` and `$causationId`. Its system projections understand them. Use them.

The flow in Liftlog:

```text
HTTP header x-correlation-id ──► request extensions ──► CommandContext
      ──► EventData metadata {"$correlationId", "$causationId"} ──► KurrentDB
      ──► subscription reads metadata ──► projection span correlation_id=...
```

Week 4 already wrote this metadata from the CLI. Week 5 only changes where the context comes from: the HTTP adapter builds it from the request instead of the CLI building it per invocation. The application layer still never reads HTTP headers:

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Who and what caused this command. Week 4's type; the HTTP adapter now builds it.
#[derive(Debug, Clone)]
pub struct CommandContext {
    pub command_id: Uuid,
    pub correlation_id: String,
    pub actor: String, // "athlete:<uuid>" or "system:<component>"
    pub occurred_at: DateTime<Utc>,
}

/// Stored as the metadata of every event we append (capstone/docs/event-catalog.md).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    #[serde(rename = "$correlationId")]
    pub correlation_id: String,
    #[serde(rename = "$causationId")]
    pub causation_id: String,
    pub actor: String,
    pub schema_version: u32,
    pub occurred_at: DateTime<Utc>,
}

impl EventMetadata {
    pub fn caused_by(ctx: &CommandContext, schema_version: u32) -> Self {
        Self {
            correlation_id: ctx.correlation_id.clone(),
            causation_id: ctx.command_id.to_string(),
            actor: ctx.actor.clone(),
            schema_version,
            occurred_at: ctx.occurred_at,
        }
    }
}
```

Rust fields stay `snake_case`; `#[serde(rename)]` produces KurrentDB's `$`-prefixed keys on the wire.

> **Pitfall:** In week 4 the CLI generated the correlation id, so a `Uuid` field was safe. Now it arrives in a client header, and a client may send `demo-42`. Choose one policy and apply it in the middleware: accept only UUIDs (replace anything else with a fresh UUID v7), or widen the field to a validated `String`. The `middleware` exercise takes the second path.

When appending, attach it with `EventData::json(event_type, &payload)?.id(event_id).metadata_as_json(&metadata)?` from the `kurrentdb` crate. When a projection receives the event, it parses the metadata and opens a span:

```rust
use tracing::{Instrument, info_span};

#[derive(serde::Deserialize)]
struct Metadata {
    #[serde(rename = "$correlationId")]
    correlation_id: Option<String>,
}

pub async fn on_event(projection: &str, commit_position: u64, metadata_json: &[u8]) {
    let correlation_id = serde_json::from_slice::<Metadata>(metadata_json)
        .ok()
        .and_then(|m| m.correlation_id)
        .unwrap_or_default();
    let span = info_span!("project", projection, commit_position, %correlation_id);
    async {
        tracing::debug!("applying event");
        // ... update the read model ...
    }
    .instrument(span)
    .await;
}
```

Now one search for a correlation id shows the HTTP request, the append, and every projection update it caused, even though they ran in different tasks and minutes apart.

> **Coming from Spring Cloud Sleuth / Micrometer Tracing:** this is the same idea as trace ids, done by hand. For distributed tracing across services, `tracing-opentelemetry` bridges spans to OpenTelemetry. That is outside this course's crate list; the explicit ids you build here still work alongside it.

## Exercises

`exercises/src/middleware.rs` — exercise 1 (validate or generate a correlation id) and exercise 3 (a request span with a field recorded later). The test module contains a tiny hand-written `Subscriber`; read it to see what a subscriber receives.

**Key points**

- Spans give context to events and follow futures across threads; that is why `tracing` replaces MDC-style logging in async Rust.
- Put variables in fields, keep messages constant, and never log secrets.
- Install the subscriber once in `main`: `EnvFilter` + pretty output locally, JSON in production.
- Declare every span field up front; use `field::Empty` for values you record later.
- Use `.instrument(span)` or `#[instrument]` for async code, never `span.enter()` across `.await`.
- Propagate correlation and causation ids explicitly into event metadata (`$correlationId`, `$causationId`) and back into projection spans.
