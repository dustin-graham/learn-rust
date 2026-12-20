# Lesson 05 — `UnsafeCell`, `MaybeUninit`, `Send`/`Sync`, and Miri

## What you will learn

- Why `UnsafeCell` is the only legal way to mutate through a shared reference.
- How `Cell`, `RefCell`, `Mutex`, and atomics build on it.
- How to handle uninitialized memory with `MaybeUninit`.
- When it is sound to write `unsafe impl Send` or `Sync`.
- How to run Miri and read its reports.

## `UnsafeCell`: the root of interior mutability

The compiler assumes the data behind a `&T` does not change while the reference is live. It uses that to cache values in registers and reorder reads. Writing through a `&T` breaks that assumption, so it is UB — even with raw pointer casts.

```rust,compile_fail
fn bump(counter: &u32) {
    let p = counter as *const u32 as *mut u32;
    unsafe { *p += 1 } // UB: mutation through a shared reference
}
```

The compiler rejects this obvious form with a deny-by-default lint:

```text
error: assigning to `&T` is undefined behavior, consider using an `UnsafeCell`
```

The lint (`invalid_reference_casting`) only catches simple cases. Hide the cast behind a function call and the code compiles. It is still UB.

`UnsafeCell<T>` is the one exception. It tells the compiler "the contents may change behind a shared reference". `UnsafeCell::get(&self) -> *mut T` gives you a raw pointer you may write through, as long as you prevent data races and overlapping references yourself.

Every interior mutability type in std is a safe wrapper over `UnsafeCell`:

| Type | How it stays sound |
|---|---|
| `Cell<T>` | Never hands out `&T` to the inside. Only copies or moves values in and out. `!Sync`. |
| `RefCell<T>` | Tracks borrows at run time; panics on conflict. `!Sync`. |
| `Mutex<T>` / `RwLock<T>` | Uses OS or atomic locking so only one writer exists. `Sync`. |
| `AtomicU64` etc. | Hardware atomic instructions. `Sync`. |
| `OnceLock<T>` | Writes once, then only hands out `&T`. |

Exercise U3 builds `MyCell<T>`. The whole trick is in the method signatures:

```rust
use std::cell::UnsafeCell;

pub struct MyCell<T> {
    value: UnsafeCell<T>,
}

impl<T: Copy> MyCell<T> {
    pub fn get(&self) -> T {
        // SAFETY: `MyCell` is `!Sync` (because `UnsafeCell` is), so no other
        // thread can access it. We never hand out a reference to the inside,
        // so no `&T` or `&mut T` to the value is live during this read.
        unsafe { *self.value.get() }
    }
}
```

If `MyCell` had a method `fn get_ref(&self) -> &T`, a caller could hold that `&T` while calling `set`. That would be a shared reference to data being mutated: UB. The API shape *is* the safety argument.

## `MaybeUninit<T>`: memory that is not a `T` yet

Uninitialized memory is not "a `T` with random bits". Reading it as a `T` is UB. `MaybeUninit<T>` is a wrapper that may or may not hold a valid `T`. The compiler makes no assumptions about its contents.

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut slots: Box<[MaybeUninit<String>]> = Box::new_uninit_slice(2);
    slots[0].write(String::from("squat"));

    // SAFETY: slot 0 was initialized on the line above.
    let first: String = unsafe { slots[0].assume_init_read() };
    assert_eq!(first, "squat");

    // Slot 0 is now logically uninitialized again: we moved its String out.
    // Slot 1 was never written. Dropping `slots` drops no Strings: correct.
}
```

Rules:

- `write` initializes a slot without dropping old contents.
- `assume_init_read` copies the value out bitwise. You now own it. **Do not read it again** or both copies get dropped.
- `assume_init_ref` borrows the value. `assume_init_drop` drops it in place.
- Dropping a `MaybeUninit<T>` never drops the `T`. You must track which slots are live.

That bookkeeping is exactly what the ring buffer exercise (R1–R5) asks for. Its invariant: logical positions `0..len` (physical `(head + i) % capacity`) are initialized; everything else is not.

> **Pitfall:** `std::mem::uninitialized::<T>()` is deprecated and UB for almost every `T`, even `u32`: an integer must be initialized. `std::mem::zeroed::<T>()` is UB when all-zero bits are not a valid `T`, for example `&T`, `Box<T>`, `NonZeroU32`, or a `fn` pointer. It is fine for integers, `bool`, and `Option<&T>`. Use `MaybeUninit` instead.

## `Send` and `Sync` for your own types

The compiler implements `Send` and `Sync` automatically when all fields are `Send`/`Sync`. Raw pointers are neither, as a safe default: the compiler cannot know who owns the pointee.

When your type uses a raw pointer to *own* data (like `Vec`), you restore the right impls yourself:

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct MiniVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
    _owns: PhantomData<T>,
}

// SAFETY: `MiniVec<T>` owns its elements exclusively, like `Vec<T>`.
// Moving it to another thread moves the `T`s, which is fine if `T: Send`.
unsafe impl<T: Send> Send for MiniVec<T> {}

// SAFETY: `&MiniVec<T>` only gives out `&T` (via `as_slice`).
// Sharing that across threads is fine if `T: Sync`.
unsafe impl<T: Sync> Sync for MiniVec<T> {}
```

The bounds matter. `unsafe impl<T> Send for MiniVec<T>` without `T: Send` would let you move an `Rc` to another thread inside a `MiniVec`. That is a data race on the reference count.

`PhantomData<T>` documents that the struct logically owns `T`s. It affects variance, auto traits, and drop checking. Here `NonNull<T>` is already covariant, and a type with its own `Drop` impl is already assumed to drop `T`s. So in stable Rust the marker mostly states intent. `std`'s `Vec` needs it for drop checking because it uses the unstable `#[may_dangle]` attribute. The Rustonomicon's "PhantomData" and "Drop Check" chapters explain the details.

## Miri: an interpreter that detects UB

Tests prove behaviour on the inputs you tried. They cannot prove absence of UB, because UB often "works". **Miri** runs your tests in an interpreter for Rust's mid-level IR and checks every operation against the language rules. It detects:

- Out-of-bounds and use-after-free accesses.
- Reads of uninitialized memory.
- Invalid values (a `bool` of 2, a null reference).
- Aliasing violations under the Stacked Borrows or Tree Borrows model.
- Memory leaks (at the end of the test).
- Some data races.

Miri needs the nightly toolchain. That is a tool, not a language feature: your code stays on stable.

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri setup
cargo +nightly miri test -p week06 ring_buffer
```

Miri is roughly 100–1000× slower than native code. Run it on the modules with `unsafe` and keep their tests small.

A typical report:

```text
error: Undefined Behavior: using uninitialized data, but this operation requires initialized memory
  --> src/ring_buffer.rs:71:22
   |
71 |         let v = unsafe { self.buf[idx].assume_init_read() };
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ using uninitialized data
```

Read the bottom-most frame in *your* code first. Then ask: which invariant did I break before this line ran?

Useful flags (set in `MIRIFLAGS`):

- `-Zmiri-tree-borrows` uses the newer, more permissive aliasing model. Stacked Borrows is the default; code that passes both is safest.
- `-Zmiri-strict-provenance` rejects integer-to-pointer casts.

> **Pitfall:** Miri checks only the code paths your tests execute. It cannot run FFI calls into C libraries or most I/O. Write unit tests that drive every unsafe path, including wrap-around, full, empty, and drop.

## A workflow for writing unsafe code

1. Write the invariants as a comment at the top of the module.
2. Write the safe public API first, with `todo!()` bodies. Check that no signature can leak a reference that breaks an invariant.
3. Write tests, including `Drop` counters and zero-sized types.
4. Implement. Comment every `unsafe` block against the invariants.
5. Run the tests natively, then under Miri.
6. Ask a reviewer to try to break it with safe code.

## Exercises

- U3 `MyCell<T>`.
- R1–R5 `RingBuffer<T>` over `Box<[MaybeUninit<T>]>`, run under Miri.
- Stretch: V1–V4 `MiniVec<T>`, including the `Send`/`Sync` SAFETY comments.

Further reading: [`UnsafeCell` docs](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html), [`MaybeUninit` docs](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html), [Miri](https://github.com/rust-lang/miri), Rustonomicon chapters [Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html) and [Implementing Vec](https://doc.rust-lang.org/nomicon/vec/vec.html).

## Key points

- Mutation through `&T` is UB unless the data is inside an `UnsafeCell`.
- `Cell`, `RefCell`, `Mutex`, and atomics are safe APIs over `UnsafeCell`. Their method signatures are the safety argument.
- Use `MaybeUninit` for memory that is not yet a valid `T`, and track which slots are live.
- `unsafe impl Send/Sync` needs the right bounds on `T` and a SAFETY comment.
- Miri finds UB that tests miss. Run it on every module that contains `unsafe`.
