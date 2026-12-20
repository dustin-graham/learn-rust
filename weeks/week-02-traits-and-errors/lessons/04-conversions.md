# Lesson 4: Conversion traits

## What you will learn

- Implement `From` and get `Into` for free.
- Model fallible conversions with `TryFrom` and parsing with `FromStr`.
- Accept flexible arguments with `AsRef` and `impl Into<String>`.
- Use `Deref` for smart-pointer-like wrappers, and know when not to.

## `From` and `Into`

`From<T> for U` says "a `U` can always be built from a `T`". It cannot fail.

```rust
#[derive(Debug, PartialEq)]
struct Celsius(f64);

#[derive(Debug, PartialEq)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f = Fahrenheit::from(Celsius(100.0));
    assert_eq!(f, Fahrenheit(212.0));

    // `Into` comes for free from a blanket impl in std.
    let g: Fahrenheit = Celsius(0.0).into();
    assert_eq!(g, Fahrenheit(32.0));
}
```

The standard library contains `impl<T, U: From<T>> Into<U> for T`. So you implement `From`, and every caller gets `.into()`.

> **Idiom:** Implement `From`, never `Into` directly. Accept `impl Into<T>` in function arguments when you want callers to pass several types.

The most common case is strings:

```rust
struct Exercise {
    name: String,
}

impl Exercise {
    fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

fn main() {
    let a = Exercise::new("Squat");               // &str
    let b = Exercise::new(String::from("Bench")); // String, moved, no copy
    assert_eq!(a.name, "Squat");
    assert_eq!(b.name, "Bench");
}
```

A caller who already owns a `String` hands it over without a new allocation. A caller with a `&str` pays one allocation. Either way the call site stays clean.

`From` also powers the `?` operator. When `?` meets an `Err(e)`, it returns `Err(From::from(e))`. Lesson 5 builds on that.

> **Pitfall:** A `From` impl should be lossless and obvious. `From<f64> for Weight` that silently clamps negative numbers to zero is a lie. Use `TryFrom` when input can be invalid.

## `TryFrom` and `TryInto`

`TryFrom` is `From` that can fail. You choose the error type.

```rust
#[derive(Debug, PartialEq)]
struct Reps(u16);

#[derive(Debug, PartialEq)]
struct OutOfRange(i64);

impl TryFrom<i64> for Reps {
    type Error = OutOfRange;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match u16::try_from(value) {
            Ok(n @ 1..=100) => Ok(Reps(n)),
            _ => Err(OutOfRange(value)),
        }
    }
}

fn main() {
    assert_eq!(Reps::try_from(5), Ok(Reps(5)));
    assert_eq!(Reps::try_from(0), Err(OutOfRange(0)));

    let r: Result<Reps, _> = 101_i64.try_into();
    assert_eq!(r, Err(OutOfRange(101)));
}
```

`type Error` is an associated type: each conversion has exactly one error type. `TryInto` is the mirror, given to you by a blanket impl like `Into`.

The numeric types use `TryFrom` too. `u16::try_from(70_000_u32)` returns an error instead of silently truncating like `as u16` would.

> **Pitfall:** `as` casts between integers truncate or wrap without warning. `300_i32 as u8` is `44`. Use `TryFrom` (or `From` for widening) in domain code. Keep `as` for float-to-int where you have checked the range, and for low-level code.

## `FromStr` and `str::parse`

`FromStr` is the parsing trait. Implement it, and callers get `"...".parse::<YourType>()`.

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Equipment {
    Barbell,
    Dumbbell,
    Bodyweight,
}

#[derive(Debug, PartialEq)]
struct UnknownEquipment(String);

impl FromStr for Equipment {
    type Err = UnknownEquipment;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "barbell" => Ok(Equipment::Barbell),
            "dumbbell" => Ok(Equipment::Dumbbell),
            "bodyweight" => Ok(Equipment::Bodyweight),
            other => Err(UnknownEquipment(other.to_string())),
        }
    }
}

fn main() {
    assert_eq!("Barbell".parse(), Ok(Equipment::Barbell));
    assert_eq!(
        "kettlebell".parse::<Equipment>(),
        Err(UnknownEquipment("kettlebell".into()))
    );
    let _ = Equipment::Dumbbell;
    let _ = Equipment::Bodyweight;
}
```

Why `FromStr` and not `TryFrom<&str>`? Both work. `FromStr` is older and is what `parse` uses. Implement `FromStr` for "text to value". Use `TryFrom` for "value to value".

## `AsRef`: cheap reference conversions

`AsRef<T>` means "I can lend you a `&T` cheaply". Use it to accept many owned or borrowed forms.

```rust
use std::path::Path;

fn file_name_len<P: AsRef<Path>>(path: P) -> usize {
    path.as_ref()
        .file_name()
        .map(|n| n.len())
        .unwrap_or(0)
}

fn count_long<I, S>(names: I) -> usize
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    names.into_iter().filter(|n| n.as_ref().len() > 5).count()
}

fn main() {
    assert_eq!(file_name_len("/tmp/plan.json"), 9);
    assert_eq!(file_name_len(String::from("a.txt")), 5);

    assert_eq!(count_long(["squat", "deadlift"]), 1);
    assert_eq!(count_long(vec![String::from("romanian deadlift")]), 1);
}
```

`std::fs::read_to_string` takes `impl AsRef<Path>`. That is why you can pass a `&str`, a `String`, or a `PathBuf`.

`AsRef` vs `Into`: `AsRef` borrows and is free. `Into` consumes and may allocate. Take `impl AsRef<str>` if you only read the string. Take `impl Into<String>` if you will store it.

> **Coming from Kotlin/Swift:** You might reach for `CharSequence` or `StringProtocol`. `AsRef<str>` plays that role: one function, many string-like inputs, no copies.

`Borrow<T>` looks similar. It adds a promise that `Eq`, `Hash`, and `Ord` behave the same on the borrowed form. That is why `HashMap<String, V>::get` accepts a `&str`. You will rarely implement `Borrow` yourself.

## `Deref`: and when not to use it

`Deref` powers the `*` operator and **auto-deref**: if a method is not found on `T`, the compiler tries `*T`, then `**T`, and so on. `String` derefs to `str`. `Vec<T>` derefs to `[T]`. `Box<T>` derefs to `T`. That is why `my_string.len()` and `my_vec.iter()` work: those methods live on `str` and `[T]`.

`Deref` fits a type that *is a pointer to* or *is a container of* its target and adds an invariant:

```rust
use std::ops::Deref;

/// A Vec that is never empty.
struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    fn new(first: T) -> Self {
        NonEmpty(vec![first])
    }

    fn head(&self) -> &T {
        &self.0[0] // safe: never empty
    }
}

impl<T> Deref for NonEmpty<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

fn main() {
    let list = NonEmpty::new(3);
    assert_eq!(*list.head(), 3);
    assert_eq!(list.len(), 1);          // a slice method, through Deref
    assert_eq!(list.iter().sum::<i32>(), 3);
}
```

Note the target is `[T]`, not `Vec<T>`. A shared slice cannot change length. If you also added `DerefMut<Target = Vec<T>>`, any caller could write `list.clear()` and break the "never empty" promise.

> **Pitfall:** Do not use `Deref` to fake inheritance. A `struct Admin { user: User }` with `Deref<Target = User>` looks handy. But it confuses readers, breaks with generic code (trait bounds do not auto-deref), and leaks the inner type's whole API. The API Guidelines say: only smart pointers implement `Deref` ([C-DEREF](https://rust-lang.github.io/api-guidelines/predictability.html#c-deref)). For a domain newtype, write explicit methods or an `as_inner()` accessor.

## The conversion map

| You want | Use |
|---|---|
| Infallible value conversion | `impl From<A> for B`, call `.into()` |
| Fallible value conversion | `impl TryFrom<A> for B` |
| Parse text | `impl FromStr`, call `.parse()` |
| Accept many borrowed forms | `impl AsRef<str>` / `AsRef<Path>` / `AsRef<[T]>` |
| Accept many owned forms to store | `impl Into<String>` |
| Smart pointer or container access | `impl Deref` (rarely) |

## Further reading

- [std::convert](https://doc.rust-lang.org/std/convert/index.html)
- [std::ops::Deref](https://doc.rust-lang.org/std/ops/trait.Deref.html) and the "Deref coercion" notes
- [Rust API Guidelines: Predictability](https://rust-lang.github.io/api-guidelines/predictability.html)

## Key points

- Implement `From`. Callers get `Into` for free. `?` uses `From` to convert errors.
- Use `TryFrom` and `FromStr` for anything that can fail. Never hide failure inside `From`.
- Prefer `TryFrom` over `as` for integer conversions in domain code.
- `AsRef` borrows cheaply. `Into` takes ownership. Pick based on whether you store the value.
- `Deref` is for smart pointers and containers. Do not use it to imitate inheritance.
