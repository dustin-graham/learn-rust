# Lesson 5 — Lifetimes in depth: subtyping, variance, and `'static`

**What you will learn**

- How lifetimes form a subtyping relation (`'long: 'short`).
- What covariance, contravariance, and invariance mean, with the table you need to remember.
- Why `&mut T` is invariant in `T`, and the "borrowed forever" bug that follows from it.
- The two meanings of `'static`: `&'static T` and `T: 'static`.
- How trait objects get default lifetime bounds, and how `Box::leak` makes `'static` data.

Week 2 taught lifetime annotations and elision. This lesson explains *why*
some code that "should" work does not.

## Lifetimes are subtypes

`'a: 'b` reads "`'a` outlives `'b`". If `'long: 'short`, then
`&'long T` is a **subtype** of `&'short T`: you may use a longer-lived
reference where a shorter one is expected. The compiler shrinks lifetimes for
you all the time.

```rust
fn pick_first<'a>(x: &'a str, _y: &'a str) -> &'a str {
    x
}

fn main() {
    let forever: &'static str = "Back Squat";
    let local = String::from("Front Squat");
    // 'a is inferred as the shorter lifetime; `forever` is shrunk to fit.
    let first = pick_first(forever, &local);
    println!("{first}");
}
```

Lifetimes are the only source of subtyping in Rust. There is no class
inheritance. But it is enough to make **variance** matter.

## Variance

Variance answers: if `'long: 'short`, how does `F<'long>` relate to `F<'short>`?

- **Covariant**: `F<'long>` can be used as `F<'short>`. (Same direction.)
- **Contravariant**: `F<'short>` can be used as `F<'long>`. (Flipped.)
- **Invariant**: neither. The lifetimes must match exactly.

The same applies to type parameters (`T = &'long str` vs `T = &'short str`).

| Type | In `'a` | In `T` |
|---|---|---|
| `&'a T` | covariant | covariant |
| `&'a mut T` | covariant | **invariant** |
| `Box<T>`, `Vec<T>`, `Rc<T>`, `Option<T>` | — | covariant |
| `Cell<T>`, `RefCell<T>`, `Mutex<T>`, `UnsafeCell<T>` | — | **invariant** |
| `*const T` | — | covariant |
| `*mut T` | — | invariant |
| `fn(T) -> U` | — | **contravariant** in `T`, covariant in `U` |
| `PhantomData<T>` | — | covariant (like owning a `T`) |

A struct's variance comes from its fields. If any field is invariant in `T`,
the struct is invariant in `T`.

### Contravariance: function arguments

Contravariance is rare, but you should recognise it. A function that accepts
any `&'a str` can stand in where a function taking `&'static str` is
expected. It will only ever receive the longer-lived strings, and it can
handle them.

```rust
fn print_name(name: &str) {
    println!("{name}");
}

fn call_with_literal(f: fn(&'static str)) {
    f("Back Squat");
}

fn forward<'a>(f: fn(&'a str)) {
    // `fn(&'a str)` is used where `fn(&'static str)` is expected. Allowed,
    // because `&'static str` is a subtype of `&'a str`: the direction flips.
    call_with_literal(f);
}

fn main() {
    forward(print_name);
}
```

The reverse fails. A `fn(&'static str)` cannot be used as a `fn(&'a str)`:
a caller could pass it a short-lived string it was never promised to handle.

> **Coming from Kotlin/Java:** this is the same idea as Kotlin's `out T`
> (covariant) and `in T` (contravariant), or Java's `? extends` and `? super`.
> `MutableList<T>` is invariant in Kotlin for the same reason `&mut T` is
> invariant in Rust: you can both read and write through it.

## Why `&mut T` must be invariant

Suppose `&mut T` were covariant. Then a `&mut &'static str` could be used as a
`&mut &'short str`. You could write a short-lived string into a slot that
promises `'static`, and read a dangling reference later. Invariance forbids it:

```rust,compile_fail
fn overwrite<'a>(target: &mut &'a str, value: &'a str) {
    *target = value;
}

fn main() {
    let mut name: &'static str = "Back Squat";
    {
        let temporary = String::from("Zercher Squat");
        overwrite(&mut name, &temporary);
    } // temporary is freed here
    println!("{name}"); // would read freed memory
}
```

```text
error[E0597]: `temporary` does not live long enough
   |
 6 |     let mut name: &'static str = "Back Squat";
   |                   ------------ type annotation requires that `temporary` is borrowed for `'static`
 7 |     {
 8 |         let temporary = String::from("Zercher Squat");
   |             --------- binding `temporary` declared here
 9 |         overwrite(&mut name, &temporary);
   |                              ^^^^^^^^^^ borrowed value does not live long enough
10 |     } // temporary is freed here
   |     - `temporary` dropped here while still borrowed
```

Because `&mut &'a str` is invariant in `&'a str`, `'a` must be exactly
`'static`. So `&temporary` would need to live forever.

## The "borrowed forever" trap

Invariance also causes a common, confusing error. Here one lifetime is used
for two different things:

```rust,compile_fail
fn add<'a>(list: &'a mut Vec<&'a str>, item: &'a str) {
    list.push(item);
}

fn main() {
    let mut list: Vec<&str> = Vec::new();
    add(&mut list, "squat");
    add(&mut list, "bench");
    println!("{list:?}");
}
```

```text
error[E0499]: cannot borrow `list` as mutable more than once at a time
  |
7 |     add(&mut list, "squat");
  |         --------- first mutable borrow occurs here
8 |     add(&mut list, "bench");
  |         ^^^^^^^^^
  |         |
  |         second mutable borrow occurs here
  |         first borrow later used here
```

`Vec<&'x str>` is behind `&mut`, so `'a` must equal `'x`, the lifetime of the
strings in the list. That lifetime covers every later use of `list`. So the
first `&mut list` borrow must also last that long: the list is mutably
borrowed for the rest of its life. The fix is to give the two roles separate
lifetimes (or let elision do it):

```rust
fn add<'a>(list: &mut Vec<&'a str>, item: &'a str) {
    list.push(item);
}

fn main() {
    let mut list: Vec<&str> = Vec::new();
    add(&mut list, "squat");
    add(&mut list, "bench");
    println!("{list:?}");
}
```

> **Pitfall:** `&'a mut Thing<'a>` is almost always a bug. If you see it in
> your own signatures, split the lifetimes.

## `'static`: two different meanings

### `&'static T`: a reference valid until the program ends

String literals, `static` items, and leaked boxes have this type.

```rust
static DEFAULT_UNIT: &str = "kg"; // &'static str

fn config_name() -> &'static str {
    let s = String::from("liftlog-dev");
    Box::leak(s.into_boxed_str()) // never freed; fine for one-time config
}

fn main() {
    println!("{DEFAULT_UNIT} {}", config_name());
}
```

### `T: 'static`: the type holds no short-lived borrows

A bound `T: 'static` does **not** mean "lives forever". It means "a value of
`T` *could* be kept forever, because it borrows nothing that might die".
Every owned type qualifies: `String`, `Vec<u8>`, `Box<dyn Error>`, `u32`.
A type with a non-static reference does not: `&'a str`, `Parser<'a>`.

```rust
use std::fmt::Debug;

fn keep_for_later<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    Box::new(value)
}

fn main() {
    let owned = String::from("owned is fine");
    let boxed = keep_for_later(owned); // String: 'static
    println!("{boxed:?}");
}
```

```rust,compile_fail
use std::fmt::Debug;

fn keep_for_later<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    Box::new(value)
}

fn main() {
    let local = String::from("local");
    let boxed = keep_for_later(&local); // T = &'a String: not 'static
    println!("{boxed:?}");
}
```

```text
error[E0597]: `local` does not live long enough
   |
 9 |     let boxed = keep_for_later(&local); // T = &'a String: not 'static
   |                 ---------------^^^^^^-
   |                 |              |
   |                 |              borrowed value does not live long enough
   |                 argument requires that `local` is borrowed for `'static`
```

You meet `T: 'static` constantly: `std::thread::spawn` needs `F: 'static`,
`tokio::spawn` needs `F: 'static`, and `Box<dyn Error>` means
`Box<dyn Error + 'static>`. The fix is almost never "make it live forever".
The fix is "pass owned data" (`move` it, clone it, or wrap it in `Arc`).

## Trait object lifetime defaults

Every trait object has a lifetime bound, often hidden:

- `Box<dyn Trait>` means `Box<dyn Trait + 'static>`.
- `&'a dyn Trait` means `&'a (dyn Trait + 'a)`.

So `Vec<Box<dyn Projection>>` cannot hold a projection that borrows a local.
If you need that, write it out: `Vec<Box<dyn Projection + 'a>>`.

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Borrowing<'a> {
    name: &'a str,
}

impl Describe for Borrowing<'_> {
    fn describe(&self) -> String {
        format!("borrowing {}", self.name)
    }
}

fn describe_all<'a>(items: &[Box<dyn Describe + 'a>]) -> Vec<String> {
    items.iter().map(|i| i.describe()).collect()
}

fn main() {
    let name = String::from("Bench");
    let items: Vec<Box<dyn Describe + '_>> = vec![Box::new(Borrowing { name: &name })];
    println!("{:?}", describe_all(&items));
}
```

## Higher-ranked trait bounds (preview)

Sometimes a closure must work for *any* lifetime the caller picks, not one
fixed lifetime. You write that as `for<'a> Fn(&'a str) -> &'a str`. You
rarely type it: `Fn(&str) -> &str` in a bound already means that, through
elision. You will see `for<'a>` in compiler errors and library docs. Read it
as "for every lifetime `'a`".

## Further reading

- [The Rustonomicon: Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)
- [The Reference: Subtyping and Variance](https://doc.rust-lang.org/reference/subtyping.html)
- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md) — read misconceptions 2 and 5.

## Key points

- `'long: 'short` makes `&'long T` usable as `&'short T`. Lifetimes are Rust's only subtyping.
- `&T` is covariant. `&mut T`, `Cell<T>`, and `RefCell<T>` are invariant in `T`. `fn(T)` is contravariant in `T`.
- Invariance prevents writing short-lived data into long-lived slots.
- `&'a mut Thing<'a>` locks the value for its whole life. Split the lifetimes.
- `&'static T` lives forever. `T: 'static` only means "holds no borrows shorter than `'static`". Owned types satisfy it.
- `Box<dyn Trait>` is `Box<dyn Trait + 'static>`. Write `+ 'a` to store borrowing trait objects.
