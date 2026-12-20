# Lesson 1 — Stack, heap, sizes, and `Sized`

**What you will learn**

- Where Rust values live: the stack, the heap, and static memory.
- How to measure a type with `size_of`, `size_of_val`, and `align_of`.
- Why padding, field reordering, and "niches" change a type's size.
- What dynamically sized types (DSTs) are, and why `str`, `[T]`, and `dyn Trait` always sit behind a pointer.
- What fat pointers carry, and what the `Sized` and `?Sized` bounds mean.

## The model in one paragraph

Every Rust value has a fixed home. A local variable lives in the current
function's **stack frame**. The frame is created on call and freed on return.
That costs almost nothing. The **heap** holds data whose size is only known at
run time, or that must outlive the frame. A type such as `Vec<T>`, `String`,
or `Box<T>` is a small value on the stack that *owns* a heap buffer. When the
owner goes out of scope, it frees the buffer. There is no garbage collector.

```rust
fn main() {
    let n: u64 = 7; // 8 bytes, in this stack frame
    let name = String::from("Back Squat"); // 24 bytes on the stack + 10 bytes on the heap
    let sets = vec![5u8, 5, 5]; // 24 bytes on the stack + 3 bytes on the heap
    let label: &'static str = "PR"; // 16-byte pointer to bytes in the binary
    println!("{n} {name} {sets:?} {label}");
} // `sets`, then `name`, are dropped here; their heap buffers are freed
```

> **Coming from Java/Kotlin:** every object is on the heap, reached through a
> reference, and carries a 12–16 byte header. Rust has no object header. A
> `struct` is just its fields, stored inline wherever you put it: on the
> stack, inside another struct, or inside a `Vec`'s buffer.
>
> **Coming from Swift:** Rust structs behave like Swift structs (value types).
> There is no Rust equivalent of a `class` reference by default. You opt into
> shared, counted ownership with `Rc` or `Arc` (lesson 2).

## Measuring types

`std::mem::size_of::<T>()` returns the size of `T` in bytes. `align_of`
returns the alignment: the address of a `T` must be a multiple of it.

```rust
use std::mem::{align_of, size_of};

#[allow(dead_code)] // the fields exist only to show layout
struct Set {
    reps: u8,
    weight_kg: f32,
    rpe: u8,
}

#[allow(dead_code)]
#[repr(C)]
struct SetC {
    reps: u8,
    weight_kg: f32,
    rpe: u8,
}

fn main() {
    println!("u8: {}  f32: {}", size_of::<u8>(), size_of::<f32>());
    println!("Set (Rust layout): {}", size_of::<Set>()); // 8
    println!("SetC (C layout):   {}", size_of::<SetC>()); // 12
    println!("align of Set:      {}", align_of::<Set>()); // 4
    println!("String: {}", size_of::<String>()); // 24, no matter the text
}
```

**Why.** `f32` needs 4-byte alignment. With C layout the fields keep their
order: `u8`, 3 bytes of padding, `f32`, `u8`, then 3 bytes of tail padding so
that arrays of `SetC` stay aligned: 12 bytes. The default Rust layout may
reorder fields. It puts the `f32` first and packs both `u8`s after it: 8 bytes.
The exact Rust layout is unspecified. 8 is what today's compiler picks, not a
promise. Use `#[repr(C)]` only when you need a stable layout, for example for FFI.

> **Pitfall:** `size_of::<Vec<T>>()` is always 24 on a 64-bit target. It
> measures the handle (pointer, capacity, length), not the elements. For heap
> usage, count `capacity() * size_of::<T>()` yourself.

## Niches: why `Option<Box<T>>` is free

An `Option<T>` needs somewhere to record "is this `None`?". If `T` has a bit
pattern that is never valid, the compiler stores `None` there. That unused
pattern is called a **niche**. References and `Box` are never null, so null
encodes `None`.

```rust
use std::mem::size_of;
use std::num::NonZeroU32;

fn main() {
    assert_eq!(size_of::<&u64>(), 8);
    assert_eq!(size_of::<Option<&u64>>(), 8); // null pointer = None
    assert_eq!(size_of::<Option<Box<u64>>>(), 8);
    assert_eq!(size_of::<u32>(), 4);
    assert_eq!(size_of::<Option<u32>>(), 8); // no niche: needs a tag + padding
    assert_eq!(size_of::<Option<NonZeroU32>>(), 4); // 0 is the niche
    assert_eq!(size_of::<Option<bool>>(), 1); // bool uses only 0 and 1
    println!("all niche checks passed");
}
```

> **Idiom:** if an ID can never be zero, store it as `NonZeroU64`. You get a
> free `Option` and a type that documents the rule.

## Zero-sized types

A type with nothing to store has size 0: `()`, a unit struct such as
`struct Marker;`, an empty array, and `PhantomData<T>`. They cost nothing at
run time. Typestate markers (week 2) are zero-sized, so the compiler checks
your state machine for free. A `Vec<()>` never allocates; it only counts.

## Dynamically sized types

Some types have no size known at compile time:

| Type | What it is | Size is known... |
|---|---|---|
| `str` | UTF-8 bytes | only at run time |
| `[T]` | a run of `T`s | only at run time |
| `dyn Trait` | some type that implements `Trait` | only at run time |

You cannot hold a DST by value. A local variable needs a fixed slot in the
stack frame. So a DST always sits behind a pointer: `&str`, `Box<[T]>`,
`Rc<str>`, `&dyn Display`, `Box<dyn Error>`.

```rust,compile_fail
fn main() {
    let text: str = *"hello";
    println!("{}", &text);
}
```

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
```

## Fat pointers

A pointer to a DST needs extra data, so it is twice as wide. We call it a
**fat pointer** (or wide pointer).

- `&[T]` and `&str` carry **(address, length)**.
- `&dyn Trait` carries **(address, vtable pointer)**. The vtable is a static
  table with the type's size, alignment, drop function, and one entry per
  trait method.

```rust
use std::fmt::Display;
use std::mem::{size_of, size_of_val};

fn main() {
    let word = "deadlift";
    let weights = [60u16, 80, 100];
    let shown: &dyn Display = &42u8;

    println!("&u8:          {}", size_of::<&u8>()); // 8
    println!("&str:         {}", size_of::<&str>()); // 16 = pointer + length
    println!("&[u16]:       {}", size_of::<&[u16]>()); // 16
    println!("&dyn Display: {}", size_of::<&dyn Display>()); // 16 = pointer + vtable
    println!("Box<dyn Display>: {}", size_of::<Box<dyn Display>>()); // 16

    // size_of_val reads the size from the value, so it works on DSTs.
    println!("bytes in word:    {}", size_of_val(word)); // 8
    println!("bytes in slice:   {}", size_of_val(&weights[..])); // 6
    println!("bytes behind dyn: {}", size_of_val(shown)); // 1
}
```

## `Sized` and `?Sized`

`Sized` is a marker trait. The compiler implements it for every type with a
known size. Every generic parameter has an **implicit `T: Sized` bound**:

```rust
fn show<T: std::fmt::Debug>(value: &T) { // really: T: Debug + Sized
    println!("{value:?}");
}

fn main() {
    show(&5);
}
```

That default is usually right, because most code moves `T` by value. But it
rejects DSTs even when you only take `&T`:

```rust,compile_fail
fn show<T: std::fmt::Debug>(value: &T) {
    println!("{value:?}");
}

fn main() {
    show("a str slice"); // T would be `str`
}
```

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
  = help: the trait `Sized` is not implemented for `str`
note: required by an implicit `Sized` bound in `show`
help: consider relaxing the implicit `Sized` restriction
  |
1 | fn show<T: std::fmt::Debug + ?Sized>(value: &T) {
  |                            ++++++++
```

`?Sized` means "may or may not be sized". It removes the default bound.
It is the only `?` bound in stable Rust.

```rust
use std::fmt::Debug;

fn show<T: Debug + ?Sized>(value: &T) {
    println!("{value:?} ({} bytes)", std::mem::size_of_val(value));
}

fn main() {
    show(&5u32);
    show("a str slice");
    show(&[1, 2, 3][..]);
    let d: &dyn Debug = &'x';
    show(d);
}
```

With `T: ?Sized` you may only use `T` behind a pointer. The standard library
does this everywhere: `impl<T: ?Sized> Deref for Box<T>`, `Rc<T: ?Sized>`,
`AsRef<T: ?Sized>`. That is why `Box<dyn Error>` and `Rc<str>` exist.

> **Idiom:** when you write a blanket impl such as `impl<T: MyTrait + ?Sized>
> MyTrait for &T`, add `?Sized`. Without it, `&dyn MyTrait` does not get the
> impl. Exercise 3.22 practises this.

Traits are the opposite: inside `trait Foo { }`, `Self` is `?Sized` by
default, so `dyn Foo` can exist. Add `where Self: Sized` to a method to keep
it off the trait object.

## Stack size is limited

A thread stack is small: 8 MiB for the main thread on most Linux systems,
2 MiB for spawned threads. Big arrays and deep recursion overflow it.

```rust
fn main() {
    // let big = [0u8; 16 * 1024 * 1024]; // likely "thread 'main' has overflowed its stack"
    let big = vec![0u8; 16 * 1024 * 1024]; // the buffer is on the heap
    println!("{} bytes", big.len());
}
```

> **Pitfall:** recursive algorithms on deep inputs (a DFS on a 1-million-node
> path, dropping a 1-million-node linked list) overflow the stack. Use an
> explicit `Vec` as a stack. Exercises 3.3 and 3.25 make you do this.

## Further reading

- [The Rustonomicon: Data Layout](https://doc.rust-lang.org/nomicon/data.html)
- [The Rust Reference: Type layout](https://doc.rust-lang.org/reference/type-layout.html)
- [std::mem](https://doc.rust-lang.org/std/mem/index.html)

## Key points

- Values live inline where you declare them. Owning types such as `Vec`, `String`, and `Box` add a heap buffer.
- Padding and alignment shape sizes. Rust may reorder fields; `#[repr(C)]` stops that.
- Niches make `Option<&T>`, `Option<Box<T>>`, and `Option<NonZero*>` cost nothing extra.
- `str`, `[T]`, and `dyn Trait` are unsized. They live behind fat pointers that carry a length or a vtable.
- Generic parameters are `Sized` by default. Write `T: ?Sized` when you only use `T` behind a pointer.
- The stack is small. Put big or unbounded data on the heap and turn deep recursion into loops.
