# 04 — Atomics and memory ordering (intro)

**What you will learn**

- Use `AtomicU64`, `AtomicBool`, and `AtomicUsize` for counters and flags.
- Write a compare-and-swap (CAS) loop.
- Explain `Relaxed`, `Acquire`, `Release`, `AcqRel`, and `SeqCst` in plain words.
- Pick the right ordering for the common cases, and know when to stop and use a lock.

## Why atomics

A `Mutex<u64>` for a counter works, but every increment takes a lock. An atomic integer does the read-modify-write in one CPU instruction (`lock xadd` on x86, `ldadd` or an LL/SC loop on ARM). No lock. No blocking.

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

static EVENTS_PROJECTED: AtomicU64 = AtomicU64::new(0);

fn main() {
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    EVENTS_PROJECTED.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{}", EVENTS_PROJECTED.load(Ordering::Relaxed)); // 4000
}
```

Atomics have **interior mutability**: `fetch_add` takes `&self`. So an atomic can be a `static`, or shared with `&` or `Arc` without a lock.

The operations you will use most:

| Method | Does |
|---|---|
| `load(ord)` / `store(v, ord)` | read / write |
| `fetch_add`, `fetch_sub`, `fetch_or`, `fetch_max`, ... | read-modify-write; returns the **old** value |
| `swap(v, ord)` | write `v`, return the old value |
| `compare_exchange(current, new, success, failure)` | write `new` only if the value is still `current` |

## Compare-and-swap loops

`compare_exchange` is the building block for every lock-free algorithm. Read the value, compute a new one, and write it only if nobody changed it in between. If someone did, retry with the value you got back.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

/// Records a new personal record if `kg` beats the current one.
fn try_set_pr(best: &AtomicU64, kg: u64) -> bool {
    let mut current = best.load(Ordering::Relaxed);
    loop {
        if kg <= current {
            return false;
        }
        match best.compare_exchange_weak(current, kg, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return true,
            Err(actual) => current = actual, // someone else won; re-check
        }
    }
}

fn main() {
    let best = AtomicU64::new(100);
    assert!(try_set_pr(&best, 120));
    assert!(!try_set_pr(&best, 110));
    println!("{}", best.load(Ordering::Relaxed));
}
```

`compare_exchange_weak` may fail even when the value matches (on LL/SC CPUs like ARM). Inside a loop that does not matter, and the weak form is faster there. Use the strong `compare_exchange` when you do not loop.

> **Coming from Java:** this is `AtomicLong.compareAndSet` and `updateAndGet`. Rust's `fetch_update` is the `updateAndGet` equivalent; it runs this same loop.

For this exact job, `best.fetch_max(kg, Ordering::Relaxed)` does it in one call (it returns the old value, so `old < kg` means you set a record). The loop is here because it is the general pattern: it works for any update rule, not only `max`.

Notice the shape: this is optimistic concurrency. Read a version, compute, write if unchanged, retry on conflict. The capstone's event store does the same thing at a larger scale: read a stream at revision *n*, decide, append "expecting revision *n*", retry on `WrongExpectedVersion`. Same idea, different granularity.

## Memory ordering in plain words

CPUs and compilers reorder memory operations for speed. On one thread you never notice. Across threads you can. The `Ordering` argument tells the compiler and CPU which reorderings are forbidden.

The key term is **happens-before**. If operation A happens-before operation B, then B sees every memory effect of A. Inside one thread, program order gives you happens-before for free. Across threads you only get it through synchronization: a lock, a channel, a `join`, or an `Acquire` load that reads a `Release` store.

The five orderings:

- **`Relaxed`** — The operation itself is atomic. Nothing else is promised. Other memory operations may move around it. Good for counters and statistics where the number is the only thing that matters.
- **`Release`** (on a store) — Every write *before* this store becomes visible to any thread whose `Acquire` load reads the value this store wrote. "Publish."
- **`Acquire`** (on a load) — If this load reads a value written by a `Release` store, that store happens-before this load. Every write before the store is visible *after* this load. "Subscribe."
- **`AcqRel`** — Both, for read-modify-write operations such as `fetch_add` or `compare_exchange` that both observe and publish.
- **`SeqCst`** — The `Acquire`/`Release`/`AcqRel` guarantees, plus one global order of all `SeqCst` operations that every thread agrees on. Strongest. Rarely needed: the classic case is two threads that each store one flag and then load the other's flag.

The classic pattern is a flag that publishes data:

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;

static DATA: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    thread::scope(|s| {
        s.spawn(|| {
            DATA.store(42, Ordering::Relaxed);
            READY.store(true, Ordering::Release); // publish: DATA write happens-before this
        });
        s.spawn(|| {
            while !READY.load(Ordering::Acquire) {
                std::hint::spin_loop();
            }
            // Acquire saw the Release store, so DATA's write is visible.
            assert_eq!(DATA.load(Ordering::Relaxed), 42);
        });
    });
}
```

If both `READY` operations were `Relaxed`, the reader could see `READY == true` and still read `DATA == 0`. Two things can cause it. The compiler may reorder the two stores on any CPU. And ARM hardware (every Apple Silicon Mac, most phones, AWS Graviton) may reorder them too. x86 hardware keeps stores in order, so there the bug shows up only when the compiler moves things. It is still a bug: the Rust memory model, not your CPU, defines what is correct.

> **Pitfall:** "It works on my machine" is weak evidence for atomics. x86 has a strong hardware memory model and hides many ordering bugs. Test on ARM, and use [`loom`](https://docs.rs/loom) to explore interleavings when you write real lock-free code.

## Choosing an ordering

| Situation | Ordering |
|---|---|
| Counter, metric, ID generator — only the number matters | `Relaxed` |
| A flag or pointer that publishes other data | `Release` store, `Acquire` load |
| CAS that publishes and observes | `AcqRel` on success, `Acquire` on failure |
| You are unsure and it is not hot | `SeqCst`, and leave a comment (then learn which you need) |
| More than one variable must change together | stop; use a `Mutex` |

Two warnings about `SeqCst`. First, it is not a fix for a broken algorithm. If your code is wrong with `Acquire`/`Release`, it is usually still wrong with `SeqCst`. Second, it is not free. On x86 a `SeqCst` store compiles to a full-barrier instruction (`xchg`), much slower than a plain store. On ARM64, `SeqCst` loads and stores use the same or similar instructions as `Acquire`/`Release` (`ldar`, `stlr`), so the cost difference is small there. The bigger cost is to readers of your code: `SeqCst` everywhere hides which operations actually publish data.

The last row of the table matters most. Atomics make *one* variable consistent. Two atomics updated one after another are not a transaction. Another thread can see one change without the other. If an invariant spans two values, use a lock.

> **Idiom:** Use `Relaxed` for counters and say why in a comment: `// Relaxed: only the count matters; it publishes nothing.` Reviewers then know it was a decision, not an accident.

## Where atomics appear in practice

- `Arc` uses `fetch_add(Relaxed)` to clone and `fetch_sub(Release)` plus an `Acquire` fence to drop. Reading its source is a good exercise.
- Shutdown flags: `AtomicBool` checked by worker threads. In async code, prefer `tokio::sync::watch` (lesson 08), which can also wake sleeping tasks.
- Metrics counters in services.
- Sequence numbers. The in-memory event store from week 3 could hand out global positions with `fetch_add` — but it must also append to a `Vec` atomically with that number, so a `Mutex` is simpler and correct.

This is an introduction. For the full story, read Mara Bos, *Rust Atomics and Locks* (free online), chapters 2 and 3. It is the best book on this topic in any language.

Further reading: [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html), [The Rustonomicon, "Atomics"](https://doc.rust-lang.org/nomicon/atomics.html), [Rust Atomics and Locks](https://marabos.nl/atomics/).

## Key points

- Atomics give lock-free, single-variable read-modify-write through `&self`.
- `compare_exchange_weak` in a loop is the universal lock-free update; it is optimistic concurrency.
- `Relaxed` = atomic only. `Release`/`Acquire` = publish/subscribe other memory. `SeqCst` = one global order.
- Counters: `Relaxed`. Flags that publish data: `Release`/`Acquire`.
- Invariants across more than one variable need a lock.
- x86 hardware hides many ordering bugs; ARM and the compiler reveal them. `SeqCst` is not a cure for a wrong algorithm.
