# Lesson 4 — `Drop`, RAII, `mem::take`, and `Cow`

**What you will learn**

- How `Drop` works, and the exact order in which Rust drops values.
- How RAII guards tie cleanup to scope, including on early return and panic.
- Why leaking is "safe", and why you cannot rely on `Drop` for soundness.
- How to move a value out of a `&mut` with `mem::take`, `mem::replace`, and `mem::swap`.
- How `Cow<'_, T>` avoids allocation when you usually do not need to change data.

## `Drop`: code that runs when a value dies

When an owner goes out of scope, Rust calls `drop` on the value. For most
types this is generated for you: drop each field. Implement the `Drop` trait
to run your own code first.

```rust
struct Timer {
    label: &'static str,
    start: std::time::Instant,
}

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{} took {:?}", self.label, self.start.elapsed());
    }
}

fn main() {
    let _t = Timer { label: "load stream", start: std::time::Instant::now() };
    let total: u64 = (1..=1_000).sum();
    println!("total = {total}");
} // prints "load stream took ..."
```

You cannot call `value.drop()` yourself (error E0040), because the compiler
would call it again at scope end. Call `std::mem::drop(value)` (in the
prelude as `drop`) to end a value early. It is just `fn drop<T>(_x: T) {}`: it
takes ownership, and the value dies at the end of that empty function.

A type cannot be both `Copy` and `Drop`. A bit-copy would run the destructor twice.

### Drop order

The order is defined, and tests sometimes depend on it:

1. **Local variables** drop in **reverse** order of declaration.
2. **Struct fields** drop in **declaration** order, after the struct's own `Drop::drop`.
3. **Elements** of a `Vec`, array, or tuple drop **front to back**.
4. **Temporaries** drop at the end of the full statement.
5. `let _ = expr;` does **not** bind. If `expr` makes a new value (a
   temporary such as `Noisy("x")` or `mutex.lock()`), it drops at the end of
   that statement. If `expr` names an existing variable, nothing moves and
   nothing drops. `let _guard = expr;` binds and lives to the end of the scope.

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let _ = Noisy("ignored"); // drops right here
    let _b = Noisy("b");
    let pair = (Noisy("p1"), Noisy("p2"));
    drop(pair); // p1, then p2
    println!("end of main");
} // b, then a
```

Output: `drop ignored`, `drop p1`, `drop p2`, `end of main`, `drop b`, `drop a`.

> **Pitfall:** `let _ = mutex.lock();` unlocks at once. You meant
> `let _guard = mutex.lock();`. Exercise 3.10 has a test for this trap.

## RAII: resources follow scope

**Resource Acquisition Is Initialization** means: get a resource in a
constructor, release it in `Drop`. Then the compiler inserts the cleanup on
every exit path: normal return, `?`, `break`, and panic unwinding. You have
already used RAII types: `Vec` frees memory, `File` closes the descriptor,
`MutexGuard` unlocks, `RefMut` ends the borrow.

Here is a guard that rolls back a change unless you confirm success:

```rust
struct Rollback<'a> {
    stream: &'a mut Vec<String>,
    len_before: usize,
    committed: bool,
}

impl<'a> Rollback<'a> {
    fn new(stream: &'a mut Vec<String>) -> Self {
        let len_before = stream.len();
        Rollback { stream, len_before, committed: false }
    }
    fn push(&mut self, event: &str) {
        self.stream.push(event.to_string());
    }
    fn commit(mut self) {
        self.committed = true;
    } // self drops here, sees committed = true
}

impl Drop for Rollback<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.stream.truncate(self.len_before);
        }
    }
}

fn append_batch(stream: &mut Vec<String>, events: &[&str]) -> Result<(), String> {
    let mut tx = Rollback::new(stream);
    for e in events {
        if e.is_empty() {
            return Err("empty event".into()); // tx drops: rollback
        }
        tx.push(e);
    }
    tx.commit();
    Ok(())
}

fn main() {
    let mut stream = vec!["SessionStarted".to_string()];
    let bad = append_batch(&mut stream, &["SetLogged", ""]);
    println!("{bad:?} {stream:?}"); // Err, only SessionStarted
    append_batch(&mut stream, &["SetLogged", "SessionCompleted"]).unwrap();
    println!("{stream:?}");
}
```

> **Coming from Java/Kotlin/Swift:** `try-with-resources`, Kotlin's `use {}`,
> and Swift's `defer` are opt-in at each call site. RAII is opt-in once, at
> the type. Every user of the type gets correct cleanup for free.

### Leaks are safe; `Drop` is not guaranteed

`std::mem::forget(value)` skips the destructor. `Rc` cycles never drop.
`Box::leak` turns a box into a `&'static mut T` (for `T: 'static`) on purpose. All of these are
safe functions. So:

> **Pitfall:** never write `unsafe` code whose soundness depends on a
> destructor running. Use `Drop` for cleanup and correctness, not for memory
> safety. (The standard library learned this the hard way; search
> "leakpocalypse" if you are curious.)

### Panics inside `drop`

If `drop` panics while the thread is already unwinding from another panic,
the process aborts. Keep `drop` simple and infallible. If cleanup can fail
(flushing a file, committing a transaction), expose an explicit
`close(self) -> Result<..>` method and let `Drop` be the best-effort fallback.

## Moving out of `&mut`: `take`, `replace`, `swap`

You cannot move a field out of something you only borrow. The owner would be
left with a hole:

```rust,compile_fail
enum State {
    Draft { name: String },
    Published { name: String },
}

struct Plan {
    state: State,
}

impl Plan {
    fn publish(&mut self) {
        if let State::Draft { name } = self.state {
            self.state = State::Published { name };
        }
    }
}

fn main() {}
```

```text
error[E0507]: cannot move out of `self.state.name` as enum variant `Draft` which is behind a mutable reference
```

`std::mem` has three tools that move *and* refill in one step:

- `mem::replace(&mut place, new)` puts `new` in and returns the old value.
- `mem::take(&mut place)` is `replace(place, Default::default())`.
- `mem::swap(&mut a, &mut b)` exchanges two places.

```rust
use std::mem;

#[derive(Debug)]
enum State {
    Draft { name: String },
    Published { name: String },
    Archived,
}

struct Plan {
    state: State,
    pending: Vec<String>,
}

impl Plan {
    fn publish(&mut self) {
        // Put a cheap placeholder in, get the old state out by value.
        self.state = match mem::replace(&mut self.state, State::Archived) {
            State::Draft { name } => State::Published { name }, // String moved, not cloned
            other => other,
        };
    }

    fn drain_pending(&mut self) -> Vec<String> {
        mem::take(&mut self.pending) // leaves an empty Vec (no allocation)
    }
}

fn main() {
    let mut plan = Plan {
        state: State::Draft { name: "5x5".into() },
        pending: vec!["PlanPublished".into()],
    };
    plan.publish();
    if let State::Published { name } = &plan.state {
        println!("published {name}");
    }
    println!("drained {:?}", plan.drain_pending());
    println!("{:?}", plan.pending); // []
}
```

> **Idiom:** `Option::take()` is `mem::take` for `Option`: it moves the value
> out and leaves `None`. It is the standard way to consume a field from
> `Drop::drop` or from a `&mut self` method (exercise 3.11).

## `Cow`: borrow when you can, own when you must

`std::borrow::Cow<'a, B>` ("clone on write") is an enum:

```text
enum Cow<'a, B: ?Sized + ToOwned> {
    Borrowed(&'a B),
    Owned(<B as ToOwned>::Owned),
}
```

`Cow<'a, str>` is either a `&'a str` or a `String`. It derefs to `&str` either
way. Use it as a return type when a function *usually* returns its input
unchanged but *sometimes* must build a new value.

```rust
use std::borrow::Cow;

/// Exercise names are stored in Title Case. Most input already is.
fn normalize_name(input: &str) -> Cow<'_, str> {
    let is_clean = input.split(' ').all(|w| w.chars().next().is_some_and(char::is_uppercase));
    if is_clean {
        return Cow::Borrowed(input); // no allocation
    }
    let fixed: Vec<String> = input
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect();
    Cow::Owned(fixed.join(" "))
}

fn main() {
    for raw in ["Back Squat", "romanian deadlift"] {
        match normalize_name(raw) {
            Cow::Borrowed(s) => println!("borrowed: {s}"),
            Cow::Owned(s) => println!("owned:    {s}"),
        }
    }
    // Callers that do not care just use it as &str:
    let name = normalize_name("front squat");
    println!("{} chars", name.len());
}
```

Useful methods: `to_mut()` clones into `Owned` if needed and gives `&mut`;
`into_owned()` gives the owned value. The standard library uses `Cow` in
`String::from_utf8_lossy` and `Path::to_string_lossy`.

> **Pitfall:** do not put `Cow` everywhere. It adds a lifetime parameter and a
> branch. Use it on hot paths where most calls can skip an allocation, or in
> types that hold "either borrowed or owned" data (for example, a parsed event
> that borrows from the input buffer when it can).

## Further reading

- [std::ops::Drop](https://doc.rust-lang.org/std/ops/trait.Drop.html) and [The Reference: destructors](https://doc.rust-lang.org/reference/destructors.html)
- [std::mem::take](https://doc.rust-lang.org/std/mem/fn.take.html), [replace](https://doc.rust-lang.org/std/mem/fn.replace.html)
- [std::borrow::Cow](https://doc.rust-lang.org/std/borrow/enum.Cow.html)

## Key points

- `Drop` runs your cleanup when a value dies. Locals drop in reverse order, fields in declaration order.
- `let _ = make_guard();` drops the new value at once. Bind guards to a named `_guard`.
- RAII guards clean up on every exit path, including `?` and panics.
- Leaking is safe, so `Drop` must never be required for memory safety.
- `mem::take`, `mem::replace`, and `Option::take` move values out of `&mut` places without cloning.
- `Cow` returns borrowed data on the fast path and owned data only when you must change it.
