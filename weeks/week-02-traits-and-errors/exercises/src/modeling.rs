//! Module 7: type-driven design. Newtypes, "parse, don't validate",
//! typestate, and `serde`.
//!
//! Lessons: `09-type-driven-design.md`, `10-serde-and-proptest.md`.
#![allow(unused_variables, dead_code)]

use std::fmt;
use std::marker::PhantomData;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::std_traits::{Reps, RepsOutOfRange};

// ---------------------------------------------------------------------------
// Exercise 7.1: Email
// ---------------------------------------------------------------------------

/// A syntactically valid, normalized email address.
///
/// The field is private. The only way to get an `Email` is `Email::parse`.
/// So every `Email` in the program is valid: no function needs to check
/// again.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EmailError {
    #[error("email must contain exactly one `@`")]
    AtSign,
    #[error("email has an empty local part")]
    EmptyLocal,
    #[error("email domain must contain a `.` that is not first or last")]
    BadDomain,
}

impl Email {
    /// Exercise 7.1: parse, don't validate.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Trim the input, then lowercase it. Then check, in this order:
    /// 1. exactly one `@` -> else `AtSign`
    /// 2. a non-empty part before `@` -> else `EmptyLocal`
    /// 3. the domain contains a `.` that is neither its first nor its last
    ///    character -> else `BadDomain`
    ///
    /// ```text
    /// Email::parse("  Ana@Example.COM ") -> Ok, as_str() == "ana@example.com"
    /// Email::parse("a@@b.c")             -> Err(AtSign)
    /// Email::parse("@b.c")               -> Err(EmptyLocal)
    /// Email::parse("a@localhost")        -> Err(BadDomain)
    /// ```
    pub fn parse(input: &str) -> Result<Self, EmailError> {
        todo!()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// ---------------------------------------------------------------------------
// Exercise 7.2: Load with validated deserialization
// ---------------------------------------------------------------------------

/// The weight on the bar, from 0 to 1000 kg, stored as whole grams.
///
/// This is the capstone's `Load` type in miniature. Events store integer
/// grams, never floating-point kilograms: integers have no rounding drift
/// and can be `Eq`, `Ord`, and `Hash`. Kilograms appear only at the edge
/// (user input and display).
///
/// Exercise 7.2 (part 3): add this attribute above the struct:
///
/// ```text
/// #[serde(try_from = "u32", into = "u32")]
/// ```
///
/// Then `serde` serializes a `Load` as a plain integer (`82500`) and runs
/// `TryFrom<u32>` on every deserialize. Invalid JSON can never produce an
/// invalid `Load`. The tests fail until you add it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Load {
    grams: u32,
}

/// Why a load was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum LoadError {
    #[error("load must be a finite number between 0 and 1000 kg, got {0}")]
    InvalidKg(f64),
    #[error("load must be at most 1000000 g, got {0}")]
    TooHeavy(u32),
}

impl Load {
    pub const MAX_GRAMS: u32 = 1_000_000;

    pub fn grams(self) -> u32 {
        self.grams
    }

    /// Exercise 7.2 (part 2): parse kilograms from untrusted input.
    ///
    /// Difficulty: ★★☆
    ///
    /// A CLI or a form gives you kilograms as `f64`. Reject NaN,
    /// infinities, negatives, and values above 1000 kg with
    /// `InvalidKg(kg)`. Round to the nearest gram.
    ///
    /// ```text
    /// Load::from_kg(82.5)     -> Ok, grams() == 82_500
    /// Load::from_kg(0.0004)   -> Ok, grams() == 0
    /// Load::from_kg(-1.0)     -> Err(InvalidKg(-1.0))
    /// Load::from_kg(f64::NAN) -> Err(InvalidKg(..))
    /// ```
    pub fn from_kg(kg: f64) -> Result<Self, LoadError> {
        todo!()
    }
}

/// Exercise 7.2 (part 1): the only way in from stored data.
///
/// Difficulty: ★☆☆
///
/// ```text
/// Load::try_from(82_500)    -> Ok
/// Load::try_from(1_000_001) -> Err(TooHeavy(1_000_001))
/// ```
impl TryFrom<u32> for Load {
    type Error = LoadError;

    fn try_from(grams: u32) -> Result<Self, Self::Error> {
        todo!()
    }
}

/// The way out: the raw gram count. `serde`'s `into = "u32"` uses it.
impl From<Load> for u32 {
    fn from(load: Load) -> u32 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 7.3: typestate
// ---------------------------------------------------------------------------

/// Typestate markers. They have no data and no runtime cost.
#[derive(Debug)]
pub struct Draft;
#[derive(Debug)]
pub struct Published;
#[derive(Debug)]
pub struct Archived;

/// A workout plan whose lifecycle state is part of its *type*.
///
/// `Plan<Draft>` has `add_exercise` and `publish`. Drafts and published
/// plans can be archived. Calling a method in the wrong state is a
/// compile error, not a runtime error:
///
/// ```compile_fail
/// use week02::modeling::Plan;
/// let mut plan = Plan::new("Push day");
/// plan.add_exercise("bench");
/// let mut published = plan.publish().unwrap();
/// published.add_exercise("dips"); // error[E0599]: no method named `add_exercise`
/// ```
///
/// An archived plan cannot be archived again:
///
/// ```compile_fail
/// use week02::modeling::Plan;
/// let archived = Plan::new("Old").archive();
/// archived.archive(); // error[E0599]: method exists, but its trait bounds were not satisfied
/// ```
#[derive(Debug)]
pub struct Plan<S> {
    name: String,
    exercises: Vec<String>,
    state: PhantomData<S>,
}

impl Plan<Draft> {
    /// Exercise 7.3 (part 1): start a draft.
    ///
    /// Difficulty: ★★☆
    pub fn new(name: impl Into<String>) -> Self {
        todo!()
    }

    pub fn add_exercise(&mut self, exercise: impl Into<String>) {
        todo!()
    }

    /// Exercise 7.3 (part 2): a state transition consumes `self`.
    ///
    /// A plan with no exercises cannot be published. On failure, give the
    /// draft back to the caller in `Err` so nothing is lost.
    pub fn publish(self) -> Result<Plan<Published>, Plan<Draft>> {
        todo!()
    }
}

/// The states a plan may be archived from. The capstone allows archiving
/// a `Draft` or a `Published` plan, so both markers implement it.
///
/// A trait bound on the state parameter lets one method serve several
/// states, without copying it into each `impl` block.
pub trait CanArchive {}

impl CanArchive for Draft {}
impl CanArchive for Published {}

impl<S: CanArchive> Plan<S> {
    /// Exercise 7.3 (part 3): archive a draft or a published plan.
    pub fn archive(self) -> Plan<Archived> {
        todo!()
    }
}

impl<S> Plan<S> {
    /// Available in every state.
    pub fn name(&self) -> &str {
        todo!()
    }

    pub fn exercises(&self) -> &[String] {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 7.4: validate at the boundary, collect every error
// ---------------------------------------------------------------------------

/// Untrusted input, for example from a form or a JSON request.
#[derive(Debug, Clone, PartialEq)]
pub struct RawSet {
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: i64,
    pub rpe: Option<f64>,
}

/// Rate of perceived exertion: 1.0 to 10.0 in steps of 0.5.
/// Stored as half-points (2..=20) so it can be `Eq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rpe(u8);

impl Rpe {
    pub fn value(self) -> f64 {
        f64::from(self.0) / 2.0
    }
}

/// Trusted, validated data. Every field is already the right type.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidSet {
    pub exercise: String,
    pub load: Load,
    pub reps: Reps,
    pub rpe: Option<Rpe>,
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum FieldError {
    #[error("exercise name is empty")]
    EmptyExercise,
    #[error(transparent)]
    Load(#[from] LoadError),
    #[error(transparent)]
    Reps(#[from] RepsOutOfRange),
    #[error("rpe must be 1.0 to 10.0 in steps of 0.5, got {0}")]
    Rpe(f64),
}

/// Exercise 7.4: collect all field errors, not just the first.
///
/// Difficulty: ★★★ (Stretch)
///
/// Check every field. Trim the exercise name. If anything is wrong,
/// return *all* the errors, in field order: exercise, load, reps, rpe.
/// A form can then show every problem at once.
///
/// Reuse `Load::from_kg` and `Reps::try_from` (from module 2). The
/// `#[from]` attributes let you write `FieldError::from(e)` or `e.into()`.
///
/// ```text
/// validate_set(&RawSet { exercise: " ".into(), weight_kg: -1.0, reps: 0, rpe: Some(10.5) })
///     == Err(vec![EmptyExercise, Load(..), Reps(..), Rpe(10.5)])
/// ```
pub fn validate_set(raw: &RawSet) -> Result<ValidSet, Vec<FieldError>> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 7.5: serde for events
// ---------------------------------------------------------------------------

/// Events of a workout session.
///
/// Exercise 7.5 (part 2): add `serde` attributes so the JSON looks like
/// this (the tests are the spec):
///
/// ```text
/// {"type":"SessionStarted","data":{"session_id":"s-1"}}
/// {"type":"SessionStarted","data":{"session_id":"s-1","plan_id":"p-9"}}
/// {"type":"SetLogged","data":{"exercise_id":"squat","set_number":1,"load_grams":100000,"reps":5}}
/// {"type":"SessionCompleted"}
/// ```
///
/// The capstone's events also carry their aggregate id in every payload
/// (see `capstone/docs/event-catalog.md`). This exercise leaves it out of
/// `SetLogged` and `SessionCompleted` to keep the JSON short.
///
/// You need two attributes on the enum and one on `plan_id`:
/// - adjacent tagging: `tag = "type", content = "data"`
/// - `plan_id`: omit when `None` on write, and default to `None` when
///   missing on read (old events written before the field existed).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SessionEvent {
    SessionStarted {
        session_id: String,
        plan_id: Option<String>,
    },
    SetLogged {
        exercise_id: String,
        set_number: u32,
        load_grams: Load,
        reps: u32,
    },
    SessionCompleted,
}

impl SessionEvent {
    /// Exercise 7.5 (part 1): stable event type names.
    ///
    /// Difficulty: ★★☆
    ///
    /// Return the variant name as a `&'static str`. It must equal the
    /// `"type"` field in the JSON. These names are stored forever in the
    /// event store, so they never change, even if you rename the variant.
    pub fn event_type(&self) -> &'static str {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn ex7_1_email_normalizes() {
        let e = Email::parse("  Ana@Example.COM ").unwrap();
        assert_eq!(e.as_str(), "ana@example.com");
        assert_eq!(e.to_string(), "ana@example.com");
    }

    #[test]
    fn ex7_1_email_errors() {
        assert_eq!(Email::parse("a@@b.c"), Err(EmailError::AtSign));
        assert_eq!(Email::parse("no-at.com"), Err(EmailError::AtSign));
        assert_eq!(Email::parse("@b.c"), Err(EmailError::EmptyLocal));
        assert_eq!(Email::parse("a@localhost"), Err(EmailError::BadDomain));
        assert_eq!(Email::parse("a@.com"), Err(EmailError::BadDomain));
        assert_eq!(Email::parse("a@com."), Err(EmailError::BadDomain));
        assert!(Email::parse("a@b.co").is_ok());
    }

    #[test]
    fn ex7_2_from_kg() {
        assert_eq!(Load::from_kg(82.5).map(Load::grams), Ok(82_500));
        assert_eq!(Load::from_kg(0.0004).map(Load::grams), Ok(0));
        assert_eq!(Load::from_kg(0.0006).map(Load::grams), Ok(1));
        assert_eq!(Load::from_kg(1000.0).map(Load::grams), Ok(1_000_000));
        assert_eq!(Load::from_kg(-1.0), Err(LoadError::InvalidKg(-1.0)));
        assert_eq!(Load::from_kg(1000.001), Err(LoadError::InvalidKg(1000.001)));
        assert!(matches!(
            Load::from_kg(f64::NAN),
            Err(LoadError::InvalidKg(_))
        ));
        assert_eq!(
            Load::from_kg(f64::INFINITY),
            Err(LoadError::InvalidKg(f64::INFINITY))
        );
    }

    #[test]
    fn ex7_2_try_from_grams() {
        assert_eq!(Load::try_from(0).map(Load::grams), Ok(0));
        assert_eq!(
            Load::try_from(Load::MAX_GRAMS).map(Load::grams),
            Ok(1_000_000)
        );
        assert_eq!(
            Load::try_from(1_000_001),
            Err(LoadError::TooHeavy(1_000_001))
        );
        let raw: u32 = Load::try_from(82_500).unwrap().into();
        assert_eq!(raw, 82_500);
    }

    #[test]
    fn ex7_2_serde_as_integer_grams() {
        let load = Load::from_kg(82.5).unwrap();
        assert_eq!(serde_json::to_string(&load).unwrap(), "82500");
        let back: Load = serde_json::from_str("82500").unwrap();
        assert_eq!(back, load);
    }

    #[test]
    fn ex7_2_serde_rejects_invalid() {
        assert!(serde_json::from_str::<Load>("1000001").is_err());
        assert!(serde_json::from_str::<Load>("-5").is_err());
        assert!(serde_json::from_str::<Load>("82.5").is_err());
        assert!(serde_json::from_str::<Load>(r#"{"grams":5}"#).is_err());
    }

    proptest! {
        #[test]
        fn ex7_2_load_round_trips(grams in 0u32..=Load::MAX_GRAMS) {
            let load = Load::try_from(grams).unwrap();
            let json = serde_json::to_string(&load).unwrap();
            prop_assert_eq!(&json, &grams.to_string());
            let back: Load = serde_json::from_str(&json).unwrap();
            prop_assert_eq!(back, load);
            // Kilograms at the edge convert back to the same grams.
            prop_assert_eq!(Load::from_kg(f64::from(grams) / 1000.0), Ok(load));
        }
    }

    #[test]
    fn ex7_3_publish_and_archive() {
        let mut plan = Plan::new("Push day");
        plan.add_exercise("bench");
        plan.add_exercise(String::from("dips"));
        let published = plan.publish().expect("has exercises");
        assert_eq!(published.name(), "Push day");
        let archived = published.archive();
        assert_eq!(archived.exercises(), ["bench", "dips"]);
    }

    #[test]
    fn ex7_3_draft_can_be_archived() {
        let mut draft = Plan::new("Abandoned idea");
        draft.add_exercise("curl");
        let archived = draft.archive();
        assert_eq!(archived.name(), "Abandoned idea");
        assert_eq!(archived.exercises(), ["curl"]);
    }

    #[test]
    fn ex7_3_empty_plan_cannot_publish() {
        let draft = Plan::new("Empty");
        let mut draft = draft.publish().expect_err("no exercises");
        assert_eq!(draft.name(), "Empty");
        draft.add_exercise("squat");
        assert!(draft.publish().is_ok());
    }

    fn raw(exercise: &str, weight_kg: f64, reps: i64, rpe: Option<f64>) -> RawSet {
        RawSet {
            exercise: exercise.into(),
            weight_kg,
            reps,
            rpe,
        }
    }

    #[test]
    fn ex7_4_valid_set() {
        let set = validate_set(&raw(" squat ", 100.0, 5, Some(8.5))).unwrap();
        assert_eq!(set.exercise, "squat");
        assert_eq!(set.load.grams(), 100_000);
        assert_eq!(set.reps.get(), 5);
        assert_eq!(set.rpe.map(Rpe::value), Some(8.5));
        assert_eq!(validate_set(&raw("row", 0.0, 1, None)).unwrap().rpe, None);
    }

    #[test]
    fn ex7_4_collects_all_errors_in_order() {
        let errors = validate_set(&raw(" ", -1.0, 0, Some(10.5))).unwrap_err();
        assert_eq!(
            errors,
            vec![
                FieldError::EmptyExercise,
                FieldError::Load(LoadError::InvalidKg(-1.0)),
                FieldError::Reps(RepsOutOfRange(0)),
                FieldError::Rpe(10.5),
            ]
        );
    }

    #[test]
    fn ex7_4_rpe_steps() {
        assert!(validate_set(&raw("a", 1.0, 1, Some(1.0))).is_ok());
        assert!(validate_set(&raw("a", 1.0, 1, Some(10.0))).is_ok());
        assert_eq!(
            validate_set(&raw("a", 1.0, 1, Some(7.3))).unwrap_err(),
            vec![FieldError::Rpe(7.3)]
        );
        assert_eq!(
            validate_set(&raw("a", 1.0, 1, Some(0.5))).unwrap_err(),
            vec![FieldError::Rpe(0.5)]
        );
    }

    fn logged(set_number: u32) -> SessionEvent {
        SessionEvent::SetLogged {
            exercise_id: "squat".into(),
            set_number,
            load_grams: Load::try_from(100_000).unwrap(),
            reps: 5,
        }
    }

    #[test]
    fn ex7_5_event_type_names() {
        let started = SessionEvent::SessionStarted {
            session_id: "s-1".into(),
            plan_id: None,
        };
        assert_eq!(started.event_type(), "SessionStarted");
        assert_eq!(logged(1).event_type(), "SetLogged");
        assert_eq!(
            SessionEvent::SessionCompleted.event_type(),
            "SessionCompleted"
        );
    }

    #[test]
    fn ex7_5_json_shape() {
        let started = SessionEvent::SessionStarted {
            session_id: "s-1".into(),
            plan_id: None,
        };
        assert_eq!(
            serde_json::to_value(&started).unwrap(),
            json!({"type": "SessionStarted", "data": {"session_id": "s-1"}})
        );
        assert_eq!(
            serde_json::to_value(logged(1)).unwrap(),
            json!({"type": "SetLogged", "data": {
                "exercise_id": "squat", "set_number": 1, "load_grams": 100_000, "reps": 5
            }})
        );
        assert_eq!(
            serde_json::to_value(SessionEvent::SessionCompleted).unwrap(),
            json!({"type": "SessionCompleted"})
        );
    }

    #[test]
    fn ex7_5_reads_old_events_without_plan_id() {
        let old = r#"{"type":"SessionStarted","data":{"session_id":"s-1"}}"#;
        let event: SessionEvent = serde_json::from_str(old).unwrap();
        assert_eq!(
            event,
            SessionEvent::SessionStarted {
                session_id: "s-1".into(),
                plan_id: None
            }
        );
    }

    #[test]
    fn ex7_5_rejects_unknown_type_and_bad_load() {
        assert!(serde_json::from_str::<SessionEvent>(r#"{"type":"Nope"}"#).is_err());
        let bad = r#"{"type":"SetLogged","data":{"exercise_id":"x","set_number":1,"load_grams":2000000,"reps":5}}"#;
        assert!(serde_json::from_str::<SessionEvent>(bad).is_err());
    }

    fn any_event() -> impl Strategy<Value = SessionEvent> {
        prop_oneof![
            ("[a-z0-9-]{1,12}", proptest::option::of("[a-z0-9-]{1,12}")).prop_map(
                |(session_id, plan_id)| SessionEvent::SessionStarted {
                    session_id,
                    plan_id
                }
            ),
            ("[a-z]{1,10}", 1u32..50, 0u32..=Load::MAX_GRAMS, 1u32..=100).prop_map(
                |(exercise_id, set_number, grams, reps)| {
                    SessionEvent::SetLogged {
                        exercise_id,
                        set_number,
                        load_grams: Load::try_from(grams).unwrap(),
                        reps,
                    }
                }
            ),
            Just(SessionEvent::SessionCompleted),
        ]
    }

    proptest! {
        #[test]
        fn ex7_5_every_event_round_trips(event in any_event()) {
            let json = serde_json::to_value(&event).unwrap();
            prop_assert_eq!(json["type"].as_str(), Some(event.event_type()));
            let back: SessionEvent = serde_json::from_value(json).unwrap();
            prop_assert_eq!(back, event);
        }
    }
}
