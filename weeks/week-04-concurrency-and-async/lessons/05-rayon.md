# 05 — Data parallelism with `rayon`

**What you will learn**

- Turn a sequential iterator chain into a parallel one with `par_iter`.
- Use `fold` + `reduce` to aggregate without locks.
- Use `join` and parallel sorts.
- Know when rayon helps, when it hurts, and why it must not run inside async tasks.

## One import, one method

`rayon` is the standard crate for data parallelism. It keeps a global thread pool (one thread per logical core by default) and balances work with *work stealing*. Each thread has a queue of pending jobs. An idle thread takes jobs from the back of a busy thread's queue.

```rust
use rayon::prelude::*;

fn main() {
    let weights: Vec<f64> = (1..=1_000_000).map(f64::from).collect();

    let sequential: f64 = weights.iter().map(|w| w * 1.1).sum();
    let parallel: f64 = weights.par_iter().map(|w| w * 1.1).sum();

    assert!((sequential - parallel).abs() / sequential < 1e-9);
    println!("{parallel}");
}
```

`par_iter()` replaces `iter()`. Most adapters you know exist on parallel iterators: `map`, `filter`, `flat_map`, `sum`, `min_by_key`, `any`, `collect`. There are also `into_par_iter()` and `par_iter_mut()`.

Why the float tolerance? Parallel `sum` adds in a different order. Floating-point addition is not associative, so the last digits can differ. Integer sums are exact.

> **Coming from Java:** this is `list.parallelStream()`. The big difference: rayon's closures must be `Send + Sync` where needed, and the compiler checks it. A closure that mutates a captured `Vec` will not compile, where Java would race silently.

## Why it is safe

`par_iter` on a `&[T]` needs `T: Sync`, because many threads read the slice. Closures passed to `map` must be `Fn + Sync + Send`: shared by many threads, and called concurrently. So you cannot do this:

```rust,ignore
let mut seen = Vec::new();
items.par_iter().for_each(|x| seen.push(x)); // error: cannot borrow `seen` as mutable
```

The `Fn` bound forbids mutating captured state. The compiler pushes you toward the right shape: produce values and combine them.

## Aggregating with `fold` and `reduce`

To build a `HashMap` in parallel, give each worker its own accumulator and merge at the end.

```rust
use rayon::prelude::*;
use std::collections::HashMap;

struct LoggedSet {
    exercise: &'static str,
    reps: u32,
}

fn reps_per_exercise(sets: &[LoggedSet]) -> HashMap<&'static str, u32> {
    sets.par_iter()
        .fold(HashMap::new, |mut acc, s| {
            *acc.entry(s.exercise).or_insert(0) += s.reps;
            acc
        })
        .reduce(HashMap::new, |mut a, b| {
            for (k, v) in b {
                *a.entry(k).or_insert(0) += v;
            }
            a
        })
}

fn main() {
    let sets = [
        LoggedSet { exercise: "squat", reps: 5 },
        LoggedSet { exercise: "bench", reps: 8 },
        LoggedSet { exercise: "squat", reps: 5 },
    ];
    println!("{:?}", reps_per_exercise(&sets));
}
```

Rayon's `fold` differs from `Iterator::fold`. It produces **one accumulator per split of the work**, not one total. So its result is another parallel iterator of partial maps. `reduce` merges them pairwise. The first argument of each is a function that makes an empty value (the *identity*), because rayon may need many of them.

> **Pitfall:** Wrapping one `Mutex<HashMap>` and locking it in `for_each` compiles and gives correct results. It also serializes every update on one lock, so it can be slower than the sequential loop. Thread-local accumulation then merge is the pattern to remember. You use it by hand in `threads::parallel_word_freq` and with rayon in `parallel::par_word_count`.

## `join`: fork two tasks

`rayon::join(a, b)` runs two closures, possibly in parallel, and returns both results. All of rayon's iterators are built on it. Use it for divide-and-conquer.

```rust
fn parallel_max(data: &[u64]) -> Option<u64> {
    if data.len() <= 4096 {
        return data.iter().copied().max();
    }
    let (left, right) = data.split_at(data.len() / 2);
    let (a, b) = rayon::join(|| parallel_max(left), || parallel_max(right));
    a.max(b)
}

fn main() {
    let data: Vec<u64> = (0..100_000).collect();
    println!("{:?}", parallel_max(&data));
}
```

The cutoff (4096 here) matters. Below some size, the cost of splitting is more than the work. Rayon's iterators pick this adaptively; with `join` you pick it.

## Parallel sorts

```rust
use rayon::prelude::*;

fn main() {
    let mut volumes: Vec<(u32, f64)> = (0..100_000u32)
        .map(|id| (id, f64::from(id.wrapping_mul(7919) % 10_000)))
        .collect();

    // Highest volume first; ties by id.
    volumes.par_sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("{:?}", &volumes[..3]);
}
```

`par_sort`, `par_sort_unstable`, and their `_by` / `_by_key` variants mirror the slice methods. `f64` is not `Ord` (because of `NaN`), so use `total_cmp`.

## When rayon helps

Parallelism has overhead: splitting, stealing, merging, and cache traffic. It pays off when:

- the work per element is large, **or** there are many elements (rough guide: tens of thousands of cheap items, or hundreds of expensive ones);
- the work is CPU-bound (math, parsing, hashing, compression);
- the elements are independent.

It does not help with I/O-bound work. Threads waiting on the network do not make the network faster. Use async for that.

Always measure. Week 6 teaches `criterion` benchmarks. For now, `std::time::Instant` around both versions is enough to see the difference.

## Rayon and async do not mix directly

Rayon's `par_iter` **blocks** the calling thread until the work is done. Calling it from an async task blocks a tokio worker thread. Other tasks on that worker stall.

The safe bridge:

```rust,ignore
let result = tokio::task::spawn_blocking(move || {
    sets.par_iter().map(expensive).sum::<f64>()
})
.await?;
```

Or send the work to rayon with `rayon::spawn` and get the result back over a `tokio::sync::oneshot` channel. Lesson 07 explains blocking in async in depth.

## Custom thread pools

The global pool has one thread per logical core. To isolate workloads, build your own:

```rust
fn main() -> Result<(), rayon::ThreadPoolBuildError> {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(2).build()?;
    let sum: u64 = pool.install(|| {
        use rayon::prelude::*;
        (1..=1000u64).into_par_iter().sum()
    });
    println!("{sum}");
    Ok(())
}
```

`install` runs the closure inside that pool. Any `par_iter` inside uses the pool's threads.

Further reading: [rayon docs](https://docs.rs/rayon), [the rayon FAQ](https://github.com/rayon-rs/rayon/blob/main/FAQ.md).

## Key points

- `par_iter()` parallelizes iterator chains over rayon's work-stealing pool.
- Closures must be `Send + Sync`; you cannot mutate captured state, by design.
- Aggregate with `fold` (per-split accumulators) then `reduce` (merge). Avoid one shared lock.
- `rayon::join` is the divide-and-conquer primitive; choose a sensible cutoff.
- Rayon is for CPU-bound work. Never call it directly on an async worker; use `spawn_blocking`.
