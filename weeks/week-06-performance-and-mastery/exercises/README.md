# Week 6 exercises

## What you will learn

- To predict and control memory layout with `size_of`, field order, niches, and boxing.
- To write allocation-aware code and prove it with allocation-counting tests.
- To build safe APIs over `unsafe` code and check them with Miri.
- To write `macro_rules!` macros with repetition, recursion, and item generation.
- To upcast event schemas and rehydrate aggregates from snapshots.

## How to run

```bash
cargo test -p week06                    # all tests (they panic with `todo!` until you implement)
cargo test -p week06 macros             # one module
cargo test -p week06 l3_                # one exercise (test names start with the exercise id)
cargo bench -p week06                   # criterion benchmarks in benches/week06.rs
cargo bench -p week06 -- volume         # one benchmark group
```

### Miri

The `unsafe_basics`, `ring_buffer`, and `mini_vec` modules are done only when they pass under Miri. Miri needs nightly as a *tool*; your code stays on stable.

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri setup
cargo +nightly miri test -p week06 -- unsafe_basics ring_buffer mini_vec
```

Miri is slow. Expect tens of seconds.

### Allocation-counting tests

`src/alloc_count.rs` installs a counting global allocator **in test builds only**. Tests call `count_allocations(|| ...)` and assert a budget, such as "exactly one allocation". Read the file. It is short and uses `unsafe impl GlobalAlloc`.

### Lint allowances in stubs

Some modules start with `#![allow(unused_variables, dead_code, ...)]` so the stubs compile cleanly under `clippy -D warnings`. Remove the `allow` line when you finish a module, then fix any warnings.

## Exercise list

| Module | Id | Exercise | Difficulty |
|---|---|---|---|
| `layout` | L1 | `predicted_sizes`: predict 12 `size_of` values | ★☆☆ |
| `layout` | L2 | `PackedSet`: reorder a `repr(C)` struct from 24 to 16 bytes | ★☆☆ |
| `layout` | L3 | `SetId`: a niche so `Option<SetId>` is 4 bytes | ★☆☆ |
| `layout` | L4 | `Envelope`: shrink an enum with a large variant | ★★☆ |
| `layout` | L5 | `working_volume_rows`: volume over an array of structs | ★☆☆ |
| `layout` | L6 | `SetColumns`: struct of arrays, `from_rows` and `working_volume` | ★★☆ |
| `perf` | P1 | `join_with` in exactly one allocation | ★☆☆ |
| `perf` | P2 | `split_fields_into` a reused buffer, zero allocations | ★☆☆ |
| `perf` | P3 | `dedup_sorted` in place with two pointers | ★☆☆ |
| `perf` | P4 | `top_k` in O(n log k) with a bounded heap | ★★☆ |
| `perf` | P5 | `Interner`: string interning with `Symbol` handles (Stretch) | ★★☆ |
| `perf` | P6 | `InlineVec<T, N>`: inline storage that spills to the heap (Stretch) | ★★★ |
| `macros` | M1 | `max_of!`: recursive, evaluate once | ★☆☆ |
| `macros` | M2 | `hashmap!`: pre-sized map literal | ★☆☆ |
| `macros` | M3 | `count_tts!`: compile-time count, usable in `const` | ★★☆ |
| `macros` | M4 | `ensure!`: early return with `From` conversion | ★☆☆ |
| `macros` | M5 | `newtype!`: validated newtype with attribute pass-through | ★★☆ |
| `macros` | M6 | `event_names!`: enum with `name`, `ALL`, `from_name` | ★★★ |
| `unsafe_basics` | U1 | `u32s_as_bytes`: reinterpret a slice | ★☆☆ |
| `unsafe_basics` | U2 | `split_at_mut` with raw pointers | ★★☆ |
| `unsafe_basics` | U3 | `MyCell<T>` over `UnsafeCell` | ★★☆ |
| `ring_buffer` | R1 | Construction and queries | ★☆☆ |
| `ring_buffer` | R2 | `push` and `pop` with `MaybeUninit` | ★★☆ |
| `ring_buffer` | R3 | `peek` and `push_overwrite` | ★★☆ |
| `ring_buffer` | R4 | Borrowing iterator | ★★☆ |
| `ring_buffer` | R5 | `Drop`: drop live slots exactly once | ★★☆ |
| `mini_vec` | V1 | `new`, `push`, doubling growth with `std::alloc` (Stretch) | ★★★ |
| `mini_vec` | V2 | `pop` (Stretch) | ★★☆ |
| `mini_vec` | V3 | `as_slice`, `as_mut_slice` (Stretch) | ★★☆ |
| `mini_vec` | V4 | `Drop`, plus the `Send`/`Sync` SAFETY comments (Stretch) | ★★☆ |
| `versioning` | E1 | `SetKind` parsing and `counts_for_records` | ★☆☆ |
| `versioning` | E2 | `upcast_v1`: typed v1 → v2 | ★☆☆ |
| `versioning` | E3 | `upcast_set_logged_v1_json`: JSON v1 → v2 | ★★☆ |
| `versioning` | E4 | `UpcasterChain` | ★★★ |
| `versioning` | E5 | `decode_set_logged` by metadata version | ★★☆ |
| `versioning` | E6 | `rehydrate` with an optional snapshot | ★★☆ |

36 exercises; 30 core and 6 marked Stretch (P5, P6, V1–V4). Suggested order: `layout`, `perf` P1–P3, `unsafe_basics`, `ring_buffer`, `macros`, `perf` P4, `versioning`. Then, if you have time: `perf` P5–P6 and `mini_vec`.

## Benchmarks

`benches/week06.rs` compares:

- `volume`: rows (AoS) vs columns (SoA) at three sizes.
- `join`: one pre-sized allocation vs naive growth.
- `top_k`: bounded heap vs full sort vs a full `BinaryHeap`.
- `ring`: your `RingBuffer` vs `VecDeque`.

Run them after the matching exercises pass. Write down one sentence per group explaining the result.

## Hints

### Layout

<details><summary>Hint L1</summary>

Tuples and structs follow the same padding rules. `Option<u32>` has no niche (every `u32` bit pattern is valid), so it needs a separate tag, padded to alignment 4. `Box`, `&`, and `NonZeroU32` all have niches. Fat pointers are two words. `String` is three words. `()` is zero-sized.

</details>

<details><summary>Hint L2</summary>

Sort by alignment, largest first. Then add up the sizes and check that no field needs padding before it.

</details>

<details><summary>Hint L3</summary>

`std::num::NonZeroU32::new(raw)` returns `Option<NonZeroU32>`. `Option::map` with a tuple-struct constructor (`.map(SetId)`) is idiomatic.

</details>

<details><summary>Hint L4</summary>

Which variant makes the enum large? How big is a *pointer* to that data? After the change, which variant is the largest, and can its niche hold the tag?

</details>

<details><summary>Hint L5–L6</summary>

Widen before you multiply: `u64::from(reps) * u64::from(load_grams)`. An iterator chain with `filter`, `map`, and `sum::<u64>()` reads well. For the columns, `zip` the three columns you need; nested `zip` gives nested tuples. For `from_rows`, the test counts allocations: how many does each column get if you know `rows.len()` up front? `with_capacity(0)` does not allocate.

</details>

### Perf

<details><summary>Hint P1</summary>

Total length = sum of part lengths + `sep.len() * (parts.len() - 1)`. Handle empty input first; `String::new()` does not allocate.

</details>

<details><summary>Hint P2</summary>

`out.clear()` keeps the capacity. `out.extend(line.split(sep))` pushes borrowed slices.

</details>

<details><summary>Hint P3</summary>

Keep a `write` index: the number of unique values kept so far. Compare each value with the last value you *kept*, not with its neighbour. What is the right starting value of `write`, and what breaks if the vector is empty?

</details>

<details><summary>Hint P4</summary>

`BinaryHeap` is a max-heap; `Reverse` flips it. Which element should leave the heap when it grows past `k`? The heap does not iterate in sorted order, so you still need to order the final `k` values.

</details>

<details><summary>Hint P5</summary>

`self.lookup.get(s)` works with `s: &str` because `Box<str>: Borrow<str>`. Allocate only on a miss. The `Symbol` is the index of the string in `strings`.

</details>

<details><summary>Hint P6</summary>

Match on `&mut self.storage`. There are three cases: inline with room, inline and full, and heap. Only the "inline and full" case allocates, and it must allocate once. A match guard on `len` separates the two inline cases.

</details>

### Macros

<details><summary>Hint M1</summary>

Two rules: one expression, and "one expression, then at least one more". Rules are tried top to bottom, so order them carefully. The recursive call needs a path that works from other crates. Bind before you compare.

</details>

<details><summary>Hint M2</summary>

You need the number of entries before the first `insert`. M3 counts token trees. A captured `$key:expr` is forwarded as a single token tree, whatever it contains.

</details>

<details><summary>Hint M3</summary>

Turn each token tree into a value that costs nothing, put them all in an array, and ask for its length. An internal `@`-rule can do the "turn each one into" part. Slice `len` is a `const fn`.

</details>

<details><summary>Hint M4</summary>

`if !($cond) { return ::core::result::Result::Err(::core::convert::From::from($err)); }`. Parenthesize the condition.

</details>

<details><summary>Hint M5</summary>

Repeat `$meta` above the struct. Hygiene matters for `new`: the predicate `$check` names the user's `$arg`, so the parameter of `new` must be that same identifier, not one you invent. For `Display`, delegate to the inner value's `Display`.

</details>

<details><summary>Hint M6</summary>

All three items repeat over `$variant`. `stringify!` expands to a string literal, and a macro call that expands to a literal may appear as a `match` pattern. `ALL` is a `const` slice reference.

</details>

### Unsafe

<details><summary>Hint U1</summary>

`values.as_ptr().cast::<u8>()` and `std::mem::size_of_val(values)` for the byte length. Alignment of `u8` is 1, so any pointer is aligned. `(u8, u32)` has 3 padding bytes, and padding is uninitialized: exposing it as `u8` is UB.

</details>

<details><summary>Hint U2</summary>

Check `mid` before any `unsafe`. Read `slice.len()` before you take the raw pointer; afterwards the borrow checker treats `slice` as mutably borrowed. The second half starts `mid` elements after the first.

</details>

<details><summary>Hint U3</summary>

Only `replace` and `get` need `unsafe`; `set` can be written with `replace`. Any `&mut T` you create from `UnsafeCell::get` must die before the method returns, and no other reference to the inside may exist while it lives. `std::mem::replace` is useful. `UnsafeCell` has its own `into_inner`.

</details>

<details><summary>Hint R1–R5</summary>

Physical index of logical position `i` is `(head + i) % capacity`. Write down which logical position `push` fills and which `pop` empties, then update `head` and `len` so the invariants hold. `push_overwrite` can reuse other methods. For zero-sized types, `Box::new_uninit_slice` does not allocate, and the bookkeeping is the same. Run Miri after every method.

</details>

<details><summary>Hint V1–V4</summary>

Build every layout with `Layout::array::<T>(n)`. `realloc` takes the *old* layout and the *new size*. Check the returned pointer for null before you wrap it in `NonNull`. Never assign with `*p = value` into a slot that is not initialized. In `Drop`, `ptr::slice_from_raw_parts_mut` plus `ptr::drop_in_place` drops all live elements in one call. Read the Rustonomicon's "Implementing Vec" chapter after you finish, not before.

</details>

### Versioning

<details><summary>Hint E1–E2</summary>

E1: a `match` on `s` covers four names and a catch-all. Why must the catch-all own its string? E2: every field moves across unchanged; only one is new. Struct literal syntax keeps it obvious.

</details>

<details><summary>Hint E3</summary>

Get a mutable view of the object first (`Value::as_object_mut`). What should happen if it is `None`? Check for `kind` before you insert anything. `serde_json::json!` builds the value to insert.

</details>

<details><summary>Hint E4</summary>

Normalise the version first (0 counts as 1). Reject the future case before you touch the data. Then loop: one lookup and one step per version until you reach `latest`.

</details>

<details><summary>Hint E5</summary>

Three cases for the metadata field: absent, a number that fits in `u32`, anything else. `Value::as_u64` and `u32::try_from` cover the middle one. `?` converts a `serde_json::Error` because of `#[from]`.

</details>

<details><summary>Hint E6</summary>

Two decisions: where to start (the snapshot, or the default state) and which events to skip. Track the last applied revision in an `Option<u64>`. What should you return if the snapshot is valid and no event follows it?

</details>
