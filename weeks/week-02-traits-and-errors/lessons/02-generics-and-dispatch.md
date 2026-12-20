# Lesson 2: Generics, monomorphization, and `dyn Trait`

## What you will learn

- Write generic structs, enums, and `impl` blocks.
- Explain monomorphization and its cost.
- Use `dyn Trait` trait objects and explain the vtable.
- Know which traits can be used as `dyn` (dyn compatibility, also called object safety).
- Choose between associated types and generic trait parameters.

## Generic types

Structs, enums, and `impl` blocks take type parameters, just like functions.

```rust
#[derive(Debug, PartialEq)]
struct Pair<T> {
    left: T,
    right: T,
}

impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        if self.left >= self.right { &self.left } else { &self.right }
    }
}

// Methods only for one concrete type.
impl Pair<f64> {
    fn mean(&self) -> f64 {
        (self.left + self.right) / 2.0
    }
}

fn main() {
    let p = Pair { left: 3, right: 9 };
    assert_eq!(*p.larger(), 9);
    assert_eq!(Pair { left: 1.0, right: 2.0 }.mean(), 1.5);
}
```

Read `impl<T: PartialOrd> Pair<T>` as: "for every `T` that is `PartialOrd`, `Pair<T>` has these methods". The second block adds `mean` only to `Pair<f64>`. `Option<T>` and `Result<T, E>` are generic enums built the same way.

## Monomorphization

The compiler generates a separate copy of generic code for each concrete type you use. This is **monomorphization**.

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    // Two copies exist in the binary: largest::<i32> and largest::<f64>.
    assert_eq!(largest(&[1, 5, 3]), 5);
    assert_eq!(largest(&[0.5, 0.1]), 0.5);
}
```

The benefit: each copy is specialized. Calls are direct and can be inlined. Generic Rust code runs as fast as hand-written code for each type. This is a "zero-cost abstraction".

The cost: more machine code and longer compile times. A generic function used with fifty types is compiled fifty times.

> **Coming from Java/Kotlin:** JVM generics are *erased*. `List<String>` and `List<Integer>` share one compiled class, and every element is a boxed object. Rust does the opposite: each instantiation is its own code, and a `Vec<i32>` stores raw `i32`s inline. Swift sits in between: it specializes when it can and passes witness tables when it cannot.

## Trait objects: `dyn Trait`

Sometimes you need values of *different* types in one collection. Generics cannot do that: a `Vec<T>` has one `T`. A **trait object** can.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Square(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle(1.0)), Box::new(Square(2.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    assert!((total - (std::f64::consts::PI + 4.0)).abs() < 1e-9);
}
```

`dyn Shape` is a type whose size is unknown at compile time. A `Circle` and a `Square` differ in size. So you always use it behind a pointer: `&dyn Shape`, `Box<dyn Shape>`, or `Arc<dyn Shape>`.

That pointer is a **fat pointer**: two words. One points at the data. The other points at a **vtable**, a static table holding the size, alignment, drop function, and one function pointer per trait method. A call such as `s.area()` loads the function pointer from the vtable and calls it. This is **dynamic dispatch**.

```rust
use std::mem::size_of;

trait Shape {
    fn area(&self) -> f64;
}

fn main() {
    assert_eq!(size_of::<&u8>(), size_of::<usize>());
    assert_eq!(size_of::<&dyn Shape>(), 2 * size_of::<usize>());
}
```

> **Coming from Kotlin/Java/Swift:** Every interface call on the JVM is dynamic dispatch, and every object carries a class pointer. In Rust, a value has no hidden header. The vtable pointer lives in the *reference*, and only when you ask for `dyn`. Swift's `any Protocol` existential is the closest match.

### Static vs dynamic dispatch: the trade-off

| | Generics (`T: Trait`) | Trait objects (`dyn Trait`) |
|---|---|---|
| Dispatch | Static. Direct call, inlinable. | Dynamic. Indirect call via vtable. |
| Mixed types in one collection | No | Yes |
| Binary size | Grows per type used | One copy |
| Needs a pointer | No | Yes (`&`, `Box`, `Arc`) |
| Trait restrictions | None | Must be dyn compatible |

> **Idiom:** Default to generics. Reach for `dyn` when you need a heterogeneous collection, a plugin-style registry, or a smaller binary and faster compile. The vtable call itself costs a few nanoseconds. The lost inlining usually matters more.

`Box<dyn Trait>` also solves the "two return types" problem from Lesson 1:

```rust
fn numbers(evens: bool) -> Box<dyn Iterator<Item = u32>> {
    if evens {
        Box::new((0..10).filter(|n| n % 2 == 0))
    } else {
        Box::new((0..10).map(|n| n * 3))
    }
}

fn main() {
    assert_eq!(numbers(true).count(), 5);
    assert_eq!(numbers(false).last(), Some(27));
}
```

## Dyn compatibility (object safety)

Not every trait can become a `dyn Trait`. The vtable needs one function pointer per method. Some methods cannot have one. The Rust Reference calls the rule **dyn compatibility**. Older docs call it **object safety**.

A trait is *not* dyn compatible if any method:

- mentions `Self` anywhere except the receiver, as in `-> Self` or `other: &Self` (behind `dyn`, the concrete type is unknown),
- has its own generic type parameters (there would be infinitely many copies),
- takes no `self` at all (there is no data pointer to dispatch on),
- returns `impl Trait`, which includes every `async fn` in a trait (each implementor returns a different hidden type),

unless that method opts out with `where Self: Sized`. The trait also must not require `Self: Sized` itself, and must not have associated constants.

```rust,compile_fail
trait Cloner {
    fn duplicate(&self) -> Self;
}

fn use_it(_c: &dyn Cloner) {}

fn main() {}
```

```text
error[E0038]: the trait `Cloner` is not dyn compatible
```

The escape hatch: mark the offending method `where Self: Sized`. It then disappears from the vtable. Concrete types can still call it.

```rust
trait Cloner {
    fn name(&self) -> String;

    fn duplicate(&self) -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
struct Plan(String);

impl Cloner for Plan {
    fn name(&self) -> String {
        self.0.clone()
    }
    fn duplicate(&self) -> Self {
        self.clone()
    }
}

fn main() {
    let p = Plan("push".into());
    let d: &dyn Cloner = &p;
    assert_eq!(d.name(), "push");
    assert_eq!(p.duplicate().0, "push");
}
```

This is why `Clone` itself is not dyn compatible (`clone` returns `Self`), and why `Iterator` is (its generic adapters all carry `where Self: Sized`).

## Associated types vs generic parameters

A trait can have a type "slot" that each implementor fills in. Two ways exist.

**Associated type**: one choice per implementing type.

```rust
trait Projection {
    type Event;
    type State: Default;

    fn apply(state: Self::State, event: &Self::Event) -> Self::State;
}

struct Counter;

impl Projection for Counter {
    type Event = i64;
    type State = i64;

    fn apply(state: i64, event: &i64) -> i64 {
        state + event
    }
}

fn main() {
    let total = [1, 2, 3].iter().fold(0, Counter::apply);
    assert_eq!(total, 6);
}
```

**Generic parameter**: many impls per type, one per parameter.

```rust
trait Convert<T> {
    fn convert(&self) -> T;
}

struct Grams(u32);

impl Convert<f64> for Grams {
    fn convert(&self) -> f64 {
        f64::from(self.0) / 1000.0
    }
}

impl Convert<String> for Grams {
    fn convert(&self) -> String {
        format!("{} g", self.0)
    }
}

fn main() {
    let g = Grams(2500);
    let kg: f64 = g.convert();
    let label: String = g.convert();
    assert_eq!(kg, 2.5);
    assert_eq!(label, "2500 g");
}
```

The rule of thumb: if a type can sensibly implement the trait only once, use an associated type. `Iterator` has `type Item` because a given iterator yields one kind of item. `From<T>` is generic because `String` converts from `&str`, `char`, `Box<str>`, and more.

Associated types also keep signatures short. Compare `fn sum<I: Iterator>(i: I) -> I::Item` with a world where you would write `fn sum<I: Iterator<T>, T>(i: I) -> T` everywhere.

> **Pitfall:** Using a generic parameter "for flexibility" when an associated type fits. Callers then need type annotations at every call, because the compiler cannot infer which impl you meant.

The capstone's `Aggregate` trait uses associated types for `Command`, `Event`, `Error`, and `State`. An aggregate has exactly one of each.

## Further reading

- [The Rust Book, ch. 10.1: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [The Rust Book, ch. 18.2: Trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Rust Reference: Dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [The Rust Book, ch. 20.2: Associated types](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)

## Key points

- Generics are monomorphized: one specialized copy per concrete type. Fast calls, bigger binaries.
- `dyn Trait` lives behind a fat pointer (data + vtable). It allows mixed types at the cost of indirect calls and lost inlining.
- Default to generics. Use `dyn` for heterogeneous collections and registries.
- A trait is dyn compatible only if every method can go in a vtable. `where Self: Sized` exempts a method.
- Use an associated type when each implementor picks exactly one type. Use a generic parameter when a type can implement the trait many times.
