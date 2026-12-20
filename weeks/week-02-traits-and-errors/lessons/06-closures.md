# Lesson 6: Closures and the `Fn` traits

## What you will learn

- Write closures and predict how they capture variables.
- Explain `Fn`, `FnMut`, and `FnOnce` and pick the right bound.
- Use `move` closures and know when you need them.
- Return closures with `impl Fn` and store them with `Box<dyn Fn>`.

## Closures capture their environment

A closure is an anonymous function that can use variables from the scope where you define it.

```rust
fn main() {
    let bar_kg = 20.0;
    let total = |plates_kg: f64| bar_kg + 2.0 * plates_kg;
    assert_eq!(total(25.0), 70.0);
}
```

Parameter and return types are usually inferred. Each closure has its own unique, unnameable type. That is why you pass closures through generics or `impl Fn`, never by naming their type.

> **Coming from Kotlin/Swift:** Kotlin lambdas and Swift closures capture by reference and keep captured objects alive through the GC or ARC. A Rust closure captures in the *least powerful* way that works: by shared reference, by mutable reference, or by value. The borrow checker then applies the usual rules to those captures.

## Three ways to capture, three traits

The compiler looks at what the body *does* with each captured variable:

| Body does | Capture | Closure implements |
|---|---|---|
| Only reads it | `&T` | `Fn` (and `FnMut`, `FnOnce`) |
| Mutates it | `&mut T` | `FnMut` (and `FnOnce`) |
| Moves it out (consumes it) | `T` | `FnOnce` only |

The traits form a hierarchy. Every `Fn` is also `FnMut`. Every `FnMut` is also `FnOnce`.

- `Fn`: callable many times through `&self`. No mutation.
- `FnMut`: callable many times through `&mut self`. May mutate its captures.
- `FnOnce`: callable once, through `self`. May consume its captures.

```rust
fn main() {
    // Fn: reads `unit`.
    let unit = String::from("kg");
    let label = |w: u32| format!("{w} {unit}");
    assert_eq!(label(100), "100 kg");
    assert_eq!(label(60), "60 kg");

    // FnMut: mutates `count`. The closure itself must be `mut`.
    let mut count = 0;
    let mut tick = || count += 1;
    tick();
    tick();
    assert_eq!(count, 2);

    // FnOnce: moves `name` out of the closure.
    let name = String::from("squat");
    let consume = move || name;
    let owned: String = consume();
    assert_eq!(owned, "squat");
    // consume(); // error[E0382]: use of moved value: `consume`
}
```

Note `assert_eq!(count, 2)` after the calls. While `tick` exists and is still used, it holds `&mut count`, so you could not read `count`. After the last use of `tick`, the borrow ends.

## Choosing the bound

When you *accept* a closure, ask for the least you need. That lets callers pass the most closures.

```rust
// Called once: accept FnOnce. Any closure qualifies.
fn with_default<T>(value: Option<T>, make: impl FnOnce() -> T) -> T {
    match value {
        Some(v) => v,
        None => make(),
    }
}

// Called many times, may mutate: accept FnMut.
fn repeat(n: usize, mut f: impl FnMut(usize)) {
    for i in 0..n {
        f(i);
    }
}

// Called many times, maybe from several places at once: accept Fn.
fn apply_all(values: &[i32], f: impl Fn(i32) -> i32) -> Vec<i32> {
    values.iter().map(|&v| f(v)).collect()
}

fn main() {
    let fallback = String::from("bodyweight");
    assert_eq!(with_default(None, move || fallback), "bodyweight");

    let mut seen = Vec::new();
    repeat(3, |i| seen.push(i));
    assert_eq!(seen, vec![0, 1, 2]);

    assert_eq!(apply_all(&[1, 2], |v| v * 10), vec![10, 20]);
}
```

The standard library follows the same rule. `Option::unwrap_or_else` takes `FnOnce`. `Iterator::map` takes `FnMut`. `thread::spawn` takes `FnOnce + Send + 'static`.

> **Idiom:** Accept `FnOnce` if you call it once, `FnMut` if you call it repeatedly, and `Fn` only if you must call it through a shared reference (for example, from several threads).

## `move` closures

`move` forces the closure to take ownership of everything it captures, even if the body only reads it. You need it when the closure outlives the current scope.

```rust,compile_fail
fn make_greeter(name: String) -> impl Fn() -> String {
    // Borrows `name`, which dies when this function returns.
    || format!("hello, {name}")
}

fn main() {}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `name`, which is owned by the current function
```

The fix is `move || format!("hello, {name}")`. The compiler error even suggests it.

`move` does not change which `Fn` trait the closure implements. A `move` closure that only reads its captures is still `Fn`. `move` decides *how* values are captured; the body decides *what* the closure can do with them.

> **Pitfall:** `move` moves every captured variable. If you need to keep using one of them, clone it first under a new name and move the clone:
> `let unit2 = unit.clone(); let f = move || unit2.len();`

## Returning closures

A function returns a closure with `impl Fn...`. The closure almost always needs `move`.

```rust
fn make_counter(start: u32) -> impl FnMut() -> u32 {
    let mut n = start;
    move || {
        n += 1;
        n
    }
}

fn plate_loader(bar_kg: f64) -> impl Fn(f64) -> f64 {
    move |per_side| bar_kg + 2.0 * per_side
}

fn main() {
    let mut next = make_counter(0);
    assert_eq!(next(), 1);
    assert_eq!(next(), 2);

    let olympic = plate_loader(20.0);
    assert_eq!(olympic(50.0), 120.0);
}
```

The counter owns `n`. Each call mutates it, so the closure is `FnMut`. Two counters from two calls have separate state.

## Storing closures: `Box<dyn Fn>`

`impl Fn` is one concrete type. To store *different* closures in one collection, use a trait object.

```rust
type Handler = Box<dyn Fn(&str) -> String>;

struct Commands {
    handlers: Vec<(String, Handler)>,
}

impl Commands {
    fn on(&mut self, name: &str, f: impl Fn(&str) -> String + 'static) {
        self.handlers.push((name.to_string(), Box::new(f)));
    }

    fn run(&self, name: &str, arg: &str) -> Option<String> {
        self.handlers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, f)| f(arg))
    }
}

fn main() {
    let mut cmds = Commands { handlers: Vec::new() };
    let suffix = String::from("!");
    cmds.on("shout", move |s| format!("{}{suffix}", s.to_uppercase()));
    cmds.on("len", |s| s.len().to_string());

    assert_eq!(cmds.run("shout", "go").as_deref(), Some("GO!"));
    assert_eq!(cmds.run("len", "squat").as_deref(), Some("5"));
    assert_eq!(cmds.run("nope", ""), None);
}
```

Why `+ 'static`? A `Box<dyn Fn>` has no lifetime parameter here, so the default bound is `'static`: the closure may not hold short-lived borrows. Moving owned data in satisfies it.

> **Pitfall:** `Box<dyn FnOnce()>` can be called (since Rust 1.35), but only once, by value. To store "call later, at most once", hold it in an `Option<Box<dyn FnOnce()>>` and `take()` it. Exercise 4.4 uses that pattern with a generic `F: FnOnce`.

## Function pointers

A plain function or a closure that captures nothing coerces to a function pointer, `fn(A) -> B`. Function pointers implement all three `Fn` traits.

```rust
fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    let ops: [fn(i32) -> i32; 2] = [double, |x| x + 1];
    assert_eq!(ops.iter().map(|f| f(10)).collect::<Vec<_>>(), vec![20, 11]);

    // Pass a named function wherever a closure is expected.
    let v: Vec<i32> = [1, 2].into_iter().map(double).collect();
    assert_eq!(v, vec![2, 4]);
}
```

In the capstone, `Iterator::fold(state, A::evolve)` passes the associated function `evolve` as the folding closure.

## Further reading

- [The Rust Book, ch. 13.1: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [std::ops::Fn](https://doc.rust-lang.org/std/ops/trait.Fn.html), [FnMut](https://doc.rust-lang.org/std/ops/trait.FnMut.html), [FnOnce](https://doc.rust-lang.org/std/ops/trait.FnOnce.html)

## Key points

- A closure captures each variable by `&`, `&mut`, or value, the least that its body needs.
- `Fn` reads, `FnMut` mutates, `FnOnce` consumes. Every `Fn` is `FnMut`; every `FnMut` is `FnOnce`.
- Accept the weakest bound you can: `FnOnce` if called once, else `FnMut`, else `Fn`.
- `move` changes how captures are taken (by value), not which trait the closure implements.
- Return closures with `impl Fn...`. Store mixed closures as `Box<dyn Fn...>`.
