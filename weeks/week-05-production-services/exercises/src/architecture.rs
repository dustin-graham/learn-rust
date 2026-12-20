//! Hexagonal architecture: a given-when-then test harness, a port with an
//! in-memory adapter, an application service, and an HTTP adapter.
//!
//! Lessons: `lessons/09-hexagonal-workspace.md`, `lessons/10-testing-services.md`.
//!
//! The `WorkoutPlan` domain below is provided and pure. You write the
//! layers around it.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::HashMap;
use std::fmt::Debug;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use thiserror::Error;

// ---------------------------------------------------------------------------
// Domain (provided)
// ---------------------------------------------------------------------------

/// The functional core of an aggregate.
///
/// This is a trimmed copy of the `Aggregate` trait you wrote in week 2
/// (same `decide` and `evolve` signatures; no `CATEGORY`, `Id`, or default
/// methods), so this crate stands alone. In the capstone, use your real
/// `Aggregate` trait instead.
pub trait Decider {
    type State: Default;
    type Command;
    type Event: Clone + Debug + PartialEq;
    type Error: Debug + PartialEq;

    fn decide(state: &Self::State, command: Self::Command)
    -> Result<Vec<Self::Event>, Self::Error>;
    fn evolve(state: Self::State, event: &Self::Event) -> Self::State;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    Draft,
    Published,
    Archived,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlanState {
    pub status: Option<PlanStatus>,
    pub exercise_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum PlanCommand {
    DraftPlan { name: String },
    AddPlannedExercise { exercise_id: String },
    PublishPlan,
    ArchivePlan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanEvent {
    PlanDrafted { name: String },
    PlannedExerciseAdded { exercise_id: String },
    PlanPublished,
    PlanArchived,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlanError {
    #[error("plan not found")]
    NotFound,
    #[error("plan already exists")]
    AlreadyExists,
    #[error("plan is not a draft")]
    NotDraft,
    #[error("plan has no exercises")]
    EmptyPlan,
    #[error("plan is archived")]
    Archived,
    #[error("plan name must not be blank")]
    BlankName,
}

/// The `WorkoutPlan` aggregate as a `Decider`.
pub struct WorkoutPlan;

impl Decider for WorkoutPlan {
    type State = PlanState;
    type Command = PlanCommand;
    type Event = PlanEvent;
    type Error = PlanError;

    /// Already-done commands (publish a published plan, archive an archived
    /// one) succeed with no events, as in the capstone spec.
    fn decide(state: &PlanState, command: PlanCommand) -> Result<Vec<PlanEvent>, PlanError> {
        use PlanCommand::*;
        use PlanStatus::*;
        match (state.status, command) {
            (None, DraftPlan { name }) if name.trim().is_empty() => Err(PlanError::BlankName),
            (None, DraftPlan { name }) => Ok(vec![PlanEvent::PlanDrafted {
                name: name.trim().to_owned(),
            }]),
            (Some(_), DraftPlan { .. }) => Err(PlanError::AlreadyExists),
            (None, _) => Err(PlanError::NotFound),
            (Some(Draft), AddPlannedExercise { exercise_id }) => {
                Ok(vec![PlanEvent::PlannedExerciseAdded { exercise_id }])
            }
            (Some(Published | Archived), AddPlannedExercise { .. }) => Err(PlanError::NotDraft),
            (Some(Draft), PublishPlan) if state.exercise_count == 0 => Err(PlanError::EmptyPlan),
            (Some(Draft), PublishPlan) => Ok(vec![PlanEvent::PlanPublished]),
            (Some(Published), PublishPlan) => Ok(vec![]),
            (Some(Archived), PublishPlan) => Err(PlanError::Archived),
            (Some(Draft | Published), ArchivePlan) => Ok(vec![PlanEvent::PlanArchived]),
            (Some(Archived), ArchivePlan) => Ok(vec![]),
        }
    }

    fn evolve(mut state: PlanState, event: &PlanEvent) -> PlanState {
        match event {
            PlanEvent::PlanDrafted { .. } => state.status = Some(PlanStatus::Draft),
            PlanEvent::PlannedExerciseAdded { .. } => state.exercise_count += 1,
            PlanEvent::PlanPublished => state.status = Some(PlanStatus::Published),
            PlanEvent::PlanArchived => state.status = Some(PlanStatus::Archived),
        }
        state
    }
}

// ---------------------------------------------------------------------------
// Exercise 1 — given-when-then harness
// ---------------------------------------------------------------------------

/// A given-when-then scenario for any `Decider`.
///
/// This is the fluent, reusable form of week 2's
/// `given_when_then<A: Aggregate>(given, when, then)` helper. Same idea,
/// split into three steps so a failing test names the step that failed.
///
/// ```text
/// Scenario::<WorkoutPlan>::given(vec![PlanDrafted { .. }])
///     .when(PublishPlan)
///     .then_error(PlanError::EmptyPlan);
/// ```
pub struct Scenario<D: Decider> {
    given: Vec<D::Event>,
    _decider: PhantomData<D>,
}

/// The result of `when`. Holds the outcome of `decide`.
pub struct Outcome<D: Decider> {
    result: Result<Vec<D::Event>, D::Error>,
}

impl<D: Decider> Scenario<D> {
    /// Exercise 1a — store the history. Difficulty: ★☆☆
    pub fn given(events: Vec<D::Event>) -> Self {
        todo!()
    }

    /// Exercise 1b — fold `given` with `D::evolve` from `D::State::default()`,
    /// then call `D::decide`. Difficulty: ★☆☆
    pub fn when(self, command: D::Command) -> Outcome<D> {
        todo!()
    }
}

impl<D: Decider> Outcome<D> {
    /// Exercise 1c — assert success with exactly these events.
    /// Panic with a helpful message otherwise. Difficulty: ★☆☆
    pub fn then(self, expected: Vec<D::Event>) {
        todo!()
    }

    /// Exercise 1d — assert failure with exactly this error.
    /// Panic with a helpful message otherwise. Difficulty: ★☆☆
    pub fn then_error(self, expected: D::Error) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 2 — a port and an in-memory adapter
// ---------------------------------------------------------------------------

/// Infrastructure failures, as the application layer sees them.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RepoError {
    #[error("wrong expected revision: expected {expected:?}, actual {actual:?}")]
    Conflict {
        expected: Option<u64>,
        actual: Option<u64>,
    },
    #[error("store unavailable: {0}")]
    Unavailable(String),
}

/// The port: what the application needs from storage.
///
/// Revisions follow KurrentDB: `None` means the stream does not exist;
/// `Some(n)` is the 0-based revision of the last event.
///
/// The methods return `impl Future + Send` instead of using `async fn` so
/// that callers in axum handlers (which must be `Send`) can rely on it.
pub trait PlanRepository: Send + Sync + 'static {
    /// Return all events and the current revision.
    fn load(
        &self,
        plan_id: &str,
    ) -> impl Future<Output = Result<(Vec<PlanEvent>, Option<u64>), RepoError>> + Send;

    /// Append if the current revision equals `expected`. Return the new revision.
    fn append(
        &self,
        plan_id: &str,
        expected: Option<u64>,
        events: Vec<PlanEvent>,
    ) -> impl Future<Output = Result<u64, RepoError>> + Send;
}

/// Exercise 2 — the in-memory adapter.
///
/// Difficulty: ★★☆
///
/// - `load` of an unknown plan returns `(vec![], None)`.
/// - `append` checks the expected revision against the current one
///   (`None` for no stream, else `Some(len - 1)`). On mismatch return
///   `RepoError::Conflict`. Otherwise push the events and return the new
///   revision `len - 1`.
/// - `append` with an empty `events` vector: return the current revision
///   if it matches, without changing anything. If the stream does not
///   exist, return `Conflict`. (There is no revision to return.)
///
/// Do not hold the `Mutex` guard across an `.await` (there is no await
/// inside, so this is easy here — but notice why `std::sync::Mutex` is fine).
#[derive(Debug, Clone, Default)]
pub struct InMemoryPlans {
    streams: Arc<Mutex<HashMap<String, Vec<PlanEvent>>>>,
}

impl PlanRepository for InMemoryPlans {
    async fn load(&self, plan_id: &str) -> Result<(Vec<PlanEvent>, Option<u64>), RepoError> {
        todo!()
    }

    async fn append(
        &self,
        plan_id: &str,
        expected: Option<u64>,
        events: Vec<PlanEvent>,
    ) -> Result<u64, RepoError> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 — the application service
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ServiceError {
    #[error(transparent)]
    Domain(#[from] PlanError),
    #[error("too many concurrent modifications")]
    Conflict,
    #[error("storage unavailable")]
    Unavailable,
}

/// The application service: load → decide → append, generic over the port.
pub struct PlanService<R> {
    repo: R,
    max_attempts: u32,
}

impl<R: PlanRepository> PlanService<R> {
    pub fn new(repo: R, max_attempts: u32) -> Self {
        Self { repo, max_attempts }
    }

    /// Exercise 3 — handle a command with optimistic concurrency.
    ///
    /// Difficulty: ★★★
    ///
    /// Loop up to `max_attempts` times:
    /// 1. `load` the stream; fold with `WorkoutPlan::evolve`.
    /// 2. `WorkoutPlan::decide`. A domain error is final: return it.
    /// 3. `append` with the loaded revision as `expected`.
    ///    - `Ok(rev)` → return `Ok(rev)`.
    ///    - `Conflict` → someone wrote in between. Try again from step 1.
    ///    - `Unavailable` → return `ServiceError::Unavailable`.
    ///
    /// If every attempt conflicts, return `ServiceError::Conflict`.
    ///
    /// A `load` error maps to `Unavailable`. If `decide` returns no events,
    /// return the loaded revision (or `Conflict` if there is none).
    ///
    /// `decide` takes the command by value, but a retry needs it again.
    /// `PlanCommand` is `Clone`: decide on a clone in each attempt.
    pub async fn handle(&self, plan_id: &str, command: PlanCommand) -> Result<u64, ServiceError> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 4 — the HTTP adapter
// ---------------------------------------------------------------------------

/// Response body for successful commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandAccepted {
    pub revision: u64,
}

/// Exercise 4a — map service errors to HTTP.
///
/// Difficulty: ★☆☆
///
/// | Error                                   | Status |
/// |-----------------------------------------|--------|
/// | `NotFound`                              | 404    |
/// | `AlreadyExists`, `NotDraft`, `Archived`, `Conflict` | 409 |
/// | `EmptyPlan`, `BlankName`                | 422    |
/// | `Unavailable`                           | 503    |
///
/// Reuse `crate::api_errors::ApiError` so the body is problem JSON.
impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        todo!()
    }
}

/// Exercise 4b — the routes.
///
/// Difficulty: ★★★
///
/// | Route                           | Body                     | Command              | Success |
/// |---------------------------------|--------------------------|----------------------|---------|
/// | `POST /plans/{id}`              | `{"name": "..."}`        | `DraftPlan`          | 201     |
/// | `POST /plans/{id}/exercises`    | `{"exercise_id": "..."}` | `AddPlannedExercise` | 200     |
/// | `POST /plans/{id}/publish`      | none                     | `PublishPlan`        | 200     |
/// | `POST /plans/{id}/archive`      | none                     | `ArchivePlan`        | 200     |
///
/// Every success returns JSON `CommandAccepted { revision }`.
///
/// Handlers are generic: `async fn publish<R: PlanRepository>(State(svc):
/// State<Arc<PlanService<R>>>, Path(id): Path<String>) -> ...`, routed as
/// `post(publish::<R>)`. Define the request-body structs yourself.
pub fn plan_routes<R: PlanRepository>(service: Arc<PlanService<R>>) -> Router {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use PlanCommand::*;
    use PlanEvent::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use std::sync::atomic::{AtomicU32, Ordering};
    use tower::ServiceExt;

    fn drafted() -> PlanEvent {
        PlanDrafted {
            name: "Push day".into(),
        }
    }

    fn added(id: &str) -> PlanEvent {
        PlannedExerciseAdded {
            exercise_id: id.into(),
        }
    }

    // ---- Exercise 1 ----

    #[test]
    fn gwt_draft_a_new_plan() {
        Scenario::<WorkoutPlan>::given(vec![])
            .when(DraftPlan {
                name: " Push day ".into(),
            })
            .then(vec![drafted()]);
    }

    #[test]
    fn gwt_publish_requires_exercises() {
        Scenario::<WorkoutPlan>::given(vec![drafted()])
            .when(PublishPlan)
            .then_error(PlanError::EmptyPlan);
        Scenario::<WorkoutPlan>::given(vec![drafted(), added("bench")])
            .when(PublishPlan)
            .then(vec![PlanPublished]);
    }

    #[test]
    fn gwt_published_plans_are_frozen() {
        Scenario::<WorkoutPlan>::given(vec![drafted(), added("bench"), PlanPublished])
            .when(AddPlannedExercise {
                exercise_id: "dips".into(),
            })
            .then_error(PlanError::NotDraft);
    }

    #[test]
    fn gwt_archive_from_draft_or_published_and_repeat_is_a_no_op() {
        Scenario::<WorkoutPlan>::given(vec![drafted()])
            .when(ArchivePlan)
            .then(vec![PlanArchived]);
        Scenario::<WorkoutPlan>::given(vec![drafted(), added("bench"), PlanPublished])
            .when(ArchivePlan)
            .then(vec![PlanArchived]);
        Scenario::<WorkoutPlan>::given(vec![drafted(), PlanArchived])
            .when(ArchivePlan)
            .then(vec![]);
        Scenario::<WorkoutPlan>::given(vec![drafted(), PlanArchived])
            .when(PublishPlan)
            .then_error(PlanError::Archived);
    }

    #[test]
    #[should_panic]
    fn gwt_then_panics_on_wrong_events() {
        Scenario::<WorkoutPlan>::given(vec![drafted(), added("bench")])
            .when(PublishPlan)
            .then(vec![PlanArchived]);
    }

    #[test]
    #[should_panic]
    fn gwt_then_error_panics_on_success() {
        Scenario::<WorkoutPlan>::given(vec![])
            .when(DraftPlan { name: "x".into() })
            .then_error(PlanError::BlankName);
    }

    // ---- Exercise 2 ----

    #[tokio::test]
    async fn in_memory_append_and_load() {
        let repo = InMemoryPlans::default();
        assert_eq!(repo.load("p1").await, Ok((vec![], None)));
        assert_eq!(repo.append("p1", None, vec![drafted()]).await, Ok(0));
        assert_eq!(
            repo.append("p1", Some(0), vec![added("a"), added("b")])
                .await,
            Ok(2)
        );
        let (events, rev) = repo.load("p1").await.unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(rev, Some(2));
    }

    #[tokio::test]
    async fn in_memory_rejects_wrong_expected_revision() {
        let repo = InMemoryPlans::default();
        repo.append("p1", None, vec![drafted()]).await.unwrap();
        assert_eq!(
            repo.append("p1", None, vec![drafted()]).await,
            Err(RepoError::Conflict {
                expected: None,
                actual: Some(0)
            })
        );
        assert_eq!(
            repo.append("p2", Some(3), vec![drafted()]).await,
            Err(RepoError::Conflict {
                expected: Some(3),
                actual: None
            })
        );
    }

    // ---- Exercise 3 ----

    /// A repository that fails the first `conflicts` appends with a
    /// conflict, after sneaking in a concurrent write.
    struct RacyRepo {
        inner: InMemoryPlans,
        conflicts: AtomicU32,
    }

    impl PlanRepository for RacyRepo {
        async fn load(&self, plan_id: &str) -> Result<(Vec<PlanEvent>, Option<u64>), RepoError> {
            self.inner.load(plan_id).await
        }

        async fn append(
            &self,
            plan_id: &str,
            expected: Option<u64>,
            events: Vec<PlanEvent>,
        ) -> Result<u64, RepoError> {
            if self.conflicts.load(Ordering::SeqCst) > 0 {
                self.conflicts.fetch_sub(1, Ordering::SeqCst);
                // Another writer adds an exercise first.
                self.inner
                    .append(plan_id, expected, vec![added("sneaky")])
                    .await?;
            }
            self.inner.append(plan_id, expected, events).await
        }
    }

    #[tokio::test]
    async fn service_drafts_and_publishes() {
        let svc = PlanService::new(InMemoryPlans::default(), 3);
        assert_eq!(
            svc.handle("p1", DraftPlan { name: "A".into() }).await,
            Ok(0)
        );
        assert_eq!(
            svc.handle(
                "p1",
                AddPlannedExercise {
                    exercise_id: "squat".into()
                }
            )
            .await,
            Ok(1)
        );
        assert_eq!(svc.handle("p1", PublishPlan).await, Ok(2));
    }

    #[tokio::test]
    async fn service_returns_domain_errors() {
        let svc = PlanService::new(InMemoryPlans::default(), 3);
        assert_eq!(
            svc.handle("missing", PublishPlan).await,
            Err(ServiceError::Domain(PlanError::NotFound))
        );
        svc.handle("p1", DraftPlan { name: "A".into() })
            .await
            .unwrap();
        assert_eq!(
            svc.handle("p1", PublishPlan).await,
            Err(ServiceError::Domain(PlanError::EmptyPlan))
        );
    }

    #[tokio::test]
    async fn service_retries_on_conflict_with_fresh_state() {
        let inner = InMemoryPlans::default();
        inner
            .append("p1", None, vec![drafted(), added("bench")])
            .await
            .unwrap();
        let svc = PlanService::new(
            RacyRepo {
                inner: inner.clone(),
                conflicts: AtomicU32::new(1),
            },
            3,
        );
        // Attempt 1 conflicts: a concurrent writer added "sneaky" first.
        // Attempt 2 reloads at revision 2 and appends at revision 3.
        let cmd = AddPlannedExercise {
            exercise_id: "dips".into(),
        };
        assert_eq!(svc.handle("p1", cmd).await, Ok(3));
        let (events, _) = inner.load("p1").await.unwrap();
        assert_eq!(
            events,
            vec![drafted(), added("bench"), added("sneaky"), added("dips")]
        );
    }

    #[tokio::test]
    async fn service_gives_up_after_max_attempts() {
        let inner = InMemoryPlans::default();
        inner.append("p1", None, vec![drafted()]).await.unwrap();
        let svc = PlanService::new(
            RacyRepo {
                inner,
                conflicts: AtomicU32::new(10),
            },
            3,
        );
        assert_eq!(
            svc.handle(
                "p1",
                AddPlannedExercise {
                    exercise_id: "x".into()
                }
            )
            .await,
            Err(ServiceError::Conflict)
        );
    }

    // ---- Exercise 4 ----

    fn app() -> Router {
        plan_routes(Arc::new(PlanService::new(InMemoryPlans::default(), 3)))
    }

    fn post(uri: &str, json: Option<&str>) -> Request<Body> {
        let builder = Request::post(uri);
        match json {
            Some(j) => builder
                .header("content-type", "application/json")
                .body(Body::from(j.to_owned()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        }
    }

    async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Vec<u8>) {
        let resp = app.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, body.to_vec())
    }

    #[tokio::test]
    async fn http_happy_path() {
        let app = app();
        let (status, body) = send(&app, post("/plans/p1", Some(r#"{"name":"Legs"}"#))).await;
        assert_eq!(status, StatusCode::CREATED);
        let accepted: CommandAccepted = serde_json::from_slice(&body).unwrap();
        assert_eq!(accepted.revision, 0);

        let (status, _) = send(
            &app,
            post("/plans/p1/exercises", Some(r#"{"exercise_id":"squat"}"#)),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (status, body) = send(&app, post("/plans/p1/publish", None)).await;
        assert_eq!(status, StatusCode::OK);
        let accepted: CommandAccepted = serde_json::from_slice(&body).unwrap();
        assert_eq!(accepted.revision, 2);
    }

    #[tokio::test]
    async fn http_maps_errors_to_statuses() {
        let app = app();
        assert_eq!(
            send(&app, post("/plans/nope/publish", None)).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            send(&app, post("/plans/p1", Some(r#"{"name":"  "}"#)))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        send(&app, post("/plans/p1", Some(r#"{"name":"A"}"#))).await;
        assert_eq!(
            send(&app, post("/plans/p1", Some(r#"{"name":"A"}"#)))
                .await
                .0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            send(&app, post("/plans/p1/publish", None)).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            send(&app, post("/plans/p1/archive", None)).await.0,
            StatusCode::OK
        );
        assert_eq!(
            send(&app, post("/plans/p1/publish", None)).await.0,
            StatusCode::CONFLICT
        );
    }

    #[tokio::test]
    async fn http_repeated_archive_is_a_no_op() {
        let app = app();
        send(&app, post("/plans/p1", Some(r#"{"name":"A"}"#))).await;
        let (status, body) = send(&app, post("/plans/p1/archive", None)).await;
        assert_eq!(status, StatusCode::OK);
        let first: CommandAccepted = serde_json::from_slice(&body).unwrap();
        let (status, body) = send(&app, post("/plans/p1/archive", None)).await;
        assert_eq!(status, StatusCode::OK);
        let second: CommandAccepted = serde_json::from_slice(&body).unwrap();
        assert_eq!(first, second, "no new event, same revision");
    }

    #[tokio::test]
    async fn service_error_renders_problem_json() {
        let resp = ServiceError::Unavailable.into_response();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(
            resp.headers()["content-type"],
            crate::api_errors::PROBLEM_JSON
        );
    }
}
