# Lesson 10 — `unsafe`: what it means (introduction)

**What you will learn**

- What `unsafe` does and does not turn off.
- The five operations ("superpowers") that require `unsafe`.
- What undefined behaviour (UB) is, with the common examples.
- How to wrap `unsafe` code in a safe API, and how to document it with `SAFETY:` comments.
- What edition 2024 changed: `unsafe_op_in_unsafe_fn`, `static_mut_refs`, `unsafe extern` blocks, and unsafe attributes.
- How this week's types (`Vec`, `Rc`, `RefCell`) rely on `unsafe` inside, and why your capstone should forbid it.

Week 6 treats `unsafe` in depth: raw pointer rules, `UnsafeCell`, soundness
proofs, and Miri. This lesson gives you the vocabulary and the mental model.

## What `unsafe` means

Safe Rust guarantees: no use-after-free, no data races, no out-of-bounds
access, no invalid values. The compiler proves these for safe code. Some
correct programs cannot be proven safe by the compiler: a `Vec`'s growth
logic, a lock-free queue, a call into C.

An `unsafe` block says: **"I, the programmer, guarantee the rules hold
here."** It does not turn off the borrow checker or type checker. Borrowing
rules still apply to references. `unsafe` only unlocks five extra operations.

## The five superpowers

Inside an `unsafe` block or `unsafe fn` you may:

1. **Dereference a raw pointer** (`*const T`, `*mut T`).
2. **Call an `unsafe` function** (including foreign functions not marked `safe`).
3. **Read or write a mutable `static`** (and any `extern` static).
4. **Implement an `unsafe` trait** (for example `Send` or `Sync`).
5. **Read a field of a `union`.** Writing a union field is safe.

Creating a raw pointer is safe. Using it is not:

```rust
fn main() {
    let mut reps = 5;
    let p: *mut i32 = &raw mut reps; // creating a raw pointer: safe
    // SAFETY: `p` points to `reps`, which is alive, aligned, and not borrowed elsewhere.
    unsafe {
        *p += 1;
    }
    println!("{reps}"); // 6
}
```

Without `unsafe`, the compiler refuses:

```rust,compile_fail
fn main() {
    let mut reps = 5;
    let p: *mut i32 = &raw mut reps;
    *p += 1;
    println!("{reps}");
}
```

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
```

## Undefined behaviour

If the guarantee you made in `unsafe` is false, the program has **undefined
behaviour**. UB is not "it might crash". The optimizer assumes UB never
happens, so it may produce any result, now or after the next compiler
upgrade. Common sources:

- Dereferencing a dangling, null, or misaligned pointer.
- Creating two `&mut` to the same data at once, or a `&mut` while a `&` is in use.
- A data race (two threads, one writing, no synchronisation).
- An invalid value: a `bool` that is not 0 or 1, a `char` outside Unicode, an invalid enum tag, a `&T` that is null.
- Reading uninitialised memory.
- Breaking a safety contract of an `unsafe fn` you call (for example `get_unchecked` out of bounds).

> **Coming from Java/Kotlin/Swift:** the JVM has no UB; a bad index throws.
> Swift has `UnsafePointer` and friends with the same idea as Rust: the
> unsafe API is explicit, rare, and the caller carries the proof.

## Safe abstractions over `unsafe` code

The goal is never "use `unsafe`". The goal is a **safe function** that uses
`unsafe` inside and cannot cause UB for *any* input from safe code. That
property is called **soundness**.

The Book's classic example splits one slice into two non-overlapping mutable
halves. The borrow checker cannot see that the halves do not overlap:

```rust,compile_fail
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len);
    (&mut values[..mid], &mut values[mid..])
}

fn main() {}
```

```text
error[E0499]: cannot borrow `*values` as mutable more than once at a time
```

With raw pointers, and a proof in a `SAFETY:` comment:

```rust
use std::slice;

/// Splits `values` into `[0, mid)` and `[mid, len)`.
///
/// # Panics
/// Panics if `mid > values.len()`.
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid out of bounds"); // the check that makes this sound
    let ptr = values.as_mut_ptr();
    // SAFETY: `ptr` is valid for `len` elements. The two ranges [0, mid) and
    // [mid, len) are in bounds (checked above) and do not overlap, so the two
    // `&mut` slices never alias. Both borrow from `values`, so they cannot
    // outlive it.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut weights = [60, 80, 100, 120];
    let (warmups, working) = split_at_mut(&mut weights, 2);
    warmups[0] += 2;
    working[0] += 5;
    println!("{weights:?}"); // [62, 80, 105, 120]
}
```

Remove the `assert!` and the function becomes **unsound**: safe code could
call `split_at_mut(&mut v, 99)` and read out of bounds. The `unsafe` block is
where the bug *shows*, but the missing check is the bug.

> **Idiom:** every `unsafe` block gets a `// SAFETY:` comment that explains
> why each requirement holds. Every `unsafe fn` gets a `# Safety` doc section
> listing what callers must guarantee. Clippy's
> `undocumented_unsafe_blocks` lint can enforce this.

### `unsafe fn` in edition 2024

An `unsafe fn` is a function with a contract the compiler cannot check. In
edition 2024 its body is *not* an implicit `unsafe` block. You still write
`unsafe { }` around each unsafe operation inside it (the
`unsafe_op_in_unsafe_fn` lint warns otherwise). This keeps the dangerous
lines visible.

```rust
/// Returns the element at `index` without a bounds check.
///
/// # Safety
/// `index` must be less than `values.len()`.
unsafe fn at_unchecked(values: &[u32], index: usize) -> u32 {
    // SAFETY: the caller guarantees `index < values.len()`.
    unsafe { *values.get_unchecked(index) }
}

fn main() {
    let reps = [5, 5, 3];
    // SAFETY: 2 < 3.
    let last = unsafe { at_unchecked(&reps, 2) };
    println!("{last}");
}
```

### Mutable statics

`static mut` is almost always the wrong tool. In edition 2024, taking a `&` or
`&mut` reference to one triggers the `static_mut_refs` lint, which is
**deny-by-default**: the build fails unless you `#[allow]` it. (If you truly
need the address, `&raw const` and `&raw mut` make raw pointers without a
reference.) Use an atomic, a `Mutex`, or `OnceLock` instead. They are safe
and just as fast for most uses.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

static EVENTS_APPENDED: AtomicU64 = AtomicU64::new(0);

fn main() {
    EVENTS_APPENDED.fetch_add(3, Ordering::Relaxed);
    println!("{}", EVENTS_APPENDED.load(Ordering::Relaxed));
}
```

### `unsafe extern` blocks and unsafe attributes (edition 2024)

Edition 2024 adds two more places where you write `unsafe`. Neither is a
sixth superpower. Each marks a promise the compiler cannot check.

- **`unsafe extern` blocks.** Declaring a foreign function is a promise that
  the signature matches the real one. So the block itself must be written
  `unsafe extern "C" { ... }`. Inside, mark each item `safe` or `unsafe`.
  A `safe fn` can be called without an `unsafe` block.
- **Unsafe attributes.** `#[no_mangle]`, `#[export_name]`, and
  `#[link_section]` can clash with other symbols and cause UB. You now write
  them as `#[unsafe(no_mangle)]`.

```rust
use std::ffi::c_char;

unsafe extern "C" {
    // `abs` from the C library has no preconditions, so declare it `safe`.
    pub safe fn abs(x: i32) -> i32;
    // `strlen` reads until a NUL byte. Callers must pass a valid C string.
    pub unsafe fn strlen(s: *const c_char) -> usize;
}

// An unmangled symbol could collide with another library's symbol.
#[unsafe(no_mangle)]
pub extern "C" fn liftlog_version() -> u32 {
    3
}

fn main() {
    println!("{}", abs(-5)); // a `safe` item: no unsafe block
    let name = c"squat";
    // SAFETY: `name` is a valid, NUL-terminated C string literal.
    let len = unsafe { strlen(name.as_ptr()) };
    println!("{len} {}", liftlog_version());
}
```

Week 6 covers FFI properly. For now, recognise the syntax.

## `unsafe` under this week's types

You used `unsafe` code all week without writing any:

- `Vec<T>` manages a raw buffer and its length by hand.
- `Rc<T>` keeps counts next to the value and frees it with raw pointer code.
- `Cell`, `RefCell`, `Mutex`, and `OnceCell` all wrap `UnsafeCell<T>`, the
  only legal way to mutate through a `&`.

Each of these is a small, heavily reviewed, sound abstraction. That is the
model: `unsafe` code is concentrated in a few places, with documented
invariants, behind safe APIs.

> **Idiom:** application code rarely needs `unsafe`. Put
> `#![forbid(unsafe_code)]` at the top of each capstone crate. If you ever
> think you need `unsafe`, first look for a safe standard-library API or an
> approved crate that already wraps it.

## Further reading

- [The Book, ch. 20.1: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/) — read "Meet Safe and Unsafe" now; the rest in week 6.
- [The Reference: Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)

## Key points

- `unsafe` unlocks five operations. It does not disable the borrow checker or type checker.
- In an `unsafe` block you promise that Rust's rules still hold. If they do not, the behaviour is undefined.
- Write safe APIs around `unsafe` code. They must be sound for every possible safe caller.
- Document every `unsafe` block with `// SAFETY:` and every `unsafe fn` with `# Safety`.
- Edition 2024: `unsafe fn` bodies need explicit `unsafe {}` blocks (warn-by-default lint), references to `static mut` are denied by default, `extern` blocks are `unsafe extern`, and `no_mangle` is `#[unsafe(no_mangle)]`.
- Forbid `unsafe` in application crates. Week 6 goes deeper.
