# Lesson 04 — `unsafe` in depth: contracts, raw pointers, and undefined behaviour

## What you will learn

- What `unsafe` actually permits, and what it does not switch off.
- What undefined behaviour (UB) is and why "it works on my machine" means nothing.
- How to work with raw pointers: creating, offsetting, reading, and writing.
- How to state and check safety contracts with `# Safety` docs and `// SAFETY:` comments.
- How to keep `unsafe` small, local, and wrapped in a safe API.

## What `unsafe` means

Week 3 listed the five extra powers an `unsafe` block grants:

1. Dereference a raw pointer.
2. Call an `unsafe fn` (including FFI functions).
3. Access or modify a `static mut`. (Edition 2024 denies taking a reference to one: `static_mut_refs`. Prefer atomics or `Mutex`.)
4. Implement an `unsafe trait` (such as `Send`, `Sync`, `GlobalAlloc`).
5. Access fields of a `union`.

That is the entire list. `unsafe` does **not** turn off the borrow checker, type checking, or lifetimes. A `&mut T` inside an `unsafe` block is still checked.

What changes is **who proves correctness**. Outside `unsafe`, the compiler proves memory safety. Inside, you do. The keyword is a promise: "I checked the rules the compiler could not check."

> **Coming from Swift:** `UnsafeMutablePointer` and `withUnsafeBytes` are the same idea. Swift marks the type; Rust marks the block. **Coming from Java:** think `sun.misc.Unsafe`, except Rust's version is a documented, supported part of the language with precise rules.

## Undefined behaviour

UB is a program state the language does not define. The compiler assumes UB never happens and optimizes on that assumption. If it does happen, any outcome is allowed: a crash, wrong results, or correct results today and wrong ones after a compiler upgrade.

The main sources of UB in Rust (see the Reference for the full list):

- Dereferencing a dangling, null, or misaligned pointer.
- Reading uninitialized memory as a typed value (for example an uninitialized `bool` or integer).
- Breaking the aliasing rules: a `&mut T` that overlaps any other live reference, or writing through a `&T` without `UnsafeCell`.
- Producing an invalid value: a `bool` that is not 0 or 1, a `char` above `0x10FFFF`, an enum with an unknown tag, a null `&T`.
- Data races.
- Calling a function with the wrong ABI, or unwinding across an FFI boundary that does not allow it.

The aliasing rule is the one that surprises people. A `&mut T` promises "nothing else touches this data while I am live". Suppose you create `a = &mut *p`, then write through `p` or create `b = &mut *p`, and then use `a` again. That is UB, even though your program "only ever does one thing at a time". References carry promises the optimizer relies on. Raw pointers do not. The exact rules are still being specified (Stacked Borrows, Tree Borrows); Miri checks your code against them (lesson 05).

## Raw pointers

`*const T` and `*mut T` are pointers without lifetime or aliasing guarantees. Creating one is safe. Dereferencing one is unsafe.

```rust
fn main() {
    let mut reps = [5u16, 5, 3];
    let p: *mut u16 = reps.as_mut_ptr();

    // SAFETY: `p` points into `reps`, which is alive and not borrowed
    // elsewhere. Index 2 is in bounds (len 3), so `p.add(2)` is valid and aligned.
    unsafe {
        *p.add(2) += 1;
    }
    assert_eq!(reps, [5, 5, 4]);
}
```

Key operations:

| Operation | What it requires |
|---|---|
| `p.add(n)` | The result stays inside the same allocation (or one past the end). |
| `*p` / `p.read()` | `p` is non-null, aligned, points to an initialized `T`, and no conflicting `&mut` is live. |
| `p.write(v)` | `p` is valid for writes and aligned. Does **not** drop the old value. |
| `p.read_unaligned()` | Like `read`, without the alignment rule. |
| `ptr::copy_nonoverlapping` | Like `memcpy`: both ranges valid, no overlap. |
| `slice::from_raw_parts(p, len)` | `p` non-null and aligned even when `len == 0`; `len` initialized `T`s; total size ≤ `isize::MAX`. |

Prefer `NonNull<T>` when a pointer is never null. It is covariant, it enables the `Option` niche, and it documents intent.

### `write` vs assignment

```rust
use std::ptr;

fn main() {
    let mut slot = String::from("old");
    let p: *mut String = &mut slot;

    // SAFETY: `p` is valid and points to an initialized String.
    // Assignment drops "old" first, which is what we want here.
    unsafe { *p = String::from("new") };

    // SAFETY: as above. `replace` returns the old value instead of dropping it.
    let previous = unsafe { ptr::replace(p, String::from("newer")) };
    assert_eq!(previous, "new");
}
```

`*p = v` drops the old value. That is UB if the slot is uninitialized, because `drop` reads garbage. Use `p.write(v)` (or `MaybeUninit::write`) to fill uninitialized memory.

## Contracts: `# Safety` and `// SAFETY:`

Every `unsafe fn` has preconditions the caller must uphold. Write them in a `# Safety` doc section. Every `unsafe` block relies on some facts. Write them in a `// SAFETY:` comment directly above it. Clippy can enforce both: `clippy::missing_safety_doc` (on by default) and `clippy::undocumented_unsafe_blocks` (opt-in; turn it on in your capstone).

```rust
/// Returns the element at `index` without a bounds check.
///
/// # Safety
///
/// `index` must be less than `values.len()`.
pub unsafe fn get_unchecked_u64(values: &[u64], index: usize) -> u64 {
    // SAFETY: the caller guarantees `index < values.len()`.
    unsafe { *values.get_unchecked(index) }
}

pub fn sum_at(values: &[u64], indices: &[usize]) -> u64 {
    // Check every index once, up front.
    assert!(indices.iter().all(|&i| i < values.len()));
    indices
        .iter()
        // SAFETY: every index was checked against `values.len()` above.
        .map(|&i| unsafe { get_unchecked_u64(values, i) })
        .sum()
}
```

Since edition 2024, the body of an `unsafe fn` is **not** an implicit unsafe block. You need an explicit `unsafe { }` inside it. This keeps each unsafe operation visible and commented.

> **Pitfall:** Unchecked indexing rarely pays off. The optimizer removes most bounds checks on its own, especially with iterators. Benchmark before you reach for `get_unchecked`.

## Soundness: the property that matters

A safe function is **sound** if no safe caller can cause UB through it, whatever arguments they pass. A sound API may use `unsafe` inside. An unsound API is a bug even if every current caller happens to use it correctly.

This function is unsound:

```rust
pub fn first_unchecked(values: &[u32]) -> u32 {
    // Not sound: `values` may be empty.
    unsafe { *values.get_unchecked(0) }
}
```

It compiles. It passes tests that never pass an empty slice. But `first_unchecked(&[])` is UB, and the caller wrote no `unsafe`. The fix is either to check (`values.first().copied()`) or to make the function `unsafe fn` with a `# Safety` section, moving the obligation to the caller.

The test for soundness: **"Can I write safe code that calls this and causes UB?"** Try hard. Pass empty slices, huge lengths, `usize::MAX`, zero-sized types, types with `Drop`, values that panic in `Clone`, and closures that re-enter your API.

## Unsafe code depends on safe code

Unsafe code inside a module trusts the module's invariants. Every function that can touch those fields must keep the invariants, **including safe functions**.

```rust
pub struct Buffer {
    data: Vec<u8>,
    filled: usize, // invariant: filled <= data.len()
}

impl Buffer {
    pub fn filled(&self) -> &[u8] {
        // SAFETY: `filled <= data.len()` is an invariant of `Buffer`.
        unsafe { self.data.get_unchecked(..self.filled) }
    }

    // A safe function that breaks the invariant makes `filled` unsound.
    pub fn set_filled(&mut self, n: usize) {
        self.filled = n; // BUG: must check n <= data.len()
    }
}
```

`set_filled` contains no `unsafe`, yet it is the bug. The **module** is the unit of safety. That is why fields that unsafe code relies on must be private.

## Panics and partial state

Code can panic halfway through a method: an index out of bounds, an `unwrap`, or a user's `Clone` or `Drop` panicking. When it does, the destructor of your type still runs. If you had moved a value out of a slot but not yet updated `len`, the destructor drops it again: a double free.

The rule: **update bookkeeping so the invariants hold at every point where a panic can happen.** Common patterns:

- Decrement `len` *before* reading a value out (`Vec::pop` does this).
- Set `len = 0` before dropping elements in a loop, so a panicking `Drop` leaks instead of double-dropping. Leaking is safe; `std::mem::forget` is a safe function.
- Use a guard struct whose `Drop` restores the invariant.

## Design guidance

1. Prefer safe code. Most Rust programs never need `unsafe`.
2. When you need it, put it in a small module with private fields and a safe API.
3. Write the invariants at the top of the module before writing code.
4. Comment every unsafe block. A reviewer must be able to check each comment against the invariants.
5. Test with Miri (lesson 05). Test with `Drop` types, ZSTs, and panics.

## Exercises

Exercises U1 (`u32s_as_bytes`) and U2 (`split_at_mut`) practise raw pointers and slice construction. Exercises V1–V4 (`MiniVec`, Stretch) are a larger safe wrapper over raw allocation.

Further reading: [The Rustonomicon](https://doc.rust-lang.org/nomicon/), [Reference — Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html), [`std::ptr` module docs](https://doc.rust-lang.org/std/ptr/index.html).

## Key points

- `unsafe` grants five extra operations. It never disables the borrow checker.
- UB lets the compiler do anything. "It works" proves nothing.
- Write `# Safety` on every `unsafe fn` and `// SAFETY:` on every `unsafe` block.
- A safe function is sound only if no safe caller can trigger UB. Unsound is a bug.
- The module is the unit of safety. Keep relied-upon fields private.
- Keep invariants true at every point where a panic can happen.
