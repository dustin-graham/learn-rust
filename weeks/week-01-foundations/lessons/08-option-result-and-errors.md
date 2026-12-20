# Lesson 08: `Option`, `Result`, and the `?` Operator

**What you will learn**

- How `Option<T>` replaces `null`, and the methods that make it pleasant to use.
- How `Result<T, E>` represents operations that can fail.
- How the `?` operator propagates `None` and `Err` with one character.
- When to panic and when to return an error.
- How to design a small error enum for a domain.

## `Option<T>`: a value or nothing

```rust
fn heaviest(weights: &[f64]) -> Option<f64> {
    let mut best: Option<f64> = None;
    for &w in weights {
        best = match best {
            Some(b) if b >= w => Some(b),
            _ => Some(w),
        };
    }
    best
}

fn main() {
    match heaviest(&[60.0, 100.0, 80.0]) {
        Some(kg) => println!("heaviest: {kg}"),
        None => println!("no sets"),
    }
}
```

The return type tells the caller: "there might be no answer". The caller cannot use the `f64` without first handling `None`. A whole category of `NullPointerException` bugs disappears.

> **Coming from Kotlin/Swift:** `Option<f64>` is `Double?`. Pattern matching replaces `if (x != null)` and `if let x`. The method names differ: Kotlin's `?.let { }` is `.map(...)`, `?:` is `.unwrap_or(...)`, and `!!` is `.unwrap()`.

### The everyday `Option` methods

```rust
// In real code, Options come from look-ups like this one.
fn find_reps(found: bool) -> Option<u32> {
    if found { Some(5) } else { None }
}

fn default_reps() -> u32 {
    9
}

fn main() {
    let some = find_reps(true);
    let none = find_reps(false);

    // Extract with a fallback.
    assert_eq!(some.unwrap_or(0), 5);
    assert_eq!(none.unwrap_or(0), 0);
    assert_eq!(none.unwrap_or_default(), 0);
    assert_eq!(none.unwrap_or_else(default_reps), 9); // runs only on None

    // Transform the inside, keep the Option.
    assert_eq!(some.map(|r| r * 2), Some(10));
    assert_eq!(none.map(|r| r * 2), None);

    // Chain a step that can itself fail.
    assert_eq!(some.and_then(|r| r.checked_sub(10)), None);

    // Keep only if a condition holds.
    assert_eq!(some.filter(|&r| r > 3), Some(5));

    // Ask.
    assert!(some.is_some());
    assert!(none.is_none());
    assert!(some.is_some_and(|r| r > 4));

    // Convert to Result (see below).
    assert_eq!(none.ok_or("missing"), Err("missing"));
}
```

`|r| r * 2` is a **closure**: an anonymous function. Week 2 covers closures fully. For now, read `|args| body` like Kotlin's `{ args -> body }`.

### `unwrap` and `expect`

`unwrap()` returns the value or **panics** on `None`. `expect("msg")` does the same with your message.

```rust
fn main() {
    let reps: Option<u32> = "5".parse().ok();
    let r = reps.expect("the literal \"5\" always parses");
    println!("{r}");
}
```

A panic stops the current thread with an error message. It is for bugs, not for expected situations.

> **Pitfall:** `unwrap()` in production code is a crash waiting for unusual input. Use it freely in tests and quick experiments. In real code, handle the `None`, or use `expect` with a message that explains why `None` is impossible.

## `Result<T, E>`: success or a reason for failure

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Use `Result` when an operation can fail and the caller should decide what to do.

```rust
fn parse_reps(s: &str) -> Result<u32, String> {
    match s.trim().parse::<u32>() {
        Ok(0) => Err("reps must be at least 1".to_string()),
        Ok(n) => Ok(n),
        Err(e) => Err(format!("not a number: {e}")),
    }
}

fn main() {
    for input in ["5", "0", "five"] {
        match parse_reps(input) {
            Ok(n) => println!("{input}: {n} reps"),
            Err(msg) => println!("{input}: error: {msg}"),
        }
    }
}
```

`str::parse` itself returns a `Result`. Its error type for integers is `ParseIntError`. The `Err(e)` arm formats it into our message.

> **Coming from Java/Kotlin:** Rust has no exceptions. Errors are ordinary return values. The function signature tells you it can fail, and the compiler warns if you ignore the `Result` (it is marked `#[must_use]`). Think of Kotlin's `Result<T>` or Swift's `Result<Success, Failure>`, but used everywhere, with language support.

`Result` has the same family of methods as `Option`: `map`, `and_then`, `unwrap_or`, `unwrap_or_else`, `is_ok`, `is_err`, `ok()` (to `Option`), and one more that matters a lot: `map_err`, which transforms the error.

## The `?` operator

Matching on every `Result` gets verbose quickly. The `?` operator does it for you:

- On `Ok(v)`, the expression evaluates to `v`.
- On `Err(e)`, the function returns `Err(e)` immediately.

```rust
fn parse_set(s: &str) -> Result<(f64, u32), String> {
    let (w, r) = s.split_once('x').ok_or("missing 'x'")?;
    let weight: f64 = w.trim().parse().map_err(|_| format!("bad weight: {w}"))?;
    let reps: u32 = r.trim().parse().map_err(|_| format!("bad reps: {r}"))?;
    Ok((weight, reps))
}

fn main() {
    assert_eq!(parse_set("100x5"), Ok((100.0, 5)));
    assert_eq!(parse_set("100"), Err("missing 'x'".to_string()));
    assert!(parse_set("abcx5").is_err());
}
```

Read it as a pipeline. Each line either produces a value or bails out with an error. The happy path stays flat.

Two details:

1. `ok_or("missing 'x'")` turns the `Option` from `split_once` into a `Result<_, &str>`. The function's error type is `String`. `?` converts the error with `From::from`, and `String: From<&str>` exists. That is why the types line up. Week 2 uses this conversion to build error hierarchies.
2. `map_err` replaces a library error with your own before `?` propagates it.

`?` works on `Option` too, in a function that returns `Option`:

```rust
fn total_volume(sets: &[(u32, u32)]) -> Option<u32> {
    let mut total: u32 = 0;
    for &(weight, reps) in sets {
        total = total.checked_add(weight.checked_mul(reps)?)?;
    }
    Some(total)
}

fn main() {
    assert_eq!(total_volume(&[(100, 5), (80, 8)]), Some(1140));
    assert_eq!(total_volume(&[(u32::MAX, 2)]), None);
}
```

You cannot use `?` on an `Option` inside a function that returns `Result`, or the reverse. Convert first with `ok_or` or `.ok()`.

```rust,compile_fail
fn first_reps(sets: &[u32]) -> Result<u32, String> {
    let r = sets.first()?;
    Ok(*r)
}

fn main() {
    println!("{:?}", first_reps(&[5]));
}
```

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
 --> src/main.rs:2:25
  |
1 | fn first_reps(sets: &[u32]) -> Result<u32, String> {
  | -------------------------------------------------- this function returns a `Result`
2 |     let r = sets.first()?;
  |                         ^ use `.ok_or(...)?` to provide an error compatible with `Result<u32, String>`
```

The compiler even tells you the fix.

## Collecting results

An iterator of `Result<T, E>` can be collected into `Result<Vec<T>, E>`. It stops at the first error.

```rust
fn main() {
    let good: Result<Vec<u32>, _> = ["5", "8", "3"].iter().map(|s| s.parse::<u32>()).collect();
    assert_eq!(good, Ok(vec![5, 8, 3]));

    let bad: Result<Vec<u32>, _> = ["5", "x", "3"].iter().map(|s| s.parse::<u32>()).collect();
    assert!(bad.is_err());
}
```

Exercise 6.4 asks you to write this both with a loop and with `collect`.

## Design an error type

`String` errors are fine for a script. A library should return an **enum** of failure reasons. Callers can then match on the reason instead of parsing a message.

```rust
#[derive(Debug, Clone, PartialEq)]
enum PlanError {
    EmptyName,
    NameTooLong { max: usize, actual: usize },
    TooManySets(u32),
}

fn validate(name: &str, sets: u32) -> Result<(), PlanError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(PlanError::EmptyName);
    }
    let len = name.chars().count();
    if len > 100 {
        return Err(PlanError::NameTooLong {
            max: 100,
            actual: len,
        });
    }
    if sets > 20 {
        return Err(PlanError::TooManySets(sets));
    }
    Ok(())
}

fn main() {
    assert_eq!(validate("  ", 3), Err(PlanError::EmptyName));
    assert_eq!(validate("5x5", 25), Err(PlanError::TooManySets(25)));
    assert_eq!(validate("5x5", 5), Ok(()));
}
```

`Result<(), E>` means "succeeds with no value, or fails with `E`". Deriving `PartialEq` lets tests compare errors with `assert_eq!`.

Week 2 adds `Display` and `std::error::Error` implementations, and the `thiserror` crate to write them for you. The capstone's domain errors start as plain enums like this one.

> **Idiom:** Make illegal states unrepresentable, and make failure reasons matchable. An error enum is documentation that the compiler checks.

## Panic or `Result`?

| Situation | Use |
|---|---|
| The caller can reasonably cause or handle it (bad input, missing record, network failure) | `Result` |
| A value might simply be absent (empty list, no record yet) | `Option` |
| A bug: an invariant your own code should guarantee was broken | `panic!`, `unreachable!`, `assert!`, `expect` |
| Tests, examples, prototypes | `unwrap` / `expect` are fine |

A panic in a library is a decision made for every caller. Prefer `Result` unless the situation is truly a programming error.

Out-of-bounds indexing panics in every build. Integer overflow panics in debug builds. Both signal bugs.

## `main` can return `Result`

```rust
fn main() -> Result<(), String> {
    let reps: u32 = "8".parse().map_err(|e| format!("{e}"))?;
    println!("{reps}");
    Ok(())
}
```

If `main` returns `Err`, the program prints the error and exits with a non-zero status. Week 2 introduces `anyhow` for application-level errors in `main`.

Read more: [The Rust Book, chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html), [std::option](https://doc.rust-lang.org/std/option/), [std::result](https://doc.rust-lang.org/std/result/).

Now do exercises 6.1–6.5, then return to 5.4 if you skipped it.

## Key points

- `Option<T>` replaces `null`. You must handle `None` before you use the value.
- `Result<T, E>` replaces exceptions. Errors are values, and ignoring a `Result` triggers a warning.
- `?` unwraps `Some`/`Ok` or returns early with `None`/`Err`. It converts error types with `From`.
- Use `map`, `and_then`, `ok_or`, `map_err`, and `unwrap_or` to transform without nested `match`es.
- Return an error enum from libraries. Panic only for bugs. `unwrap` belongs in tests.
