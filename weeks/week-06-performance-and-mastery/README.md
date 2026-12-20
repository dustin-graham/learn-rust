# Week 6 — Performance, unsafe, macros, and the senior bar

## What you will learn

- Measure before you optimize: benchmark with `criterion`, profile with flamegraphs and `samply`, and reason about allocation and cache locality.
- Write `unsafe` code that is sound: state invariants, wrap them in a safe API, and check them with Miri.
- Write declarative macros with `macro_rules!` and read procedural macros with confidence.
- Design crates that can evolve: semver, `#[non_exhaustive]`, rustdoc, and CI with GitHub Actions.
- Evolve an event-sourced system: schema versioning, upcasting, and snapshots.
- Prepare for senior and staff Rust interviews: deep-dive questions, live coding, system design, code review, and behavioural rounds.

## Objectives

By the end of the week you can:

1. Write a Criterion benchmark with groups, input sizes, baselines, and `black_box`, and explain its output.
2. Produce and read a flamegraph, and describe a profiling method in five steps.
3. Predict `size_of` for common types, explain padding and niches, and choose AoS or SoA with evidence.
4. Explain amortized O(1) `Vec::push` with the aggregate and accounting methods.
5. Write a safe abstraction over `MaybeUninit` and raw allocation, with `// SAFETY:` comments, that passes Miri.
6. Explain `UnsafeCell`, why `Cell` is `!Sync`, and when `unsafe impl Send` is sound.
7. Describe how FFI works: `extern "C"`, `#[repr(C)]`, ownership across the boundary, and panics.
8. Write `macro_rules!` macros with repetition, internal rules, `$crate`, and hygiene in mind.
9. List semver-breaking changes and use `#[non_exhaustive]`, sealed traits, and doc tests.
10. Set up CI with fmt, clippy `-D warnings`, tests with service containers, and `cargo-deny`.
11. Version Liftlog events (`SetLogged` v2 adds `kind`), upcast v1 to v2, and decide with data whether to snapshot.
12. Run a system design interview end to end for an event-sourced system.

## Schedule

About 24 hours: about 3.5 hours on each weekday and 6–8 hours at the weekend. Type every example by hand. Lessons 06 (FFI) and 08 (procedural macros) are reading-only overviews. Items marked **Stretch** in the exercises and the capstone are optional; do them only if you have time left.

| Day | Lessons | Practice | Time |
|---|---|---|---|
| 1 | [01 Benchmarking](lessons/01-benchmarking-with-criterion.md), [02 Profiling](lessons/02-profiling.md), [03 Data layout](lessons/03-data-layout-and-allocation.md) | `layout` L1–L6, `perf` P1–P3; [fundamentals](fundamentals.md) parts 1–3 | 3.5–4 h |
| 2 | [04 Unsafe in depth](lessons/04-unsafe-in-depth.md), [05 UnsafeCell and Miri](lessons/05-unsafecell-and-miri.md) | `unsafe_basics` U1–U3, `ring_buffer` R1–R5 (under Miri) | 3.5–4 h |
| 3 | [06 FFI overview](lessons/06-ffi-overview.md), [07 Declarative macros](lessons/07-declarative-macros.md), [08 Procedural macros](lessons/08-procedural-macros-overview.md) | `macros` M1–M6, `perf` P4. Stretch: `perf` P5–P6, `mini_vec` V1–V4 | 3.5–4 h |
| 4 | [09 API stability and docs](lessons/09-api-stability-and-docs.md), [10 CI](lessons/10-ci-with-github-actions.md), [11 Versioning and snapshots](lessons/11-event-versioning-and-snapshots.md) | `versioning` E1–E6; run `cargo bench -p week06`; [fundamentals](fundamentals.md) part 4 | 3.5–4 h |
| 5 | [Interview prep](interview-prep/README.md) | [Rust deep dive](interview-prep/rust-deep-dive.md), two [live-coding](interview-prep/live-coding.md) problems under time, one [system design](interview-prep/system-design.md) prompt, the [code review](interview-prep/code-review.md); [review](review.md). Spread the rest of interview prep over the following week | 3.5–4 h |
| Weekend | [Capstone M6](capstone.md) | `SetLogged` v2 and upcasting, snapshots, benchmarks, CI, ADRs, final self-review. Stretch: flamegraph | 6–8 h |

[Challenges](challenges.md) are optional. Pick one or two that match the roles you target.

## How to run the exercises

```bash
cargo test -p week06 layout            # one module
cargo test -p week06                   # everything
cargo +nightly miri test -p week06 ring_buffer   # unsafe modules under Miri
cargo bench -p week06 -- volume        # one benchmark group
```

See [exercises/README.md](exercises/README.md) for the list, difficulty, and hints.

## Checklist

- [ ] I benchmarked two implementations and can explain the confidence interval.
- [ ] I produced a flamegraph of my own code and found the widest frame.
- [ ] I predicted all 12 sizes in L1 and can explain every miss.
- [ ] My ring buffer passes under Miri, with a `// SAFETY:` comment on every `unsafe` block. (Stretch: `MiniVec` too.)
- [ ] I can explain soundness in one sentence and give an unsound safe function as an example.
- [ ] All six macro exercises pass, and I used `cargo expand` at least once.
- [ ] I can list five semver-breaking changes, including a non-obvious one.
- [ ] Capstone CI is green on a pull request: fmt, clippy `-D warnings`, tests, `cargo-deny`.
- [ ] Liftlog reads v1 and v2 `SetLogged` events (v1 as `kind: working`), and I have a benchmark that justifies my snapshot decision.
- [ ] I wrote the M6 ADRs in `capstone/docs/adr/` and completed the final self-review rubric.
- [ ] I answered the deep-dive questions out loud and timed two live-coding problems.
- [ ] I completed the [review](review.md) without looking at the answers.
