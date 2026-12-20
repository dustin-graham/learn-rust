//! Routers, handlers, extractors, and shared state with axum.
//!
//! Lesson: `lessons/01-axum-routers-and-handlers.md`.
//!
//! You build a tiny exercise-catalog API. `AppState` is provided: it hides
//! the storage so you can focus on HTTP. Tests drive the router in-process
//! with `tower::ServiceExt::oneshot`. No socket is opened.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde::{Deserialize, Serialize};

use crate::api_errors::ApiError;

/// A catalog exercise as the API returns it. Provided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exercise {
    pub id: u64,
    pub name: String,
    pub category: String,
}

/// Request body for `POST /exercises`. Provided.
#[derive(Debug, Clone, Deserialize)]
pub struct CreateExercise {
    pub name: String,
    pub category: String,
}

/// Query string for `GET /exercises?limit=..&offset=..`. Provided.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Pagination {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Default)]
struct Catalog {
    next_id: u64,
    items: BTreeMap<u64, Exercise>,
}

/// Shared application state. Cheap to clone: it is an `Arc` inside.
/// Provided.
#[derive(Debug, Clone, Default)]
pub struct AppState {
    catalog: Arc<RwLock<Catalog>>,
}

impl AppState {
    /// Insert a new exercise and return it with its assigned id (1, 2, 3, ...).
    pub fn insert(&self, name: &str, category: &str) -> Exercise {
        let mut catalog = self.catalog.write().expect("lock poisoned");
        catalog.next_id += 1;
        let exercise = Exercise {
            id: catalog.next_id,
            name: name.to_owned(),
            category: category.to_owned(),
        };
        catalog.items.insert(exercise.id, exercise.clone());
        exercise
    }

    /// Look up one exercise.
    pub fn get(&self, id: u64) -> Option<Exercise> {
        self.catalog
            .read()
            .expect("lock poisoned")
            .items
            .get(&id)
            .cloned()
    }

    /// A page of exercises ordered by id.
    pub fn list(&self, offset: usize, limit: usize) -> Vec<Exercise> {
        self.catalog
            .read()
            .expect("lock poisoned")
            .items
            .values()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect()
    }
}

impl Pagination {
    /// Exercise 1 — normalize pagination input.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Return `(offset, limit)`:
    /// - `offset` defaults to 0.
    /// - `limit` defaults to 20 and is clamped to `1..=100`.
    ///
    /// ```text
    /// {}                          -> (0, 20)
    /// {limit: 0}                  -> (0, 1)
    /// {limit: 500, offset: 40}    -> (40, 100)
    /// ```
    pub fn normalize(&self) -> (usize, usize) {
        todo!()
    }
}

/// Exercise 2 — `POST /exercises`.
///
/// Difficulty: ★★☆
///
/// - Trim `name` and `category`. If either is empty after trimming, return
///   `ApiError::Unprocessable` with a short detail.
/// - Otherwise insert it and respond `201 Created` with:
///   - header `location: /exercises/<id>`
///   - JSON body: the created `Exercise`.
///
/// Hint: a tuple `(StatusCode, [(HeaderName, String); 1], Json<T>)`
/// implements `IntoResponse`.
pub async fn create_exercise(
    State(state): State<AppState>,
    Json(body): Json<CreateExercise>,
) -> Result<Response, ApiError> {
    todo!()
}

/// Exercise 3 — `GET /exercises/{id}`.
///
/// Difficulty: ★☆☆
///
/// Return the exercise as JSON, or `ApiError::NotFound("exercise <id> not found")`.
pub async fn get_exercise(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Exercise>, ApiError> {
    todo!()
}

/// Exercise 4 — `GET /exercises?limit=&offset=`.
///
/// Difficulty: ★☆☆
///
/// Use `Pagination::normalize` and `AppState::list`.
pub async fn list_exercises(
    State(state): State<AppState>,
    Query(page): Query<Pagination>,
) -> Json<Vec<Exercise>> {
    todo!()
}

/// Exercise 5 — assemble the router.
///
/// Difficulty: ★★☆
///
/// Routes:
/// - `GET  /health`         → `200 OK`, body `ok`
/// - `POST /exercises`      → `create_exercise`
/// - `GET  /exercises`      → `list_exercises`
/// - `GET  /exercises/{id}` → `get_exercise`
/// - anything else          → the `ApiError::NotFound("no route")` problem response
///
/// Remember: axum 0.8 writes path parameters as `{id}`, not `:id`.
/// Call `.with_state(state)` last so the result is a `Router<()>`.
pub fn app(state: AppState) -> Router {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode, header};
    use tower::ServiceExt;

    async fn send(app: Router, req: Request<Body>) -> (StatusCode, Option<String>, Vec<u8>) {
        let resp = app.oneshot(req).await.expect("infallible");
        let status = resp.status();
        let location = resp
            .headers()
            .get(header::LOCATION)
            .map(|v| v.to_str().unwrap().to_owned());
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        (status, location, body)
    }

    fn get(uri: &str) -> Request<Body> {
        Request::get(uri).body(Body::empty()).unwrap()
    }

    fn post_json(uri: &str, json: &str) -> Request<Body> {
        Request::post(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_owned()))
            .unwrap()
    }

    #[test]
    fn normalize_uses_defaults() {
        assert_eq!(Pagination::default().normalize(), (0, 20));
    }

    #[test]
    fn normalize_clamps_limit_to_at_least_one() {
        let p = Pagination {
            limit: Some(0),
            offset: None,
        };
        assert_eq!(p.normalize(), (0, 1));
    }

    #[test]
    fn normalize_clamps_limit_to_at_most_one_hundred() {
        let p = Pagination {
            limit: Some(500),
            offset: Some(40),
        };
        assert_eq!(p.normalize(), (40, 100));
    }

    #[tokio::test]
    async fn health_is_ok() {
        let (status, _, body) = send(app(AppState::default()), get("/health")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, b"ok");
    }

    #[tokio::test]
    async fn create_returns_201_with_location() {
        let (status, location, body) = send(
            app(AppState::default()),
            post_json("/exercises", r#"{"name":" Back Squat ","category":"legs"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(location.as_deref(), Some("/exercises/1"));
        let created: Exercise = serde_json::from_slice(&body).unwrap();
        assert_eq!(created.name, "Back Squat");
    }

    #[tokio::test]
    async fn create_rejects_blank_name_with_422() {
        let (status, _, _) = send(
            app(AppState::default()),
            post_json("/exercises", r#"{"name":"   ","category":"legs"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn json_extractor_rejects_missing_field() {
        // axum's `Json` rejection, not your code, produces this status.
        let (status, _, _) = send(
            app(AppState::default()),
            post_json("/exercises", r#"{"name":"Deadlift"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn get_existing_and_missing() {
        let state = AppState::default();
        state.insert("Bench Press", "push");
        let (status, _, body) = send(app(state.clone()), get("/exercises/1")).await;
        assert_eq!(status, StatusCode::OK);
        let ex: Exercise = serde_json::from_slice(&body).unwrap();
        assert_eq!(ex.name, "Bench Press");

        let (status, _, _) = send(app(state), get("/exercises/99")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn bad_path_parameter_is_400() {
        let (status, _, _) = send(app(AppState::default()), get("/exercises/abc")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn list_uses_pagination() {
        let state = AppState::default();
        for n in 0..5 {
            state.insert(&format!("ex{n}"), "misc");
        }
        let (status, _, body) = send(app(state), get("/exercises?offset=1&limit=2")).await;
        assert_eq!(status, StatusCode::OK);
        let page: Vec<Exercise> = serde_json::from_slice(&body).unwrap();
        let ids: Vec<u64> = page.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![2, 3]);
    }

    #[tokio::test]
    async fn list_defaults_to_first_twenty() {
        let state = AppState::default();
        for n in 0..25 {
            state.insert(&format!("ex{n}"), "misc");
        }
        let (status, _, body) = send(app(state), get("/exercises")).await;
        assert_eq!(status, StatusCode::OK);
        let page: Vec<Exercise> = serde_json::from_slice(&body).unwrap();
        assert_eq!(page.len(), 20);
        assert_eq!(page[0].id, 1);
    }

    #[tokio::test]
    async fn unknown_route_is_problem_404() {
        let resp = app(AppState::default())
            .oneshot(get("/nope"))
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            resp.headers()[header::CONTENT_TYPE],
            crate::api_errors::PROBLEM_JSON
        );
    }
}
