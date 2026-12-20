# Lesson 03: Ownership and Moves

**What you will learn**

- The three ownership rules, and the problem they solve without a garbage collector.
- What happens in memory when you assign a `String` to another variable.
- What a move is, and how function calls and returns move values.
- The difference between `Copy` and `Clone`, and when each applies.
- How to read error `E0382: borrow of moved value`.

This lesson and the next are the heart of Rust. Go slowly. Type every example and break it on purpose.

## The problem

Every language must answer one question: *when is memory freed?*

- Java, Kotlin, and Dart use a garbage collector. It finds unreachable objects at runtime. You pay with pauses and memory overhead.
- Swift uses automatic reference counting. Every copy of a reference increments a counter. You pay on every copy, and cycles leak.
- C and C++ make you free memory by hand. You pay with use-after-free and double-free bugs.

Rust answers at compile time. Every value has exactly one **owner**. When the owner goes out of scope, the value is dropped. The compiler inserts the cleanup. There is no collector and no reference count. Freeing memory still costs time, but deciding *when* to free costs nothing at runtime.

## The three rules

1. Each value has one owner (a variable, a field, a collection slot).
2. There is only one owner at a time.
3. When the owner goes out of scope, the value is dropped.

```rust
fn main() {
    {
        let name = String::from("deadlift"); // `name` owns the String
        println!("{name}");
    } // scope ends: the String's heap memory is freed here
}
```

"Dropped" means its memory is released and any cleanup code runs. Week 3 covers the `Drop` trait, which lets you hook into this.

## Stack and heap, briefly

A `String` has two parts:

```text
 stack (the `name` variable)          heap
+----------+---------------+          +---+---+---+---+---+---+---+---+
| ptr      | ------------------------>| d | e | a | d | l | i | f | t |
| len  = 8 |               |          +---+---+---+---+---+---+---+---+
| cap  = 8 |               |
+----------+---------------+
```

The three-word header (pointer, length, capacity) lives in the variable. The bytes live on the heap. Someone must free the heap bytes exactly once. Ownership decides who.

An `i32` is just four bytes in the variable. It owns no heap memory.

## Moves

Now assign one `String` to another variable:

```rust
fn main() {
    let a = String::from("squat");
    let b = a;
    println!("{b}");
}
```

Rust copies the three-word header from `a` to `b`. It does **not** copy the heap bytes. If both `a` and `b` stayed valid, both would free the same heap memory at the end of scope. That is a double free.

So Rust declares `a` invalid after the assignment. Ownership **moved** from `a` to `b`. Try to use `a`:

```rust,compile_fail
fn main() {
    let a = String::from("squat");
    let b = a;
    println!("{a} {b}");
}
```

```text
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:4:16
  |
2 |     let a = String::from("squat");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{a} {b}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let b = a.clone();
  |              ++++++++
```

Read the error from top to bottom. It tells you the type, where the move happened, and where you used the moved value. This is error `E0382`. You will see it often this week.

> **Coming from Kotlin/Java:** `val b = a` gives you two references to one object. Both stay usable. In Rust, `let b = a` *transfers* the object. `a` is now an empty name. The compiler tracks this, so a moved-from variable can never be read.

> **Coming from Swift:** Swift's `String` is a value type with copy-on-write. Assignment looks like a copy. Rust's assignment is a move: cheap, and the source becomes unusable. Swift 5.9's `consume` operator is the same idea, made explicit.

A move copies the value's own bytes: for a `String`, the 24-byte header. It never copies heap data, and the optimizer often removes even the header copy. Moves are what make Rust fast by default.

## Function calls move too

Passing a value to a function moves it into the parameter:

```rust,compile_fail
fn log_exercise(name: String) {
    println!("logged {name}");
} // `name` is dropped here

fn main() {
    let exercise = String::from("bench press");
    log_exercise(exercise);
    log_exercise(exercise);
}
```

```text
error[E0382]: use of moved value: `exercise`
 --> src/main.rs:8:18
  |
6 |     let exercise = String::from("bench press");
  |         -------- move occurs because `exercise` has type `String`, which does not implement the `Copy` trait
7 |     log_exercise(exercise);
  |                  -------- value moved here
8 |     log_exercise(exercise);
  |                  ^^^^^^^^ value used here after move
```

The compiler also points at the parameter and suggests borrowing instead. That is the next lesson.

Returning a value moves it out to the caller:

```rust
fn with_suffix(mut name: String) -> String {
    name.push_str(" (paused)");
    name // moves back out to the caller
}

fn main() {
    let lift = String::from("squat");
    let lift = with_suffix(lift);
    println!("{lift}");
}
```

`with_suffix` takes ownership, changes the value, and gives it back. No heap bytes are copied. Exercise 2.1 asks for exactly this.

Note the `mut name` in the parameter list. It makes the local binding mutable. It does not change the function's signature for callers.

Passing ownership in and out works, but it is clumsy for read-only access. Most functions *borrow* instead. You will learn borrowing in lesson 04.

## Moves into collections and out of loops

Putting a value into a `Vec` moves it. Iterating a `Vec` by value moves each element out and consumes the `Vec`.

```rust
fn main() {
    let name = String::from("row");
    let mut names = Vec::new();
    names.push(name); // `name` moved into the Vec
    // println!("{name}"); // error: borrow of moved value

    for n in names {
        // each `n` is an owned String, moved out of `names`
        println!("{n}");
    }
    // `names` is gone: the `for` loop consumed it
}
```

Iterate with `for n in &names` to borrow instead. Lesson 04 explains.

## Clone: an explicit deep copy

When you really need two independent values, call `.clone()`:

```rust
fn main() {
    let a = String::from("squat");
    let b = a.clone(); // new heap allocation, bytes copied
    println!("{a} {b}");
}
```

`clone()` is always visible in the code. When you see it, you know a potentially expensive copy happens. Nothing expensive happens implicitly.

> **Pitfall:** Beginners add `.clone()` until the compiler stops complaining. The code compiles, but it allocates on every call and hides a design question. Before cloning, ask: "Could this function borrow instead?" Default Clippy catches only a few needless clones, such as `clone_on_copy`. The broader `redundant_clone` lint sits in the opt-in `nursery` group. Your judgment is the main defence.

Cloning is not wrong. It is a cost you choose. Cloning a small string once at a system boundary is fine. Cloning a large `Vec` in a hot loop is not.

## Copy: types that are duplicated, not moved

Some types are so cheap to duplicate that moving them makes no sense. They implement the `Copy` trait. Assignment copies them, and the source stays valid.

```rust
fn main() {
    let a: u32 = 5;
    let b = a; // copy, not move
    println!("{a} {b}");

    let set = (100.0, 5u32); // tuple of Copy types is Copy
    let other = set;
    println!("{set:?} {other:?}");
}
```

`Copy` types:

- All integer types, floats, `bool`, `char`.
- Shared references `&T` (lesson 04).
- Tuples and arrays whose elements are all `Copy`.
- Your own structs and enums, if you add `#[derive(Clone, Copy)]` and every field is `Copy`.

Types that own heap memory, such as `String` and `Vec<T>`, can never be `Copy`. A bitwise copy would create two owners.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct WorkingSet {
    weight_kg: f64,
    reps: u32,
}

fn main() {
    let a = WorkingSet {
        weight_kg: 100.0,
        reps: 5,
    };
    let b = a; // copied: both remain valid
    println!("{a:?} {b:?}");
}
```

Every `Copy` type is also `Clone`. That is why the derive lists both.

| | `Copy` | `Clone` |
|---|---|---|
| How it happens | Implicitly, on assignment and calls | Explicitly, by calling `.clone()` |
| Cost | A cheap bitwise copy | Anything, often a heap allocation |
| Which types | Plain data with no owned resources | Almost every type |

> **Idiom:** Derive `Copy` for small plain-data types: ids, coordinates, enums without data. Do not derive it for large structs. A 1 KB struct copied on every call is slow, and adding a `String` field later becomes a breaking change.

## Why this design pays off

Ownership gives you guarantees that GC languages cannot:

- **No use-after-free and no double free.** The compiler proves each value is freed once, after its last use.
- **Deterministic cleanup.** Files, sockets, and locks close at the end of scope, not "sometime later". Week 3 calls this RAII.
- **Fearless concurrency.** Data races need two references to the same data with one writing. Ownership and borrowing rule that out. Week 4 builds on this.
- **Explicit cost.** Every deep copy is a visible `.clone()`.

The price is that you must think about who owns what. That habit makes you a better engineer in any language.

## Partial moves (preview)

You can move one field out of a struct. Then the struct as a whole is no longer usable, but its other fields are.

```rust
struct Exercise {
    name: String,
    muscle: String,
}

fn main() {
    let e = Exercise {
        name: String::from("squat"),
        muscle: String::from("quads"),
    };
    let name = e.name; // partial move
    println!("{name} {}", e.muscle); // fine: `muscle` was not moved
    // println!("{}", e.name);       // error: value moved
}
```

You will rarely do this on purpose. It explains some confusing errors when you match on structs.

Read more: [The Rust Book, chapter 4.1](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html), [std::marker::Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html).

Now do exercises 2.1 and 2.2.

## Key points

- Every value has one owner. When the owner goes out of scope, the value is dropped. The compiler inserts the cleanup.
- Assignment, function arguments, and returns **move** non-`Copy` values. The source becomes unusable.
- A move copies only the value's inline bytes (for `String`, the header). It never copies heap data.
- `.clone()` is an explicit, possibly expensive deep copy. Reach for borrowing first.
- `Copy` types (numbers, `bool`, `char`, `&T`, small plain structs) are duplicated implicitly and stay valid.
- `E0382` means "you used a value after moving it". Find the move the compiler points at.
