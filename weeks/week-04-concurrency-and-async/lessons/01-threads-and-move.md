# 01 — Threads, `move` closures, and scoped threads

**What you will learn**

- Start OS threads with `std::thread::spawn` and collect results with `JoinHandle`.
- Explain why `spawn` needs `'static` data and how `move` closures provide it.
- Borrow local data from threads safely with `std::thread::scope`.
- Handle a panic in a thread.
- Choose between threads and async tasks.

## OS threads, one-to-one

`std::thread::spawn` starts a real operating-system thread. There is no green-thread runtime in the standard library. One Rust thread is one kernel thread, with its own stack (2 MiB by default).

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        let volume: u32 = [100, 100, 80].iter().sum();
        volume
    });

    let volume = handle.join().unwrap();
    println!("volume = {volume}");
}
```

`spawn` returns a `JoinHandle<T>`. `T` is the closure's return type. `join()` blocks until the thread ends and returns `Result<T, Box<dyn Any + Send>>`. The `Err` case means the thread panicked.

Why does `join` return a `Result`? A panic in a spawned thread does not crash the process. It unwinds that thread only. (The exception: a profile with `panic = "abort"` ends the whole process on any panic.) The parent learns about it through `join`. If you drop the handle without joining, the thread is *detached*: it keeps running, and its panic goes unnoticed.

> **Coming from Java/Kotlin:** `thread::spawn` is `Thread { }.start()`, and `join` is `Thread.join()` plus `Future.get()` in one call. There is no `ExecutorService` in `std`; you get that from `rayon` (lesson 05) or a hand-made pool (fundamentals).

## Why `spawn` needs `'static`

Here is the most common first error:

```rust,compile_fail
use std::thread;

fn main() {
    let sets = vec![5, 5, 3];
    let handle = thread::spawn(|| {
        println!("{sets:?}");
    });
    handle.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `sets`, which is owned by the current function
 --> src/main.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `sets`
6 |         println!("{sets:?}");
  |                    ---- `sets` is borrowed here
help: to force the closure to take ownership of `sets` (and any other referenced variables), use the `move` keyword
```

The signature explains it:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
```

`F: 'static` means the closure may not hold borrows of shorter-lived data. The compiler cannot know when the thread ends. It might outlive `main`'s stack frame. A borrow of `sets` could then point to freed memory.

The fix is `move`. The closure takes ownership of `sets`:

```rust
use std::thread;

fn main() {
    let sets = vec![5, 5, 3];
    let handle = thread::spawn(move || {
        println!("{sets:?}");
        sets.len()
    });
    println!("{} sets", handle.join().unwrap());
}
```

After the `move`, `main` can no longer use `sets`. Ownership went to the thread. If you need the data in both places, clone it before the move, or share it with `Arc` (lesson 03).

> **Idiom:** Clone into a short block right before the `move`:
> ```rust,ignore
> let handle = {
>     let sets = sets.clone();
>     thread::spawn(move || sets.len())
> };
> ```
> The block keeps the clone's name from leaking into the rest of the function.

## Scoped threads: borrow without `'static`

Often you want threads that end before the function returns. Then borrowing is safe, and you do not want to clone. `std::thread::scope` (stable since 1.63) gives you that.

```rust
use std::thread;

fn total_volume(sets: &[(f64, u32)]) -> f64 {
    let mid = sets.len() / 2;
    let (left, right) = sets.split_at(mid);

    thread::scope(|s| {
        let a = s.spawn(|| left.iter().map(|(w, r)| w * f64::from(*r)).sum::<f64>());
        let b = s.spawn(|| right.iter().map(|(w, r)| w * f64::from(*r)).sum::<f64>());
        a.join().unwrap() + b.join().unwrap()
    })
}

fn main() {
    let sets = [(100.0, 5), (100.0, 5), (90.0, 8)];
    println!("{}", total_volume(&sets));
}
```

Every thread spawned on `s` is joined automatically when `scope` returns. So the borrow of `sets` provably outlives the threads. The borrow checker applies its normal rules: many shared borrows, or one mutable borrow.

> **Pitfall:** Spawning in a loop and mutating shared data.
>
> ```rust,compile_fail
> fn main() {
>     let mut volumes = vec![0u32; 4];
>     std::thread::scope(|s| {
>         for i in 0..4 {
>             s.spawn(|| volumes[i] += 100);
>         }
>     });
> }
> ```
> ```text
> error[E0499]: cannot borrow `volumes` as mutable more than once at a time
> error[E0373]: closure may outlive the current function, but it borrows `i`, ...
> ```
> Two fixes: split the data into disjoint `&mut` pieces with `iter_mut()` or `chunks_mut()` and `move` each piece into its thread. Or use a lock or atomics.

The disjoint-pieces fix:

```rust
fn main() {
    let mut volumes = vec![0u32; 4];
    std::thread::scope(|s| {
        for v in volumes.iter_mut() {
            s.spawn(move || *v += 100);
        }
    });
    assert_eq!(volumes, [100; 4]);
}
```

Each `&mut u32` is a separate exclusive borrow. Moving it into the closure moves the borrow, not the vector. This is the "fearless concurrency" claim in practice: the compiler proved the threads never touch the same element.

## Panics in threads

```rust
use std::thread;

fn main() {
    let h = thread::spawn(|| {
        let reps: Vec<u32> = Vec::new();
        reps[0] // index out of bounds: panics
    });
    match h.join() {
        Ok(r) => println!("reps = {r}"),
        Err(_) => eprintln!("worker panicked"),
    }
}
```

In a scope, if any thread panicked and you did not join it yourself, `scope` itself panics after all threads finish. Panics never vanish silently in scoped code.

A panic while holding a `Mutex` *poisons* it. Lesson 03 covers that.

## Naming threads and the builder

`thread::Builder` lets you set a name and a stack size. Names appear in panic messages and debuggers.

```rust
use std::thread;

fn main() -> std::io::Result<()> {
    let h = thread::Builder::new()
        .name("projection-worker".into())
        .stack_size(4 * 1024 * 1024)
        .spawn(|| thread::current().name().map(str::to_owned))?;
    println!("{:?}", h.join().unwrap());
    Ok(())
}
```

`Builder::spawn` returns `io::Result` because the OS may refuse to create a thread. Plain `thread::spawn` panics in that case.

## Threads or async?

Both run work concurrently. They cost different things.

| | OS threads | Async tasks (tokio) |
|---|---|---|
| Cost per unit | ~2 MiB stack reserve, kernel scheduling | a few hundred bytes, user-space scheduling |
| Good for | CPU-bound work, blocking APIs | many concurrent I/O waits |
| Preemption | yes, by the kernel | no, cooperative at `.await` |
| Practical count | hundreds to low thousands | hundreds of thousands |

Rule of thumb: CPU-bound work → threads or `rayon`. Many network calls → async. The capstone uses async for KurrentDB I/O. A CPU-heavy job inside async code goes to `spawn_blocking` (lesson 07).

> **Coming from Kotlin:** coroutines are the async column. `Dispatchers.Default` resembles the rayon pool, and `Dispatchers.IO` resembles tokio's blocking pool.

Type each example above by hand and run it. Change `move` to no `move`, and read the errors.

Further reading: [The Rust Book, ch. 16.1](https://doc.rust-lang.org/book/ch16-01-threads.html), [`std::thread::scope`](https://doc.rust-lang.org/std/thread/fn.scope.html).

## Key points

- `thread::spawn` starts an OS thread. It requires `F: Send + 'static`, so the closure must own its data: use `move`.
- `join()` returns `Err` if the thread panicked. A dropped handle detaches the thread.
- `thread::scope` lets threads borrow local data, because all threads are joined before the scope returns.
- Split data into disjoint `&mut` pieces to mutate in parallel without locks.
- Threads for CPU-bound and blocking work; async for many concurrent I/O waits.
