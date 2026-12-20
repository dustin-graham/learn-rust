# Lesson 07: Enums and Pattern Matching

**What you will learn**

- How to define enums whose variants carry different data.
- How `match` works, and why exhaustiveness checking is a design tool.
- Patterns: destructuring, `|`, ranges, guards, bindings with `@`, and nested patterns.
- When to use `if let`, `let else`, and `matches!` instead of a full `match`.
- Why enums are the natural way to model commands, events, and state.

## Enums with data

A Rust enum is a type that is exactly one of several **variants**. Each variant can carry its own data.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum BarLoad {
    Bodyweight, // no data
    Kg(f64),    // tuple-like variant
    Lb(f64),
    Banded { tension_kg: f64, bar_kg: f64 }, // struct-like variant
}

fn main() {
    let loads = [
        BarLoad::Bodyweight,
        BarLoad::Kg(100.0),
        BarLoad::Lb(225.0),
        BarLoad::Banded {
            tension_kg: 20.0,
            bar_kg: 60.0,
        },
    ];
    for l in loads {
        println!("{l:?}");
    }
}
```

The compiler stores a small tag that says which variant is active, plus room for the largest variant's data. You cannot read `Kg`'s number without first checking that the value *is* a `Kg`.

> **Coming from Kotlin/Swift:** This is a Swift `enum` with associated values, or a Kotlin `sealed class` hierarchy, in one line per case. Java 21's sealed interfaces with records are the same idea. It is not a Java `enum`, whose constants all share the same fields.

## `match`

`match` compares a value against patterns, top to bottom. The first match wins. It is an expression.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum BarLoad {
    Bodyweight,
    Kg(f64),
    Lb(f64),
    Banded { tension_kg: f64, bar_kg: f64 },
}

const KG_PER_LB: f64 = 0.453_592_37;

fn to_kg(load: BarLoad, bodyweight_kg: f64) -> f64 {
    match load {
        BarLoad::Bodyweight => bodyweight_kg,
        BarLoad::Kg(kg) => kg,
        BarLoad::Lb(lb) => lb * KG_PER_LB,
        BarLoad::Banded { tension_kg, bar_kg } => tension_kg + bar_kg,
    }
}

fn main() {
    let loads = [
        BarLoad::Bodyweight,
        BarLoad::Kg(100.0),
        BarLoad::Lb(225.0),
        BarLoad::Banded {
            tension_kg: 20.0,
            bar_kg: 60.0,
        },
    ];
    for l in loads {
        println!("{l:?} = {:.2} kg", to_kg(l, 80.0));
    }
}
```

Patterns **destructure**: `BarLoad::Kg(kg)` checks the variant and binds its field to `kg` in one step.

### Exhaustiveness

A `match` must cover every possible value. Delete the `Banded` arm and the compiler refuses:

```text
error[E0004]: non-exhaustive patterns: `BarLoad::Banded { .. }` not covered
 --> src/main.rs:12:11
  |
12|     match load {
  |           ^^^^ pattern `BarLoad::Banded { .. }` not covered
```

This is a design tool, not a nuisance. When you add a variant to an enum, the compiler lists every `match` that must now handle it. Refactoring a state machine becomes a guided task.

> **Idiom:** Avoid `_ =>` on your own enums. A wildcard silences the exhaustiveness check, so a new variant falls silently into the default branch. List variants explicitly. Use `_` for open-ended types like integers and strings.

## Patterns

```rust
fn describe(reps: u32) -> &'static str {
    match reps {
        0 => "no lift",
        1 => "single",
        2..=5 => "strength", // inclusive range
        6..=8 => "hypertrophy",
        9 | 10 | 12 => "classic volume", // alternatives
        n if n <= 15 => "volume",        // guard
        _ => "endurance",
    }
}

fn main() {
    for r in [0, 1, 3, 8, 12, 30] {
        println!("{r}: {}", describe(r));
    }
}
```

| Pattern | Matches |
|---|---|
| `5` | a literal |
| `2..=5` | an inclusive range (numbers and `char`s) |
| `a \| b` | either pattern |
| `x` | anything, binding it to `x` |
| `_` | anything, binding nothing |
| `n if cond` | anything, if the guard is true |
| `n @ 1..=5` | the range, and also binds the value to `n` |
| `(a, _)` | a tuple, destructured |
| `Variant { field, .. }` | a variant, binding one field and ignoring the rest |

### Matching on tuples

Matching a tuple of two values is a clean way to write a state machine. Each arm is one rule.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plan {
    Draft { exercises: u32 },
    Published,
    Archived,
}

#[derive(Debug, Clone, Copy)]
enum Action {
    AddExercise,
    Publish,
    Archive,
}

fn next(plan: Plan, action: Action) -> Option<Plan> {
    match (plan, action) {
        (Plan::Draft { exercises }, Action::AddExercise) => Some(Plan::Draft {
            exercises: exercises + 1,
        }),
        (Plan::Draft { exercises }, Action::Publish) if exercises > 0 => Some(Plan::Published),
        (Plan::Published, Action::Archive) => Some(Plan::Archived),
        _ => None,
    }
}

fn main() {
    let p = Plan::Draft { exercises: 0 };
    assert_eq!(next(p, Action::Publish), None); // cannot publish an empty plan
    let p = next(p, Action::AddExercise).unwrap();
    assert_eq!(next(p, Action::Publish), Some(Plan::Published));
    assert_eq!(next(Plan::Published, Action::Archive), Some(Plan::Archived));
}
```

Here `_ => None` is fine: it means "every other combination is not allowed", which is the rule we want. This is the shape of the capstone's `WorkoutPlan` lifecycle. Exercise 5.3 does the same for sessions.

### Matching on references

When you match on a reference, bindings become references automatically. This is called **default binding modes**.

```rust
#[derive(Debug)]
enum Command {
    Rename { new_name: String },
    Archive,
}

fn summary(cmd: &Command) -> String {
    match cmd {
        // `new_name` is `&String` here, because `cmd` is a reference.
        Command::Rename { new_name } => format!("rename to {new_name}"),
        Command::Archive => "archive".to_string(),
    }
}

fn main() {
    let c = Command::Rename {
        new_name: String::from("Back Squat"),
    };
    println!("{}", summary(&c));
    println!("{c:?}"); // still ours: we only borrowed it
    println!("{}", summary(&Command::Archive));
}
```

Matching on the value itself (`match cmd` where `cmd: Command`) would move `new_name` out of `cmd`. Match on `&value` when you want to keep the value.

## Enums have methods too

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Equipment {
    Barbell,
    Dumbbell,
    Machine,
    Bodyweight,
}

impl Equipment {
    fn needs_rack(self) -> bool {
        match self {
            Equipment::Barbell => true,
            Equipment::Dumbbell | Equipment::Machine | Equipment::Bodyweight => false,
        }
    }
}

fn main() {
    use Equipment::*;
    for e in [Barbell, Dumbbell, Machine, Bodyweight] {
        println!("{e:?} needs a rack: {}", e.needs_rack());
    }
}
```

For small `Copy` enums, take `self` by value. It is as cheap as a reference.

## `Option` is just an enum

The standard library defines `Option` like this:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

`T` is a generic type parameter. `Option<u32>` is "maybe a `u32`". Rust has no `null`. A value that may be absent has type `Option<T>`, and you must handle `None` before you can use the value. Lesson 08 covers `Option` and `Result` in depth.

## `if let`: match one pattern

When you care about one variant only, `match` with a `_ => {}` arm is noisy. Use `if let`:

```rust
fn main() {
    let best: Option<f64> = Some(140.0);

    if let Some(kg) = best {
        println!("best: {kg} kg");
    } else {
        println!("no record yet");
    }
}
```

`if let PATTERN = EXPR { ... }` runs the block when the pattern matches. The `else` is optional.

## `let else`: match or leave

Often you want to bind a value or leave early. `let else` keeps the happy path unindented:

```rust
fn total_reps(lines: &[&str]) -> u32 {
    let mut total = 0;
    for line in lines {
        let Some((_weight, reps)) = line.split_once('x') else {
            continue; // not a set: skip the line
        };
        let Ok(reps) = reps.trim().parse::<u32>() else {
            continue; // bad number: skip the line
        };
        total += reps;
    }
    total
}

fn main() {
    assert_eq!(total_reps(&["100x5", "warm-up", "80x8", "60xmany"]), 13);
}
```

The `else` block must **diverge**: `return`, `break`, `continue`, or `panic!`. After the statement, the binding is in scope for the rest of the block.

When the `else` would just be `return None` or `return Err(e)`, the `?` operator (lesson 08) is shorter, and Clippy will tell you so. `let else` shines when the exit does something else: `continue`, a different error, or a log line.

> **Coming from Swift:** `let else` is Swift's `guard let ... else { return }`. Same shape, same purpose.

## `matches!`: a pattern as a `bool`

```rust
#[derive(Debug, Clone, Copy)]
enum Equipment {
    Barbell,
    Dumbbell,
    Machine,
}

fn main() {
    for e in [Equipment::Barbell, Equipment::Dumbbell, Equipment::Machine] {
        let free = matches!(e, Equipment::Barbell | Equipment::Dumbbell);
        println!("{e:?} is a free weight: {free}");
    }
    let best: Option<u32> = Some(150);
    let heavy = matches!(best, Some(kg) if kg > 140);
    println!("heavy: {heavy}");
}
```

`matches!` is concise, but like `_` it is not exhaustive. When the answer must be updated for new variants, write a full `match`.

## Which tool when

| You want to | Use |
|---|---|
| Handle every variant | `match` |
| Do something for one variant, nothing otherwise | `if let` |
| Bind a value or exit the function | `let else` |
| Get a `bool` from a pattern | `matches!` |

## Enums model the domain

In the capstone, commands and events are enums:

```rust
#[derive(Debug, Clone, PartialEq)]
enum ExerciseCommand {
    Create { name: String },
    Rename { new_name: String },
}

#[derive(Debug, Clone, PartialEq)]
enum ExerciseEvent {
    Created { name: String },
    Renamed { old_name: String, new_name: String },
}

fn to_event(cmd: ExerciseCommand, current_name: &str) -> ExerciseEvent {
    match cmd {
        ExerciseCommand::Create { name } => ExerciseEvent::Created { name },
        ExerciseCommand::Rename { new_name } => ExerciseEvent::Renamed {
            old_name: current_name.to_string(),
            new_name,
        },
    }
}

fn main() {
    let create = ExerciseCommand::Create {
        name: "Squat".into(),
    };
    let rename = ExerciseCommand::Rename {
        new_name: "Back Squat".into(),
    };
    println!("{:?}", to_event(create, ""));
    println!("{:?}", to_event(rename, "Squat"));
}
```

A `match` over a command enum lists every case. Add a command, and the compiler shows you every function that must learn about it. In Kotlin you would get the same from a `sealed` hierarchy and an exhaustive `when`. In Java, a visitor or a sealed interface. In Rust it is the default.

Read more: [The Rust Book, chapter 6](https://doc.rust-lang.org/book/ch06-00-enums.html) and [chapter 19 (patterns)](https://doc.rust-lang.org/book/ch19-00-patterns.html), [Rust Reference: let-else](https://doc.rust-lang.org/reference/statements.html#let-else-statements).

Now do exercises 5.1–5.4.

## Key points

- Enum variants can carry different data. An enum value is exactly one variant at a time.
- `match` is exhaustive. Adding a variant shows you every place that must change. Avoid `_` on your own enums.
- Patterns destructure, combine with `|`, match ranges, and take guards.
- Use `if let` for one variant, `let else` to bind-or-return, and `matches!` for a `bool`.
- `Option<T>` is an ordinary enum. Rust has no `null`.
- Commands, events, and states are enums. The compiler keeps them in sync with your `match`es.
