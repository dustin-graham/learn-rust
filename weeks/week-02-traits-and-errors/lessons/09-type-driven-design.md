# Lesson 9: Type-driven design

## What you will learn

- Use the newtype pattern to give primitive values meaning and rules.
- Apply "parse, don't validate": turn untrusted input into types that cannot be invalid.
- Encode a lifecycle in types with the typestate pattern.
- Decide when typestate is worth it and when a runtime enum is better.

## The problem with primitives

```rust
fn log_set(_session: u64, _exercise: u64, _kg: f64, _reps: u32) {}

fn main() {
    let session_id = 7;
    let exercise_id = 42;
    // Compiles. Wrong order. Nobody notices until the data is corrupt.
    log_set(exercise_id, session_id, 5.0, 100);
}
```

Every argument is a number. The compiler cannot tell an exercise id from a session id, or kilograms from reps. And nothing stops `-3.0` kg or `0` reps.

## The newtype pattern

A **newtype** is a tuple struct with one field. It costs nothing at runtime: `ExerciseId(u64)` has exactly the size and layout of a `u64`. But it is a distinct type.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SessionId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ExerciseId(u64);

fn log_set(session: SessionId, exercise: ExerciseId) -> String {
    format!("session {} / exercise {}", session.0, exercise.0)
}

fn main() {
    let s = SessionId(7);
    let e = ExerciseId(42);
    assert_eq!(log_set(s, e), "session 7 / exercise 42");
    // log_set(e, s); // error[E0308]: mismatched types
}
```

Newtypes also solve the orphan rule from Lesson 1. You cannot implement `Display` for `Vec<String>`. You can implement it for `struct Tags(Vec<String>)`.

> **Coming from Kotlin/Swift:** Kotlin's `@JvmInline value class ExerciseId(val raw: Long)` is the same idea. Swift developers use a struct with one property. In Rust it is the default way to model domain values, not an optimization.

## Parse, don't validate

*Validation* checks data and returns a `bool` or `Result<(), E>`. The data stays the same type. Every later function must trust that someone checked, or check again.

*Parsing* checks data and returns a **new type** that proves the check happened. Later code takes the new type. It cannot receive unchecked data, because unchecked data has a different type.

The key is a private field plus one fallible constructor:

```rust
mod domain {
    use std::fmt;

    /// Between 1 and 100 reps. The only way to build one is `Reps::new`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Reps(u16);

    #[derive(Debug, PartialEq)]
    pub struct InvalidReps(pub i64);

    impl fmt::Display for InvalidReps {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "reps must be 1 to 100, got {}", self.0)
        }
    }

    impl Reps {
        pub fn new(n: i64) -> Result<Self, InvalidReps> {
            match u16::try_from(n) {
                Ok(v @ 1..=100) => Ok(Reps(v)),
                _ => Err(InvalidReps(n)),
            }
        }

        pub fn get(self) -> u16 {
            self.0
        }
    }
}

use domain::Reps;

// No check needed here. A `Reps` is valid by construction.
fn volume(kg: f64, reps: Reps) -> f64 {
    kg * f64::from(reps.get())
}

fn main() {
    let reps = Reps::new(5).unwrap();
    assert_eq!(volume(100.0, reps), 500.0);
    assert!(Reps::new(0).is_err());
    // let bad = domain::Reps(0); // error[E0603]: tuple struct constructor `Reps` is private
}
```

The privacy boundary is the module. Inside `domain`, code can write `Reps(0)`. Outside, it cannot. So the invariant has one place to live and one place to test.

Where to parse: **at the edge**. HTTP handlers, CLI argument parsing, and event deserialization turn raw input into domain types. Everything inside the edge works with valid types only. The capstone's `decide` functions take commands made of newtypes. They never see a negative weight.

> **Idiom:** Name the fallible constructor `new` or `parse` and return `Result`. Or implement `TryFrom` and `FromStr` (Lesson 4). Provide a cheap accessor (`get`, `as_str`) or `From<Reps> for u16` to get the raw value back.

> **Pitfall:** A public field (`pub struct Reps(pub u16)`) turns the newtype into a label with no guarantees. Anyone can write `Reps(0)`. Keep the field private when the type has an invariant.

### Pick the representation that makes bad states impossible

Parsing is a chance to choose a better representation, not just to check.

- A weight as `f64` allows NaN and cannot be `Eq` or `Hash`. A weight as whole grams in a `u32` cannot be NaN or negative, and is `Eq`, `Ord`, and `Hash`.
- An RPE of "1 to 10 in half steps" as `f64` allows `7.3`. As half-points in a `u8` (2 to 20), it cannot.
- A plan's exercise list "must not be empty when published" can be a `NonEmpty<PlannedExercise>` in the published state.

Standard library types help too: `std::num::NonZeroU32` is a `u32` that cannot be zero, and `Option<NonZeroU32>` is still 4 bytes.

## Collecting all errors

`?` stops at the first error. For user input, you often want every problem at once. Parse each field, keep the errors, and build the valid type only if there are none.

```rust
#[derive(Debug, PartialEq)]
enum FieldError {
    EmptyName,
    BadReps(i64),
}

#[derive(Debug)]
struct NewSet {
    exercise: String,
    reps: u16,
}

fn parse_set(name: &str, reps: i64) -> Result<NewSet, Vec<FieldError>> {
    let mut errors = Vec::new();

    let name = name.trim();
    if name.is_empty() {
        errors.push(FieldError::EmptyName);
    }
    let reps = match u16::try_from(reps) {
        Ok(r @ 1..=100) => Some(r),
        _ => {
            errors.push(FieldError::BadReps(reps));
            None
        }
    };

    match reps {
        Some(reps) if errors.is_empty() => Ok(NewSet { exercise: name.to_string(), reps }),
        _ => Err(errors),
    }
}

fn main() {
    assert_eq!(parse_set("squat", 5).unwrap().reps, 5);
    assert_eq!(parse_set("squat", 5).unwrap().exercise, "squat");
    assert_eq!(
        parse_set(" ", 0).unwrap_err(),
        vec![FieldError::EmptyName, FieldError::BadReps(0)]
    );
}
```

## Typestate: put the state machine in the type

A workout plan moves Draft → Published → Archived. You can only add exercises to a draft. With a runtime enum, calling `add_exercise` on a published plan is a runtime error. With **typestate**, it is a compile error.

```rust
use std::marker::PhantomData;

struct Draft;
struct Published;

struct Plan<State> {
    exercises: Vec<String>,
    state: PhantomData<State>,
}

impl Plan<Draft> {
    fn new() -> Self {
        Plan { exercises: Vec::new(), state: PhantomData }
    }

    fn add(&mut self, exercise: &str) {
        self.exercises.push(exercise.to_string());
    }

    // Consumes the draft. Returns it unchanged on failure.
    fn publish(self) -> Result<Plan<Published>, Self> {
        if self.exercises.is_empty() {
            return Err(self);
        }
        Ok(Plan { exercises: self.exercises, state: PhantomData })
    }
}

impl<S> Plan<S> {
    fn len(&self) -> usize {
        self.exercises.len()
    }
}

fn main() {
    let mut plan = Plan::new();
    plan.add("squat");
    let published = plan.publish().ok().unwrap();
    assert_eq!(published.len(), 1);
}
```

How it works:

- `Draft` and `Published` are zero-sized marker types. `PhantomData<State>` lets the struct mention `State` without storing one. The markers cost nothing at runtime.
- `impl Plan<Draft>` methods exist only on drafts.
- A transition takes `self` by value and returns a different type. The old value is moved, so you cannot keep using the draft by accident.

Calling a draft-only method on a published plan fails to compile:

```rust,compile_fail
use std::marker::PhantomData;

struct Draft;
struct Published;

struct Plan<State> {
    exercises: Vec<String>,
    state: PhantomData<State>,
}

impl Plan<Draft> {
    fn add(&mut self, exercise: &str) {
        self.exercises.push(exercise.to_string());
    }
}

fn main() {
    let mut p: Plan<Published> = Plan { exercises: vec![], state: PhantomData };
    p.add("dips");
}
```

```text
error[E0599]: no method named `add` found for struct `Plan<Published>` in the current scope
```

### When typestate fits, and when it does not

Typestate shines when the state is known at compile time, in one flow of code: builders, connection setup (`Unauthenticated` → `Authenticated`), protocol handshakes.

It does not fit an event-sourced aggregate. The state of a plan comes from *replaying events loaded at runtime*. The compiler cannot know whether the stream ends in `PlanPublished`. So the capstone's aggregates use a runtime enum (`PlanState::Draft { .. }`, `PlanState::Published { .. }`) and `decide` returns `Err(PlanError::NotEditable)` for invalid transitions.

> **Idiom:** Typestate for compile-time flows. Runtime enums for state that comes from data. Do not force one into the other.

Typestate does help at the edges of the capstone. For example, a command builder can make "send" available only after all required fields are set.

## Further reading

- [Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/) by Alexis King. The examples are Haskell; the idea is universal.
- [Rust API Guidelines: C-NEWTYPE](https://rust-lang.github.io/api-guidelines/type-safety.html#c-newtype)
- [The Rust Book, ch. 18.3: Encoding states and behavior as types](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)
- [std::marker::PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)

## Key points

- A newtype is a zero-cost distinct type. Use it for ids, units, and any value with rules.
- Parse, don't validate: a private field plus a fallible constructor makes invalid values unrepresentable.
- Parse at the edge of the system. Inside, functions take valid types and never re-check.
- Choose representations that remove bad states (grams as `u32`, half-points as `u8`).
- Typestate moves a lifecycle into the type system. Use it for compile-time flows, not for state replayed from data.
