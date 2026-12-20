//! Module 3: error design. Hand-written errors, `thiserror`, context, and
//! application-level errors.
//!
//! Lesson: `05-error-handling.md`.
#![allow(unused_variables)]

use std::error::Error;
use std::fmt;
use std::num::{ParseFloatError, ParseIntError};

use thiserror::Error;

/// Errors from reading a tiny `key=value` config.
#[derive(Debug, PartialEq)]
pub enum ConfigError {
    /// A required key was not present.
    Missing(&'static str),
    /// A key was present but its value did not parse as a number.
    Invalid { key: String, source: ParseIntError },
}

/// Exercise 3.1 (part 1): `Display` by hand.
///
/// Difficulty: ★☆☆
///
/// ```text
/// Missing("port")                        -> "missing key `port`"
/// Invalid { key: "port".into(), .. }     -> "invalid value for `port`"
/// ```
///
/// Do not print the source error in the message. Callers reach it
/// through `Error::source`. Printing it twice makes noisy logs.
impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 3.1 (part 2): `Error::source` by hand.
///
/// Return the inner `ParseIntError` for `Invalid`, and `None` for
/// `Missing`. This is the error *chain*: tools like `anyhow` walk it to
/// print "caused by" lines.
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

/// One logged set, as parsed from text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoggedSet {
    pub weight_kg: f64,
    pub reps: u32,
}

/// Why a single set did not parse. Given: read it. Note how `#[from]`
/// creates `From` impls so `?` can convert the standard parse errors.
#[derive(Debug, Error, PartialEq)]
pub enum ParseSetError {
    #[error("expected `<weight>kg x <reps>`, got {0:?}")]
    BadFormat(String),
    #[error("invalid weight")]
    InvalidWeight(#[from] ParseFloatError),
    #[error("invalid reps")]
    InvalidReps(#[from] ParseIntError),
    #[error("reps must be between 1 and 100, got {0}")]
    RepsOutOfRange(u32),
}

/// Exercise 3.2: parse one set with `?` and `#[from]`.
///
/// Difficulty: ★★☆
///
/// The format is `<weight>kg x <reps>`. Trim the whole input. Split on
/// `" x "` exactly once. The weight part may have spaces before `kg`.
///
/// ```text
/// parse_set("100kg x 5")     == Ok(LoggedSet { weight_kg: 100.0, reps: 5 })
/// parse_set(" 62.5 kg x 8 ") == Ok(LoggedSet { weight_kg: 62.5, reps: 8 })
/// parse_set("100 x 5")       -> BadFormat("100 x 5")      (no `kg`)
/// parse_set("100kg 5")       -> BadFormat("100kg 5")      (no ` x `)
/// parse_set("abckg x 5")     -> InvalidWeight(..)
/// parse_set("100kg x five")  -> InvalidReps(..)
/// parse_set("100kg x 0")     -> RepsOutOfRange(0)
/// ```
///
/// `BadFormat` holds the trimmed input. Do not call `map_err` for the
/// parse errors: let `?` convert them.
pub fn parse_set(input: &str) -> Result<LoggedSet, ParseSetError> {
    todo!()
}

/// A set that failed to parse, with the line number it came from.
#[derive(Debug, Error, PartialEq)]
#[error("invalid set on line {line}")]
pub struct LineError {
    /// 1-based line number in the input.
    pub line: usize,
    #[source]
    pub source: ParseSetError,
}

/// Exercise 3.3: add context while collecting.
///
/// Difficulty: ★★☆
///
/// Parse every line with `parse_set`. Skip blank lines and lines that
/// start with `#` (after trimming). Stop at the first error and return a
/// `LineError` with the 1-based line number.
///
/// ```text
/// parse_log("100kg x 5\n\n# warm-up done\n120kg x 3") == Ok(vec![..2 sets..])
/// parse_log("100kg x 5\nbad")  -> Err(LineError { line: 2, .. })
/// ```
///
/// Tip: an iterator of `Result<T, E>` can `collect()` into
/// `Result<Vec<T>, E>`. It stops at the first `Err`.
pub fn parse_log(input: &str) -> Result<Vec<LoggedSet>, LineError> {
    todo!()
}

/// An application-level error type: any error, boxed.
///
/// This is the poor man's `anyhow::Error`. The crate does not depend on
/// `anyhow`, so we use the standard type.
pub type AppError = Box<dyn Error + Send + Sync + 'static>;

/// Exercise 3.4: an application-level function.
///
/// Difficulty: ★★☆
///
/// Parse the log with `parse_log` and return a one-line summary:
/// the set count and the total volume (`weight_kg * reps`, summed) with
/// one decimal place.
///
/// ```text
/// summarize("100kg x 5\n50kg x 10") == Ok("2 sets, 1000.0 kg")
/// ```
///
/// Errors:
/// - A `LineError` from `parse_log` passes through with `?`. The `?`
///   boxes it for you.
/// - If there are no sets, return the error message `"log is empty"`.
///   Tip: `&str` converts into `AppError` with `.into()`.
pub fn summarize(input: &str) -> Result<String, AppError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int_err() -> ParseIntError {
        "x".parse::<i32>().unwrap_err()
    }

    #[test]
    fn ex3_1_display() {
        assert_eq!(
            ConfigError::Missing("port").to_string(),
            "missing key `port`"
        );
        let invalid = ConfigError::Invalid {
            key: "port".into(),
            source: int_err(),
        };
        assert_eq!(invalid.to_string(), "invalid value for `port`");
    }

    #[test]
    fn ex3_1_source_chain() {
        assert!(ConfigError::Missing("port").source().is_none());
        let invalid = ConfigError::Invalid {
            key: "port".into(),
            source: int_err(),
        };
        let source = invalid.source().expect("Invalid must have a source");
        assert!(source.downcast_ref::<ParseIntError>().is_some());
    }

    #[test]
    fn ex3_2_parse_valid_sets() {
        assert_eq!(
            parse_set("100kg x 5"),
            Ok(LoggedSet {
                weight_kg: 100.0,
                reps: 5
            })
        );
        assert_eq!(
            parse_set(" 62.5 kg x 8 "),
            Ok(LoggedSet {
                weight_kg: 62.5,
                reps: 8
            })
        );
    }

    #[test]
    fn ex3_2_bad_format() {
        assert_eq!(
            parse_set("100 x 5"),
            Err(ParseSetError::BadFormat("100 x 5".into()))
        );
        assert_eq!(
            parse_set(" 100kg 5 "),
            Err(ParseSetError::BadFormat("100kg 5".into()))
        );
    }

    #[test]
    fn ex3_2_number_errors_convert_with_from() {
        assert!(matches!(
            parse_set("abckg x 5"),
            Err(ParseSetError::InvalidWeight(_))
        ));
        assert!(matches!(
            parse_set("100kg x five"),
            Err(ParseSetError::InvalidReps(_))
        ));
        let err = parse_set("100kg x -1").unwrap_err();
        assert!(err.source().is_some(), "#[from] fields are also sources");
    }

    #[test]
    fn ex3_2_reps_range() {
        assert_eq!(
            parse_set("100kg x 0"),
            Err(ParseSetError::RepsOutOfRange(0))
        );
        assert_eq!(
            parse_set("100kg x 101"),
            Err(ParseSetError::RepsOutOfRange(101))
        );
        assert!(parse_set("100kg x 100").is_ok());
    }

    #[test]
    fn ex3_3_parse_log_skips_blank_and_comments() {
        let log = "100kg x 5\n\n  # warm-up done\n120kg x 3\n";
        let sets = parse_log(log).unwrap();
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[1].reps, 3);
        assert_eq!(parse_log(""), Ok(vec![]));
    }

    #[test]
    fn ex3_3_parse_log_reports_line_number() {
        let err = parse_log("100kg x 5\n\nbad\n120kg x 0").unwrap_err();
        assert_eq!(err.line, 3);
        assert_eq!(err.source, ParseSetError::BadFormat("bad".into()));
        assert_eq!(err.to_string(), "invalid set on line 3");
        assert!(Error::source(&err).is_some());
    }

    #[test]
    fn ex3_4_summarize_ok() {
        assert_eq!(
            summarize("100kg x 5\n50kg x 10").unwrap(),
            "2 sets, 1000.0 kg"
        );
        assert_eq!(summarize("# one\n62.5kg x 3").unwrap(), "1 sets, 187.5 kg");
    }

    #[test]
    fn ex3_4_summarize_passes_typed_error_through() {
        let err = summarize("100kg x 5\noops").unwrap_err();
        let line_err = err
            .downcast_ref::<LineError>()
            .expect("the boxed error is still a LineError");
        assert_eq!(line_err.line, 2);
    }

    #[test]
    fn ex3_4_summarize_empty_log() {
        let err = summarize("\n# nothing\n").unwrap_err();
        assert_eq!(err.to_string(), "log is empty");
    }
}
