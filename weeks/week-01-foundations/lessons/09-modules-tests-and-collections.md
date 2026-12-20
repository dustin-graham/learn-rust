# Lesson 09: Modules, Tests, `Vec`, and `HashMap`

**What you will learn**

- How to split a crate into modules and files, and control visibility with `pub`.
- How `use`, `crate::`, `super::`, and `self::` paths work.
- How to write unit tests, doc tests, and integration tests, and run them selectively.
- The everyday `Vec<T>` API and how ownership applies to its elements.
- The everyday `HashMap<K, V>` API, including the entry API.

## Modules

A **module** is a named scope for items: functions, structs, enums, constants, other modules. Modules organize code and control what is visible.

```rust
mod exercise {
    pub struct Exercise {
        pub name: String,
        muscle: String, // private
    }

    impl Exercise {
        pub fn new(name: &str, muscle: &str) -> Self {
            Self {
                name: name.to_string(),
                muscle: normalize(muscle),
            }
        }

        pub fn muscle(&self) -> &str {
            &self.muscle
        }
    }

    fn normalize(s: &str) -> String {
        // private helper: invisible outside `exercise`
        s.trim().to_lowercase()
    }
}

fn main() {
    let e = exercise::Exercise::new("Squat", " Quads ");
    println!("{} trains {}", e.name, e.muscle());
}
```

Visibility rules:

- Everything is **private by default**. Private means visible in the current module and its children.
- `pub` makes an item visible to the parent module, and further if every module on the path is `pub` too.
- A `pub struct` can still have private fields. Then code outside the module cannot build it with `Exercise { ... }`. It must call `new`. This is how you protect invariants.
- Enum variants and their fields are public whenever the enum is public.
- `pub(crate)` means "visible anywhere in this crate, but not to other crates". Week 3 covers the finer options.

> **Coming from Kotlin/Java:** Rust's default is the opposite of Kotlin's `public`-by-default. A module is closer to a Kotlin file plus `internal`, or a Java package with package-private members. There are no `protected` members, because there is no inheritance.

### Modules in files

Real crates put each module in its own file. In `src/lib.rs` (or `src/main.rs`):

```rust,ignore
mod exercise;   // loads src/exercise.rs
mod plan;       // loads src/plan.rs, or src/plan/mod.rs
pub mod session; // public: other crates can use liftlog_domain::session
```

A module with submodules uses a folder:

```text
src/
  lib.rs          mod plan;
  plan.rs         mod validation;   (the `plan` module itself)
  plan/
    validation.rs (the `plan::validation` module)
```

The older layout `src/plan/mod.rs` also works. Prefer `plan.rs` plus `plan/`: your editor tabs then show useful names instead of many `mod.rs` files.

> **Pitfall:** A file is not part of your crate until some parent declares it with `mod name;`. If you create `src/session.rs` and forget `mod session;` in `lib.rs`, the compiler never reads it. No error, just silence.

### Paths and `use`

```rust
mod planning {
    pub mod exercise {
        #[derive(Debug)]
        pub struct ExerciseId(pub u32);
    }

    pub mod plan {
        use super::exercise::ExerciseId; // sibling module, relative path

        #[derive(Debug)]
        pub struct Plan {
            pub exercises: Vec<ExerciseId>,
        }

        pub fn single(id: u32) -> Plan {
            Plan {
                exercises: vec![ExerciseId(id)],
            }
        }
    }
}

use crate::planning::plan::{self, Plan}; // absolute path from the crate root

fn main() {
    let p: Plan = plan::single(7);
    println!(
        "{} exercise(s), first id {}",
        p.exercises.len(),
        p.exercises[0].0
    );
}
```

| Path start | Means |
|---|---|
| `crate::` | the root of the current crate |
| `super::` | the parent module |
| `self::` | the current module |
| a crate name (`std::`, `uuid::`) | an external crate |

`use` brings a name into scope. It does not load anything; `mod` does that.

> **Idiom:** Import functions through their parent module (`use std::mem;` then `mem::swap(...)`), so call sites show where they come from. Import types, traits, and enums directly (`use std::collections::HashMap;`).

`pub use` re-exports a name. A crate root often does this to offer a flat public API over a deep internal layout:

```rust,ignore
// src/lib.rs
mod exercise;
pub use exercise::{Exercise, ExerciseCommand, ExerciseEvent};
```

## Tests

Rust has a test runner built in. No JUnit, no XCTest setup.

### Unit tests

By convention, unit tests live in a `tests` module at the bottom of the file they test:

```rust
pub fn estimated_one_rep_max(weight_kg: f64, reps: u32) -> f64 {
    match reps {
        0 => 0.0,
        1 => weight_kg,
        n => weight_kg * (1.0 + f64::from(n) / 30.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_rep_is_the_weight() {
        assert_eq!(estimated_one_rep_max(180.0, 1), 180.0);
    }

    #[test]
    fn ten_reps_uses_epley() {
        let e1rm = estimated_one_rep_max(100.0, 10);
        assert!((e1rm - 133.333).abs() < 0.001, "got {e1rm}");
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn indexing_past_the_end_panics() {
        let v: Vec<u32> = Vec::new();
        let _ = v[0];
    }

    #[test]
    fn tests_can_return_result() -> Result<(), std::num::ParseIntError> {
        let reps: u32 = "5".parse()?;
        assert_eq!(reps, 5);
        Ok(())
    }
}
```

- `#[cfg(test)]` compiles the module only for `cargo test`. Release builds do not contain it.
- `use super::*;` imports everything from the parent module, private items included. Unit tests can test private functions.
- `assert!(cond)`, `assert_eq!(left, right)`, and `assert_ne!` panic on failure. All take an optional format message.
- `#[should_panic]` passes only if the test panics.
- A test may return `Result`. Then `?` works inside it.

Run tests:

```bash
cargo test                      # everything
cargo test one_rep              # tests whose path contains "one_rep"
cargo test tests::single        # a more specific path
cargo test -- --nocapture       # show println! output
```

> **Idiom:** Name tests as sentences about behaviour: `cannot_publish_empty_plan`, not `test_publish_2`. The test output becomes a readable spec. The capstone tests use the given-when-then shape: given past events, when a command arrives, then expect these events or this error.

### Doc tests

Code blocks in `///` doc comments are compiled and run by `cargo test`. Your examples can never go stale.

````rust
/// Returns the training volume of one set.
///
/// ```
/// let v = liftlog_domain::volume(100.0, 5);
/// assert_eq!(v, 500.0);
/// ```
pub fn volume(weight_kg: f64, reps: u32) -> f64 {
    weight_kg * f64::from(reps)
}
````

Doc tests run as if they were outside your crate. They see only public items, and they must name the crate. They are the best kind of documentation: an example that is guaranteed to work. Mark a block ` ```text ` when it is not code, ` ```no_run ` when it must compile but not run, and ` ```ignore ` to skip it entirely.

### Integration tests

Files in a top-level `tests/` folder are integration tests. Each file is compiled as a separate crate that uses your library like any other caller.

```text
liftlog-domain/
  src/lib.rs
  tests/
    exercise_lifecycle.rs
```

Integration tests can use only the public API. Week 5 uses them for HTTP and database tests.

## `Vec<T>`

`Vec<T>` is a growable array on the heap. It is the default collection.

```rust
fn main() {
    let mut reps: Vec<u32> = Vec::new();
    assert!(reps.is_empty());
    reps.push(5);
    reps.push(5);
    reps.push(3);

    let warmups = vec![10, 8, 5]; // the vec! macro
    let mut all = Vec::with_capacity(10); // avoids reallocations
    all.extend_from_slice(&warmups);
    all.extend(reps.iter()); // copies u32s out of `reps`

    assert_eq!(all.len(), 6);
    assert_eq!(all[0], 10); // panics if out of bounds
    assert_eq!(all.get(99), None); // returns Option<&u32>
    assert_eq!(all.first(), Some(&10));
    assert_eq!(all.pop(), Some(3)); // removes the last element
    assert!(all.contains(&8));

    all.retain(|&r| r >= 5); // keep only matching elements
    all.sort_unstable();
    all.dedup(); // removes consecutive duplicates
    assert_eq!(all, [5, 8, 10]);

    all.insert(0, 1); // O(n): shifts everything right
    all.remove(0); // O(n): shifts everything left
    all.swap_remove(0); // O(1): moves the last into the gap
    println!("{all:?}, capacity {}", all.capacity());
}
```

Costs to remember:

| Operation | Cost |
|---|---|
| `push`, `pop` | O(1) amortized |
| `v[i]`, `get(i)` | O(1) |
| `insert(i, x)`, `remove(i)` | O(n) |
| `swap_remove(i)` | O(1), but changes the order |
| `contains` | O(n) |
| `sort`, `sort_unstable` | O(n log n) |

A `Vec` owns its elements. Pushing a `String` moves it in. Indexing gives a place, not a copy, so you cannot move a `String` out with `v[0]`:

```rust,compile_fail
fn main() {
    let names = vec![String::from("squat"), String::from("row")];
    let first = names[0];
    println!("{first}");
}
```

```text
error[E0507]: cannot move out of index of `Vec<String>`
 --> src/main.rs:3:17
  |
3 |     let first = names[0];
  |                 ^^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
  |
help: consider borrowing here
  |
3 |     let first = &names[0];
  |                 +
```

Borrow with `&names[0]`, clone with `names[0].clone()`, or remove the element with `names.remove(0)` or `names.swap_remove(0)`.

> **Pitfall:** `v[i]` panics if `i >= v.len()`. When the index comes from input, use `v.get(i)` and handle `None`.

## `HashMap<K, V>`

```rust
use std::collections::HashMap;

fn main() {
    let mut best: HashMap<String, f64> = HashMap::new();
    best.insert("squat".to_string(), 140.0);
    best.insert("bench".to_string(), 100.0);

    // get takes a borrowed key (&str works for String keys) and returns Option<&V>.
    if let Some(kg) = best.get("squat") {
        println!("squat PR: {kg}");
    }
    assert!(best.contains_key("bench"));
    assert_eq!(best.get("deadlift"), None);

    // insert returns the previous value, if any.
    let old = best.insert("bench".to_string(), 105.0);
    assert_eq!(old, Some(100.0));

    // Change a value in place.
    if let Some(kg) = best.get_mut("squat") {
        *kg += 2.5;
    }

    best.remove("bench");

    // Iteration order is unspecified. Do not rely on it.
    for (name, kg) in &best {
        println!("{name}: {kg}");
    }
}
```

Keys must implement `Eq` and `Hash`. `String`, integers, `char`, `bool`, tuples of those, and your own types with `#[derive(PartialEq, Eq, Hash)]` all qualify. `f64` does not.

`insert` moves the key and value into the map. Look-ups borrow: a `HashMap<String, _>` accepts `&str` in `get`, `contains_key`, and `remove`.

### The entry API

"Insert if missing, then update" is the most common map operation. Do it with one lookup using `entry`:

```rust
use std::collections::HashMap;

fn main() {
    let log = [("squat", 5), ("bench", 8), ("squat", 3)];

    let mut total_reps: HashMap<&str, u32> = HashMap::new();
    for (name, reps) in log {
        *total_reps.entry(name).or_insert(0) += reps;
    }
    assert_eq!(total_reps["squat"], 8);

    let mut sets_by_name: HashMap<&str, Vec<u32>> = HashMap::new();
    for (name, reps) in log {
        sets_by_name.entry(name).or_default().push(reps);
    }
    assert_eq!(sets_by_name["squat"], [5, 3]);

    let mut best: HashMap<&str, u32> = HashMap::new();
    for (name, reps) in log {
        best.entry(name)
            .and_modify(|b| *b = (*b).max(reps))
            .or_insert(reps);
    }
    assert_eq!(best["squat"], 5);
}
```

- `entry(key)` returns a handle to the slot, occupied or vacant.
- `or_insert(v)` fills a vacant slot and returns `&mut V` either way.
- `or_default()` uses `V::default()`: `0`, an empty `Vec`, an empty `String`.
- `and_modify(f)` runs `f` only if the slot is occupied.

`map[key]` panics if the key is missing. Use it only when you know the key exists, as in tests.

> **Coming from Kotlin/Java:** `entry(k).or_insert(v)` is `getOrPut` / `computeIfAbsent`. `or_default()` saves you the lambda.

### `HashSet` and `BTreeMap`

```rust
use std::collections::{BTreeMap, HashSet};

fn main() {
    let mut seen = HashSet::new();
    assert!(seen.insert("squat")); // true: newly inserted
    assert!(!seen.insert("squat")); // false: already there

    let mut sorted = BTreeMap::new();
    sorted.insert("squat", 140);
    sorted.insert("bench", 100);
    let names: Vec<_> = sorted.keys().collect();
    assert_eq!(names, [&"bench", &"squat"]); // ordered by key
}
```

`HashSet<T>` is a `HashMap<T, ()>`. `BTreeMap` keeps keys sorted, with O(log n) operations. Use it when you need ordered iteration, such as deterministic output in tests.

The default hasher (SipHash) resists hash-flooding attacks but is not the fastest. Week 6 discusses faster hashers.

Read more: [The Rust Book, chapter 7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html), [chapter 8](https://doc.rust-lang.org/book/ch08-00-common-collections.html), [chapter 11](https://doc.rust-lang.org/book/ch11-00-testing.html), [std::collections](https://doc.rust-lang.org/std/collections/index.html).

Now do exercises 7.1–7.4. Then read `fundamentals.md` and do module 8.

## Key points

- Items are private by default. `pub` opens them up one level at a time. Private fields protect invariants.
- `mod name;` loads a file. `use` only shortens names. Paths start at `crate::`, `super::`, `self::`, or a crate name.
- Unit tests live in `#[cfg(test)] mod tests` beside the code. Doc tests keep examples honest. `tests/` holds integration tests.
- `Vec<T>` owns its elements. Index with `[i]` when you are sure, `get(i)` when you are not. You cannot move out by index.
- `HashMap` needs `Eq + Hash` keys and has no order. Use the entry API for insert-or-update.
- Know the costs: `push` O(1), `insert`/`remove` O(n), map lookups O(1) on average.
