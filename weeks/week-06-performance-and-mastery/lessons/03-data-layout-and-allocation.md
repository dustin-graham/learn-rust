# Lesson 03 — Data layout, cache locality, and allocation strategies

## What you will learn

- How Rust lays out structs and enums: size, alignment, padding, and niches.
- How to check layout with `std::mem::size_of` and `align_of`.
- Why `#[repr(C)]` exists and when to use it.
- Why memory access patterns often matter more than instruction counts.
- When small-vector, arena, and interning techniques pay off.

## Size and alignment

Every type has a **size** (bytes it occupies) and an **alignment** (its address must be a multiple of this). A `u64` has size 8 and alignment 8. A `u8` has size 1 and alignment 1. A struct's alignment is the largest alignment of its fields. Its size is a multiple of its alignment.

```rust
use std::mem::{align_of, size_of};

struct Set {
    reps: u16,
    load_grams: u32,
    is_warmup: bool,
}

fn main() {
    println!("{} {}", size_of::<Set>(), align_of::<Set>()); // 8 4 today
}
```

Written in this order, a C compiler would need 12 bytes: 2 for `reps`, 2 bytes of padding so `load_grams` starts at offset 4, 4 for `load_grams`, 1 for `is_warmup`, and 3 bytes of padding at the end. Rust prints 8. The default representation (`repr(Rust)`) lets the compiler **reorder fields**. Today it sorts them by decreasing alignment. That is an implementation choice, not a promise.

> **Coming from Java/Kotlin:** The JVM also reorders fields, but every object also carries a 12–16 byte header and lives behind a reference. A Rust struct has no header. A `Vec<Set>` is one contiguous block of 8-byte values, not an array of pointers.

## `#[repr(C)]`: when order matters

`#[repr(C)]` makes the layout match C: fields in declaration order, with C padding rules. Use it for FFI (lesson 06), for memory-mapped formats, and whenever unsafe code relies on field offsets. You then order fields yourself, largest alignment first. Exercise L2 practises this.

Other representations you will meet: `#[repr(transparent)]` (same layout as the single non-zero-sized field; used for newtypes that cross FFI) and `#[repr(u8)]` on enums (fixes the tag type).

> **Pitfall:** `repr(Rust)` gives no layout guarantees. Field order and padding may change between compiler versions. Never transmute or cast pointers between two `repr(Rust)` structs because "they have the same fields".

## Enums, tags, and niches

An enum stores a tag plus room for its largest variant.

```rust
use std::mem::size_of;

enum Command {
    Start,
    LogSet { reps: u16, load_grams: u32 },
    Note(String),
}

fn main() {
    println!("{}", size_of::<Command>()); // 24 today
}
```

`String` is 24 bytes (pointer, capacity, length). The enum is also 24 bytes, not 32. The compiler hides the tag in a **niche**: a bit pattern the `String` can never hold. A `String`'s capacity can never exceed `isize::MAX`, so values above that are free to mean "this is `Start`" or "this is `LogSet`". `LogSet`'s 6 bytes fit in the space the `String`'s other fields would use.

Only a few niche layouts are **guaranteed** by the documentation: `Option<&T>`, `Option<&mut T>`, `Option<Box<T>>`, `Option<NonNull<T>>`, `Option<NonZero*>`, and `Option` of a function pointer are the same size as the inner type. Everything else, including the 24 above, is what today's compiler does. Do not write `unsafe` code that depends on it.

The best-known niche is the null pointer. `&T`, `Box<T>`, and `NonNull<T>` are never null, so `Option<Box<T>>` is the same size as `Box<T>`. The `NonZero*` integer types (`NonZeroU32`, ...) give you the same trick for ids. Exercise L3 uses it.

Fat pointers are two words. `&[T]` and `&str` carry a pointer and a length. `&dyn Trait` and `Box<dyn Trait>` carry a data pointer and a vtable pointer.

### One large variant makes every value large

```rust
use std::mem::size_of;

enum Event {
    Started,
    Logged { reps: u16 },
    Imported([u8; 1024]), // rare
}

fn main() {
    println!("{}", size_of::<Event>()); // 1026 or more
}
```

A `Vec<Event>` of a million mostly-tiny events now uses a gigabyte. Box the rare variant: `Imported(Box<[u8; 1024]>)`. The enum drops to 16 bytes. Clippy's `large_enum_variant` lint warns about this. Exercise L4 practises it.

## Cache locality: why layout matters

A modern CPU core does several operations per nanosecond. A read from main memory takes around 80–100 ns. Caches hide that gap. They move memory in **64-byte cache lines** and prefetch the next lines when you read sequentially.

The consequence: **how you walk memory matters more than how many instructions you run.**

- A contiguous `Vec<T>` read front to back is the fastest thing you can do. The prefetcher streams lines in ahead of you.
- A `LinkedList`, a `Vec<Box<T>>`, or a tree of `Rc` nodes jumps around. Each hop can be a cache miss.
- Larger elements mean fewer per cache line. Shrinking a struct from 24 to 16 bytes fits 4 per line instead of 2.66.

Approximate latencies worth memorizing:

| Operation | Time |
|---|---|
| L1 cache hit | ~1 ns |
| L2 cache hit | ~4 ns |
| L3 cache hit | ~15 ns |
| Main memory | ~80–100 ns |
| Mutex lock/unlock (uncontended) | ~20 ns |
| Round trip within a data centre | ~500,000 ns |

### Array of structs vs struct of arrays

```rust
struct LoggedSet {
    exercise: u32,
    reps: u16,
    load_grams: u32,
    is_warmup: bool,
}

/// Working volume in grams: Σ reps × load_grams over non-warm-up sets.
fn volume_grams(sets: &[LoggedSet]) -> u64 {
    sets.iter()
        .filter(|s| !s.is_warmup)
        .map(|s| u64::from(s.reps) * u64::from(s.load_grams))
        .sum()
}
```

This is **array of structs** (AoS). To compute volume, the CPU loads whole 12-byte records, including the `exercise` field it never reads.

**Struct of arrays** (SoA) stores each field in its own `Vec`. A volume query reads only the `reps`, `load_grams`, and `is_warmup` columns. That moves less memory, and the tight, uniform loops are easier for LLVM to vectorize with SIMD. Analytical databases (columnar stores) use the same idea.

SoA has costs. Adding or removing a row touches every column. Code is clumsier. Use it for hot, read-heavy, scan-style loops. Exercises L5 and L6 build both versions, and the `volume` benchmark compares them.

> **Idiom:** Start with the simple, owned `Vec<Struct>`. Switch layouts only when a profile shows a scan dominating and a benchmark shows the switch helps.

### False sharing

Two threads that write to different variables on the **same cache line** fight over that line. Each write invalidates the other core's copy. Counters in an array indexed by thread id are the classic case. Pad hot per-thread data to its own line, for example with `#[repr(align(64))]` on a wrapper struct, or use `crossbeam_utils::CachePadded`.

## Allocation strategies

`malloc` and `free` are fast but not free: tens of nanoseconds each, plus the cache cost of touching new memory. When a profile shows allocation in the hot path, you have four tools.

**1. Pre-size and reuse.** `Vec::with_capacity`, `String::with_capacity`, and `clear()` instead of creating a new buffer. This is the cheapest fix. Exercises P1 and P2.

**2. Small vectors.** Most sessions have fewer than 32 sets. A small-vector stores up to `N` items inline (inside the struct) and spills to the heap only when it grows past `N`. The `smallvec` and `arrayvec` crates implement this. The trade-offs: every value is as large as `N` items, and every access branches on inline-or-heap. Exercise P6 builds a safe version.

**3. Arenas.** An arena (or bump allocator) hands out memory from a big block by bumping a pointer, and frees everything at once. It suits data with one shared lifetime: an AST during compilation, or all objects built while handling one request. Crates: `bumpalo`, `typed-arena`. In week 3 you used a `Vec` plus indices as a safe arena for graphs. That pattern is often all you need.

**4. Interning.** Store each distinct string once and pass around a small `Copy` handle. Comparing two handles is one integer compare. Exercise P5.

None of these crates is on the course's approved list. Learn the ideas and build the small versions in the exercises. In a real project, add the crate when a benchmark justifies it.

## Measuring allocation in tests

Exercise tests use a counting global allocator. The core of it:

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards to `System`, which implements the contract.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller upholds `alloc`'s contract; we pass it on.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn main() {
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    let v: Vec<u64> = Vec::with_capacity(100);
    let after = ALLOCATIONS.load(Ordering::Relaxed);
    println!("{} allocation(s), capacity {}", after - before, v.capacity());
}
```

The real file uses a thread-local counter, because the test harness runs tests in parallel threads.

Further reading: [The Rust Reference — Type layout](https://doc.rust-lang.org/reference/type-layout.html), [Rustonomicon — Data representation](https://doc.rust-lang.org/nomicon/data.html), [The Rust Performance Book — Heap allocations](https://nnethercote.github.io/perf-book/heap-allocations.html).

## Key points

- Size is a multiple of alignment. `repr(Rust)` reorders fields to cut padding; `repr(C)` does not.
- Niches let `Option<Box<T>>`, `Option<&T>`, and `Option<NonZeroU32>` cost nothing extra.
- Box rare, large enum variants so common values stay small.
- Sequential access over contiguous memory beats clever algorithms on scattered memory.
- SoA helps hot, read-heavy scans. Measure before you pay its complexity cost.
- Allocation fixes, cheapest first: pre-size and reuse, small vectors, arenas, interning.
