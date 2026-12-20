# Lesson 5: Designing errors

## What you will learn

- Implement `std::error::Error` by hand: `Display`, `Debug`, and `source`.
- Use `?` with `From` to convert errors without boilerplate.
- Write library errors with `thiserror`.
- Write application code with `anyhow`, and add context.
- Decide between library-style and application-style errors, and between `Result` and `panic!`.

## The `Error` trait

An error in Rust is a value. Any type can be an error if it implements `std::error::Error`. That trait requires `Debug` and `Display`, and has one useful optional method: `source`.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    Invalid { key: String, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "missing key `{key}`"),
            ConfigError::Invalid { key, .. } => write!(f, "invalid value for `{key}`"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Missing(_) => None,
            ConfigError::Invalid { source, .. } => Some(source),
        }
    }
}

fn port(raw: Option<&str>) -> Result<u16, ConfigError> {
    let raw = raw.ok_or(ConfigError::Missing("port"))?;
    raw.parse().map_err(|e| ConfigError::Invalid {
        key: "port".into(),
        source: e,
    })
}

fn main() {
    assert_eq!(port(Some("8080")).unwrap(), 8080);
    let err = port(Some("http")).unwrap_err();
    assert_eq!(err.to_string(), "invalid value for `port`");
    assert!(err.source().is_some());
}
```

`source` builds an **error chain**: each error points at the lower-level error that caused it. Reporting tools walk the chain and print every level:

```text
Error: invalid value for `port`
Caused by: invalid digit found in string
```

> **Idiom:** An error's `Display` describes *this* level only. It does not repeat the source's message. Otherwise a reporter that walks the chain prints the same text twice.

> **Coming from Java/Kotlin:** `source` is `getCause()`. The big difference: Rust has no exceptions. A function that can fail says so in its return type, `Result<T, E>`. There is no unchecked path around it, and no stack unwinding for ordinary failures.

## `?` and `From`

`?` on an `Err(e)` returns early with `Err(From::from(e))`. So if your error type implements `From<ParseIntError>`, `?` converts for you.

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum SetError {
    BadReps(ParseIntError),
    TooMany(u32),
}

impl From<ParseIntError> for SetError {
    fn from(e: ParseIntError) -> Self {
        SetError::BadReps(e)
    }
}

fn reps(text: &str) -> Result<u32, SetError> {
    let n: u32 = text.trim().parse()?; // ParseIntError -> SetError
    if n > 100 {
        return Err(SetError::TooMany(n));
    }
    Ok(n)
}

fn main() {
    assert_eq!(reps(" 8 ").unwrap(), 8);
    assert!(matches!(reps("x"), Err(SetError::BadReps(_))));
    assert!(matches!(reps("500"), Err(SetError::TooMany(500))));
}
```

That `impl From` block, plus `Display`, plus `Error`, is the boilerplate every error type repeats. `thiserror` writes it for you.

## `thiserror`: errors for libraries

[`thiserror`](https://docs.rs/thiserror) is a derive macro. It generates `Display`, `Error`, `source`, and `From` impls from attributes. It adds nothing to your public API: callers see a plain enum, as if you wrote it by hand.

```rust
use std::num::{ParseFloatError, ParseIntError};
use thiserror::Error;

#[derive(Debug, Error)]
enum ParseSetError {
    #[error("expected `<weight>kg x <reps>`, got {0:?}")]
    BadFormat(String),

    #[error("invalid weight")]
    InvalidWeight(#[from] ParseFloatError),

    #[error("invalid reps")]
    InvalidReps(#[from] ParseIntError),

    #[error("reps must be between 1 and {max}, got {got}")]
    RepsOutOfRange { got: u32, max: u32 },
}

fn parse_set(input: &str) -> Result<(f64, u32), ParseSetError> {
    let (w, r) = input
        .split_once(" x ")
        .ok_or_else(|| ParseSetError::BadFormat(input.to_string()))?;
    let w = w
        .strip_suffix("kg")
        .ok_or_else(|| ParseSetError::BadFormat(input.to_string()))?;
    let weight: f64 = w.trim().parse()?;
    let reps: u32 = r.trim().parse()?;
    if !(1..=100).contains(&reps) {
        return Err(ParseSetError::RepsOutOfRange { got: reps, max: 100 });
    }
    Ok((weight, reps))
}

fn main() {
    assert_eq!(parse_set("100kg x 5").unwrap(), (100.0, 5));
    let err = parse_set("100kg x 500").unwrap_err();
    assert_eq!(err.to_string(), "reps must be between 1 and 100, got 500");
    assert!(matches!(parse_set("abckg x 5"), Err(ParseSetError::InvalidWeight(_))));
}
```

The attributes:

- `#[error("...")]` generates `Display`. Fields are interpolated by name or index.
- `#[from]` generates `From<Inner>` and marks the field as the `source`.
- `#[source]` marks a source field without generating `From`. A field named `source` is a source automatically.
- `#[error(transparent)]` forwards both `Display` and `source` to the single inner error. Use it for "this variant just wraps that error".

> **Pitfall:** `#[from]` on two variants with the same inner type does not compile: there would be two `From` impls. And `#[from]` loses context. A bare `?` cannot tell you *which* number failed to parse. When context matters, use `map_err` to build a variant that carries it.

### Adding context in a library

Context is data. Put it in a field.

```rust
use thiserror::Error;

#[derive(Debug, Error)]
#[error("invalid set on line {line}")]
struct LineError {
    line: usize,
    #[source]
    source: std::num::ParseIntError,
}

fn parse_all(input: &str) -> Result<Vec<u32>, LineError> {
    input
        .lines()
        .enumerate()
        .map(|(i, l)| l.trim().parse().map_err(|source| LineError { line: i + 1, source }))
        .collect()
}

fn main() {
    assert_eq!(parse_all("1\n2").unwrap(), vec![1, 2]);
    assert_eq!(parse_all("1\nx").unwrap_err().line, 2);
}
```

Note the `collect()` into `Result<Vec<_>, _>`. It stops at the first `Err` and returns it. You will use this pattern constantly.

## `anyhow`: errors for applications

A library's callers need to *match* on errors and react. A binary usually does not. It needs to report the failure well and exit. [`anyhow`](https://docs.rs/anyhow) gives you one error type, `anyhow::Error`, that wraps any `Error + Send + Sync + 'static`, plus easy context.

```rust
use anyhow::{bail, Context, Result};

fn load_rest_seconds(raw: &str) -> Result<u32> {
    let secs: u32 = raw
        .trim()
        .parse()
        .with_context(|| format!("rest time {raw:?} is not a number"))?;
    if secs > 600 {
        bail!("rest time {secs}s is longer than 10 minutes");
    }
    Ok(secs)
}

fn main() {
    assert_eq!(load_rest_seconds("90").unwrap(), 90);

    let err = load_rest_seconds("ninety").unwrap_err();
    // `{:#}` prints the whole chain on one line.
    assert_eq!(
        format!("{err:#}"),
        "rest time \"ninety\" is not a number: invalid digit found in string"
    );

    // The original typed error is still inside.
    assert!(err.downcast_ref::<std::num::ParseIntError>().is_some());
}
```

- `anyhow::Result<T>` is `Result<T, anyhow::Error>`.
- `.context("...")` and `.with_context(|| ...)` wrap an error with a message. They work on `Result` and `Option`.
- `bail!(...)` returns early with a new error. `anyhow!(...)` builds one.
- `fn main() -> anyhow::Result<()>` prints the error and its chain when `main` returns `Err`.

Without `anyhow`, the standard-library equivalent is `Box<dyn std::error::Error + Send + Sync>`. `?` converts any error into it. Exercise 3.4 uses this form, because the exercises crate does not depend on `anyhow`.

## Library vs application errors

| | Library (`thiserror`) | Application (`anyhow`) |
|---|---|---|
| Who handles it | Callers who match on variants | A human reading a log or terminal |
| Type | A specific enum per module or operation | One opaque type everywhere |
| Context | Typed fields | Strings attached with `.context()` |
| Changing it | A semver concern | Free |

In the capstone, `liftlog-domain` is a library. Its errors are typed enums, such as `PlanError::NotEditable`. The API layer in week 5 *matches* on them to choose HTTP status codes. The CLI and the service `main` use `anyhow` to report infrastructure failures.

> **Pitfall:** One giant `enum Error` for a whole crate. Every function then appears to fail in every possible way, and callers cannot tell which variants matter. Prefer one error type per operation or per aggregate. Combine them with `#[from]` at the boundary that needs it.

> **Pitfall:** `Result<T, String>`. Strings cannot be matched reliably, carry no source chain, and do not implement `Error`. Use an enum.

## `panic!` vs `Result`

`panic!` is for bugs: a broken invariant that the program cannot recover from. `Result` is for expected failure: bad input, a missing file, a rejected command.

- A user sends a command to publish an empty plan: `Err(PlanError::EmptyPlan)`.
- Your code indexes `exercises[0]` right after checking that the list is not empty: indexing is fine. If it ever panics, that is a bug.
- `unwrap()` and `expect()` are fine in tests, in examples, and where you can prove the value is present. Prefer `expect("why this cannot fail")` so the panic message explains the reasoning.

A rejected command is never a panic. It is the domain doing its job.

A command whose goal is already true is not an error either. Publishing an already-published plan returns `Ok(vec![])`: no new events. Retries then stay safe (see `capstone/docs/commands.md`).

## Further reading

- [The Rust Book, ch. 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html)
- [thiserror docs](https://docs.rs/thiserror) and [anyhow docs](https://docs.rs/anyhow)
- [Rust API Guidelines: C-GOOD-ERR](https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err)

## Key points

- An error is a value that implements `Error` (`Debug` + `Display` + optional `source`).
- `?` converts errors through `From`. `#[from]` in `thiserror` generates those impls.
- Libraries expose typed error enums (`thiserror`). Applications use one opaque error with context (`anyhow`).
- `Display` describes one level. The chain lives in `source`. Do not print the source twice.
- Use `panic!` for bugs, `Result` for expected failure. A rejected domain command is an `Err`.
