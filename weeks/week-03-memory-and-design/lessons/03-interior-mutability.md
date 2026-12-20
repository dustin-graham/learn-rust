# Lesson 3 — Interior mutability: `Cell`, `RefCell`, `OnceCell`, `Mutex`, `RwLock`

**What you will learn**

- What "interior mutability" means and why Rust needs it.
- How `Cell<T>` and `RefCell<T>` mutate through `&T`, and what each one costs.
- How to compute a value once with `OnceCell`, `OnceLock`, and `LazyLock`.
- The thread-safe versions: `Arc`, `Mutex`, `RwLock`, and atomics (introduction; week 4 goes deep).
- How to choose, and when *not* to use interior mutability.

## The rule, and the escape hatch

The borrow checker enforces **aliasing XOR mutation**: at any moment you have
either many `&T` or one `&mut T`. That rule is checked at compile time.

Some designs need shared handles that can still change something:

- A cache inside a method that takes `&self`.
- A counter that many parts of a program bump.
- An event store that every command handler holds a handle to.
- A node in a graph that several other nodes point to.

**Interior mutability** lets you mutate through a shared reference `&T`. The
type keeps the rule safe in another way: by never handing out references
(`Cell`), by checking borrows at run time (`RefCell`), or by locking
(`Mutex`). Underneath, all of them are built on `UnsafeCell<T>`, the one
primitive that tells the compiler "this memory may change behind a `&`".

> **Coming from Java/Kotlin/Swift:** in those languages any reference can
> mutate any field, and you add `synchronized`, `@Volatile`, or actors when
> threads appear. Rust inverts the default: shared means read-only unless the
> type says otherwise. Interior mutability is how a type says otherwise.

## `Cell<T>`: move values in and out

`Cell<T>` never gives you a reference to its contents. You can only copy a
value out (`get`, for `T: Copy`), put one in (`set`), or swap (`replace`,
`take`). With no reference to the inside, there is nothing to alias.

```rust
use std::cell::Cell;

struct RateLimiter {
    remaining: Cell<u32>,
}

impl RateLimiter {
    fn try_acquire(&self) -> bool {
        // &self, yet we change state.
        let left = self.remaining.get();
        if left == 0 {
            return false;
        }
        self.remaining.set(left - 1);
        true
    }
}

fn main() {
    let limiter = RateLimiter { remaining: Cell::new(2) };
    let a = &limiter;
    let b = &limiter; // two shared references at once
    println!("{} {} {}", a.try_acquire(), b.try_acquire(), a.try_acquire()); // true true false
}
```

**Cost:** zero. `Cell<u32>` is a `u32` with a different API. It is `!Sync`,
so the compiler keeps it on one thread.

## `RefCell<T>`: borrow checking at run time

`RefCell<T>` hands out references. It tracks them with a counter, and checks
the borrow rules when you borrow:

- `borrow()` returns a `Ref<T>` guard (shared). Many may exist.
- `borrow_mut()` returns a `RefMut<T>` guard (exclusive). Only one, and no `Ref` at the same time.
- The guard releases the borrow when it drops.

```rust
use std::cell::RefCell;
use std::collections::HashMap;

struct Catalog {
    lookups: RefCell<HashMap<String, u32>>,
}

impl Catalog {
    fn record_lookup(&self, name: &str) {
        *self.lookups.borrow_mut().entry(name.to_string()).or_default() += 1;
    }

    fn count(&self, name: &str) -> u32 {
        self.lookups.borrow().get(name).copied().unwrap_or(0)
    }
}

fn main() {
    let catalog = Catalog { lookups: RefCell::new(HashMap::new()) };
    catalog.record_lookup("bench");
    catalog.record_lookup("bench");
    println!("{}", catalog.count("bench")); // 2
}
```

If you break the rule, you get a **panic**, not a compile error:

```rust,should_panic
use std::cell::RefCell;

fn main() {
    let log = RefCell::new(vec![1, 2, 3]);
    let first = log.borrow(); // shared borrow is alive...
    log.borrow_mut().push(4); // ...so this panics
    println!("{first:?}");
}
```

```text
thread 'main' panicked at src/main.rs:6:9:
RefCell already borrowed
```

> **Pitfall:** the dangerous pattern is holding a guard while you call code
> that borrows the same cell again, often through a callback. Keep guards
> short. Copy or clone out what you need, drop the guard, *then* call out.
> Exercise 3.9 (the event bus) tests exactly this.

Use `try_borrow()` and `try_borrow_mut()` when a conflict is possible and you
want a `Result` instead of a panic (exercise 3.8).

**Cost:** one extra `isize` for the counter, and a check on each borrow. The
real cost is design: a bug that the compiler would have caught now hides
until a test or a user hits it.

### `Rc<RefCell<T>>`

`Rc` gives shared ownership; `RefCell` gives mutation. Together they give
"many owners, all can mutate" on one thread. This is the closest thing Rust
has to a Java object reference. Use it when ownership is truly shared and
dynamic: UI widget trees, test doubles that record calls, observer lists.

## Compute once: `OnceCell`, `OnceLock`, `LazyLock`

A common need is "fill this the first time someone asks, then never change
it". `OnceCell<T>` does that, and because the value never changes after it is
set, `get_or_init` can return a plain `&T`, not a guard.

```rust
use std::cell::OnceCell;

struct Plan {
    exercises: Vec<String>,
    summary: OnceCell<String>,
}

impl Plan {
    fn summary(&self) -> &str {
        self.summary.get_or_init(|| {
            println!("(computing summary)");
            self.exercises.join(", ")
        })
    }
}

fn main() {
    let plan = Plan {
        exercises: vec!["Squat".into(), "Bench".into()],
        summary: OnceCell::new(),
    };
    println!("{}", plan.summary()); // computes
    println!("{}", plan.summary()); // cached
}
```

For globals use the thread-safe versions: `std::sync::OnceLock<T>` and
`std::sync::LazyLock<T>`.

```rust
use std::collections::HashSet;
use std::sync::LazyLock;

static MUSCLE_GROUPS: LazyLock<HashSet<&'static str>> =
    LazyLock::new(|| ["quads", "hamstrings", "glutes", "chest", "back"].into());

fn main() {
    println!("{}", MUSCLE_GROUPS.contains("quads"));
}
```

## The thread-safe family (introduction)

`Cell` and `RefCell` are `!Sync`: you cannot share them across threads. Each
has a thread-safe counterpart. Week 4 covers threads, `Send`, and `Sync` in
depth; here is the map.

| Single thread | Across threads | Notes |
|---|---|---|
| `Rc<T>` | `Arc<T>` | Atomic reference counts. |
| `Cell<u64>` | `AtomicU64` | Lock-free; needs a memory ordering. |
| `RefCell<T>` | `Mutex<T>` | One accessor at a time; blocks instead of panicking. |
| `RefCell<T>` (many readers) | `RwLock<T>` | Many readers *or* one writer. |
| `OnceCell<T>` | `OnceLock<T>` | Set once. |

```rust
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    let total_volume = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for set_volume in [500u64, 750, 1000] {
        let total = Arc::clone(&total_volume);
        handles.push(thread::spawn(move || {
            let mut guard = total.lock().unwrap(); // blocks until free
            *guard += set_volume;
        })); // guard dropped here: unlocked
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("{}", total_volume.lock().unwrap()); // 2250

    let plans = RwLock::new(vec!["5x5".to_string()]);
    {
        let r1 = plans.read().unwrap();
        let r2 = plans.read().unwrap(); // many readers are fine
        println!("{} {}", r1.len(), r2.len());
    }
    plans.write().unwrap().push("PPL".to_string()); // one writer
}
```

`lock()` returns a `Result` because of **poisoning**: if a thread panics while
holding the lock, later `lock()` calls return `Err`, warning you that the data
may be half-updated. Most code calls `.unwrap()` or `.expect("...")` and treats
poisoning as a bug.

> **Pitfall:** `RefCell` panics on a conflicting borrow. `Mutex` *blocks*. So
> the same bug that panics with `RefCell` usually deadlocks with `Mutex`:
> locking twice on one thread never returns (std leaves it unspecified whether
> it hangs or panics). Never call back into unknown code while you hold a lock.

### Which one for a shared in-memory store?

This week's capstone builds an in-memory event store with methods that take
`&self`. Its `append` must check the expected revision *and* write, as one
atomic step. Options:

- `RefCell<Inner>` works on one thread but makes the store `!Sync`. Week 4's
  async version could not share it across tasks.
- `Mutex<Inner>` is `Sync`, simple, and makes check-then-write atomic.
- `RwLock<Inner>` lets many readers (projections, queries) run at once, and
  takes the write lock for `append`. A good fit for read-heavy workloads.

The capstone asks you to pick one and justify it.

## Choosing, in order of preference

1. **No interior mutability.** Pass `&mut self`. Restructure ownership so one
   place owns the data. This is the default and the most common answer.
2. `Cell` for small `Copy` values (counters, flags).
3. `OnceCell` / `OnceLock` / `LazyLock` for compute-once values.
4. `RefCell` when you must hand out references to shared, changing data on one thread.
5. `Mutex` / `RwLock` / atomics when threads share the data.

> **Idiom:** keep interior mutability private. Expose a clean `&self` API
> (`store.append(...)`) and hide the `RwLock` inside. Callers should not see
> `RefCell` in your signatures.

## Further reading

- [std::cell module docs](https://doc.rust-lang.org/std/cell/index.html) — excellent overview.
- [The Book, ch. 15.5: RefCell](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html)
- [The Book, ch. 16.3: Shared-state concurrency](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## Key points

- Interior mutability allows mutation through `&T`. Safety comes from the type's API, a run-time check, or a lock.
- `Cell` swaps values in and out and never lends a reference. It costs nothing.
- `RefCell` checks borrows at run time and panics on conflict. Keep its guards short.
- `OnceCell`, `OnceLock`, and `LazyLock` compute a value once and then lend plain `&T`.
- Across threads use `Arc` with `Mutex`, `RwLock`, or atomics. A double lock deadlocks where `RefCell` would panic.
- Prefer plain ownership and `&mut`. Reach for interior mutability on purpose, and keep it behind a clean API.
