# Lesson 09 — API stability, semver, and documentation

## What you will learn

- What semantic versioning means for a Rust crate, and what counts as a breaking change.
- How `#[non_exhaustive]`, sealed traits, and private fields keep room to evolve.
- How to write rustdoc that teaches: summaries, examples, `# Errors`, `# Panics`, `# Safety`.
- How doc tests keep examples correct.
- How to check for accidental breaking changes before you publish.

## Why this is a senior topic

A junior engineer asks "does it work?". A senior engineer also asks "what can I change later without breaking anyone?". Every `pub` item is a promise. In a service, the promise is to other crates in the workspace. In a library, it is to strangers. In an event-sourced system, your **events are an API too**: other services and your future self read them for years (lesson 11).

## Semantic versioning in Cargo

Cargo uses semver: `MAJOR.MINOR.PATCH`.

- **PATCH** (1.4.2 → 1.4.3): bug fixes only.
- **MINOR** (1.4.2 → 1.5.0): new features, backwards compatible.
- **MAJOR** (1.4.2 → 2.0.0): breaking changes.

Cargo treats `serde = "1.0.200"` as `^1.0.200`: any `1.x.y` at or above it. So a minor release of your crate reaches every user on their next `cargo update`. For `0.x` versions, the left-most non-zero number acts as the major: `0.7 → 0.8` is breaking.

### What breaks users

Some breaking changes are obvious. Many are not. From the [Cargo semver reference](https://doc.rust-lang.org/cargo/reference/semver.html):

| Change | Breaking? | Why |
|---|---|---|
| Remove or rename a `pub` item | Yes | Callers no longer compile. |
| Add a public field to a struct with all-public fields | Yes | Struct literals `S { a, b }` no longer compile. |
| Add a variant to a public enum | Yes | Exhaustive `match` no longer compiles. |
| Add a method to a public trait without a default | Yes | Every implementor breaks. |
| Add a trait impl for an existing type | Sometimes | Can cause ambiguity in method resolution or inference. |
| Tighten a generic bound (`T` → `T: Clone`) | Yes | Callers with non-`Clone` types break. |
| Make a type lose `Send` or `Sync` | Yes | Often by accident, by adding an `Rc` field. |
| Bump a public dependency's major version | Yes | Its types appear in your API. |
| Add a new `pub fn` | No (minor) | |
| Loosen a bound | No (minor) | |

The `Send`/`Sync` row deserves attention. Auto traits leak through your types. Adding a `Rc<...>` or a raw pointer field to a private part of a public struct silently removes `Send`. Users' `tokio::spawn` calls then fail to compile. Guard against it with a compile-time assertion in your tests:

```rust
pub struct EventStoreClient {
    endpoint: String,
}

fn assert_send_sync<T: Send + Sync>() {}

const _: () = {
    // Fails to compile if the type ever loses Send or Sync.
    let _ = assert_send_sync::<EventStoreClient>;
};
```

## Leaving room to grow

### `#[non_exhaustive]`

```rust
#[derive(Debug)]
#[non_exhaustive]
pub enum AppendError {
    WrongExpectedRevision { expected: u64, actual: u64 },
    StreamDeleted,
    Unavailable,
}
```

Outside your crate, users cannot match it exhaustively. They must add a wildcard arm:

```rust,ignore
match err {
    AppendError::WrongExpectedRevision { .. } => retry(),
    AppendError::StreamDeleted => give_up(),
    _ => fail(), // required outside the defining crate
}
```

Adding a variant later is then a minor change. On a struct, `#[non_exhaustive]` stops other crates from building it with a literal or destructuring it without `..`, so you can add fields.

Use it on error enums and config structs that will grow. Do not use it on enums whose variants are the whole point, such as a domain's set of states, where you *want* every caller to handle a new variant. A compile error there is a feature.

> **Pitfall:** `#[non_exhaustive]` has no effect inside the defining crate. Your own tests will not show you the wildcard requirement. In a workspace, that means it does affect other workspace crates.

### Private fields and constructors

A struct with private fields and a `new` (or a builder) can gain fields freely. This is the default you want for anything except plain data carriers.

### Sealed traits

Sometimes you want users to *use* a trait but not *implement* it, so you can add methods later. Seal it with a private supertrait:

```rust
mod private {
    pub trait Sealed {}
}

/// Implemented only by this crate's event types.
pub trait DomainEvent: private::Sealed {
    fn event_type(&self) -> &'static str;
}

pub struct SetLogged;

impl private::Sealed for SetLogged {}

impl DomainEvent for SetLogged {
    fn event_type(&self) -> &'static str {
        "SetLogged"
    }
}
```

Other crates cannot name `private::Sealed`, so they cannot implement `DomainEvent`. You can now add methods to it in a minor release.

## Checking for breaking changes

`cargo-semver-checks` compares your crate's public API against the last published version and reports breaking changes. It catches removed items, new enum variants, lost auto traits, and more. Run it in CI before every release of a library crate. For workspace-internal crates, a review checklist is usually enough.

## Documentation with rustdoc

`cargo doc --open` builds HTML docs from `///` comments. Good docs follow a fixed shape (see the [API Guidelines on documentation](https://rust-lang.github.io/api-guidelines/documentation.html)):

```rust
/// Estimates a one-rep max in kilograms with the Epley formula.
///
/// Returns `kg * (1 + reps / 30)`, where `kg = load_grams / 1000`.
/// One rep returns the load itself.
///
/// # Examples
///
/// ```
/// use liftlog_domain::epley_kg;
///
/// let estimate = epley_kg(100_000, 5)?;
/// assert!((estimate - 116.67).abs() < 0.01);
/// # Ok::<(), String>(())
/// ```
///
/// # Errors
///
/// Returns an error if `reps` is 0.
pub fn epley_kg(load_grams: u32, reps: u16) -> Result<f64, String> {
    if reps == 0 {
        return Err("reps must be at least 1".into());
    }
    let kg = f64::from(load_grams) / 1000.0;
    Ok(if reps == 1 {
        kg
    } else {
        kg * (1.0 + f64::from(reps) / 30.0)
    })
}
```

The conventions:

- **First line:** one sentence summary. It appears in module listings.
- **`# Examples`:** at least one. It is compiled and run by `cargo test` as a **doc test**, so it cannot go stale.
- **`# Errors`:** when it returns `Result`, say when it fails.
- **`# Panics`:** when it can panic, say when.
- **`# Safety`:** on every `unsafe fn`, the caller's obligations.
- Lines starting with `# ` inside a doc test are compiled but hidden from the rendered docs. Use them for setup. `Ok::<(), E>(())` at the end lets you use `?` in examples.
- Code blocks can be marked `no_run` (compile, do not run), `should_panic`, `compile_fail`, or `ignore`.
- **Intra-doc links:** `` [`Load::kg`] `` links to that item and is checked by rustdoc.

Module and crate docs use `//!` at the top of the file. Write a crate-level overview with an example of the main use case.

Enforce documentation with lints in `lib.rs` for library crates:

```rust
#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
```

> **Idiom:** Write the doc example first. If the example is awkward to write, the API is awkward to use. Fix the API.

## Deprecation

Do not delete public items in a minor release. Mark them:

```rust
#[deprecated(since = "1.4.0", note = "use `epley_kg` instead")]
pub fn one_rep_max(load_grams: u32, reps: u16) -> f64 {
    epley_kg(load_grams, reps).unwrap_or(0.0)
}
```

Users get a warning with your note. Remove the item in the next major version.

Further reading: [Cargo — SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html), [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/), [The rustdoc book](https://doc.rust-lang.org/rustdoc/), [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks).

## Key points

- Every `pub` item is a promise. Know which changes are breaking, including lost `Send`/`Sync`.
- Use `#[non_exhaustive]` on growing error enums and config structs, not on core domain states.
- Private fields, constructors, and sealed traits keep room to evolve.
- Document with a summary, examples, and `# Errors`, `# Panics`, `# Safety` sections.
- Doc tests compile and run your examples, so docs stay correct.
- Deprecate first, remove in the next major version.
