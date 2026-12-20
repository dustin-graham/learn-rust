# Lesson 04: Borrowing and Slices

**What you will learn**

- How shared references (`&T`) and mutable references (`&mut T`) let you use a value without owning it.
- The two borrow rules, and the bugs they prevent.
- How the compiler decides how long a borrow lasts.
- Why Rust has no dangling references.
- How slices (`&[T]`, `&mut [T]`) borrow part of an array or `Vec`.

## Borrowing

Lesson 03 ended with a clumsy pattern: move a value into a function, then move it back out. Most of the time you only want to *use* the value. You **borrow** it with a reference.

```rust
#[allow(clippy::ptr_arg)] // lesson 05 replaces `&String` with `&str`
fn describe(name: &String) -> usize {
    println!("describing {name}");
    name.len()
}

fn main() {
    let exercise = String::from("bench press");
    let n = describe(&exercise);
    let m = describe(&exercise); // still ours
    println!("{exercise} has {n} = {m} bytes");
}
```

`&exercise` creates a **shared reference**. `describe` can read the `String`, but it does not own it. When `describe` returns, the reference goes away. Nothing is dropped. `exercise` is still valid.

(Clippy prefers `&str` over `&String` here. Lesson 05 explains why. The `allow` line silences it for now.)

A reference is a pointer that the compiler checks. It is never null. It always points at a valid value.

> **Coming from Java/Kotlin:** Every object variable in Java is a reference, and any number of them may read and write the object at any time. Rust references look similar but come with compile-time rules about who may write and for how long.

## Mutable references

To change a borrowed value, take a **mutable reference** with `&mut`:

```rust
fn add_warmup(sets: &mut Vec<u32>) {
    sets.insert(0, 10);
}

fn main() {
    let mut sets = vec![5, 5, 5];
    add_warmup(&mut sets);
    println!("{sets:?}"); // [10, 5, 5, 5]
}
```

Three things must line up:

1. The variable is declared `let mut`.
2. The caller writes `&mut sets`.
3. The parameter type is `&mut Vec<u32>`.

The call site shows that the function may change your data. In Kotlin you cannot tell from `addWarmup(sets)` whether `sets` changes.

To change a value behind a reference to a `Copy` type, **dereference** it with `*`:

```rust
fn bump(reps: &mut u32) {
    *reps += 1;
}

fn main() {
    let mut reps = 5;
    bump(&mut reps);
    assert_eq!(reps, 6);
}
```

Method calls dereference automatically. That is why `sets.insert(...)` above needs no `*`.

## The borrow rules

At any point in the program, for a given value, you can have **either**:

- any number of shared references (`&T`), **or**
- exactly one mutable reference (`&mut T`).

Never both. And every reference must be valid for as long as it is used.

Think of it as a compile-time read-write lock: many readers or one writer.

```rust,compile_fail
fn main() {
    let mut sets = vec![5, 5, 5];
    let first = &sets[0];
    sets.push(3);
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `sets` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &sets[0];
  |                  ---- immutable borrow occurs here
4 |     sets.push(3);
  |     ^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Why does Rust refuse? `push` may run out of capacity and move the whole buffer to a new heap location. Then `first` would point at freed memory. In C++ this is undefined behaviour. Java avoids the dangling pointer with a GC, but its cousin, changing a list while you iterate it, throws `ConcurrentModificationException` at runtime, if you are lucky. In Rust it does not compile.

Two mutable borrows at once also fail:

```rust,compile_fail
fn main() {
    let mut reps = 5;
    let a = &mut reps;
    let b = &mut reps;
    *a += 1;
    *b += 1;
}
```

```text
error[E0499]: cannot borrow `reps` as mutable more than once at a time
```

Remember the two error codes: `E0502` (shared and mutable overlap) and `E0499` (two mutable borrows overlap).

## How long a borrow lasts

A borrow lasts from where it is created to its **last use**, not to the end of the block. This is called non-lexical lifetimes (NLL).

```rust
fn main() {
    let mut sets = vec![5, 5, 5];
    let first = &sets[0];
    println!("{first}"); // last use of `first`: the borrow ends here
    sets.push(3); // fine
    println!("{sets:?}");
}
```

Most borrow errors are fixed by reordering: finish reading before you write. Or copy the value out: `let first = sets[0];` copies a `u32`, and no borrow remains.

> **Idiom:** When the borrow checker complains, first ask: "Do I still need that reference at this point?" Often you can end the borrow earlier, copy out a small value, or split the work into two steps.

## No dangling references

A reference must never outlive the value it points to.

```rust,compile_fail
fn make_name() -> &String {
    let s = String::from("squat");
    &s
}

fn main() {
    println!("{}", make_name());
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:19
  |
1 | fn make_name() -> &String {
  |                   ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
```

`s` is dropped when `make_name` returns. A reference to it would dangle. The compiler says: there is nothing to borrow from. The fix is to return the owned `String`.

The full error also suggests `&'static String`. Ignore that suggestion here. It does not compile either, and it is almost never what you want. The compiler's second suggestion, return `String`, is the right one.

The error mentions **lifetimes**. A lifetime is the region of code where a reference is valid. The compiler infers almost all of them. Week 2 teaches when you must write them. For now, one rule covers most cases: if a function takes one reference and returns a reference, the result borrows from the input.

## Slices

A **slice** is a reference to a contiguous run of elements. Its type is `&[T]` (or `&mut [T]`). It is a "fat pointer": a pointer plus a length.

```rust
fn main() {
    let weights = [60, 80, 100, 110, 120];
    let all: &[i32] = &weights; // whole array
    let middle = &weights[1..4]; // [80, 100, 110]
    let first_two = &weights[..2]; // [60, 80]
    let from_three = &weights[3..]; // [110, 120]
    println!("{all:?} {middle:?} {first_two:?} {from_three:?}");
    println!("len {}", middle.len());
}
```

Range syntax: `a..b` is start inclusive, end exclusive. Omit either end. Out-of-range bounds panic.

Slices are the idiomatic parameter type for "a sequence of things I only read":

```rust
fn total_reps(reps: &[u32]) -> u32 {
    let mut sum = 0;
    for r in reps {
        sum += r;
    }
    sum
}

fn main() {
    let array = [5, 5, 3];
    let vector = vec![8, 8, 8, 6];
    println!("{}", total_reps(&array)); // &[u32; 3] coerces to &[u32]
    println!("{}", total_reps(&vector)); // &Vec<u32> coerces to &[u32]
    println!("{}", total_reps(&vector[1..]));
}
```

A `&[u32]` parameter accepts arrays, vectors, and parts of either. A `&Vec<u32>` parameter accepts only whole vectors. Clippy warns about `&Vec<T>` parameters (`ptr_arg`).

> **Idiom:** Take `&[T]` instead of `&Vec<T>`, and `&str` instead of `&String`. Take `&mut Vec<T>` only when you need to grow or shrink the vector. Take `&mut [T]` when you only change elements in place.

### Mutable slices

`&mut [T]` lets you change elements but not the length:

```rust
fn double_all(values: &mut [i32]) {
    for v in values.iter_mut() {
        *v *= 2;
    }
}

fn main() {
    let mut weights = vec![10, 20, 30, 40];
    double_all(&mut weights[2..]);
    assert_eq!(weights, [10, 20, 60, 80]);
    weights.swap(0, 3);
    assert_eq!(weights, [80, 20, 60, 10]);
}
```

`iter_mut()` yields `&mut i32` for each element. `*v *= 2` writes through the reference.

### Returning slices

A function can return a slice of its input. The result borrows from the argument:

```rust
fn heaviest_three(sorted_weights: &[u32]) -> &[u32] {
    let start = sorted_weights.len().saturating_sub(3);
    &sorted_weights[start..]
}

fn main() {
    let w = vec![40, 60, 80, 100, 120];
    let top = heaviest_three(&w);
    println!("{top:?}");
}
```

No allocation happens. `top` points into `w`'s buffer. While `top` is alive, you cannot change `w`. Exercises 2.4 and 2.5 practise this.

## Iterating by reference

```rust
fn main() {
    let mut names = vec![String::from("squat"), String::from("row")];

    for n in &names {
        // n: &String
        println!("{n}");
    }
    for n in &mut names {
        // n: &mut String
        n.push('!');
    }
    for n in names {
        // n: String (moves; `names` is consumed)
        println!("{n}");
    }
}
```

| You write | You get | Afterwards |
|---|---|---|
| `for x in &v` | `&T` | `v` is unchanged |
| `for x in &mut v` | `&mut T` | `v` may be changed |
| `for x in v` | `T` | `v` is gone |

> **Pitfall:** `for x in v` where you meant `for x in &v` moves the vector. The next line that uses `v` fails with `E0382`. When you see "value moved here" pointing at a `for` loop, add `&`.

## Patterns with references

When you iterate `&[(f64, u32)]`, each item is `&(f64, u32)`. You can destructure the reference in the pattern:

```rust
fn volume(sets: &[(f64, u32)]) -> f64 {
    let mut total = 0.0;
    for &(weight, reps) in sets {
        total += weight * f64::from(reps);
    }
    total
}

fn main() {
    println!("{}", volume(&[(100.0, 5), (80.0, 8)]));
}
```

`&(weight, reps)` matches a reference to a tuple and copies out the fields. This works only because `f64` and `u32` are `Copy`. Exercise 2.3 uses it.

## Why the rules are worth it

The borrow rules remove whole classes of bugs at compile time:

- Iterator invalidation (changing a collection while you loop over it).
- Dangling pointers.
- Data races: two threads, one writing, no synchronization. Week 4 shows that the same rules make threads safe.
- "Spooky action at a distance": a function you call changes your data without you noticing.

The rules sometimes reject correct programs. That is rare in practice, and the fix is usually a small restructure. Weeks 2 and 3 show the tools for the hard cases.

Read more: [The Rust Book, chapter 4.2–4.3](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html), [primitive slice docs](https://doc.rust-lang.org/std/primitive.slice.html).

Now do exercises 2.3–2.5.

## Key points

- `&T` borrows to read. `&mut T` borrows to write. Neither takes ownership.
- Many shared borrows **or** one mutable borrow. Never both at once. `E0502` and `E0499` report violations.
- A borrow lasts until its last use. Reorder code or copy small values out to end borrows early.
- References can never dangle. Return owned values from functions that create them.
- Slices (`&[T]`, `&mut [T]`) borrow a contiguous range. Prefer them over `&Vec<T>` as parameters.
- `for x in &v` borrows, `for x in &mut v` borrows mutably, `for x in v` consumes.
