//! Event schema versioning, upcasting, and snapshots.
//! Lesson: `lessons/11-event-versioning-and-snapshots.md`.
//!
//! The scenario mirrors capstone milestone M6. Version 1 of `SetLogged` has
//! no `kind`. Version 2 adds `kind` (`warmup`, `working`, `drop`, `failure`).
//! Every v1 event was a working set, so the upcaster adds `"kind": "working"`.
//! Old events stay in the store forever, so the reader must upcast them.
//!
//! The types are trimmed copies of Liftlog's: ids are plain strings and the
//! timestamp is left out, so the crate needs no `uuid` or `chrono`. Load is
//! integer grams, as in the capstone.

#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::HashMap;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// What kind of set the athlete performed. New in `SetLogged` v2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SetKind {
    Warmup,
    Working,
    Drop,
    Failure,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KindError {
    #[error("unknown set kind `{0}`")]
    Unknown(String),
}

impl FromStr for SetKind {
    type Err = KindError;

    /// Exercise E1 — parse the wire name of a set kind.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Accept exactly the four JSON names: `"warmup"`, `"working"`, `"drop"`,
    /// `"failure"`. Anything else, including `"Warmup"` and `""`, is
    /// `KindError::Unknown` carrying the input. The CLI uses this for `--kind`.
    fn from_str(s: &str) -> Result<SetKind, KindError> {
        todo!("E1")
    }
}

impl SetKind {
    /// Exercise E1 (continued).
    ///
    /// Personal records ignore warm-up sets. Every other kind counts.
    pub fn counts_for_records(self) -> bool {
        todo!("E1")
    }
}

/// `SetLogged`, schema version 1 (as stored by milestones M1–M5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetLoggedV1 {
    pub session_id: String,
    pub set_id: String,
    pub exercise_id: String,
    pub set_number: u16,
    pub reps: u16,
    pub load_grams: u32,
    pub rpe: Option<u8>,
}

/// `SetLogged`, schema version 2 (current). The domain only ever sees this.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetLoggedV2 {
    pub session_id: String,
    pub set_id: String,
    pub exercise_id: String,
    pub set_number: u16,
    pub reps: u16,
    pub load_grams: u32,
    pub rpe: Option<u8>,
    pub kind: SetKind,
}

#[derive(Debug, Error)]
pub enum UpcastError {
    #[error("schema version {found} is newer than this reader understands (latest {latest})")]
    FromTheFuture { found: u32, latest: u32 },
    #[error("no upcaster registered from schema version {0}")]
    MissingStep(u32),
    #[error("missing, unexpected, or invalid field `{0}`")]
    Field(&'static str),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Exercise E2 — typed upcast from v1 to v2.
///
/// Difficulty: ★☆☆
///
/// Every v1 set was a working set. Keep every other field. This step cannot
/// fail, so it returns `SetLoggedV2`, not a `Result`.
pub fn upcast_v1(v1: SetLoggedV1) -> SetLoggedV2 {
    todo!("E2")
}

/// Exercise E3 — JSON-level upcast from v1 to v2.
///
/// Difficulty: ★★☆
///
/// Real upcasters often work on the raw JSON, before any typed struct exists.
/// Then the code never needs to keep old structs around forever.
///
/// ```text
/// {"session_id":"s","set_id":"x","exercise_id":"e","set_number":1,
///  "reps":5,"load_grams":100000,"rpe":8}
///   ->
/// {"session_id":"s","set_id":"x","exercise_id":"e","set_number":1,
///  "reps":5,"load_grams":100000,"rpe":8,"kind":"working"}
/// ```
///
/// Errors:
/// - `UpcastError::Field("<root>")` if `data` is not a JSON object.
/// - `UpcastError::Field("kind")` if a v1 payload already has `kind`. A v1
///   event must not have it. Do not overwrite data you do not understand.
///
/// Leave every other field untouched, including unknown ones (forward
/// compatibility). Do not validate `load_grams` here: that is not this
/// step's job.
pub fn upcast_set_logged_v1_json(data: Value) -> Result<Value, UpcastError> {
    todo!("E3")
}

/// One upcasting step: takes JSON at version `n`, returns JSON at version `n + 1`.
pub type UpcastStep = fn(Value) -> Result<Value, UpcastError>;

/// Exercise E4 — a chain of upcasters for one event type.
///
/// Difficulty: ★★★
///
/// `register(n, step)` registers the step from version `n` to `n + 1`.
/// `upcast(version, data)` applies steps until it reaches `latest`.
///
/// - `version == latest`: return `data` unchanged.
/// - `version > latest`: `FromTheFuture` (an old reader met a new writer;
///   this happens during a rolling deploy — fail loudly, do not guess).
/// - A missing step: `MissingStep(n)`.
/// - Treat version 0 as version 1 (some writers omit the version).
pub struct UpcasterChain {
    latest: u32,
    steps: HashMap<u32, UpcastStep>,
}

impl UpcasterChain {
    pub fn new(latest: u32) -> UpcasterChain {
        todo!("E4")
    }

    pub fn register(mut self, from_version: u32, step: UpcastStep) -> UpcasterChain {
        todo!("E4")
    }

    pub fn latest(&self) -> u32 {
        self.latest
    }

    pub fn upcast(&self, version: u32, data: Value) -> Result<Value, UpcastError> {
        todo!("E4")
    }
}

/// Exercise E5 — decode a stored `SetLogged` of any known version.
///
/// Difficulty: ★★☆
///
/// The schema version lives in the event metadata, next to the correlation
/// ids: `{"schema_version": 2, "$correlationId": "..."}`. Treat a missing
/// `schema_version` as version 1. A value that is not a number, or does not
/// fit in `u32`, is `UpcastError::Field("schema_version")`.
///
/// Build an `UpcasterChain` with latest = 2 and the v1 step from E3, upcast,
/// then deserialize into `SetLoggedV2` with `serde_json::from_value`.
pub fn decode_set_logged(metadata: &Value, data: Value) -> Result<SetLoggedV2, UpcastError> {
    todo!("E5")
}

/// Events of a `WorkoutSession`, simplified for this exercise.
#[derive(Debug, Clone, PartialEq)]
pub enum SessionEvent {
    SessionStarted,
    SetLogged(SetLoggedV2),
    SessionCompleted,
}

/// Session state. Snapshots store this struct, so it has its own schema version.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionState {
    pub started: bool,
    pub sets_logged: u32,
    /// Sets that count for records (every kind except warm-up).
    pub record_sets: u32,
    /// Σ reps × load_grams over every set, warm-ups included.
    pub volume_grams: u64,
    pub completed: bool,
}

/// Bump this whenever `SessionState` or `evolve` changes meaning.
/// Old snapshots then become invalid and are ignored.
/// Version 2 added `record_sets` when `SetLogged` v2 introduced `kind`.
pub const SESSION_STATE_SCHEMA: u32 = 2;

/// Provided: the pure fold step.
pub fn evolve(mut state: SessionState, event: &SessionEvent) -> SessionState {
    match event {
        SessionEvent::SessionStarted => state.started = true,
        SessionEvent::SetLogged(set) => {
            state.sets_logged += 1;
            if set.kind != SetKind::Warmup {
                state.record_sets += 1;
            }
            state.volume_grams += u64::from(set.reps) * u64::from(set.load_grams);
        }
        SessionEvent::SessionCompleted => state.completed = true,
    }
    state
}

/// A stored snapshot: the state after applying every event up to and
/// including `revision`. In Liftlog it lives in `session_snapshot-<uuid>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub revision: u64,
    pub state: SessionState,
}

/// Exercise E6 — rehydrate from an optional snapshot plus events.
///
/// Difficulty: ★★☆
///
/// `events` holds `(stream_revision, event)` pairs in order. It may start
/// before the snapshot (the caller read the whole stream) or after it.
///
/// - Use the snapshot only if `schema_version == SESSION_STATE_SCHEMA`.
///   Otherwise start from `SessionState::default()` and replay everything.
/// - Skip events whose revision is `<=` the snapshot revision.
/// - Return the state and the last revision it reflects (`None` for an empty
///   stream with no snapshot). The caller uses it as the expected revision for
///   the next append.
///
/// Property: for any valid snapshot, the result equals a full replay.
pub fn rehydrate(
    snapshot: Option<&Snapshot>,
    events: &[(u64, SessionEvent)],
) -> (SessionState, Option<u64>) {
    todo!("E6")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v1_json() -> Value {
        json!({
            "session_id": "s-1",
            "set_id": "x-1",
            "exercise_id": "e-1",
            "set_number": 1,
            "reps": 5,
            "load_grams": 100_000,
            "rpe": 8
        })
    }

    fn set(n: u16, reps: u16, load_grams: u32, kind: SetKind) -> SessionEvent {
        SessionEvent::SetLogged(SetLoggedV2 {
            session_id: "s-1".into(),
            set_id: format!("x-{n}"),
            exercise_id: "e-1".into(),
            set_number: n,
            reps,
            load_grams,
            rpe: None,
            kind,
        })
    }

    fn stream() -> Vec<(u64, SessionEvent)> {
        vec![
            (0, SessionEvent::SessionStarted),
            (1, set(1, 5, 60_000, SetKind::Warmup)),
            (2, set(2, 5, 100_000, SetKind::Working)),
            (3, set(3, 5, 100_000, SetKind::Working)),
            (4, set(4, 3, 110_000, SetKind::Failure)),
            (5, SessionEvent::SessionCompleted),
        ]
    }

    #[test]
    fn e1_parse_kind() {
        assert_eq!("warmup".parse::<SetKind>(), Ok(SetKind::Warmup));
        assert_eq!("working".parse::<SetKind>(), Ok(SetKind::Working));
        assert_eq!("drop".parse::<SetKind>(), Ok(SetKind::Drop));
        assert_eq!("failure".parse::<SetKind>(), Ok(SetKind::Failure));
        assert_eq!(
            "Warmup".parse::<SetKind>(),
            Err(KindError::Unknown("Warmup".into()))
        );
        assert_eq!(
            "".parse::<SetKind>(),
            Err(KindError::Unknown(String::new()))
        );
    }

    #[test]
    fn e1_parse_agrees_with_serde() {
        for kind in [
            SetKind::Warmup,
            SetKind::Working,
            SetKind::Drop,
            SetKind::Failure,
        ] {
            let Value::String(name) = serde_json::to_value(kind).unwrap() else {
                panic!("SetKind must serialize as a string");
            };
            assert_eq!(name.parse::<SetKind>(), Ok(kind));
        }
    }

    #[test]
    fn e1_counts_for_records() {
        assert!(!SetKind::Warmup.counts_for_records());
        assert!(SetKind::Working.counts_for_records());
        assert!(SetKind::Drop.counts_for_records());
        assert!(SetKind::Failure.counts_for_records());
    }

    #[test]
    fn e2_typed_upcast() {
        let v1: SetLoggedV1 = serde_json::from_value(v1_json()).unwrap();
        let v2 = upcast_v1(v1.clone());
        assert_eq!(v2.kind, SetKind::Working);
        assert_eq!(v2.session_id, v1.session_id);
        assert_eq!(v2.set_id, v1.set_id);
        assert_eq!(v2.exercise_id, v1.exercise_id);
        assert_eq!(v2.set_number, v1.set_number);
        assert_eq!(v2.reps, v1.reps);
        assert_eq!(v2.load_grams, v1.load_grams);
        assert_eq!(v2.rpe, v1.rpe);
    }

    #[test]
    fn e3_json_upcast() {
        let mut input = v1_json();
        input["future_field"] = json!(true);
        let out = upcast_set_logged_v1_json(input).unwrap();
        assert_eq!(out["kind"], json!("working"));
        assert_eq!(out["load_grams"], json!(100_000));
        assert_eq!(out["future_field"], json!(true));
        let typed: SetLoggedV2 = serde_json::from_value(out).unwrap();
        let expected = upcast_v1(serde_json::from_value(v1_json()).unwrap());
        assert_eq!(typed, expected);
    }

    #[test]
    fn e3_json_upcast_errors() {
        let mut has_kind = v1_json();
        has_kind["kind"] = json!("warmup");
        assert!(matches!(
            upcast_set_logged_v1_json(has_kind),
            Err(UpcastError::Field("kind"))
        ));
        assert!(matches!(
            upcast_set_logged_v1_json(json!([1, 2])),
            Err(UpcastError::Field("<root>"))
        ));
    }

    #[test]
    fn e3_does_not_validate_other_fields() {
        let out = upcast_set_logged_v1_json(json!({"reps": 5})).unwrap();
        assert_eq!(out, json!({"reps": 5, "kind": "working"}));
    }

    fn add_tempo(mut v: Value) -> Result<Value, UpcastError> {
        v.as_object_mut()
            .ok_or(UpcastError::Field("<root>"))?
            .insert("tempo".into(), Value::Null);
        Ok(v)
    }

    #[test]
    fn e4_chain_applies_steps_in_order() {
        let chain = UpcasterChain::new(3)
            .register(1, upcast_set_logged_v1_json)
            .register(2, add_tempo);
        assert_eq!(chain.latest(), 3);
        let out = chain.upcast(1, v1_json()).unwrap();
        assert_eq!(out["kind"], json!("working"));
        assert_eq!(out["tempo"], Value::Null);
        let from_v2 = chain.upcast(2, json!({"kind": "drop"})).unwrap();
        assert_eq!(from_v2, json!({"kind": "drop", "tempo": null}));
        let unchanged = chain.upcast(3, json!({"x": 1})).unwrap();
        assert_eq!(unchanged, json!({"x": 1}));
    }

    #[test]
    fn e4_chain_errors() {
        let chain = UpcasterChain::new(3).register(1, upcast_set_logged_v1_json);
        assert!(matches!(
            chain.upcast(2, json!({})),
            Err(UpcastError::MissingStep(2))
        ));
        assert!(matches!(
            chain.upcast(4, json!({})),
            Err(UpcastError::FromTheFuture {
                found: 4,
                latest: 3
            })
        ));
    }

    #[test]
    fn e4_version_zero_means_one() {
        let chain = UpcasterChain::new(2).register(1, upcast_set_logged_v1_json);
        let out = chain.upcast(0, v1_json()).unwrap();
        assert_eq!(out["kind"], json!("working"));
    }

    #[test]
    fn e5_decode_any_version() {
        let from_v1 = decode_set_logged(&json!({}), v1_json()).unwrap();
        assert_eq!(from_v1.kind, SetKind::Working);
        let explicit_v1 = decode_set_logged(&json!({"schema_version": 1}), v1_json()).unwrap();
        assert_eq!(explicit_v1, from_v1);

        let mut v2_data = serde_json::to_value(&from_v1).unwrap();
        v2_data["kind"] = json!("warmup");
        let from_v2 = decode_set_logged(&json!({"schema_version": 2}), v2_data).unwrap();
        assert_eq!(from_v2.kind, SetKind::Warmup);
        assert_eq!(from_v2.load_grams, from_v1.load_grams);
    }

    #[test]
    fn e5_decode_errors() {
        let future = decode_set_logged(&json!({"schema_version": 9}), json!({}));
        assert!(matches!(
            future,
            Err(UpcastError::FromTheFuture {
                found: 9,
                latest: 2
            })
        ));
        let not_a_number = decode_set_logged(&json!({"schema_version": "2"}), v1_json());
        assert!(matches!(
            not_a_number,
            Err(UpcastError::Field("schema_version"))
        ));
        let too_big = decode_set_logged(&json!({"schema_version": u64::MAX}), v1_json());
        assert!(matches!(too_big, Err(UpcastError::Field("schema_version"))));
        let bad_v2 = decode_set_logged(&json!({"schema_version": 2}), v1_json());
        assert!(matches!(bad_v2, Err(UpcastError::Json(_))));
    }

    #[test]
    fn e6_full_replay() {
        let (state, revision) = rehydrate(None, &stream());
        assert_eq!(revision, Some(5));
        assert_eq!(state.sets_logged, 4);
        assert_eq!(state.record_sets, 3);
        assert_eq!(state.volume_grams, 1_630_000);
        assert!(state.completed);
        assert_eq!(rehydrate(None, &[]), (SessionState::default(), None));
    }

    #[test]
    fn e6_snapshot_with_no_new_events() {
        let (state, revision) = rehydrate(None, &stream());
        let snapshot = Snapshot {
            schema_version: SESSION_STATE_SCHEMA,
            revision: revision.unwrap(),
            state: state.clone(),
        };
        assert_eq!(rehydrate(Some(&snapshot), &[]), (state, Some(5)));
    }

    #[test]
    fn e6_snapshot_equals_full_replay() {
        let events = stream();
        let full = rehydrate(None, &events);
        for at in 0..events.len() {
            let (state, revision) = rehydrate(None, &events[..=at]);
            let snapshot = Snapshot {
                schema_version: SESSION_STATE_SCHEMA,
                revision: revision.unwrap(),
                state,
            };
            assert_eq!(
                rehydrate(Some(&snapshot), &events),
                full,
                "whole stream, snapshot at {at}"
            );
            assert_eq!(
                rehydrate(Some(&snapshot), &events[at + 1..]),
                full,
                "tail only, snapshot at {at}"
            );
        }
    }

    #[test]
    fn e6_stale_snapshot_is_ignored() {
        let bogus = Snapshot {
            schema_version: SESSION_STATE_SCHEMA - 1,
            revision: 5,
            state: SessionState {
                sets_logged: 999,
                ..SessionState::default()
            },
        };
        let (state, revision) = rehydrate(Some(&bogus), &stream());
        assert_eq!(state.sets_logged, 4);
        assert_eq!(revision, Some(5));
    }
}
