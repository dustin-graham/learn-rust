//! API design: validated newtypes, builders, typestate, and collection traits.
//!
//! Lesson: `07-api-design-and-builders.md`.
#![allow(dead_code, unused_variables, unused_mut)]

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Exercise 3.16: a validated newtype with the conversions callers expect
// ---------------------------------------------------------------------------

/// Why a string is not a valid [`Email`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailError {
    Empty,
    MissingAt,
    MultipleAt,
    EmptyLocalPart,
    InvalidDomain,
}

impl fmt::Display for EmailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            EmailError::Empty => "email is empty",
            EmailError::MissingAt => "email has no '@'",
            EmailError::MultipleAt => "email has more than one '@'",
            EmailError::EmptyLocalPart => "email has nothing before '@'",
            EmailError::InvalidDomain => "email domain is invalid",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for EmailError {}

/// Exercise 3.16 — An email address that is valid by construction.
///
/// Parsing rules, checked in this order on the trimmed input:
/// 1. Empty → `Empty`.
/// 2. No `'@'` → `MissingAt`. More than one → `MultipleAt`.
/// 3. Nothing before `'@'` → `EmptyLocalPart`.
/// 4. Domain is empty, has no `'.'`, or starts or ends with `'.'` → `InvalidDomain`.
///
/// Store the address in lowercase.
///
/// Implement: `TryFrom<&str>`, `FromStr` (delegate to `TryFrom`), `as_str`,
/// `Display`, and `AsRef<str>`. These follow the API Guidelines (C-CONV,
/// C-COMMON-TRAITS): callers can use `?`, `.parse()`, `format!`, and any
/// function that takes `impl AsRef<str>`.
///
/// Difficulty: ★☆☆
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Email(String);

impl TryFrom<&str> for Email {
    type Error = EmailError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        todo!()
    }
}

impl FromStr for Email {
    type Err = EmailError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

impl Email {
    /// The address as a string slice.
    pub fn as_str(&self) -> &str {
        todo!()
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.17: a consuming builder with validation in `build`
// ---------------------------------------------------------------------------

/// HTTP method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    #[default]
    Get,
    Post,
    Put,
    Delete,
}

/// A validated request. Fields are private; read them through getters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    method: Method,
    url: String,
    headers: Vec<(String, String)>,
    timeout: Duration,
    body: Option<String>,
}

/// Why [`RequestBuilder::build`] failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// The URL does not start with `http://` or `https://`. Holds the URL.
    InvalidUrl(String),
    /// Only `Post` and `Put` may have a body. Holds the method used.
    BodyNotAllowed(Method),
    /// A zero timeout would fail every request.
    ZeroTimeout,
}

/// Exercise 3.17 — Builds a [`Request`].
///
/// Defaults: method `Get`, no headers, timeout 30 seconds, no body.
///
/// Every setter takes `self` and returns `Self`, so calls chain:
///
/// ```text
/// let req = Request::builder("https://api.liftlog.dev/plans")
///     .method(Method::Post)
///     .header("Content-Type", "application/json")
///     .body("{}")
///     .build()?;
/// ```
///
/// `build` validates (see [`BuildError`]). Check the URL first, then the
/// body rule, then the timeout. `header` appends; it never replaces.
///
/// The builder derives `Clone`, so callers can keep a "base" builder and
/// derive many requests from it.
///
/// Difficulty: ★★☆
#[derive(Debug, Clone)]
#[must_use = "a builder does nothing until you call `build`"]
pub struct RequestBuilder {
    method: Method,
    url: String,
    headers: Vec<(String, String)>,
    timeout: Duration,
    body: Option<String>,
}

impl Request {
    /// Starts a builder for `url` with the defaults above.
    pub fn builder(url: impl Into<String>) -> RequestBuilder {
        todo!()
    }

    /// Getter (given).
    pub fn method(&self) -> Method {
        self.method
    }

    /// Getter (given).
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Getter (given).
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Getter (given).
    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }

    /// All headers in insertion order (given).
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// First header with this name, compared case-insensitively (given).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

impl RequestBuilder {
    pub fn method(mut self, method: Method) -> Self {
        todo!()
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        todo!()
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        todo!()
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        todo!()
    }

    pub fn build(self) -> Result<Request, BuildError> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.18: a typestate builder
// ---------------------------------------------------------------------------

/// Typestate marker: no athlete set yet.
#[derive(Debug)]
pub struct NoAthlete;

/// Typestate marker: athlete set.
#[derive(Debug)]
pub struct HasAthlete(String);

/// A finished workout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workout {
    pub athlete: String,
    /// `(exercise name, sets)` in the order they were added.
    pub exercises: Vec<(String, u32)>,
}

/// Exercise 3.18 — A builder where `build` exists only after `athlete`.
///
/// The type parameter `A` records whether an athlete is set. The compiler
/// rejects `build()` on `WorkoutBuilder<NoAthlete>`. No runtime check needed.
///
/// ```compile_fail
/// use week03::api_design::WorkoutBuilder;
/// // error[E0599]: no method named `build` found for struct `WorkoutBuilder<NoAthlete>`
/// let w = WorkoutBuilder::new().exercise("Squat", 5).build();
/// ```
///
/// Difficulty: ★★☆
#[derive(Debug)]
pub struct WorkoutBuilder<A> {
    athlete: A,
    exercises: Vec<(String, u32)>,
}

impl WorkoutBuilder<NoAthlete> {
    /// Starts a builder with no athlete and no exercises.
    pub fn new() -> Self {
        todo!()
    }

    /// Sets the athlete. Moves the exercises into a builder of the new type.
    pub fn athlete(self, name: &str) -> WorkoutBuilder<HasAthlete> {
        todo!()
    }
}

impl Default for WorkoutBuilder<NoAthlete> {
    fn default() -> Self {
        Self::new()
    }
}

impl<A> WorkoutBuilder<A> {
    /// Adds an exercise. Available in every state.
    pub fn exercise(mut self, name: &str, sets: u32) -> Self {
        todo!()
    }
}

impl WorkoutBuilder<HasAthlete> {
    /// Finishes the workout.
    pub fn build(self) -> Workout {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.19: collection traits (C-ITER, C-COLLECT)
// ---------------------------------------------------------------------------

/// A song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Song {
    pub title: String,
    pub seconds: u32,
}

impl Song {
    /// Given.
    pub fn new(title: &str, seconds: u32) -> Self {
        Song {
            title: title.to_string(),
            seconds,
        }
    }
}

/// Exercise 3.19 — Make `Playlist` behave like a standard collection.
///
/// Implement:
/// - `len`, `is_empty`, `total_seconds`, and `iter` (return `std::slice::Iter`).
/// - `FromIterator<Song>` so `.collect::<Playlist>()` works.
/// - `Extend<Song>`.
/// - `IntoIterator for Playlist` (by value, yields `Song`).
/// - `IntoIterator for &Playlist` (yields `&Song`), so `for s in &playlist` works.
///
/// Difficulty: ★★☆
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playlist {
    songs: Vec<Song>,
}

impl Playlist {
    /// Given.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn total_seconds(&self) -> u32 {
        todo!()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Song> {
        todo!()
    }
}

impl FromIterator<Song> for Playlist {
    fn from_iter<I: IntoIterator<Item = Song>>(iter: I) -> Self {
        todo!()
    }
}

impl Extend<Song> for Playlist {
    fn extend<I: IntoIterator<Item = Song>>(&mut self, iter: I) {
        todo!()
    }
}

impl IntoIterator for Playlist {
    type Item = Song;
    type IntoIter = std::vec::IntoIter<Song>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a Song;
    type IntoIter = std::slice::Iter<'a, Song>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- 3.16 Email ---

    #[test]
    fn email_accepts_and_normalizes() {
        let e = Email::try_from("  Ana@Example.COM ").unwrap();
        assert_eq!(e.as_str(), "ana@example.com");
        assert_eq!(e.to_string(), "ana@example.com");
    }

    #[test]
    fn email_rejects_bad_input() {
        assert_eq!(Email::try_from("   "), Err(EmailError::Empty));
        assert_eq!(
            Email::try_from("ana.example.com"),
            Err(EmailError::MissingAt)
        );
        assert_eq!(Email::try_from("a@b@c.com"), Err(EmailError::MultipleAt));
        assert_eq!(
            Email::try_from("@example.com"),
            Err(EmailError::EmptyLocalPart)
        );
        assert_eq!(
            Email::try_from("ana@localhost"),
            Err(EmailError::InvalidDomain)
        );
        assert_eq!(Email::try_from("ana@.com"), Err(EmailError::InvalidDomain));
        assert_eq!(Email::try_from("ana@"), Err(EmailError::InvalidDomain));
    }

    #[test]
    fn email_parses_with_from_str() {
        let e: Email = "coach@liftlog.dev".parse().unwrap();
        assert_eq!(e.as_str(), "coach@liftlog.dev");
        assert!("nope".parse::<Email>().is_err());
    }

    #[test]
    fn email_works_with_as_ref_str() {
        fn shout(s: impl AsRef<str>) -> String {
            s.as_ref().to_uppercase()
        }
        let e = Email::try_from("a@b.co").unwrap();
        assert_eq!(shout(&e), "A@B.CO");
        assert_eq!(shout(e), "A@B.CO");
    }

    // --- 3.17 RequestBuilder ---

    #[test]
    fn builder_defaults() {
        let r = Request::builder("https://liftlog.dev").build().unwrap();
        assert_eq!(r.method(), Method::Get);
        assert_eq!(r.url(), "https://liftlog.dev");
        assert_eq!(r.timeout(), Duration::from_secs(30));
        assert_eq!(r.body(), None);
        assert!(r.headers().is_empty());
    }

    #[test]
    fn builder_chains_setters() {
        let r = Request::builder(String::from("http://localhost:3000/plans"))
            .method(Method::Post)
            .header("Content-Type", "application/json")
            .header("X-Trace", "1")
            .timeout(Duration::from_secs(5))
            .body("{}")
            .build()
            .unwrap();
        assert_eq!(r.method(), Method::Post);
        assert_eq!(r.header("content-type"), Some("application/json"));
        assert_eq!(r.headers().len(), 2);
        assert_eq!(r.timeout(), Duration::from_secs(5));
        assert_eq!(r.body(), Some("{}"));
    }

    #[test]
    fn builder_validates() {
        assert_eq!(
            Request::builder("ftp://x").build(),
            Err(BuildError::InvalidUrl("ftp://x".to_string()))
        );
        assert_eq!(
            Request::builder("https://x").body("hi").build(),
            Err(BuildError::BodyNotAllowed(Method::Get))
        );
        assert_eq!(
            Request::builder("https://x")
                .method(Method::Delete)
                .body("hi")
                .build(),
            Err(BuildError::BodyNotAllowed(Method::Delete))
        );
        assert_eq!(
            Request::builder("https://x")
                .timeout(Duration::ZERO)
                .build(),
            Err(BuildError::ZeroTimeout)
        );
        assert!(
            Request::builder("https://x")
                .method(Method::Put)
                .body("{}")
                .build()
                .is_ok()
        );
    }

    #[test]
    fn builder_reports_errors_in_documented_order() {
        // URL first, then body rule, then timeout.
        assert_eq!(
            Request::builder("x")
                .body("hi")
                .timeout(Duration::ZERO)
                .build(),
            Err(BuildError::InvalidUrl("x".to_string()))
        );
        assert_eq!(
            Request::builder("http://x")
                .body("hi")
                .timeout(Duration::ZERO)
                .build(),
            Err(BuildError::BodyNotAllowed(Method::Get))
        );
    }

    #[test]
    fn builder_can_be_cloned_as_a_template() {
        let base = Request::builder("https://liftlog.dev").header("Auth", "token");
        let a = base.clone().method(Method::Delete).build().unwrap();
        let b = base.build().unwrap();
        assert_eq!(a.method(), Method::Delete);
        assert_eq!(b.method(), Method::Get);
        assert_eq!(a.header("auth"), b.header("auth"));
    }

    // --- 3.18 WorkoutBuilder ---

    #[test]
    fn typestate_builds_after_athlete() {
        let w = WorkoutBuilder::new()
            .athlete("Sam")
            .exercise("Squat", 5)
            .exercise("Bench", 3)
            .build();
        assert_eq!(w.athlete, "Sam");
        assert_eq!(
            w.exercises,
            vec![("Squat".to_string(), 5), ("Bench".to_string(), 3)]
        );
    }

    #[test]
    fn typestate_keeps_exercises_added_before_athlete() {
        let w = WorkoutBuilder::new()
            .exercise("Deadlift", 1)
            .athlete("Kim")
            .exercise("Row", 4)
            .build();
        assert_eq!(w.exercises.len(), 2);
        assert_eq!(w.exercises[0].0, "Deadlift");
    }

    #[test]
    fn typestate_markers_are_cheap() {
        assert_eq!(std::mem::size_of::<NoAthlete>(), 0);
        let empty = WorkoutBuilder::default().athlete("Lee").build();
        assert!(empty.exercises.is_empty());
    }

    // --- 3.19 Playlist ---

    fn songs() -> Vec<Song> {
        vec![
            Song::new("Intro", 60),
            Song::new("Main", 200),
            Song::new("Outro", 40),
        ]
    }

    #[test]
    fn playlist_collects_and_measures() {
        let p: Playlist = songs().into_iter().collect();
        assert_eq!(p.len(), 3);
        assert!(!p.is_empty());
        assert_eq!(p.total_seconds(), 300);
        assert!(Playlist::new().is_empty());
    }

    #[test]
    fn playlist_extends() {
        let mut p = Playlist::new();
        p.extend(songs());
        p.extend(std::iter::once(Song::new("Encore", 100)));
        assert_eq!(p.len(), 4);
        assert_eq!(p.total_seconds(), 400);
    }

    #[test]
    fn playlist_iterates_by_reference() {
        let p: Playlist = songs().into_iter().collect();
        let mut titles = Vec::new();
        for song in &p {
            titles.push(song.title.as_str());
        }
        assert_eq!(titles, ["Intro", "Main", "Outro"]);
        assert_eq!(p.iter().count(), 3);
    }

    #[test]
    fn playlist_iterates_by_value() {
        let p: Playlist = songs().into_iter().collect();
        let owned: Vec<Song> = p.into_iter().filter(|s| s.seconds > 50).collect();
        assert_eq!(owned.len(), 2);
    }
}
