//! Middleware: correlation ids, tracing spans, a hand-written tower
//! `Service`, and layer ordering.
//!
//! Lessons: `lessons/03-tower-middleware.md`, `lessons/04-tracing-and-correlation.md`.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderMap, HeaderName, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use tower::{Layer, Service};
use tower_http::timeout::TimeoutLayer;
use tracing::Span;

/// The header that carries the correlation id in and out.
pub const CORRELATION_HEADER: HeaderName = HeaderName::from_static("x-correlation-id");

/// A request's correlation id. Stored in request extensions by the
/// middleware so handlers can extract it with `Extension<CorrelationId>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrelationId(pub String);

/// Generates ids `gen-1`, `gen-2`, ... Provided. A real service uses a UUID v7.
pub fn next_generated_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("gen-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Exercise 1 — accept or replace an incoming correlation id.
///
/// Difficulty: ★☆☆
///
/// Use the `x-correlation-id` header if it is valid:
/// - 1 to 64 bytes long, and
/// - only ASCII letters, digits, `-` and `_`.
///
/// Otherwise call `generate()` and use its result. Never trust client input
/// blindly: the id ends up in logs and in event metadata.
///
/// ```text
/// "req-42"         -> CorrelationId("req-42")
/// ""               -> generated
/// "a b"            -> generated
/// (header absent)  -> generated
/// ```
pub fn resolve_correlation_id(
    headers: &HeaderMap,
    generate: impl FnOnce() -> String,
) -> CorrelationId {
    todo!()
}

/// Exercise 2 — correlation-id middleware for `axum::middleware::from_fn`.
///
/// Difficulty: ★★☆
///
/// 1. Resolve the id with `resolve_correlation_id(req.headers(), next_generated_id)`.
/// 2. Insert a clone into `req.extensions_mut()`.
/// 3. Run the rest of the stack with `next.run(req).await`.
/// 4. Set `x-correlation-id` on the response.
///
/// Hint: `HeaderValue::from_str(&id.0)` cannot fail for ids that passed
/// validation, but generated ids are not validated. Handle the `Result`.
pub async fn correlation_id(mut req: Request, next: Next) -> Response {
    todo!()
}

/// Exercise 3a — create the request span.
///
/// Difficulty: ★★☆
///
/// Return an `info`-level span named `http_request` with fields:
/// - `method` (Display of the method),
/// - `path` (the path string),
/// - `correlation_id` (the id string),
/// - `status`, declared **empty** with `tracing::field::Empty` so it can be
///   recorded later.
pub fn request_span(method: &Method, path: &str, correlation_id: &CorrelationId) -> Span {
    todo!()
}

/// Exercise 3b — record the response status on the span.
///
/// Difficulty: ★☆☆
///
/// Record `status` as a `u64` (use `status.as_u16()`). This only works
/// because `request_span` declared the field up front.
pub fn record_status(span: &Span, status: StatusCode) {
    todo!()
}

/// Exercise 4 — a tower `Layer` and `Service` that count requests.
///
/// Difficulty: ★★☆
///
/// - `RequestCounterLayer::layer` wraps `inner` in a `RequestCounter` that
///   shares the same `Arc<AtomicU64>`.
/// - `poll_ready` delegates to the inner service.
/// - `call` increments the counter **once per call**, then forwards the
///   request and returns the inner future unchanged.
///
/// Why `type Future = S::Future`: you add no async work, so you need no
/// boxing and no custom future type.
#[derive(Debug, Clone)]
pub struct RequestCounterLayer {
    count: Arc<AtomicU64>,
}

impl RequestCounterLayer {
    pub fn new(count: Arc<AtomicU64>) -> Self {
        Self { count }
    }
}

/// The service produced by `RequestCounterLayer`.
#[derive(Debug, Clone)]
pub struct RequestCounter<S> {
    inner: S,
    count: Arc<AtomicU64>,
}

impl<S> Layer<S> for RequestCounterLayer {
    type Service = RequestCounter<S>;

    fn layer(&self, inner: S) -> Self::Service {
        todo!()
    }
}

impl<S, Req> Service<Req> for RequestCounter<S>
where
    S: Service<Req>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        todo!()
    }

    fn call(&mut self, req: Req) -> Self::Future {
        todo!()
    }
}

/// The timeout layer used by `with_standard_layers`. Provided.
///
/// A request that runs longer than `timeout` is dropped and answered with
/// `503 Service Unavailable`.
pub fn timeout_layer(timeout: Duration) -> TimeoutLayer {
    TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, timeout)
}

/// Exercise 5 — apply the standard layers in the right order.
///
/// Difficulty: ★★★
///
/// Wrap `router` with:
/// - `RequestCounterLayer::new(counter)`,
/// - `timeout_layer(timeout)`,
/// - `axum::middleware::from_fn(correlation_id)`.
///
/// Requirements (the tests check them):
/// - A request that times out still gets an `x-correlation-id` header.
///   So the correlation layer must be **outside** the timeout layer.
/// - The counter counts every request, including ones that time out.
///
/// Remember: with `Router::layer`, the layer you add **last** is the
/// **outermost**. With `tower::ServiceBuilder`, the **first** is outermost.
pub fn with_standard_layers(router: Router, timeout: Duration, counter: Arc<AtomicU64>) -> Router {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::Extension;
    use axum::body::Body;
    use axum::http::HeaderValue;
    use axum::routing::get;
    use std::fmt::Debug;
    use std::sync::Mutex;
    use tower::ServiceExt;
    use tracing::field::{Field, Visit};
    use tracing::span::{Attributes, Id, Record};
    use tracing::{Event, Metadata, Subscriber};

    // ---- A tiny subscriber that records span names and fields (test helper) ----

    type SpanLog = Arc<Mutex<Vec<(String, Vec<(String, String)>)>>>;

    #[derive(Clone, Default)]
    struct Recorder {
        spans: SpanLog,
    }

    struct Fields<'a>(&'a mut Vec<(String, String)>);

    impl Visit for Fields<'_> {
        fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
            self.0.push((field.name().to_owned(), format!("{value:?}")));
        }
        fn record_str(&mut self, field: &Field, value: &str) {
            self.0.push((field.name().to_owned(), value.to_owned()));
        }
        fn record_u64(&mut self, field: &Field, value: u64) {
            self.0.push((field.name().to_owned(), value.to_string()));
        }
    }

    impl Subscriber for Recorder {
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, attrs: &Attributes<'_>) -> Id {
            let mut spans = self.spans.lock().unwrap();
            let mut fields = Vec::new();
            attrs.record(&mut Fields(&mut fields));
            spans.push((attrs.metadata().name().to_owned(), fields));
            Id::from_u64(spans.len() as u64)
        }
        fn record(&self, id: &Id, values: &Record<'_>) {
            let mut spans = self.spans.lock().unwrap();
            let idx = id.into_u64() as usize - 1;
            values.record(&mut Fields(&mut spans[idx].1));
        }
        fn record_follows_from(&self, _: &Id, _: &Id) {}
        fn event(&self, _: &Event<'_>) {}
        fn enter(&self, _: &Id) {}
        fn exit(&self, _: &Id) {}
    }

    fn field<'a>(fields: &'a [(String, String)], name: &str) -> Option<&'a str> {
        fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    // ---- Exercise 1 ----

    fn headers_with(value: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(
            CORRELATION_HEADER,
            HeaderValue::from_bytes(value.as_bytes()).unwrap(),
        );
        h
    }

    #[test]
    fn keeps_a_valid_incoming_id() {
        let id = resolve_correlation_id(&headers_with("req-42_A"), || "generated".into());
        assert_eq!(id, CorrelationId("req-42_A".into()));
    }

    #[test]
    fn generates_when_absent_or_empty() {
        let gen_id = || "generated".to_owned();
        assert_eq!(
            resolve_correlation_id(&HeaderMap::new(), gen_id).0,
            "generated"
        );
        assert_eq!(
            resolve_correlation_id(&headers_with(""), gen_id).0,
            "generated"
        );
    }

    #[test]
    fn generates_when_characters_are_not_allowed() {
        let gen_id = || "generated".to_owned();
        assert_eq!(
            resolve_correlation_id(&headers_with("a b"), gen_id).0,
            "generated"
        );
        assert_eq!(
            resolve_correlation_id(&headers_with("a/b"), gen_id).0,
            "generated"
        );
        assert_eq!(
            resolve_correlation_id(&headers_with("ünï"), gen_id).0,
            "generated"
        );
    }

    #[test]
    fn enforces_the_length_limit() {
        let gen_id = || "generated".to_owned();
        let long = "x".repeat(65);
        assert_eq!(
            resolve_correlation_id(&headers_with(&long), gen_id).0,
            "generated"
        );
        let max = "x".repeat(64);
        assert_eq!(resolve_correlation_id(&headers_with(&max), gen_id).0, max);
    }

    // ---- Exercise 2 ----

    fn echo_app() -> Router {
        Router::new()
            .route(
                "/echo",
                get(|Extension(id): Extension<CorrelationId>| async move { id.0 }),
            )
            .layer(axum::middleware::from_fn(correlation_id))
    }

    #[tokio::test]
    async fn middleware_propagates_incoming_id() {
        let req = Request::get("/echo")
            .header(CORRELATION_HEADER, "abc-123")
            .body(Body::empty())
            .unwrap();
        let resp = echo_app().oneshot(req).await.unwrap();
        assert_eq!(resp.headers()[CORRELATION_HEADER], "abc-123");
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&body[..], b"abc-123");
    }

    #[tokio::test]
    async fn middleware_generates_missing_id() {
        let req = Request::get("/echo").body(Body::empty()).unwrap();
        let resp = echo_app().oneshot(req).await.unwrap();
        let header = resp.headers()[CORRELATION_HEADER]
            .to_str()
            .unwrap()
            .to_owned();
        assert!(header.starts_with("gen-"), "got {header}");
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        assert_eq!(&body[..], header.as_bytes());
    }

    // ---- Exercise 3 ----

    #[test]
    fn span_has_name_and_fields() {
        let recorder = Recorder::default();
        tracing::subscriber::with_default(recorder.clone(), || {
            let _span = request_span(&Method::POST, "/sessions", &CorrelationId("c-1".into()));
        });
        let spans = recorder.spans.lock().unwrap();
        let (name, fields) = &spans[0];
        assert_eq!(name, "http_request");
        assert_eq!(field(fields, "method"), Some("POST"));
        assert_eq!(field(fields, "path"), Some("/sessions"));
        assert_eq!(field(fields, "correlation_id"), Some("c-1"));
        assert_eq!(field(fields, "status"), None, "status starts empty");
    }

    #[test]
    fn status_is_recorded_later() {
        let recorder = Recorder::default();
        tracing::subscriber::with_default(recorder.clone(), || {
            let span = request_span(&Method::GET, "/", &CorrelationId("c-2".into()));
            record_status(&span, StatusCode::CREATED);
        });
        let spans = recorder.spans.lock().unwrap();
        assert_eq!(field(&spans[0].1, "status"), Some("201"));
    }

    // ---- Exercise 4 ----

    #[tokio::test]
    async fn counter_counts_calls_on_a_plain_service() {
        let count = Arc::new(AtomicU64::new(0));
        let svc =
            RequestCounterLayer::new(count.clone()).layer(tower::service_fn(|n: u32| async move {
                Ok::<_, ()>(n * 2)
            }));
        assert_eq!(svc.clone().oneshot(21).await, Ok(42));
        assert_eq!(svc.oneshot(1).await, Ok(2));
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn counter_works_as_an_axum_layer() {
        let count = Arc::new(AtomicU64::new(0));
        let app = Router::new()
            .route("/", get(|| async { "hi" }))
            .layer(RequestCounterLayer::new(count.clone()));
        for _ in 0..3 {
            let resp = app
                .clone()
                .oneshot(Request::get("/").body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(resp.status(), StatusCode::OK);
        }
        assert_eq!(count.load(Ordering::SeqCst), 3);
    }

    // ---- Exercise 5 ----

    fn slow_app() -> Router {
        Router::new()
            .route("/fast", get(|| async { "fast" }))
            .route(
                "/slow",
                get(|| async {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    "slow"
                }),
            )
    }

    #[tokio::test(start_paused = true)]
    async fn fast_requests_pass_through_all_layers() {
        let count = Arc::new(AtomicU64::new(0));
        let app = with_standard_layers(slow_app(), Duration::from_millis(100), count.clone());
        let resp = app
            .oneshot(Request::get("/fast").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(resp.headers().contains_key(CORRELATION_HEADER));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn timed_out_requests_keep_correlation_id_and_are_counted() {
        let count = Arc::new(AtomicU64::new(0));
        let app = with_standard_layers(slow_app(), Duration::from_millis(100), count.clone());
        let req = Request::get("/slow")
            .header(CORRELATION_HEADER, "slow-1")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(resp.headers()[CORRELATION_HEADER], "slow-1");
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
}
