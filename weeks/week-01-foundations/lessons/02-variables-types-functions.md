# Lesson 02: Variables, Types, Functions, and Control Flow

**What you will learn**

- How `let`, `mut`, shadowing, and `const` work, and why immutability is the default.
- The scalar types (integers, floats, `bool`, `char`) and the compound types (tuples, arrays).
- Why integer conversions are always explicit, and what happens on overflow.
- How functions work, and the difference between expressions and statements.
- How `if`, `loop`, `while`, and `for` produce values.

## Variables are immutable by default

```rust
fn main() {
    let reps = 5;
    let mut sets = 3;
    sets += 1;
    println!("{sets} sets of {reps}");
}
```

`let` binds a name to a value. Without `mut`, you cannot assign to it again. `{sets}` inside the format string captures the variable by name.

Try to change `reps`:

```rust,compile_fail
fn main() {
    let reps = 5;
    reps = 6;
    println!("{reps}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `reps`
 --> src/main.rs:3:5
  |
2 |     let reps = 5;
  |         ---- first assignment to `reps`
3 |     reps = 6;
  |     ^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut reps = 5;
  |         +++
```

> **Coming from Kotlin/Swift:** `let` is Kotlin's `val` and Swift's `let`. `let mut` is `var`. The difference: in Rust, `mut` also controls whether you can *change the value through this binding*, including its fields. There is no "immutable reference to a mutable object" by accident.

## Shadowing

You can declare a new variable with the same name. The new one hides the old one.

```rust
fn main() {
    let weight = "102.5";
    let weight: f64 = weight.parse().unwrap();
    let weight = weight * 2.0;
    println!("{weight}");
}
```

Each `let` creates a new variable. The type can change. The old value still exists until its scope ends; you just cannot name it.

Shadowing is idiomatic for transformations: raw input, then parsed, then validated. It keeps you from inventing names like `weight_str` and `weight_num`.

> **Pitfall:** Shadowing is not mutation. A shadow inside an inner block ends with that block. The outer variable is visible again after the closing brace.

## Constants

```rust
const MAX_SETS: u32 = 20;
static APP_NAME: &str = "liftlog";

fn main() {
    println!("{APP_NAME} allows {MAX_SETS} sets");
}
```

`const` values are inlined wherever you use them. The type annotation is required. Names are `SCREAMING_SNAKE_CASE`. `static` is a single fixed memory location; you will rarely need it. Prefer `const`.

## Scalar types

| Kind | Types | Default |
|---|---|---|
| Signed integers | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | `i32` |
| Unsigned integers | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | — |
| Floats | `f32`, `f64` | `f64` |
| Boolean | `bool` | — |
| Character | `char` (a Unicode scalar value, 4 bytes) | — |

`usize` and `isize` are pointer-sized. Lengths and indexes are always `usize`.

Literals can carry a suffix and underscores: `1_000_000u64`, `2.5f32`, `0xff`, `0b1010`, `b'a'` (a `u8`).

> **Coming from Java/Kotlin:** Java has no unsigned integers. Kotlin's `UInt` is a library wrapper. In Rust, unsigned types are first-class, and lengths are unsigned. A `char` is not a UTF-16 code unit; it is any Unicode scalar value, so `'🏋'` is one `char`.

### No implicit conversions

Rust never converts between numeric types silently. Not even from `i32` to `i64`.

```rust,compile_fail
fn main() {
    let reps: u32 = 5;
    let weight: f64 = 100.0;
    let volume = weight * reps;
    println!("{volume}");
}
```

```text
error[E0277]: cannot multiply `f64` by `u32`
 --> src/main.rs:4:25
  |
4 |     let volume = weight * reps;
  |                         ^ no implementation for `f64 * u32`
```

Convert explicitly:

```rust
fn main() {
    let reps: u32 = 5;
    let weight: f64 = 100.0;
    let volume = weight * f64::from(reps);
    let big: i64 = i64::from(-3i32);
    let truncated = 300i32 as u8; // 44: `as` wraps silently
    let checked = u8::try_from(300i32);
    println!("{volume} {big} {truncated} {checked:?}");
}
```

- `From` / `into()` conversions exist only when they cannot lose data. `u32` to `f64` is lossless, so `f64::from` works.
- `as` always compiles, but it can truncate, wrap, or round. Treat it as a red flag in code review.
- `try_from` returns a `Result` when the conversion can fail. You will meet `Result` in lesson 08.

> **Idiom:** Prefer `T::from(x)` when it exists, then `T::try_from(x)`. Use `as` only for float-to-int truncation you actually want, or when Clippy agrees.

### Integer overflow

In a debug build, `u8::MAX + 1` panics. In a release build, it wraps to `0`. Do not rely on either. Say what you mean:

```rust
fn main() {
    let x: u8 = 250;
    assert_eq!(x.checked_add(10), None);
    assert_eq!(x.wrapping_add(10), 4);
    assert_eq!(x.saturating_add(10), 255);
    let (value, overflowed) = x.overflowing_add(10);
    assert_eq!((value, overflowed), (4, true));
}
```

`checked_*` returns `Option<u8>`: `Some(result)` or `None`. Exercise 6.5 uses it.

## Compound types: tuples and arrays

```rust
fn main() {
    let set: (f64, u32) = (100.0, 5);
    let (weight, reps) = set; // destructuring
    println!("{weight} x {reps}, first field {}", set.0);

    let warmups = [40.0, 60.0, 80.0]; // type: [f64; 3]
    let zeros = [0u32; 5]; // five zeros
    println!("{} warmups, last {}", warmups.len(), warmups[2]);
    println!("{zeros:?}");
}
```

- A **tuple** groups a fixed number of values of different types. Access fields with `.0`, `.1`.
- An **array** `[T; N]` has a fixed length known at compile time. Its elements are stored inline, with no heap allocation: on the stack when the array is a local variable. The length is part of the type: `[f64; 3]` and `[f64; 4]` are different types.
- The empty tuple `()` is called **unit**. It is the "no value" type, like `Unit` in Kotlin or `Void` in Swift.

Indexing out of bounds panics at runtime. Rust never reads past the end of an array.

For growable lists, use `Vec<T>` (lesson 09).

## Functions

```rust
fn volume(weight_kg: f64, reps: u32) -> f64 {
    weight_kg * f64::from(reps)
}

fn main() {
    println!("{}", volume(100.0, 5));
}
```

- Parameters always need types. Rust does not infer function signatures. This is deliberate: signatures are contracts.
- The return type follows `->`. No arrow means the function returns `()`.
- Names are `snake_case`.
- There are no default arguments and no overloading. Use different names or a struct of options.

Notice: no `return` and no semicolon on the last line.

## Expressions and statements

This is the most important idea in this lesson.

- An **expression** evaluates to a value: `5`, `a + b`, `if x { 1 } else { 2 }`, a block `{ ... }`, a `match`.
- A **statement** performs an action and has no value: `let x = 5;`, or an expression followed by `;`.

A block's value is its last expression, if that expression has no semicolon.

```rust
fn main() {
    let reps = 8;
    let label = {
        let heavy = reps <= 5;
        if heavy { "strength" } else { "hypertrophy" }
    };
    println!("{label}");
}
```

Adding a semicolon turns an expression into a statement. Its value becomes `()`. This is the classic beginner error:

```rust,compile_fail
fn volume(weight_kg: f64, reps: u32) -> f64 {
    weight_kg * f64::from(reps);
}

fn main() {
    println!("{}", volume(100.0, 5));
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:1:41
  |
1 | fn volume(weight_kg: f64, reps: u32) -> f64 {
  |    ------                               ^^^ expected `f64`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     weight_kg * f64::from(reps);
  |                                - help: remove this semicolon to return this value
```

> **Idiom:** Use `return` only for early exits. The normal result is the tail expression.

> **Coming from Kotlin:** This works like Kotlin's `if` and `when` expressions, but everywhere. Every block is an expression. Swift's newer `if` expressions are the same idea.

## Control flow

### `if`

The condition must be a `bool`. There is no truthiness: `if count { }` does not compile for an integer. Both branches must have the same type when you use the value.

```rust
fn main() {
    let reps = 12;
    let zone = if reps <= 5 {
        "strength"
    } else if reps <= 12 {
        "hypertrophy"
    } else {
        "endurance"
    };
    println!("{zone}");
}
```

### `loop`, `while`, `for`

```rust
fn main() {
    // loop runs until `break`. `break value` makes the loop an expression.
    let mut attempts = 0;
    let first_square_over_50 = loop {
        attempts += 1;
        if attempts * attempts > 50 {
            break attempts;
        }
    };

    // while runs while the condition holds.
    let mut countdown = 3;
    while countdown > 0 {
        countdown -= 1;
    }

    // for iterates over anything iterable. Ranges are iterable.
    let mut total = 0;
    for rep in 1..=5 {
        total += rep;
    }

    // Labels break out of nested loops.
    'outer: for set in 0..3 {
        for rep in 0..10 {
            if set * rep > 6 {
                break 'outer;
            }
        }
    }

    println!("{first_square_over_50} {countdown} {total}");
}
```

- `1..5` is `1, 2, 3, 4`. `1..=5` includes 5.
- `for` is the default. It cannot go out of bounds, and it is as fast as an index loop.
- There is no C-style `for (i = 0; i < n; i++)`. Use a range.
- `continue` skips to the next iteration. It also takes a label.

## Formatting output

```rust
fn main() {
    let name = "squat";
    let e1rm = 143.333_333;
    println!("{name}: {e1rm:.1} kg"); // 143.3
    println!("{:>8}|{:<8}|", name, name); // right and left aligned
    println!("{:?}", (1, "two", 3.0)); // Debug formatting
    let s = format!("{name}-{}", 42); // build a String
    eprintln!("to stderr: {s}");
}
```

`{}` uses `Display` (for users). `{:?}` uses `Debug` (for developers). Week 2 covers both traits.

Read more: [The Rust Book, chapter 3](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html), [std::fmt](https://doc.rust-lang.org/std/fmt/).

Now do exercises 1.1–1.4 in `exercises/src/basics.rs`.

## Key points

- Bindings are immutable unless marked `mut`. Shadowing creates a new variable and may change its type.
- Numeric types never convert implicitly. Use `From`, then `TryFrom`, and treat `as` with suspicion.
- Overflow panics in debug and wraps in release. Use `checked_`, `wrapping_`, or `saturating_` to say what you mean.
- Blocks, `if`, `match`, and `loop` are expressions. A trailing semicolon discards the value.
- Use `for` over ranges and collections. Use `return` only for early exits.
