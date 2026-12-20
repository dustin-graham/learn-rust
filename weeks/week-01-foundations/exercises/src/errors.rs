//! Module 6: `Option`, `Result`, and the `?` operator.
//!
//! Lesson: `08-option-result-and-errors.md`.
#![allow(unused_variables)]

/// Why parsing a set failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseSetError {
    /// The input was empty or only whitespace.
    Empty,
    /// No `x` between weight and reps.
    MissingSeparator,
    /// The weight part was not a finite, non-negative number. Holds the bad text.
    InvalidWeight(String),
    /// The reps part was not a whole number of at least 1. Holds the bad text.
    InvalidReps(String),
}

/// Exercise 6.1: average of a slice.
///
/// Difficulty: ★☆☆
///
/// Return `None` for an empty slice. Otherwise return the mean.
///
/// ```text
/// average(&[1.0, 2.0, 6.0]) == Some(3.0)
/// average(&[])              == None
/// ```
pub fn average(values: &[f64]) -> Option<f64> {
    todo!()
}

/// Exercise 6.2: parse a rep count.
///
/// Difficulty: ★☆☆
///
/// Trim whitespace first.
///
/// - empty after trimming → `Err(ParseSetError::Empty)`
/// - not a `u32`, or zero → `Err(ParseSetError::InvalidReps(trimmed.to_string()))`
///
/// ```text
/// parse_reps(" 8 ") == Ok(8)
/// parse_reps("0")   == Err(InvalidReps("0"))
/// parse_reps("ten") == Err(InvalidReps("ten"))
/// ```
///
/// Hint: `str::parse::<u32>()` returns a `Result`. Use `map_err` or `match`.
pub fn parse_reps(s: &str) -> Result<u32, ParseSetError> {
    todo!()
}

/// Exercise 6.3: parse a set written as `"<weight>x<reps>"`.
///
/// Difficulty: ★★☆
///
/// The separator is `x` or `X`, with optional spaces around each part.
/// Split at the first separator.
///
/// ```text
/// parse_set("100x5")       == Ok((100.0, 5))
/// parse_set(" 62.5 X 8 ")  == Ok((62.5, 8))
/// parse_set("")            == Err(Empty)
/// parse_set("100")         == Err(MissingSeparator)
/// parse_set("heavyx5")     == Err(InvalidWeight("heavy"))
/// parse_set("-5x5")        == Err(InvalidWeight("-5"))
/// parse_set("100x")        == Err(InvalidReps(""))
/// ```
///
/// Note the last line: an empty reps part is `InvalidReps("")`, not
/// `Empty`. `Empty` is only for an empty whole input.
///
/// Constraint: reuse `parse_reps` with `?`, and map its `Empty` error.
/// Hint: `str::split_once` takes a closure: `s.split_once(|c| c == 'x' || c == 'X')`.
pub fn parse_set(s: &str) -> Result<(f64, u32), ParseSetError> {
    todo!()
}

/// Exercise 6.4: parse many sets, one per line.
///
/// Difficulty: ★★☆
///
/// Skip blank lines. Stop at the first error and return it.
///
/// ```text
/// parse_sets("100x5\n\n110x3\n") == Ok(vec![(100.0, 5), (110.0, 3)])
/// parse_sets("100x5\nbad")       == Err(MissingSeparator)
/// ```
///
/// Write it twice: once with a `for` loop and `?`, once with
/// `.map(parse_set).collect::<Result<Vec<_>, _>>()`. Keep the version you
/// find clearer.
pub fn parse_sets(text: &str) -> Result<Vec<(f64, u32)>, ParseSetError> {
    todo!()
}

/// Exercise 6.5: total volume without overflow.
///
/// Difficulty: ★★☆
///
/// Each set is `(weight_kg, reps)` as whole numbers. Return the sum of
/// `weight_kg * reps`, or `None` if any multiplication or addition
/// overflows `u32`.
///
/// Constraint: use `checked_mul`, `checked_add`, and `?` on `Option`.
/// No `unwrap`, no `if let`.
pub fn checked_volume(sets: &[(u32, u32)]) -> Option<u32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::ParseSetError::*;
    use super::*;

    #[test]
    fn average_basic() {
        assert_eq!(average(&[1.0, 2.0, 6.0]), Some(3.0));
        assert_eq!(average(&[5.0]), Some(5.0));
    }

    #[test]
    fn average_empty() {
        assert_eq!(average(&[]), None);
    }

    #[test]
    fn average_negative() {
        assert_eq!(average(&[-2.0, 2.0]), Some(0.0));
    }

    #[test]
    fn reps_ok() {
        assert_eq!(parse_reps("8"), Ok(8));
        assert_eq!(parse_reps(" 12 "), Ok(12));
    }

    #[test]
    fn reps_empty() {
        assert_eq!(parse_reps(""), Err(Empty));
        assert_eq!(parse_reps("  "), Err(Empty));
    }

    #[test]
    fn reps_invalid() {
        assert_eq!(parse_reps("0"), Err(InvalidReps("0".into())));
        assert_eq!(parse_reps("ten"), Err(InvalidReps("ten".into())));
        assert_eq!(parse_reps("-1"), Err(InvalidReps("-1".into())));
        assert_eq!(parse_reps("2.5"), Err(InvalidReps("2.5".into())));
    }

    #[test]
    fn set_ok() {
        assert_eq!(parse_set("100x5"), Ok((100.0, 5)));
        assert_eq!(parse_set(" 62.5 X 8 "), Ok((62.5, 8)));
        assert_eq!(parse_set("0x10"), Ok((0.0, 10)));
    }

    #[test]
    fn set_structure_errors() {
        assert_eq!(parse_set(""), Err(Empty));
        assert_eq!(parse_set("   "), Err(Empty));
        assert_eq!(parse_set("100"), Err(MissingSeparator));
    }

    #[test]
    fn set_bad_weight() {
        assert_eq!(parse_set("heavyx5"), Err(InvalidWeight("heavy".into())));
        assert_eq!(parse_set("-5x5"), Err(InvalidWeight("-5".into())));
        assert_eq!(parse_set("NaNx5"), Err(InvalidWeight("NaN".into())));
        assert_eq!(parse_set("x5"), Err(InvalidWeight("".into())));
    }

    #[test]
    fn set_bad_reps() {
        assert_eq!(parse_set("100x"), Err(InvalidReps("".into())));
        assert_eq!(parse_set("100x0"), Err(InvalidReps("0".into())));
        assert_eq!(parse_set("100x5x5"), Err(InvalidReps("5x5".into())));
    }

    #[test]
    fn sets_skip_blank_lines() {
        assert_eq!(
            parse_sets("100x5\n\n  \n110x3\n"),
            Ok(vec![(100.0, 5), (110.0, 3)])
        );
        assert_eq!(parse_sets(""), Ok(vec![]));
    }

    #[test]
    fn sets_first_error_wins() {
        assert_eq!(parse_sets("100x5\nbad\n-1x2"), Err(MissingSeparator));
    }

    #[test]
    fn checked_volume_ok() {
        assert_eq!(checked_volume(&[(100, 5), (80, 10)]), Some(1300));
        assert_eq!(checked_volume(&[]), Some(0));
    }

    #[test]
    fn checked_volume_mul_overflow() {
        assert_eq!(checked_volume(&[(u32::MAX, 2)]), None);
    }

    #[test]
    fn checked_volume_add_overflow() {
        assert_eq!(checked_volume(&[(u32::MAX, 1), (1, 1)]), None);
    }
}
