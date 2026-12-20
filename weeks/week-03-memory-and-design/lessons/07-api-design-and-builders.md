# Lesson 7 — API design: the Rust API Guidelines and the builder pattern

**What you will learn**

- The parts of the Rust API Guidelines that come up in every code review.
- How to choose parameter types: borrow, own, or accept `impl Into<_>` / `impl AsRef<_>`.
- Which traits to implement on your public types, and why.
- How to write a builder (consuming vs `&mut`), and when `Default` with struct update syntax is enough.
- How private fields, `#[must_use]`, and typestate keep an API hard to misuse.

The [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) are a
checklist written by the library team. Each rule has an ID such as `C-CONV`.
Senior reviewers quote them. This lesson covers the rules you will use most.

## Naming (C-CASE, C-CONV, C-GETTER, C-ITER)

Types and traits are `UpperCamelCase`. Functions, methods, modules, and
variables are `snake_case`. Constants are `SCREAMING_SNAKE_CASE`. Acronyms
are words: `Uuid`, `HttpClient`, not `UUID` or `HTTPClient`.

Conversion method prefixes tell the caller the cost:

| Prefix | Cost | Ownership | Example |
|---|---|---|---|
| `as_` | free | borrowed → borrowed | `str::as_bytes`, `Email::as_str` |
| `to_` | expensive | borrowed → owned | `str::to_lowercase`, `to_string` |
| `into_` | variable | owned → owned (consumes `self`) | `String::into_bytes`, `Vec::into_boxed_slice` |

Getters drop the `get_` prefix: `plan.name()`, not `plan.get_name()`. Use
`get` only when there is one obvious thing to get (`map.get(&k)`).

Collections offer `iter()` (yields `&T`), `iter_mut()` (yields `&mut T`), and
`into_iter()` (yields `T`). Also implement `IntoIterator` for `&Collection`
so `for x in &c` works (exercise 3.19).

> **Coming from Java/Kotlin:** no `getName()` / `setName()`. Fields are
> private, a getter has the field's name, and setters are rare. You usually
> change state through a method that means something (`plan.publish()`).

## Parameter types: be generous in what you accept

**Borrow if you only read.** Take `&str`, not `&String`; `&[T]`, not `&Vec<T>`.
A `&String` argument forces callers with a `&str` to allocate.

**Take ownership if you store.** If the function keeps the value, take
`String`. The caller decides whether to move or clone. Taking `&str` and
calling `.to_string()` inside hides a clone the caller cannot avoid.

**Accept conversions for convenience.** `impl Into<String>` accepts `&str`,
`String`, and `Box<str>`. `impl AsRef<Path>` accepts `&str`, `String`, and
`PathBuf`.

```rust
use std::path::Path;

pub struct Exercise {
    name: String,
}

impl Exercise {
    // Stores the name: take ownership, but accept anything that converts.
    pub fn new(name: impl Into<String>) -> Self {
        Exercise { name: name.into() }
    }

    // Only reads: return a borrow.
    pub fn name(&self) -> &str {
        &self.name
    }
}

// Only reads the path: accept anything path-like.
pub fn file_label(path: impl AsRef<Path>) -> String {
    path.as_ref().display().to_string()
}

fn main() {
    let a = Exercise::new("Back Squat"); // &str
    let b = Exercise::new(String::from("Bench")); // String, moved, no copy
    println!("{} {} {}", a.name(), b.name(), file_label("events.jsonl"));
}
```

> **Pitfall:** generic parameters (`impl Into<String>`) are monomorphized.
> Each caller type makes a copy of the function. For a large function, write a
> small generic wrapper that converts and calls a non-generic inner function.

**Return concrete types** when you can (`std::slice::Iter<'_, T>`), or
`impl Trait` when the real type is unnameable (closures, long adapter
chains). Avoid `Box<dyn Trait>` returns unless you need run-time choice.

## Implement the common traits (C-COMMON-TRAITS)

Users cannot add standard trait impls to your types later (the orphan rule).
So add every one that makes sense, eagerly:

- `Debug` — on every public type, always.
- `Clone`, `Copy` (small plain values), `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` when meaningful.
- `Default` when there is a natural empty value.
- `Display` for types users print (IDs, errors, money, weights).
- `From` / `TryFrom` for conversions (C-CONV-TRAITS). Implement `From`, never `Into`; the blanket impl gives you `Into`.
- `FromStr` for types parsed from text (and `clap` uses it, lesson 9).
- `AsRef<str>` / `AsRef<[u8]>` for string-like or byte-like newtypes.
- `serde::Serialize` / `Deserialize` behind an optional `serde` feature (C-SERDE) for library crates.
- Error types implement `std::error::Error` and are `Send + Sync + 'static` (C-GOOD-ERR).

> **Pitfall:** `#[derive(Clone)]` on a generic struct adds `T: Clone` to the
> impl, even when only an `Rc<T>` field needs cloning. Write the impl by hand
> when the bound is wrong (exercise 3.3).

## Future-proofing (C-STRUCT-PRIVATE, C-SEALED)

Public fields are a promise. You can never add a validation rule, change the
representation, or add a field without breaking users. Keep fields private
and expose constructors and getters. Two tools help:

- `#[non_exhaustive]` on a public struct or enum lets you add fields or
  variants later. Other crates must use a wildcard arm and cannot build the
  struct with a literal. (Inside your own crate nothing changes.) Week 6
  covers semver in depth.
- `#[must_use]` on a type or function warns when a caller ignores the result.
  Builders, guards, and `Result` use it.

## The builder pattern

Rust has no named arguments, no default argument values, and no overloading.
A constructor with seven parameters is unreadable:
`Plan::new("5x5", None, true, 90, None, Vec::new(), Unit::Kg)`. A **builder**
gives names and defaults.

```rust
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct PlannedExercise {
    exercise: String,
    sets: u8,
    reps: u8,
    load_kg: Option<f32>,
    rest: Duration,
}

#[derive(Debug, PartialEq)]
pub enum PlanError {
    ZeroSets,
    ZeroReps,
}

#[derive(Debug, Clone)]
#[must_use = "call `.build()` to get a PlannedExercise"]
pub struct PlannedExerciseBuilder {
    exercise: String,
    sets: u8,
    reps: u8,
    load_kg: Option<f32>,
    rest: Duration,
}

impl PlannedExercise {
    pub fn builder(exercise: impl Into<String>) -> PlannedExerciseBuilder {
        PlannedExerciseBuilder {
            exercise: exercise.into(),
            sets: 3,
            reps: 10,
            load_kg: None,
            rest: Duration::from_secs(90),
        }
    }
}

impl PlannedExerciseBuilder {
    pub fn sets(mut self, sets: u8) -> Self {
        self.sets = sets;
        self
    }
    pub fn reps(mut self, reps: u8) -> Self {
        self.reps = reps;
        self
    }
    pub fn load_kg(mut self, kg: f32) -> Self {
        self.load_kg = Some(kg);
        self
    }
    pub fn rest(mut self, rest: Duration) -> Self {
        self.rest = rest;
        self
    }
    pub fn build(self) -> Result<PlannedExercise, PlanError> {
        if self.sets == 0 {
            return Err(PlanError::ZeroSets);
        }
        if self.reps == 0 {
            return Err(PlanError::ZeroReps);
        }
        Ok(PlannedExercise {
            exercise: self.exercise,
            sets: self.sets,
            reps: self.reps,
            load_kg: self.load_kg,
            rest: self.rest,
        })
    }
}

fn main() {
    let squat = PlannedExercise::builder("Back Squat")
        .sets(5)
        .reps(5)
        .load_kg(100.0)
        .rest(Duration::from_secs(180))
        .build()
        .expect("valid plan");
    println!("{squat:?}");
    println!("{:?}", PlannedExercise::builder("Plank").reps(0).build());
}
```

Design notes:

- **Required values go in `builder(...)`**; optional ones get setters with defaults.
- **Validation lives in `build`**, which returns `Result`. The finished type is always valid.
- **Consuming setters (`self -> Self`)** chain well in one expression and let
  `build(self)` move fields without cloning. Deriving `Clone` lets callers keep
  a template builder.
- **`&mut self -> &mut Self` setters** suit builders you configure in steps
  (`if verbose { b.verbose(true); }`), but `build(&self)` must then clone.
  `std::process::Command` uses this style.

> **Coming from Kotlin/Swift:** you would write
> `PlannedExercise(exercise = "Squat", sets = 5)` with default parameters.
> The builder is the Rust replacement. For simple, always-valid config, the
> next pattern is lighter.

### Lighter option: `Default` + struct update syntax

When every combination of fields is valid and fields can be public:

```rust
#[derive(Debug, Clone)]
pub struct ProjectionConfig {
    pub batch_size: usize,
    pub checkpoint_every: usize,
    pub verbose: bool,
}

impl Default for ProjectionConfig {
    fn default() -> Self {
        ProjectionConfig { batch_size: 500, checkpoint_every: 1_000, verbose: false }
    }
}

fn main() {
    let cfg = ProjectionConfig { verbose: true, ..Default::default() };
    println!("{cfg:?}");
}
```

### Stronger option: typestate builders

If a value is *required* but cannot be a `builder(...)` argument (for
example, it is chosen late), encode it in the type. `build()` then exists
only on the "complete" state, and forgetting a field is a compile error.
Week 2 introduced typestate; exercise 3.18 applies it to a builder.

## Further reading

- [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html) — read it in full once.
- [Rust Design Patterns: Builder](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html)
- [Elegant Library APIs in Rust (Pascal Hertleif)](https://deterministic.space/elegant-apis-in-rust.html)

## Key points

- `as_` is free, `to_` allocates, `into_` consumes. Getters have no `get_` prefix.
- Borrow parameters you only read; take ownership of what you store; use `impl Into` / `impl AsRef` for convenience.
- Eagerly implement `Debug`, `Clone`, `PartialEq`, `Default`, `Display`, and `From` where they make sense.
- Private fields and constructors keep your options open. `#[non_exhaustive]` and `#[must_use]` help.
- Builders give names and defaults. Validate in `build`, return `Result`, and prefer consuming setters.
- Use `Default` + `..Default::default()` for simple config, and typestate when a missing field must be a compile error.
