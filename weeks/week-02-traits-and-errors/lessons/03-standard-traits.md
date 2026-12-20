# Lesson 3: The standard traits

## What you will learn

- Derive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`, and `Default`, and know what each derive generates.
- Implement `Display` by hand.
- Keep `Eq`, `Hash`, and `Ord` consistent with each other.
- Explain why `f64` is `PartialEq` but not `Eq`.

## Derive first, hand-write when the meaning differs

Most standard traits can be derived. A derive generates the obvious, field-by-field impl.

```rust
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct SetNumber(u32);

fn main() {
    let a = SetNumber(1);
    let b = a; // Copy: `a` is still usable.
    assert_eq!(a, b);
    assert!(SetNumber(1) < SetNumber(2));
    assert_eq!(SetNumber::default(), SetNumber(0));

    let mut seen = HashSet::new();
    seen.insert(a);
    assert!(seen.contains(&SetNumber(1)));
    println!("{a:?}"); // prints: SetNumber(1)
}
```

> **Coming from Kotlin/Swift:** A Kotlin `data class` gives you `equals`, `hashCode`, `toString`, and `copy` all at once. Swift synthesizes `Equatable`, `Hashable`, and `Codable` on request. Rust is like Swift: you opt in to each trait by name. Nothing is implied.

> **Idiom:** For public types, derive `Debug` always. Derive `Clone`, `PartialEq`, `Eq`, `Hash`, and `Default` when they make sense. The Rust API Guidelines call this "eagerly implement common traits" ([C-COMMON-TRAITS](https://rust-lang.github.io/api-guidelines/interoperability.html#c-common-traits)). Downstream crates cannot add them later because of the orphan rule.

## `Debug` and `Display`

`Debug` (`{:?}`) is for developers. Derive it. `{:#?}` pretty-prints over several lines.

`Display` (`{}`) is for users. It cannot be derived, because only you know what a user should see. Implementing `Display` also gives you `.to_string()` for free, through a blanket impl of `ToString`.

```rust
use std::fmt;

#[derive(Debug)]
struct Weight {
    grams: u32,
}

impl fmt::Display for Weight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kg = self.grams / 1000;
        let rest = self.grams % 1000;
        write!(f, "{kg}.{rest:03} kg")
    }
}

fn main() {
    let w = Weight { grams: 82_500 };
    assert_eq!(w.to_string(), "82.500 kg");
    assert_eq!(format!("{w:?}"), "Weight { grams: 82500 }");
}
```

`write!` returns `fmt::Result`. Return it directly. Do not `unwrap` it inside `fmt`.

> **Pitfall:** Calling `self.to_string()` or `format!("{self}")` inside your own `Display::fmt`. It recurses forever and overflows the stack.

## `Clone` and `Copy`

`Clone` is an explicit, possibly expensive copy: `.clone()`. `Copy` is an implicit bitwise copy. With `Copy`, assignment copies instead of moving.

A type can be `Copy` only if all its fields are `Copy` and it has no `Drop` impl. `String` and `Vec` are not `Copy`: copying the pointer bits would make two owners of one heap buffer.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct Named {
    name: String,
}

fn main() {
    let p = Point { x: 1.0, y: 2.0 };
    let q = p; // copied
    assert_eq!(p, q);

    let n = Named { name: "squat".into() };
    let m = n.clone(); // explicit: allocates a new String
    assert_eq!(n, m);
}
```

> **Pitfall:** Making a type `Copy` is a semver promise. Removing `Copy` later breaks every caller who relied on implicit copies. Add it to small value types (ids, units, coordinates), not to "anything that happens to qualify".

## Equality: `PartialEq` and `Eq`

`PartialEq` gives you `==` and `!=`. It already promises symmetry and transitivity. `Eq` is a marker with no methods. It adds one more promise: equality is *reflexive*, so `a == a` for every value.

`f64` breaks that promise: `f64::NAN != f64::NAN`. So `f64` is `PartialEq` but not `Eq`. Any struct with an `f64` field cannot derive `Eq`.

```rust,compile_fail
#[derive(PartialEq, Eq)]
struct Load {
    kg: f64,
}

fn main() {}
```

```text
error[E0277]: the trait bound `f64: Eq` is not satisfied
```

Why it matters: `HashMap` keys and `BTreeMap` keys need `Eq`. A NaN key could be inserted but never found again. The capstone stores weights as whole grams (`u32`) partly for this reason: it makes them `Eq`, `Hash`, and `Ord`.

## `Hash` must agree with `Eq`

The contract: if `a == b`, then `hash(a) == hash(b)`. If you write `PartialEq` by hand, write `Hash` by hand too, using the same notion of "same".

```rust
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

/// An exercise name compared without regard to ASCII case.
#[derive(Debug)]
struct Name(String);

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for Name {}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        for byte in self.0.bytes() {
            state.write_u8(byte.to_ascii_lowercase());
        }
    }
}

fn main() {
    let mut set = HashSet::new();
    set.insert(Name("Squat".into()));
    assert!(set.contains(&Name("SQUAT".into())));
}
```

If you derived `Hash` here, `"Squat"` and `"SQUAT"` would be equal but hash differently. The set would hold both. No error, no panic: just wrong answers. Clippy warns about one variant of this mistake (`derived_hash_with_manual_eq`).

## Ordering: `PartialOrd` and `Ord`

`PartialOrd` gives you `<`, `<=`, `>`, `>=` and `partial_cmp`, which returns `Option<Ordering>`. `None` means "not comparable", as with NaN. `Ord` gives a total order: `cmp` returns `Ordering` with no `Option`. `sort()`, `BTreeMap`, and `max()` need `Ord`.

Derived `Ord` on a struct compares fields in declaration order. On an enum, it orders by variant first (declaration order), then by the variant's fields. Write it by hand when that order is wrong.

```rust
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
struct Lift {
    weight_grams: u32,
    reps: u32,
}

// Heavier first. For equal weight, more reps first.
impl Ord for Lift {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .weight_grams
            .cmp(&self.weight_grams)
            .then_with(|| other.reps.cmp(&self.reps))
    }
}

impl PartialOrd for Lift {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut lifts = vec![
        Lift { weight_grams: 100_000, reps: 3 },
        Lift { weight_grams: 120_000, reps: 1 },
        Lift { weight_grams: 100_000, reps: 5 },
    ];
    lifts.sort();
    assert_eq!(lifts[0].weight_grams, 120_000);
    assert_eq!(lifts[1].reps, 5);
}
```

> **Idiom:** When you hand-write `Ord`, make `partial_cmp` return `Some(self.cmp(other))`. Then the two can never disagree. Clippy enforces this (`non_canonical_partial_ord_impl`).

For one-off orders, you often do not need a trait impl at all. `sort_by_key(|l| std::cmp::Reverse(l.weight_grams))` or `sort_by(|a, b| ...)` is enough. Implement `Ord` when the order is the *natural* one for the type.

## `Default`

`Default::default()` produces a "zero" or "empty" value. Derive it when every field's default is right. Write it by hand otherwise.

```rust
#[derive(Debug, PartialEq)]
struct RestTimer {
    seconds: u32,
    sound: bool,
}

impl Default for RestTimer {
    fn default() -> Self {
        Self { seconds: 90, sound: true }
    }
}

fn main() {
    let quiet = RestTimer { sound: false, ..Default::default() };
    assert_eq!(quiet, RestTimer { seconds: 90, sound: false });
}
```

The `..Default::default()` struct-update syntax fills the remaining fields. For an enum, derive `Default` and mark one variant `#[default]`. The capstone uses that for each aggregate's state: `Initial` is the state before the first event.

```rust
#[derive(Debug, Default, PartialEq)]
enum PlanStatus {
    #[default]
    Initial,
    Draft,
    Published,
}

fn main() {
    assert_eq!(PlanStatus::default(), PlanStatus::Initial);
    let _ = (PlanStatus::Draft, PlanStatus::Published);
}
```

> **Pitfall:** Clippy's `new_without_default` lint fires when a type has `pub fn new() -> Self` with no arguments but no `Default`. Add `impl Default` that calls `new()`.

## Further reading

- [std::fmt](https://doc.rust-lang.org/std/fmt/index.html): format specifiers in full.
- [std::cmp](https://doc.rust-lang.org/std/cmp/index.html): `PartialEq`, `Eq`, `PartialOrd`, `Ord`.
- [std::hash::Hash](https://doc.rust-lang.org/std/hash/trait.Hash.html): read the "Hash and Eq" section.
- [Rust API Guidelines: Interoperability](https://rust-lang.github.io/api-guidelines/interoperability.html)

## Key points

- Derive the common traits eagerly on public types. `Debug` always.
- `Display` is for users and is hand-written. It gives you `to_string()`.
- `Copy` means implicit bitwise copies. Use it for small value types only. It is a public promise.
- `Eq`, `Hash`, and `Ord` must agree with `PartialEq`. Hand-write them together or not at all.
- `f64` is not `Eq` or `Ord` because of NaN. Store money, weights, and ids as integers or newtypes.
