# Lesson 02 — Profiling: flamegraphs, samply, and allocation awareness

## What you will learn

- How a sampling profiler works and what it can and cannot see.
- How to produce a flamegraph with `cargo flamegraph` and explore a profile with `samply`.
- How to read a flamegraph: width, depth, and "self time".
- How to find allocation hot spots and the usual Rust fixes.
- A repeatable profiling method you can describe in an interview.

## Profilers sample the stack

A sampling profiler interrupts your program many times per second (often 1,000–10,000 Hz). Each time it records the call stack. After a run you have thousands of stacks. A function that appears in 30% of samples used about 30% of the CPU time.

This is cheap and works on release builds. It has limits:

- It sees CPU time, not waiting. A task that waits 200 ms for KurrentDB shows almost no samples. Use `tracing` spans and timings for latency (week 5).
- Inlined functions disappear into their callers unless you keep debug info.
- Short programs give few samples. Run the workload long enough, or loop it.

> **Coming from Java:** This is the same idea as async-profiler or JFR. There is no JIT, so the profile you see is the code that ships. There is also no GC, so "allocation pressure" shows up as time in `malloc` and `free`, not as GC pauses.

## Step 0: build something worth profiling

Profile release code with symbols. Add a custom profile to the workspace `Cargo.toml`:

```toml
[profile.profiling]
inherits = "release"
debug = true                 # full debug info for the profiler
```

The `profiling` profile has the same optimizations as `release` plus debug info. Your shipping `release` binary stays small. Build with `cargo build --profile profiling`. The output goes to `target/profiling/`.

On Linux, frame-pointer unwinding gives more reliable stacks than DWARF. You can enable frame pointers with `RUSTFLAGS="-C force-frame-pointers=yes"`. The standard library is prebuilt without them, so some std frames may still look odd. That is fine for finding your own hot spots.

## Flamegraphs with `cargo flamegraph`

Install once: `cargo install flamegraph`. It wraps `perf` on Linux and `dtrace` on macOS.

```bash
# profile a binary
cargo flamegraph --profile profiling --bin liftlog-bench-rehydrate

# profile a criterion benchmark (run it in "profile" mode for 10 s)
cargo flamegraph --bench rehydrate -- --bench --profile-time 10
```

It writes `flamegraph.svg`. Open it in a browser. It is interactive: click to zoom, search with Ctrl+F.

On macOS, `dtrace` needs `sudo` and may need System Integrity Protection settings. If that blocks you, use `samply` instead.

### How to read a flamegraph

- **The x-axis is not time.** Stacks are sorted alphabetically and merged. Width is the share of samples.
- **The y-axis is stack depth.** `main` is at the bottom. The function on top of a tower was running when the sample was taken.
- **Self time** is the top edge of a frame that nothing sits on. A wide frame with a wide plateau on top is where CPU really burns.
- **Look for wide towers you did not expect**: `memcpy`, `malloc`, `free`, `drop_in_place`, `clone`, `fmt::write`, hashing (`SipHash`).

A typical Liftlog surprise:

```text
[----------------- rehydrate (100%) -----------------]
[-- serde_json::from_slice (55%) --][ evolve (20%) ][ drop (15%) ]...
[ alloc (25%) ][ parse_str (20%) ]
```

Deserialization dominates, not your domain logic. More than half of it is allocation for `String` fields. The fix is not "optimize `evolve`".

## Exploring with `samply`

`samply` (`cargo install samply`) records a profile and opens it in the Firefox Profiler UI in your browser. It works on macOS and Linux without `sudo` in most setups.

```bash
cargo build --profile profiling --bin liftlog-api
samply record ./target/profiling/liftlog-api
```

The UI gives you a call tree, an inverted tree ("who calls the hot leaf?"), a timeline, and per-thread tracks. The inverted tree is the fastest way to find self time. The timeline shows whether work is spread over the run or happens in bursts (for example, one projection catch-up).

## Allocation awareness

Heap allocation in Rust is explicit but easy to miss. Every one of these allocates:

```rust
fn hidden_allocations(names: &[&str], id: u64) -> Vec<String> {
    let mut out = Vec::new();                 // no allocation yet...
    for name in names {
        out.push(name.to_string());           // one per name, plus Vec growth
    }
    let key = format!("session-{id}");        // one
    out.push(key.clone());                    // one more for the clone
    out
}
```

Common sources, in rough order of how often they show up in profiles:

1. `clone()` of `String`, `Vec`, or structs that hold them, often to "make the borrow checker happy".
2. `format!` and `to_string()` in hot paths, including log lines that are built even when the log level is off.
3. `Vec` and `String` growth without `with_capacity`.
4. Collecting into a `Vec` only to iterate it once.
5. `Box<dyn Trait>` per item, `Arc` per message.
6. Deserializing into owned `String` fields when a borrowed `&str` would do.

Fixes, in order of preference:

- **Do less.** Borrow instead of clone. Return an iterator instead of a `Vec`.
- **Pre-size.** `Vec::with_capacity(n)` when you know `n`.
- **Reuse buffers.** Pass `&mut Vec<T>` or `&mut String` into a hot loop and `clear()` it each time. The capacity stays.
- **Intern or arena-allocate** many small, repeated strings (exercise P5).
- **Inline small collections** with a small-vector type (exercise P6).

> **Pitfall:** `tracing::debug!("loaded {}", events.len())` is cheap when the level is off: the macro checks the level first. `let msg = format!(...); tracing::debug!("{msg}")` is not. Build log strings inside the macro.

### Counting allocations

You can count allocations in tests with a custom global allocator. Week 6's exercise crate includes one (`exercises/src/alloc_count.rs`). The tests then assert contracts like "re-interning a string allocates zero times". That makes a performance property part of CI.

For whole programs, use a heap profiler: `heaptrack` on Linux, Instruments' Allocations on macOS, or the `dhat` crate. They show which call stacks allocate most and how much memory is live at peak.

## A profiling method

Write this down. Interviewers ask for it.

1. **Define the question.** "p99 of `LogSet` is 40 ms; target 10 ms." A number, a workload, an environment.
2. **Reproduce it** with a load generator or a benchmark that represents production.
3. **Find where time goes at the top level.** Traces and metrics first: is it CPU, I/O, or waiting on a lock?
4. **If CPU: profile.** Flamegraph or samply on a release build with symbols.
5. **Form one hypothesis** from the widest unexpected frame.
6. **Change one thing.** Re-run the benchmark. Compare against a saved baseline.
7. **Stop** when you meet the target. Record what you learned in the PR or an ADR.

## Exercises

- Exercise P1 (`join_with`) and P2 (`split_fields_into`) make allocation budgets explicit.
- Capstone M6 asks you to profile aggregate rehydration and write down what the flamegraph shows.

Further reading: [The Rust Performance Book — Profiling](https://nnethercote.github.io/perf-book/profiling.html), [flamegraph-rs](https://github.com/flamegraph-rs/flamegraph), [samply](https://github.com/mstange/samply), Brendan Gregg's [Flame Graphs](https://www.brendangregg.com/flamegraphs.html).

## Key points

- Sampling profilers show CPU time. They do not show waiting; use tracing for that.
- Profile release builds with debug info, using a dedicated `profiling` profile.
- In a flamegraph, width is cost and the x-axis is not time. Look for wide plateaus.
- Hidden allocations (`clone`, `format!`, growth) are the most common Rust hot spot.
- Fix by doing less first, then pre-sizing, reusing buffers, interning, or inlining.
- Follow a method: question, reproduce, locate, profile, one change, re-measure.
