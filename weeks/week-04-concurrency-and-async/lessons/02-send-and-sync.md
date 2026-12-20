# 02 — `Send` and `Sync`

**What you will learn**

- Define `Send` and `Sync` precisely, and say how they relate.
- Read the compiler errors that mention them.
- Explain why `Rc`, `RefCell`, and `MutexGuard` are not thread-safe, and what replaces them.
- See how auto traits flow through your own types, futures included.

## Two marker traits carry all of thread safety

Rust has no `synchronized` keyword and no memory model rules you must remember per field. It has two marker traits in `std::marker`. They have no methods. The compiler implements them automatically.

- **`T: Send`** — a value of type `T` can be **moved** to another thread.
- **`T: Sync`** — a `&T` can be **shared** between threads. Formally: `T: Sync` if and only if `&T: Send`.

`thread::spawn` requires `F: Send` and `T: Send`. `Arc<T>` is `Send` only if `T: Send + Sync`. Those bounds are the entire mechanism. A data race in safe Rust is a type error.

Why does `Arc<T>` need both? Every clone hands out a `&T` to another thread, so `T` must be `Sync`. And the last clone to drop runs `T`'s destructor on whatever thread it lives on, which is a move, so `T` must be `Send`.

> **Coming from Java/Kotlin:** the JVM lets any object cross threads, and you find races at runtime (or never). Rust makes "may cross threads" part of the type. Think of `Send`/`Sync` as `@ThreadSafe` annotations that the compiler infers and checks.

## Auto traits

`Send` and `Sync` are *auto traits*. A struct is `Send` if all its fields are `Send`. Same for `Sync`. You do nothing.

```rust
use std::sync::Arc;
use std::thread;

#[derive(Debug)]
struct PlannedExercise {
    name: String,
    sets: u8,
}

fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    assert_send_sync::<PlannedExercise>(); // String and u8 are Send + Sync

    let plan = Arc::new(vec![PlannedExercise { name: "Squat".into(), sets: 5 }]);
    let p = Arc::clone(&plan);
    thread::spawn(move || println!("{:?}", p[0])).join().unwrap();
}
```

The `assert_send_sync` helper is a common trick. Put it in a test to lock in that a public type stays thread-safe. If someone later adds an `Rc` field, the test stops compiling.

## The types that opt out

| Type | `Send` | `Sync` | Why |
|---|---|---|---|
| `Rc<T>` | no | no | Non-atomic reference count. Two threads cloning at once corrupt it. |
| `Cell<T>`, `RefCell<T>` | yes (if `T: Send`) | no | Unsynchronized interior mutability. |
| `MutexGuard<'_, T>` | no | yes (if `T: Sync`) | Some OSes require unlock on the locking thread. |
| raw pointers `*const T`, `*mut T` | no | no | The compiler cannot reason about them. |
| `Arc<T>` | if `T: Send + Sync` | if `T: Send + Sync` | Atomic count; shares `&T` across threads. |
| `Mutex<T>` | if `T: Send` | if `T: Send` | Gives exclusive access, so `T` need not be `Sync`. |

Read the last row twice. `Mutex<T>` turns a `Send` type into a `Sync` one. That is why `Arc<Mutex<T>>` is the standard shared-mutable pattern: `Arc` gives sharing, and `Mutex` gives `Sync`.

## Reading the errors

Sending an `Rc`:

```rust,compile_fail
use std::rc::Rc;
use std::thread;

fn main() {
    let shared = Rc::new(42);
    let handle = thread::spawn(move || {
        println!("{shared}");
    });
    handle.join().unwrap();
}
```

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
  = help: within `{closure@src/main.rs:6:32: 6:39}`, the trait `Send` is not implemented for `Rc<i32>`
note: required because `shared` is used within this closure
note: required by a bound in `spawn`
```

Read the chain bottom-up: `spawn` needs `Send` → the closure captures `shared` → `Rc<i32>` is not `Send`. The fix is `Arc`.

Sharing a `RefCell` through an `Arc`:

```rust,compile_fail
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let total = Arc::new(RefCell::new(0));
    let t = Arc::clone(&total);
    thread::spawn(move || {
        *t.borrow_mut() += 1;
    })
    .join()
    .unwrap();
}
```

```text
error[E0277]: `RefCell<i32>` cannot be shared between threads safely
   = help: the trait `Sync` is not implemented for `RefCell<i32>`
   = note: if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead
   = note: required for `Arc<RefCell<i32>>` to implement `Send`
```

`Arc<T>` is `Send` only if `T: Sync`. `RefCell` is not `Sync`. The thread-safe twins are:

| Single-threaded | Thread-safe |
|---|---|
| `Rc<T>` | `Arc<T>` |
| `RefCell<T>` | `Mutex<T>` or `RwLock<T>` |
| `Cell<u64>` | `AtomicU64` |

> **Idiom:** Start with the single-threaded type. Switch only when the compiler tells you the data crosses threads. `Rc` and `RefCell` are cheaper, and the compiler catches the switch point for you.

## `Send` and futures

This matters most in week 4's async half. An `async` block compiles to a state machine. Every local variable that lives across an `.await` becomes a field of that state machine. So the auto-trait rule applies: the future is `Send` only if everything held across an `.await` is `Send`.

`tokio::spawn` on the multi-threaded runtime requires `Send` futures, because a task may resume on a different worker thread after each `.await`. Hold a `std::sync::MutexGuard` across an `.await` and you get this:

```text
error: future cannot be sent between threads safely
    = help: within `{async block@src/main.rs:12:18: 12:28}`, the trait `Send` is not implemented for `std::sync::MutexGuard<'_, u64>`
note: future is not `Send` as this value is used across an await
```

Lesson 08 shows the code and the fixes. For now, remember the shape of the rule: *what is alive at an `.await` decides `Send`.*

## Implementing `Send`/`Sync` by hand

You can write `unsafe impl Send for MyType {}`. It is `unsafe` because you promise something the compiler cannot check. You need it only when you wrap raw pointers or FFI handles. Week 6 covers it. In application code, if you feel the urge, you almost certainly want a `Mutex` or a channel instead.

There is also the reverse: a type can opt out with a `PhantomData<*const ()>` field (or the unstable negative impls). Libraries do this for handles that must stay on one thread, such as some GUI or GPU contexts.

## Why this design wins

- **Zero runtime cost.** The checks happen at compile time. `Send` and `Sync` generate no code.
- **Composable.** You never annotate your own types. Thread-safety propagates through generics: `Vec<T>` is `Send` when `T` is.
- **Local reasoning.** You can read a function signature and know whether its data can cross threads.

The guarantee has a precise scope. Safe Rust prevents **data races** (unsynchronized concurrent access where one access is a write). It does not prevent **race conditions** in your logic, deadlocks, or starvation. Two correctly locked operations can still interleave in a way your domain does not allow. That is why the capstone still needs optimistic concurrency on streams.

Further reading: [The Rustonomicon, "Send and Sync"](https://doc.rust-lang.org/nomicon/send-and-sync.html), [The Rust Book, ch. 16.4](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html).

## Key points

- `Send`: safe to move to another thread. `Sync`: safe to share `&T` across threads (`T: Sync` ⇔ `&T: Send`).
- Both are auto traits: your types get them when all fields have them.
- `Rc`, `RefCell`, `Cell`, and raw pointers opt out. Use `Arc`, `Mutex`/`RwLock`, and atomics instead.
- `Mutex<T>` is `Sync` when `T` is only `Send`; that is why `Arc<Mutex<T>>` works.
- A future is `Send` only if every value held across an `.await` is `Send`.
- Rust prevents data races, not logic races or deadlocks.
