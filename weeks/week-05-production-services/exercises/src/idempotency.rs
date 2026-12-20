//! Idempotency keys for HTTP commands.
//!
//! Read `fundamentals.md` (Idempotency keys) first.
//!
//! A client sends `Idempotency-Key: <key>` with a POST. If the network drops
//! the response, the client retries with the **same key**. The server must
//! run the command once and replay the stored response for the retry.
//!
//! The store is pure: it takes `now_ms` as a parameter instead of reading a
//! clock. That makes expiry easy to test.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderName, Method, StatusCode, Uri};
use axum::response::Response;
use axum::routing::post;
use thiserror::Error;

/// The request header that carries the key.
pub const IDEMPOTENCY_KEY: HeaderName = HeaderName::from_static("idempotency-key");
/// The response header set to `true` on a replayed response.
pub const IDEMPOTENT_REPLAYED: HeaderName = HeaderName::from_static("idempotent-replayed");

/// Exercise 1 — fingerprint a request with 64-bit FNV-1a.
///
/// Difficulty: ★☆☆
///
/// Hash these bytes in order: `method`, one `0x00` byte, `path`, one `0x00`
/// byte, `body`.
///
/// FNV-1a 64: start with `0xcbf29ce484222325`. For each byte:
/// `hash ^= byte as u64; hash = hash.wrapping_mul(0x100000001b3);`
///
/// Why not `std::hash::DefaultHasher`? Its algorithm is not specified and
/// may change between Rust releases. A fingerprint you store must be stable.
/// Why the separator? Without it, `("/ab", "")` and `("/a", "b")` collide.
pub fn fingerprint(method: &str, path: &str, body: &[u8]) -> u64 {
    todo!()
}

/// A validated idempotency key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdempotencyKey(String);

/// Why a key was rejected.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KeyError {
    #[error("idempotency key is empty")]
    Empty,
    #[error("idempotency key is longer than 255 bytes")]
    TooLong,
    #[error("idempotency key contains a non-printable or non-ASCII character")]
    InvalidChar,
}

impl IdempotencyKey {
    /// Exercise 2 — parse, don't validate.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Accept 1 to 255 bytes, each in `0x21..=0x7E` (visible ASCII, no space).
    /// Check in this order: empty, too long, invalid character.
    pub fn parse(raw: &str) -> Result<Self, KeyError> {
        todo!()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A response saved for replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// What the handler should do with a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Begin {
    /// First time we see this key (or the old entry expired). Run the command.
    Proceed,
    /// Same key and same request, already completed. Return the stored response.
    Replay(StoredResponse),
    /// Same key, and the first request is still running.
    InProgress,
    /// Same key but a different request. The client has a bug.
    Mismatch,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Entry {
    InProgress {
        fingerprint: u64,
        started_ms: u64,
    },
    Done {
        fingerprint: u64,
        response: StoredResponse,
        completed_ms: u64,
    },
}

/// An in-memory idempotency store with a time-to-live.
///
/// In production this is a Postgres table with the key as primary key. The
/// logic is the same; `INSERT ... ON CONFLICT DO NOTHING` replaces `begin`.
#[derive(Debug)]
pub struct IdempotencyStore {
    ttl_ms: u64,
    entries: HashMap<IdempotencyKey, Entry>,
}

impl IdempotencyStore {
    pub fn new(ttl_ms: u64) -> Self {
        Self {
            ttl_ms,
            entries: HashMap::new(),
        }
    }

    /// Number of entries, expired or not. Provided for tests.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Exercise 3 — decide what to do with an incoming request.
    ///
    /// Difficulty: ★★☆
    ///
    /// - No entry, or an entry older than `ttl_ms` (measured from
    ///   `started_ms` or `completed_ms`): record `InProgress` and return
    ///   `Proceed`. An entry is expired when `now_ms - t >= ttl_ms`.
    /// - Live entry with a different fingerprint: `Mismatch`. Change nothing.
    /// - Live `InProgress` entry, same fingerprint: `InProgress`.
    /// - Live `Done` entry, same fingerprint: `Replay(response)`.
    ///
    /// Why expire `InProgress` too: if the process crashed mid-request, the
    /// key would otherwise be stuck forever.
    pub fn begin(&mut self, key: &IdempotencyKey, fingerprint: u64, now_ms: u64) -> Begin {
        todo!()
    }

    /// Exercise 4a — store the final response for a key.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Replace the entry with `Done`. Keep the fingerprint recorded by
    /// `begin`. If there is no entry, do nothing.
    pub fn complete(&mut self, key: &IdempotencyKey, response: StoredResponse, now_ms: u64) {
        todo!()
    }

    /// Exercise 4b — forget an in-progress key after a failure we must not
    /// cache (a 5xx). The client may then retry and run the command again.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Remove the entry only if it is `InProgress`. Never remove a `Done` entry.
    pub fn abandon(&mut self, key: &IdempotencyKey) {
        todo!()
    }

    /// Exercise 4c — drop expired entries. Return how many were removed.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Hint: `HashMap::retain`.
    pub fn purge_expired(&mut self, now_ms: u64) -> usize {
        todo!()
    }
}

/// State for the idempotent HTTP endpoint. Provided.
#[derive(Debug, Clone)]
pub struct IdemState {
    pub store: Arc<Mutex<IdempotencyStore>>,
    /// How many times the command really ran.
    pub executions: Arc<AtomicU64>,
    /// When `true`, the next execution fails with a 500.
    pub fail_next: Arc<AtomicBool>,
    /// A clock the tests control.
    pub now_ms: Arc<AtomicU64>,
}

impl IdemState {
    pub fn new(ttl_ms: u64) -> Self {
        Self {
            store: Arc::new(Mutex::new(IdempotencyStore::new(ttl_ms))),
            executions: Arc::new(AtomicU64::new(0)),
            fail_next: Arc::new(AtomicBool::new(false)),
            now_ms: Arc::new(AtomicU64::new(0)),
        }
    }

    /// The "command": log a set. Provided.
    ///
    /// Body: `{"reps": u32, "load_grams": u32}`. Returns `201` with
    /// `{"session_id": .., "set_no": n}`, `422` for `reps == 0` or a bad
    /// body, or `500` if `fail_next` was set.
    pub fn execute(&self, session_id: &str, body: &[u8]) -> (StatusCode, Vec<u8>) {
        #[derive(serde::Deserialize)]
        struct LogSet {
            reps: u32,
            #[allow(dead_code)]
            load_grams: u32,
        }
        let n = self.executions.fetch_add(1, Ordering::SeqCst) + 1;
        if self.fail_next.swap(false, Ordering::SeqCst) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                br#"{"error":"store unavailable"}"#.to_vec(),
            );
        }
        match serde_json::from_slice::<LogSet>(body) {
            Ok(cmd) if cmd.reps > 0 => {
                let json = serde_json::json!({ "session_id": session_id, "set_no": n });
                (StatusCode::CREATED, json.to_string().into_bytes())
            }
            _ => (
                StatusCode::UNPROCESSABLE_ENTITY,
                br#"{"error":"invalid set"}"#.to_vec(),
            ),
        }
    }
}

/// Exercise 5 — the idempotent handler for `POST /sessions/{id}/sets`.
///
/// Difficulty: ★★★
///
/// 1. Read `Idempotency-Key`. Missing, not UTF-8, or invalid → `400`.
/// 2. `fp = fingerprint(method, uri.path(), &body)`; `now = state.now_ms`.
/// 3. Lock the store and call `begin`. **Release the lock** before running
///    the command.
/// 4. Map the result:
///    - `Replay(r)` → status and body of `r`, plus `idempotent-replayed: true`.
///    - `InProgress` → `409 Conflict`.
///    - `Mismatch` → `422 Unprocessable Content`.
///    - `Proceed` → `state.execute(&session_id, &body)`. If the status is a
///      server error (5xx), `abandon` the key. Otherwise `complete` it.
///      Return the status and body.
/// 5. Every response with a body from `execute` has
///    `content-type: application/json`.
///
/// Why release the lock: holding a `std::sync::Mutex` while the command runs
/// would serialize all requests, and holding it across an `.await` in real
/// code would not even compile in a `Send` future.
pub async fn log_set(
    State(state): State<IdemState>,
    Path(session_id): Path<String>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    todo!()
}

/// The router. Provided.
pub fn idempotent_app(state: IdemState) -> Router {
    Router::new()
        .route("/sessions/{id}/sets", post(log_set))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn key(s: &str) -> IdempotencyKey {
        IdempotencyKey::parse(s).unwrap()
    }

    fn ok(body: &str) -> StoredResponse {
        StoredResponse {
            status: 201,
            body: body.as_bytes().to_vec(),
        }
    }

    // ---- Exercise 1 ----

    #[test]
    fn fingerprint_matches_known_vector() {
        assert_eq!(
            fingerprint("POST", "/sessions/s-1/sets", br#"{"reps":5}"#),
            0xd164_38d3_94ca_b524
        );
    }

    #[test]
    fn fingerprint_is_deterministic_and_sensitive() {
        let a = fingerprint("POST", "/x", b"1");
        assert_eq!(a, fingerprint("POST", "/x", b"1"));
        assert_ne!(a, fingerprint("POST", "/x", b"2"));
        assert_ne!(a, fingerprint("PUT", "/x", b"1"));
    }

    #[test]
    fn fingerprint_separates_fields() {
        assert_ne!(
            fingerprint("POST", "/ab", b""),
            fingerprint("POST", "/a", b"b")
        );
    }

    // ---- Exercise 2 ----

    #[test]
    fn key_parse_accepts_visible_ascii() {
        assert_eq!(key("a1b2-c3").as_str(), "a1b2-c3");
        assert_eq!(key("!~").as_str(), "!~");
        assert!(IdempotencyKey::parse(&"k".repeat(255)).is_ok());
    }

    #[test]
    fn key_parse_rejects_empty_and_long() {
        assert_eq!(IdempotencyKey::parse(""), Err(KeyError::Empty));
        assert_eq!(
            IdempotencyKey::parse(&"k".repeat(256)),
            Err(KeyError::TooLong)
        );
    }

    #[test]
    fn key_parse_rejects_spaces_and_non_ascii() {
        assert_eq!(IdempotencyKey::parse("a b"), Err(KeyError::InvalidChar));
        assert_eq!(IdempotencyKey::parse("tab\t"), Err(KeyError::InvalidChar));
        assert_eq!(IdempotencyKey::parse("ключ"), Err(KeyError::InvalidChar));
    }

    // ---- Exercise 3 and 4 ----

    #[test]
    fn first_request_proceeds_then_is_in_progress() {
        let mut store = IdempotencyStore::new(1_000);
        assert_eq!(store.begin(&key("k1"), 7, 0), Begin::Proceed);
        assert_eq!(store.begin(&key("k1"), 7, 10), Begin::InProgress);
    }

    #[test]
    fn completed_request_replays() {
        let mut store = IdempotencyStore::new(1_000);
        store.begin(&key("k1"), 7, 0);
        store.complete(&key("k1"), ok("first"), 5);
        assert_eq!(store.begin(&key("k1"), 7, 10), Begin::Replay(ok("first")));
    }

    #[test]
    fn different_request_same_key_is_mismatch() {
        let mut store = IdempotencyStore::new(1_000);
        store.begin(&key("k1"), 7, 0);
        store.complete(&key("k1"), ok("first"), 5);
        assert_eq!(store.begin(&key("k1"), 8, 10), Begin::Mismatch);
        // The original entry is untouched.
        assert_eq!(store.begin(&key("k1"), 7, 11), Begin::Replay(ok("first")));
    }

    #[test]
    fn entries_expire_after_ttl() {
        let mut store = IdempotencyStore::new(100);
        store.begin(&key("done"), 1, 0);
        store.complete(&key("done"), ok("x"), 50);
        store.begin(&key("stuck"), 2, 0);
        // `done` completed at 50, so it is still live at 149.
        assert_eq!(store.begin(&key("done"), 1, 149), Begin::Replay(ok("x")));
        // `stuck` started at 0 and expires at 100.
        assert_eq!(store.begin(&key("stuck"), 2, 100), Begin::Proceed);
        assert_eq!(store.begin(&key("done"), 1, 150), Begin::Proceed);
    }

    #[test]
    fn abandon_only_removes_in_progress() {
        let mut store = IdempotencyStore::new(1_000);
        store.begin(&key("a"), 1, 0);
        store.abandon(&key("a"));
        assert_eq!(store.begin(&key("a"), 1, 1), Begin::Proceed);

        store.begin(&key("b"), 1, 0);
        store.complete(&key("b"), ok("kept"), 1);
        store.abandon(&key("b"));
        assert_eq!(store.begin(&key("b"), 1, 2), Begin::Replay(ok("kept")));
    }

    #[test]
    fn complete_without_begin_is_ignored() {
        let mut store = IdempotencyStore::new(1_000);
        store.complete(&key("ghost"), ok("x"), 0);
        assert!(store.is_empty());
    }

    #[test]
    fn purge_removes_only_expired() {
        let mut store = IdempotencyStore::new(100);
        store.begin(&key("old"), 1, 0);
        store.begin(&key("new"), 1, 90);
        assert_eq!(store.purge_expired(120), 1);
        assert_eq!(store.len(), 1);
        assert_eq!(store.begin(&key("new"), 1, 120), Begin::InProgress);
    }

    // ---- Exercise 5 ----

    fn post(key: Option<&str>, body: &str) -> Request<Body> {
        let mut builder =
            Request::post("/sessions/s-1/sets").header("content-type", "application/json");
        if let Some(k) = key {
            builder = builder.header(IDEMPOTENCY_KEY, k);
        }
        builder.body(Body::from(body.to_owned())).unwrap()
    }

    async fn call(state: &IdemState, req: Request<Body>) -> (StatusCode, bool, String) {
        let resp = idempotent_app(state.clone()).oneshot(req).await.unwrap();
        let status = resp.status();
        let replayed = resp
            .headers()
            .get(IDEMPOTENT_REPLAYED)
            .is_some_and(|v| v == "true");
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, replayed, String::from_utf8(bytes.to_vec()).unwrap())
    }

    const SET: &str = r#"{"reps":5,"load_grams":100000}"#;

    #[tokio::test]
    async fn retry_with_same_key_runs_once_and_replays() {
        let state = IdemState::new(60_000);
        let (s1, r1, b1) = call(&state, post(Some("retry-1"), SET)).await;
        let (s2, r2, b2) = call(&state, post(Some("retry-1"), SET)).await;
        assert_eq!((s1, r1), (StatusCode::CREATED, false));
        assert_eq!((s2, r2), (StatusCode::CREATED, true));
        assert_eq!(b1, b2);
        assert_eq!(state.executions.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn missing_or_bad_key_is_400() {
        let state = IdemState::new(60_000);
        assert_eq!(
            call(&state, post(None, SET)).await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            call(&state, post(Some("has space"), SET)).await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(state.executions.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn same_key_different_body_is_422() {
        let state = IdemState::new(60_000);
        call(&state, post(Some("k"), SET)).await;
        let (status, _, _) =
            call(&state, post(Some("k"), r#"{"reps":6,"load_grams":100000}"#)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(state.executions.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn in_progress_key_is_409() {
        let state = IdemState::new(60_000);
        let fp = fingerprint("POST", "/sessions/s-1/sets", SET.as_bytes());
        state.store.lock().unwrap().begin(&key("busy"), fp, 0);
        let (status, _, _) = call(&state, post(Some("busy"), SET)).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(state.executions.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn client_errors_are_cached_server_errors_are_not() {
        let state = IdemState::new(60_000);
        let bad = r#"{"reps":0,"load_grams":100000}"#;
        call(&state, post(Some("bad"), bad)).await;
        let (status, replayed, _) = call(&state, post(Some("bad"), bad)).await;
        assert_eq!((status, replayed), (StatusCode::UNPROCESSABLE_ENTITY, true));

        state.fail_next.store(true, Ordering::SeqCst);
        let (status, _, _) = call(&state, post(Some("flaky"), SET)).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let (status, replayed, _) = call(&state, post(Some("flaky"), SET)).await;
        assert_eq!((status, replayed), (StatusCode::CREATED, false));
    }

    #[tokio::test]
    async fn expired_key_runs_again() {
        let state = IdemState::new(1_000);
        call(&state, post(Some("old"), SET)).await;
        state.now_ms.store(5_000, Ordering::SeqCst);
        let (_, replayed, _) = call(&state, post(Some("old"), SET)).await;
        assert!(!replayed);
        assert_eq!(state.executions.load(Ordering::SeqCst), 2);
    }
}
