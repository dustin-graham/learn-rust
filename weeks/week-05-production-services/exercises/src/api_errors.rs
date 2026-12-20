//! Turning domain and application errors into HTTP responses.
//!
//! Lesson: `lessons/02-error-responses.md`.
//!
//! The types `DomainError` and `CommandError` are provided. They mirror the
//! Liftlog layers: `decide` returns `DomainError`; the application layer
//! (load, decide, append) returns `CommandError`. Your job is the HTTP edge.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors from the pure domain (`decide`). Provided.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("{0} not found")]
    NotFound(String),
    #[error("the session is already completed")]
    SessionAlreadyCompleted,
    #[error("invalid set: {0}")]
    InvalidSet(String),
    #[error("a plan needs at least one exercise before it can be published")]
    EmptyPlan,
}

/// Errors from the application layer. Provided.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("wrong expected revision: expected {expected:?}, actual {actual:?}")]
    Concurrency {
        expected: Option<u64>,
        actual: Option<u64>,
    },
    #[error("event store unavailable: {0}")]
    StoreUnavailable(String),
    #[error("internal error: {0}")]
    Internal(String),
}

/// The error type every handler returns. One variant per HTTP outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// 404 Not Found. The `String` is a safe, client-facing detail.
    NotFound(String),
    /// 409 Conflict.
    Conflict(String),
    /// 422 Unprocessable Content.
    Unprocessable(String),
    /// 400 Bad Request.
    BadRequest(String),
    /// 503 Service Unavailable, with a `Retry-After` header in seconds.
    Unavailable { retry_after_secs: u64 },
    /// 500 Internal Server Error. Carries no detail on purpose.
    Internal,
}

/// RFC 9457 "problem details" body. Serialized as `application/problem+json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    /// A URI that names the problem type. Use `"about:blank"` here.
    #[serde(rename = "type")]
    pub kind: String,
    /// The reason phrase of the status code, e.g. `"Not Found"`.
    pub title: String,
    /// The numeric status code.
    pub status: u16,
    /// A human-readable explanation. `None` is omitted from the JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The content type for problem details.
pub const PROBLEM_JSON: &str = "application/problem+json";

/// Exercise 1 — map a domain error to its HTTP status.
///
/// Difficulty: ★☆☆
///
/// | Domain error              | Status |
/// |---------------------------|--------|
/// | `NotFound`                | 404    |
/// | `SessionAlreadyCompleted` | 409    |
/// | `InvalidSet`              | 422    |
/// | `EmptyPlan`               | 422    |
///
/// Use an exhaustive `match` with no wildcard arm. When someone adds a
/// variant, the compiler then forces them to choose a status.
pub fn status_for(err: &DomainError) -> StatusCode {
    todo!()
}

/// Exercise 2 — convert application errors into `ApiError`.
///
/// Difficulty: ★★☆
///
/// Rules:
/// - `Domain(e)`: use `status_for(&e)`. 404 → `NotFound(e.to_string())`,
///   409 → `Conflict(..)`, 422 → `Unprocessable(..)`.
/// - `Concurrency { .. }` → `Conflict("the resource was modified concurrently; reload and retry")`.
///   Do not leak revisions to the client.
/// - `StoreUnavailable(_)` → `Unavailable { retry_after_secs: 1 }`.
/// - `Internal(msg)` → log `msg` with `tracing::error!` and return `Internal`.
///
/// Why: the HTTP layer decides what the client may see. Internal detail
/// goes to logs, never into the response.
impl From<CommandError> for ApiError {
    fn from(err: CommandError) -> Self {
        todo!()
    }
}

/// Exercise 3 — render `ApiError` as an RFC 9457 problem response.
///
/// Difficulty: ★★☆
///
/// - Status: 404, 409, 422, 400, 503, 500 for the variants in order.
/// - Header `content-type: application/problem+json`.
/// - Body: `Problem { kind: "about:blank", title: <canonical reason>, status, detail }`.
///   `title` is `StatusCode::canonical_reason()`, e.g. `"Not Found"`.
/// - `detail` is the variant's string. `Unavailable` uses
///   `"temporarily unavailable"`. `Internal` uses `None`.
/// - `Unavailable` also sets `retry-after: <secs>`.
///
/// Hint: build the response with `(status, headers, body).into_response()`
/// or start from `axum::Json(problem).into_response()` and edit it.
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::header;

    async fn problem_of(resp: Response) -> Problem {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .expect("body");
        serde_json::from_slice(&bytes).expect("problem json")
    }

    #[test]
    fn status_for_not_found_is_404() {
        let err = DomainError::NotFound("session-1".into());
        assert_eq!(status_for(&err), StatusCode::NOT_FOUND);
    }

    #[test]
    fn status_for_completed_session_is_409() {
        assert_eq!(
            status_for(&DomainError::SessionAlreadyCompleted),
            StatusCode::CONFLICT
        );
    }

    #[test]
    fn status_for_validation_errors_is_422() {
        assert_eq!(
            status_for(&DomainError::InvalidSet("reps must be > 0".into())),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            status_for(&DomainError::EmptyPlan),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    #[test]
    fn from_domain_errors_uses_status_mapping() {
        let api: ApiError = CommandError::from(DomainError::NotFound("plan".into())).into();
        assert_eq!(api, ApiError::NotFound("plan not found".into()));

        let api: ApiError = CommandError::from(DomainError::SessionAlreadyCompleted).into();
        assert!(matches!(api, ApiError::Conflict(_)));

        let api: ApiError = CommandError::from(DomainError::EmptyPlan).into();
        assert!(matches!(api, ApiError::Unprocessable(_)));
    }

    #[test]
    fn from_concurrency_is_conflict_without_revisions() {
        let api: ApiError = CommandError::Concurrency {
            expected: Some(3),
            actual: Some(4),
        }
        .into();
        match api {
            ApiError::Conflict(detail) => {
                assert!(!detail.contains('3') && !detail.contains('4'));
            }
            other => panic!("expected Conflict, got {other:?}"),
        }
    }

    #[test]
    fn from_store_unavailable_and_internal() {
        let api: ApiError = CommandError::StoreUnavailable("grpc timeout".into()).into();
        assert_eq!(
            api,
            ApiError::Unavailable {
                retry_after_secs: 1
            }
        );
        let api: ApiError = CommandError::Internal("pool exhausted".into()).into();
        assert_eq!(api, ApiError::Internal);
    }

    #[tokio::test]
    async fn not_found_renders_problem_json() {
        let resp = ApiError::NotFound("plan-7 not found".into()).into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        assert_eq!(resp.headers()[header::CONTENT_TYPE], PROBLEM_JSON);
        let problem = problem_of(resp).await;
        assert_eq!(
            problem,
            Problem {
                kind: "about:blank".into(),
                title: "Not Found".into(),
                status: 404,
                detail: Some("plan-7 not found".into()),
            }
        );
    }

    #[tokio::test]
    async fn unavailable_sets_retry_after() {
        let resp = ApiError::Unavailable {
            retry_after_secs: 2,
        }
        .into_response();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(resp.headers()[header::RETRY_AFTER], "2");
        assert_eq!(problem_of(resp).await.status, 503);
    }

    #[tokio::test]
    async fn internal_has_no_detail() {
        let resp = ApiError::Internal.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let problem = problem_of(resp).await;
        assert_eq!(problem.detail, None);
        assert_eq!(problem.title, "Internal Server Error");
    }

    #[tokio::test]
    async fn every_variant_has_its_status() {
        let cases = [
            (ApiError::Conflict("x".into()), 409),
            (ApiError::Unprocessable("x".into()), 422),
            (ApiError::BadRequest("x".into()), 400),
        ];
        for (err, code) in cases {
            let resp = err.into_response();
            assert_eq!(resp.status().as_u16(), code);
            assert_eq!(problem_of(resp).await.detail.as_deref(), Some("x"));
        }
    }
}
