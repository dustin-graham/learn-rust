//! Criterion benchmarks for week 6. Lesson: `lessons/01-benchmarking-with-criterion.md`.
//!
//! Run all:          cargo bench -p week06
//! Run one group:    cargo bench -p week06 -- volume
//! Save a baseline:  cargo bench -p week06 -- --save-baseline before
//! Compare:          cargo bench -p week06 -- --baseline before
//!
//! These call your exercise code, so they panic until the exercises are done.
//! Reports land in `target/criterion/report/index.html`.

use std::collections::{BinaryHeap, VecDeque};
use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use week06::layout::{LoggedSet, SetColumns, working_volume_rows};
use week06::perf::{join_with, top_k};
use week06::ring_buffer::RingBuffer;

/// Deterministic pseudo-random data. Never benchmark on all-zero input:
/// branch predictors and the optimizer make it unrealistically fast.
fn sample_sets(n: usize) -> Vec<LoggedSet> {
    let mut x: u32 = 0x9E37_79B9;
    (0..n)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            LoggedSet {
                exercise: x % 64,
                reps: (x % 12 + 1) as u16,
                load_grams: (x % 200_000) + 500,
                is_warmup: i % 5 == 0,
            }
        })
        .collect()
}

/// AoS vs SoA: same answer, different memory traffic.
fn bench_volume(c: &mut Criterion) {
    let mut group = c.benchmark_group("volume");
    for &n in &[1_000usize, 100_000, 1_000_000] {
        let rows = sample_sets(n);
        let cols = SetColumns::from_rows(&rows);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("rows", n), &rows, |b, rows| {
            b.iter(|| working_volume_rows(black_box(rows)))
        });
        group.bench_with_input(BenchmarkId::new("columns", n), &cols, |b, cols| {
            b.iter(|| black_box(cols).working_volume())
        });
    }
    group.finish();
}

/// One pre-sized allocation vs the naive "push and grow" version.
fn bench_join(c: &mut Criterion) {
    let words: Vec<String> = (0..200).map(|i| format!("exercise-{i}")).collect();
    let parts: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut group = c.benchmark_group("join");
    group.bench_function("presized", |b| {
        b.iter(|| join_with(black_box(&parts), ", "))
    });
    group.bench_function("naive", |b| {
        b.iter(|| {
            let mut out = String::new();
            for (i, part) in black_box(&parts).iter().enumerate() {
                if i > 0 {
                    out += ", ";
                }
                out += part;
            }
            out
        })
    });
    group.finish();
}

/// O(n log k) heap vs O(n log n) full sort.
fn bench_top_k(c: &mut Criterion) {
    let values: Vec<u32> = (0..100_000u32)
        .map(|i| i.wrapping_mul(2_654_435_761))
        .collect();
    let mut group = c.benchmark_group("top_k");
    group.bench_function("heap_k10", |b| b.iter(|| top_k(black_box(&values), 10)));
    group.bench_function("sort_k10", |b| {
        b.iter(|| {
            let mut v = black_box(&values).clone();
            v.sort_unstable_by(|a, b| b.cmp(a));
            v.truncate(10);
            v
        })
    });
    group.bench_function("std_heap_k10", |b| {
        b.iter(|| {
            let mut heap: BinaryHeap<u32> = black_box(&values).iter().copied().collect();
            (0..10).filter_map(|_| heap.pop()).collect::<Vec<_>>()
        })
    });
    group.finish();
}

/// Your ring buffer vs the standard library's `VecDeque`.
fn bench_ring(c: &mut Criterion) {
    let mut group = c.benchmark_group("ring");
    group.bench_function("ring_buffer", |b| {
        b.iter(|| {
            let mut ring = RingBuffer::with_capacity(64);
            for i in 0..1_000u64 {
                ring.push_overwrite(black_box(i));
            }
            ring.iter().sum::<u64>()
        })
    });
    group.bench_function("vec_deque", |b| {
        b.iter(|| {
            let mut ring = VecDeque::with_capacity(64);
            for i in 0..1_000u64 {
                if ring.len() == 64 {
                    ring.pop_front();
                }
                ring.push_back(black_box(i));
            }
            ring.iter().sum::<u64>()
        })
    });
    group.finish();
}

criterion_group!(benches, bench_volume, bench_join, bench_top_k, bench_ring);
criterion_main!(benches);
