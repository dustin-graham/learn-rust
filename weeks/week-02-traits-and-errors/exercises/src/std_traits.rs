//! Module 2: standard traits and conversions.
//!
//! Lessons: `03-standard-traits.md`, `04-conversions.md`.
#![allow(unused_variables, dead_code)]

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::str::FromStr;

/// A weight, stored as whole grams so that it can be `Eq`, `Ord`, and `Hash`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Weight {
    grams: u32,
}

impl Weight {
    pub const fn from_grams(grams: u32) -> Self {
        Self { grams }
    }

    pub const fn grams(self) -> u32 {
        self.grams
    }
}

/// Why a weight string did not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseWeightError {
    /// The input was empty or only whitespace.
    Empty,
    /// The suffix was not `kg` or `lb`. Holds the suffix found (may be empty).
    UnknownUnit(String),
    /// The number part did not parse, was negative, was not finite, or
    /// was too large to fit in a `u32` of grams.
    InvalidNumber,
}

/// Exercise 2.1 (part 1): `Display` for `Weight`.
///
/// Difficulty: ★☆☆
///
/// Show kilograms with exactly one decimal place, then `" kg"`.
/// Round half up to the nearest 100 g. Use integer math only. It must
/// work for every `u32`, including `u32::MAX`.
///
/// ```text
/// Weight::from_grams(82_500).to_string() == "82.5 kg"
/// Weight::from_grams(82_550).to_string() == "82.6 kg"
/// Weight::from_grams(100_000).to_string() == "100.0 kg"
/// Weight::from_grams(0).to_string() == "0.0 kg"
/// Weight::from_grams(u32::MAX).to_string() == "4294967.3 kg"
/// ```
impl fmt::Display for Weight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 2.1 (part 2): `FromStr` for `Weight`.
///
/// Difficulty: ★★☆
///
/// Accept a number followed by a unit, `kg` or `lb`, with optional
/// whitespace around and between them. The unit is the run of ASCII
/// letters at the end of the trimmed input. Convert to grams and round to the
/// nearest gram. One pound is exactly `453.592_37` grams.
///
/// Check the unit before the number: `"kg"` alone is `InvalidNumber`,
/// `"abc"` is `UnknownUnit("abc")`. A result above `u32::MAX` grams is
/// `InvalidNumber`. Never let `as u32` clamp it silently.
///
/// ```text
/// "82.5kg".parse::<Weight>()   == Ok(Weight::from_grams(82_500))
/// " 100 kg ".parse::<Weight>() == Ok(Weight::from_grams(100_000))
/// "1lb".parse::<Weight>()      == Ok(Weight::from_grams(454))
/// "".parse::<Weight>()         == Err(ParseWeightError::Empty)
/// "5 stone".parse::<Weight>()  == Err(ParseWeightError::UnknownUnit("stone".into()))
/// "-5kg".parse::<Weight>()     == Err(ParseWeightError::InvalidNumber)
/// "5000000kg".parse::<Weight>() == Err(ParseWeightError::InvalidNumber)
/// ```
///
/// Implementing `FromStr` gives callers `str::parse` for free.
impl FromStr for Weight {
    type Err = ParseWeightError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

/// A semantic version such as `1.4.2` or `2.0.0-beta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    /// A pre-release label such as `"beta"`. `None` means a release.
    pub pre: Option<String>,
}

/// Exercise 2.2: a hand-written `Ord`.
///
/// Difficulty: ★★☆
///
/// Compare `major`, then `minor`, then `patch`. If those are equal, a
/// release (`pre == None`) is *greater* than any pre-release. Two
/// pre-releases compare by their labels as strings.
///
/// ```text
/// 1.2.3 < 1.10.0
/// 2.0.0-alpha < 2.0.0-beta < 2.0.0
/// ```
///
/// `#[derive(Ord)]` would put `None` *before* `Some`, which is wrong here.
/// Tip: `Ordering::then_with` chains comparisons.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        todo!()
    }
}

// Given. When you write `Ord` by hand, make `PartialOrd` delegate to it.
// Then the two can never disagree.
impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A label such as `"Push"` or `"legs"`. Equality ignores ASCII case, but
/// the original spelling is kept for display.
#[derive(Debug, Clone)]
pub struct Tag(String);

impl Tag {
    pub fn new(label: impl Into<String>) -> Self {
        Self(label.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Exercise 2.3 (part 1): case-insensitive `PartialEq`.
///
/// Difficulty: ★★☆
///
/// `Tag::new("Legs") == Tag::new("LEGS")`. Ignore ASCII case only.
impl PartialEq for Tag {
    fn eq(&self, other: &Self) -> bool {
        todo!()
    }
}

impl Eq for Tag {}

/// Exercise 2.3 (part 2): a `Hash` that agrees with `Eq`.
///
/// The rule: if `a == b` then `hash(a) == hash(b)`. A `HashSet<Tag>`
/// breaks silently if you get this wrong.
///
/// Hash each byte in ASCII lowercase. Do not allocate a new `String`.
impl Hash for Tag {
    fn hash<H: Hasher>(&self, state: &mut H) {
        todo!()
    }
}

/// A rep count between 1 and 100, inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reps(u16);

impl Reps {
    pub const MIN: u16 = 1;
    pub const MAX: u16 = 100;

    pub fn get(self) -> u16 {
        self.0
    }
}

/// The value that was out of range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepsOutOfRange(pub i64);

impl fmt::Display for RepsOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "reps must be between 1 and 100, got {}", self.0)
    }
}

impl std::error::Error for RepsOutOfRange {}

/// Exercise 2.4 (part 1): a fallible conversion.
///
/// Difficulty: ★☆☆
///
/// ```text
/// Reps::try_from(5)   == Ok(Reps(5))
/// Reps::try_from(0)   == Err(RepsOutOfRange(0))
/// Reps::try_from(101) == Err(RepsOutOfRange(101))
/// ```
///
/// Implementing `TryFrom` gives callers `try_into()` for free.
impl TryFrom<i64> for Reps {
    type Error = RepsOutOfRange;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        todo!()
    }
}

/// Exercise 2.4 (part 2): an infallible conversion out of the newtype.
///
/// Implement `From<Reps> for u16`. Callers then get `let n: u16 = reps.into();`.
impl From<Reps> for u16 {
    fn from(reps: Reps) -> u16 {
        todo!()
    }
}

/// Exercise 2.5: accept anything string-like with `AsRef<str>`.
///
/// Difficulty: ★☆☆
///
/// Count the items that contain `needle`. The function must accept
/// `Vec<String>`, `&[&str]`, `[&str; N]`, and iterators of `String`.
///
/// ```text
/// count_containing(vec!["squat".to_string(), "front squat".to_string()], "squat") == 2
/// count_containing(["bench", "row"], "squat") == 0
/// ```
pub fn count_containing<I, S>(items: I, needle: &str) -> usize
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    todo!()
}

/// A `Vec` that always holds at least one element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmpty<T> {
    items: Vec<T>,
}

impl<T> NonEmpty<T> {
    /// Exercise 2.6 (part 1): constructors and accessors.
    ///
    /// Difficulty: ★★☆
    ///
    /// `new` builds a list with one element.
    pub fn new(first: T) -> Self {
        todo!()
    }

    /// Returns `None` if `items` is empty.
    pub fn from_vec(items: Vec<T>) -> Option<Self> {
        todo!()
    }

    /// Never fails: the list is never empty. Compare with `<[T]>::first`,
    /// which returns `Option<&T>`.
    pub fn head(&self) -> &T {
        todo!()
    }

    pub fn push(&mut self, item: T) {
        todo!()
    }

    pub fn into_vec(self) -> Vec<T> {
        todo!()
    }
}

/// Exercise 2.6 (part 2): `Deref` to a slice.
///
/// After this, `non_empty.len()`, `non_empty.iter()`, and `&non_empty[0]`
/// all work, because method calls auto-deref to `[T]`.
///
/// Do **not** add `DerefMut` to `Vec<T>`. Explain in a comment why that
/// would break the type's promise.
impl<T> Deref for NonEmpty<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ex2_1_display_weight() {
        assert_eq!(Weight::from_grams(82_500).to_string(), "82.5 kg");
        assert_eq!(Weight::from_grams(82_550).to_string(), "82.6 kg");
        assert_eq!(Weight::from_grams(82_549).to_string(), "82.5 kg");
        assert_eq!(Weight::from_grams(100_000).to_string(), "100.0 kg");
        assert_eq!(Weight::from_grams(0).to_string(), "0.0 kg");
        assert_eq!(Weight::from_grams(50).to_string(), "0.1 kg");
        assert_eq!(Weight::from_grams(u32::MAX).to_string(), "4294967.3 kg");
    }

    #[test]
    fn ex2_1_parse_kg() {
        assert_eq!("82.5kg".parse(), Ok(Weight::from_grams(82_500)));
        assert_eq!(" 100 kg ".parse(), Ok(Weight::from_grams(100_000)));
        assert_eq!("0kg".parse(), Ok(Weight::from_grams(0)));
    }

    #[test]
    fn ex2_1_parse_lb() {
        assert_eq!("1lb".parse(), Ok(Weight::from_grams(454)));
        assert_eq!("225 lb".parse(), Ok(Weight::from_grams(102_058)));
    }

    #[test]
    fn ex2_1_parse_errors() {
        assert_eq!("".parse::<Weight>(), Err(ParseWeightError::Empty));
        assert_eq!("   ".parse::<Weight>(), Err(ParseWeightError::Empty));
        assert_eq!(
            "5 stone".parse::<Weight>(),
            Err(ParseWeightError::UnknownUnit("stone".into()))
        );
        assert_eq!(
            "5".parse::<Weight>(),
            Err(ParseWeightError::UnknownUnit(String::new()))
        );
        assert_eq!(
            "-5kg".parse::<Weight>(),
            Err(ParseWeightError::InvalidNumber)
        );
        assert_eq!(
            "1.2.3kg".parse::<Weight>(),
            Err(ParseWeightError::InvalidNumber)
        );
        assert_eq!("kg".parse::<Weight>(), Err(ParseWeightError::InvalidNumber));
        assert_eq!(
            "abc".parse::<Weight>(),
            Err(ParseWeightError::UnknownUnit("abc".into()))
        );
    }

    #[test]
    fn ex2_1_parse_rejects_values_that_do_not_fit() {
        // 5,000,000 kg is 5e9 g: more than u32::MAX. `as u32` would clamp it.
        assert_eq!(
            "5000000kg".parse::<Weight>(),
            Err(ParseWeightError::InvalidNumber)
        );
        assert_eq!("4294967kg".parse(), Ok(Weight::from_grams(4_294_967_000)));
    }

    fn v(major: u32, minor: u32, patch: u32, pre: Option<&str>) -> Version {
        Version {
            major,
            minor,
            patch,
            pre: pre.map(String::from),
        }
    }

    #[test]
    fn ex2_2_numeric_order() {
        assert!(v(1, 2, 3, None) < v(1, 10, 0, None));
        assert!(v(2, 0, 0, None) > v(1, 99, 99, None));
        assert_eq!(v(1, 0, 0, None).cmp(&v(1, 0, 0, None)), Ordering::Equal);
    }

    #[test]
    fn ex2_2_prerelease_sorts_before_release() {
        assert!(v(2, 0, 0, Some("alpha")) < v(2, 0, 0, Some("beta")));
        assert!(v(2, 0, 0, Some("beta")) < v(2, 0, 0, None));
        assert!(v(1, 9, 9, None) < v(2, 0, 0, Some("alpha")));
    }

    #[test]
    fn ex2_2_sort_a_list() {
        let mut versions = vec![
            v(2, 0, 0, None),
            v(2, 0, 0, Some("rc")),
            v(1, 0, 0, None),
            v(2, 0, 0, Some("beta")),
        ];
        versions.sort();
        assert_eq!(
            versions,
            vec![
                v(1, 0, 0, None),
                v(2, 0, 0, Some("beta")),
                v(2, 0, 0, Some("rc")),
                v(2, 0, 0, None),
            ]
        );
    }

    #[test]
    fn ex2_3_tag_equality_ignores_case() {
        assert_eq!(Tag::new("Legs"), Tag::new("LEGS"));
        assert_ne!(Tag::new("legs"), Tag::new("leg"));
        assert_eq!(Tag::new("Legs").as_str(), "Legs");
    }

    #[test]
    fn ex2_3_tag_works_in_hash_set() {
        let mut set = HashSet::new();
        assert!(set.insert(Tag::new("Push")));
        assert!(!set.insert(Tag::new("push")));
        assert!(!set.insert(Tag::new("PUSH")));
        assert!(set.insert(Tag::new("pull")));
        assert_eq!(set.len(), 2);
        assert!(set.contains(&Tag::new("pUsH")));
    }

    #[test]
    fn ex2_4_reps_try_from() {
        assert_eq!(Reps::try_from(1).map(Reps::get), Ok(1));
        assert_eq!(Reps::try_from(100).map(Reps::get), Ok(100));
        assert_eq!(Reps::try_from(0), Err(RepsOutOfRange(0)));
        assert_eq!(Reps::try_from(101), Err(RepsOutOfRange(101)));
        assert_eq!(Reps::try_from(-3), Err(RepsOutOfRange(-3)));
        // 65_537 as u16 == 1. A truncating cast would wrongly accept it.
        assert_eq!(Reps::try_from(65_537), Err(RepsOutOfRange(65_537)));
    }

    #[test]
    fn ex2_4_try_into_and_into() {
        let reps: Reps = 8_i64.try_into().unwrap();
        let n: u16 = reps.into();
        assert_eq!(n, 8);
        let err = Reps::try_from(0).unwrap_err();
        assert_eq!(err.to_string(), "reps must be between 1 and 100, got 0");
    }

    #[test]
    fn ex2_5_count_containing_many_inputs() {
        let owned = vec!["squat".to_string(), "front squat".to_string()];
        assert_eq!(count_containing(&owned, "squat"), 2);
        assert_eq!(count_containing(owned, "front"), 1);
        assert_eq!(count_containing(["bench", "row"], "squat"), 0);
        let borrowed: &[&str] = &["deadlift", "romanian deadlift", "row"];
        assert_eq!(count_containing(borrowed, "deadlift"), 2);
        assert_eq!(count_containing(Vec::<String>::new(), "x"), 0);
    }

    #[test]
    fn ex2_6_non_empty_basics() {
        let mut list = NonEmpty::new(1);
        list.push(2);
        list.push(3);
        assert_eq!(*list.head(), 1);
        assert_eq!(list.into_vec(), vec![1, 2, 3]);
    }

    #[test]
    fn ex2_6_from_vec() {
        assert!(NonEmpty::<i32>::from_vec(vec![]).is_none());
        let list = NonEmpty::from_vec(vec!["a", "b"]).unwrap();
        assert_eq!(*list.head(), "a");
    }

    #[test]
    fn ex2_6_deref_gives_slice_methods() {
        let list = NonEmpty::from_vec(vec![3, 1, 2]).unwrap();
        assert_eq!(list.len(), 3);
        assert_eq!(list.iter().max(), Some(&3));
        assert_eq!(list[2], 2);
        let slice: &[i32] = &list;
        assert_eq!(slice, &[3, 1, 2]);
    }
}
