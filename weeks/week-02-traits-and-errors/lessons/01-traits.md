# Lesson 1: Traits

## What you will learn

- Define a trait and implement it for your own types.
- Write default methods that build on required methods.
- Constrain generic functions with trait bounds and `where` clauses.
- Use `impl Trait` in argument and return position.
- Know the orphan rule and why it exists.

## A trait is a set of capabilities

A trait names a set of methods a type can provide. Any type can implement it, including types you did not write.

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Exercise {
    name: String,
    sets: u32,
}

impl Describe for Exercise {
    fn describe(&self) -> String {
        format!("{} for {} sets", self.name, self.sets)
    }
}

fn main() {
    let squat = Exercise { name: "Squat".into(), sets: 5 };
    assert_eq!(squat.describe(), "Squat for 5 sets");
}
```

The `impl Describe for Exercise` block lives apart from the struct definition. The struct says what the data *is*. Each `impl Trait for Type` block says what it *can do*. You add capabilities without touching the struct.

> **Coming from Kotlin/Swift/Java:** A trait is closest to a Swift protocol. Like a Kotlin or Java interface, it declares methods. Unlike an interface, the implementation sits in its own block, outside the type. So you can implement your trait for `i32` or `Vec<T>`, the way a Swift extension adds conformance.

Type every example in this lesson by hand. Run it. Then break it on purpose and read the error.

## Default methods

A trait can give a method a body. Implementors get it for free and may override it.

```rust
trait Shape {
    fn name(&self) -> &'static str;
    fn area(&self) -> f64;

    // A default method. It uses the required methods.
    fn summary(&self) -> String {
        format!("{} with area {:.1}", self.name(), self.area())
    }
}

struct Square(f64);

impl Shape for Square {
    fn name(&self) -> &'static str {
        "square"
    }
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

fn main() {
    assert_eq!(Square(3.0).summary(), "square with area 9.0");
}
```

Why this matters: the trait author writes the logic once. Implementors supply only the few primitive methods. `Iterator` is the extreme case: you implement one method, `next`, and get more than seventy adapters for free. You will do that in Lesson 7.

> **Idiom:** Keep the required surface small. Build everything else as default methods on top of it.

A default method cannot read fields. Traits have no fields. A default method knows only the other methods of the trait.

## Trait bounds: generic functions that need a capability

A generic function works for many types. A **trait bound** says which capabilities those types must have.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

// T can be any type, as long as it implements Shape.
fn total_area<T: Shape>(shapes: &[T]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let squares = [Square(1.0), Square(2.0)];
    assert_eq!(total_area(&squares), 5.0);
}
```

Without the bound, the compiler refuses to call `area`. It does not guess. It checks the generic function once, against the bound, before any caller uses it.

```rust,compile_fail
fn total_area<T>(shapes: &[T]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {}
```

```text
error[E0599]: no method named `area` found for reference `&T` in the current scope
```

> **Coming from Java:** Java checks generics against bounds too (`<T extends Shape>`). C++ templates do not: they fail at the call site. Rust behaves like Java here. The error points at the generic function, not deep inside a caller.

### `where` clauses

When bounds get long, move them to a `where` clause. It means the same thing. It reads better.

```rust
use std::fmt::Debug;

fn log_pair<A, B>(a: A, b: B) -> String
where
    A: Debug + Clone,
    B: Debug,
{
    let copy = a.clone();
    format!("{copy:?} / {b:?}")
}

fn main() {
    assert_eq!(log_pair(1, "x"), "1 / \"x\"");
}
```

`A: Debug + Clone` means "A implements both". You will write `where` clauses daily.

## `impl Trait` in argument position

`impl Trait` in an argument is short for an anonymous generic parameter.

```rust
use std::fmt::Display;

fn shout(value: impl Display) -> String {
    format!("{value}!").to_uppercase()
}

// Same as:
fn shout_generic<T: Display>(value: T) -> String {
    format!("{value}!").to_uppercase()
}

fn main() {
    assert_eq!(shout("go"), "GO!");
    assert_eq!(shout_generic(42), "42!");
}
```

Use the short form when the type appears once and callers never need to name it. Use the named form when two parameters must share a type, or when a caller needs turbofish syntax (`shout_generic::<u8>(7)`).

## `impl Trait` in return position

In return position, `impl Trait` means "one concrete type that I do not name". The caller sees only the trait.

```rust
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn main() {
    let v: Vec<u32> = evens(7).collect();
    assert_eq!(v, vec![0, 2, 4, 6]);
}
```

The real type here is `Filter<Range<u32>, {closure}>`. You cannot write the closure's type at all. `impl Trait` is the only way to return it without a heap allocation.

> **Pitfall:** Return-position `impl Trait` is still *one* type. You cannot return a `Filter` in one branch and a `Map` in another. For that, see `Box<dyn Trait>` in Lesson 2.

## The orphan rule

You may write `impl Trait for Type` only if your crate defines the trait **or** the type (or both).

```rust,compile_fail
use std::fmt;

// Both Display and Vec are from std. Neither is ours.
impl fmt::Display for Vec<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes", self.len())
    }
}

fn main() {}
```

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
```

Why: if two crates could both implement `Display for Vec<u8>`, the compiler could not choose. The rule guarantees at most one impl ("coherence"). The fix is a **newtype**: wrap the foreign type in your own struct. Lesson 9 covers this.

## Traits for foreign types: extension traits

The orphan rule allows *your* trait on *their* type. This is how you add methods to standard types.

```rust
trait Kilograms {
    fn kg(self) -> f64;
}

impl Kilograms for u32 {
    fn kg(self) -> f64 {
        f64::from(self)
    }
}

fn main() {
    assert_eq!(100_u32.kg(), 100.0);
}
```

The method is visible only where the trait is in scope (`use crate::Kilograms;`). That keeps extensions explicit. Exercise 5.5 builds a real extension trait for all iterators.

## Associated functions and constants in traits

A trait method need not take `self`. It can also declare constants.

```rust
trait Aggregate {
    const CATEGORY: &'static str;

    fn stream_name(id: u64) -> String {
        format!("{}-{id}", Self::CATEGORY)
    }
}

struct Exercise;

impl Aggregate for Exercise {
    const CATEGORY: &'static str = "exercise";
}

fn main() {
    assert_eq!(Exercise::stream_name(7), "exercise-7");
}
```

`Exercise` here is a **marker type**: it holds no data. It exists only to carry trait impls. The capstone uses exactly this shape for its `Aggregate` trait.

## Further reading

- [The Rust Book, ch. 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust Reference: Implementations and coherence](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence)

## Key points

- A trait declares capabilities. `impl Trait for Type` blocks live apart from the type.
- Default methods give implementors behaviour for free. Keep the required set small.
- Trait bounds (`T: Shape`, `where` clauses) let generic code call trait methods. The compiler checks the generic body once, against the bounds.
- `impl Trait` in arguments is an anonymous generic. In return position it hides one concrete type.
- The orphan rule: you must own the trait or the type. Wrap foreign types in a newtype when you own neither.
