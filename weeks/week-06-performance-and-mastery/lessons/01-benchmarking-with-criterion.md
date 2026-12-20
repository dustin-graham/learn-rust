# Lesson 01 — Benchmarking with Criterion

## What you will learn

- Why a naive timing loop lies to you, and what a benchmark harness fixes.
- How to write, run, and compare `criterion` benchmarks.
- How to stop the optimizer from deleting the code you measure.
- How to read Criterion output: estimates, confidence intervals, and noise.
- When a micro-benchmark answers the question and when it does not.

## The rule: measure, then change

Performance work has one loop. Measure. Form a hypothesis. Change one thing. Measure again. Keep the change only if the numbers say so.

Most engineers skip the first step. They "know" that a clone is slow or a `HashMap` is fast. Rust makes intuition worse, not better. The optimizer inlines across crates, removes bounds checks, and vectorizes loops. Code that looks expensive is often free. Code that looks free is often a cache miss.

> **Coming from Java/Kotlin:** Criterion is Rust's JMH. You do not need JIT warm-up forks, because Rust compiles ahead of time. You still need warm-up, many samples, and statistics, because CPUs have caches, frequency scaling, and noisy neighbours.

## Why `Instant::now()` in a loop lies

```rust
use std::time::Instant;

fn sum_to(n: u64) -> u64 {
    (0..n).sum()
}

fn main() {
    let start = Instant::now();
    let total = sum_to(1_000_000);
    println!("{total} in {:?}", start.elapsed());
}
```

Build this in release mode and you may see a few nanoseconds. LLVM replaced the loop with the closed form `n * (n - 1) / 2`. In other programs it deletes the computation entirely because nothing uses the result. One sample also tells you nothing about variance. Was that run slow because of your code or because the OS scheduled a backup job?

A benchmark harness gives you four things:

1. **Warm-up** so caches and branch predictors reach steady state.
2. **Many samples** and a statistical estimate with a confidence interval.
3. **Optimization barriers** so the measured code is not deleted.
4. **Comparison with a baseline** so you can tell a real change from noise.

## Setting up Criterion

Criterion is a dev-dependency. Benchmarks live in `benches/`, one file per target. Turn off the default test harness for that target so Criterion's `main` runs instead.

```toml
[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "rehydrate"
harness = false
```

A benchmark file:

```rust
use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 | 1 => n,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn bench_fib(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, bench_fib);
criterion_main!(benches);
```

Run it with `cargo bench`. Filter by name with `cargo bench -- fib`. Benchmarks always build with the `bench` profile, which inherits from `release`.

**Why `black_box`?** `std::hint::black_box(x)` returns `x` but tells the optimizer "assume anything could happen to this value". Wrap inputs so the compiler cannot constant-fold them. Criterion already black-boxes the closure's return value, so you do not need to wrap the output of `b.iter`.

> **Pitfall:** Without `black_box(20)`, LLVM may compute `fibonacci(20)` at compile time. Your benchmark then measures an empty loop and reports picoseconds. If a result looks too good, it is.

## Comparing implementations

Use a group when you compare two ways of doing the same thing. Use `BenchmarkId` to vary the input size. Use `Throughput` so Criterion reports elements per second.

```rust
use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};

fn sum_indexed(v: &[u64]) -> u64 {
    let mut total = 0;
    for i in 0..v.len() {
        total += v[i];
    }
    total
}

fn sum_iter(v: &[u64]) -> u64 {
    v.iter().sum()
}

fn bench_sum(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum");
    for n in [1_000usize, 1_000_000] {
        let data: Vec<u64> = (0..n as u64).collect();
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("indexed", n), &data, |b, d| {
            b.iter(|| sum_indexed(black_box(d)))
        });
        group.bench_with_input(BenchmarkId::new("iter", n), &data, |b, d| {
            b.iter(|| sum_iter(black_box(d)))
        });
    }
    group.finish();
}

criterion_group!(benches, bench_sum);
criterion_main!(benches);
```

(Clippy flags the indexed loop with `needless_range_loop`. Here the point is to compare.)

You will often find both versions run at the same speed. The optimizer proves `i < v.len()` and removes the bounds check. That is a useful result. It means you can write the clearer version.

## Setup that must not be measured

Some routines consume their input. Rehydrating an aggregate takes a `Vec` of events by value. You must build a fresh `Vec` for each iteration, but you do not want to time the build. Use `iter_batched`:

```rust
use criterion::{BatchSize, Criterion};

fn bench_sort(c: &mut Criterion) {
    let data: Vec<u32> = (0..10_000u32).rev().collect();
    c.bench_function("sort 10k reversed", |b| {
        b.iter_batched(
            || data.clone(),            // setup: not timed
            |mut v| { v.sort(); v },    // routine: timed
            BatchSize::SmallInput,
        )
    });
}
```

`SmallInput` means "the input is cheap to hold in memory, batch many". Use `LargeInput` when each input is big.

## Reading the output

```text
sum/iter/1000000        time:   [212.41 µs 213.02 µs 213.77 µs]
                        thrpt:  [4.6780 Gelem/s 4.6944 Gelem/s 4.7078 Gelem/s]
                 change: [-1.2% +0.3% +1.9%] (p = 0.71 > 0.05)
                        No change in performance detected.
Found 4 outliers among 100 measurements (4.00%)
```

- The middle number is the estimate. The outer two bound a 95% confidence interval.
- `change` compares with the last run. Here the interval crosses zero and p > 0.05. That is noise.
- Outliers are samples far from the rest. A few are normal. Many mean your machine is busy.

Save a named baseline before a change and compare after it:

```bash
cargo bench -- --save-baseline before
# ...make the change...
cargo bench -- --baseline before
```

Criterion writes HTML reports with plots to `target/criterion/report/index.html`.

## Reducing noise

- Close the browser and the IDE indexer. Plug in the laptop.
- Run the same benchmark twice. If the two runs disagree by 5%, you cannot detect a 3% change.
- Use realistic inputs. Sorted, all-zero, or tiny inputs hit fast paths that production never sees.
- Benchmark at more than one size. A change can win at 1,000 items and lose at 1,000,000, when the data no longer fits in cache.

> **Idiom:** Keep a benchmark next to every performance claim in a pull request. "This is 30% faster" without a benchmark is an opinion.

## What micro-benchmarks cannot tell you

A micro-benchmark runs one function in a hot loop with warm caches. Production runs many things that evict each other's data. A micro-benchmark is good for "is A faster than B in isolation?". It cannot answer "why is the service slow?" For that you need a profiler (lesson 02) and production metrics.

In Liftlog, the question "how long does it take to rehydrate a session with 2,000 events?" is a fine micro-benchmark. The question "why is `POST /sessions/{id}/sets` slow at p99?" is not. The answer may be the KurrentDB round trip, a lock, or a Postgres query. Profile first.

## Exercises

Run `cargo bench -p week06 --no-run` to build the benchmarks in `exercises/benches/week06.rs`. Once you finish the `layout` and `perf` exercises, run `cargo bench -p week06 -- volume` and explain the result in one paragraph.

Further reading: [Criterion user guide](https://bheisler.github.io/criterion.rs/book/), [`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html), [The Rust Performance Book](https://nnethercote.github.io/perf-book/).

## Key points

- Measure before and after every change. Keep only changes that the numbers support.
- Use Criterion for statistics, warm-up, and baselines. Do not trust one `Instant` sample.
- Wrap inputs in `std::hint::black_box` so the optimizer cannot fold them away.
- Use `iter_batched` when setup must not be timed.
- Read the confidence interval. A change inside the noise is not a change.
- Micro-benchmarks answer "A or B?". Profilers answer "where does the time go?".
