# Lesson 06 — FFI overview: calling C and being called from C

## What you will learn

- How Rust declares and calls foreign functions with `extern "C"`.
- How to pass strings, slices, and structs across the boundary safely.
- How to expose a Rust function to C, and why panics must not cross the boundary.
- Which tools generate bindings (`bindgen`, `cbindgen`) and wrap them (`-sys` crates).
- How to put a safe Rust API over a C library.

This lesson is an overview. You will not write FFI in the capstone. You need to recognise the patterns, review FFI code, and discuss the risks in an interview.

## The C ABI is the lingua franca

Every mainstream language can call C functions. C has a stable **ABI** (application binary interface): how arguments go into registers, how structs are laid out, who cleans up the stack. Rust's own ABI is unstable on purpose, so Rust talks to other languages through the C ABI.

> **Coming from Kotlin/Java:** This is JNI without the JVM in the middle. **Coming from Swift:** Swift imports C headers automatically through Clang. Rust needs a binding step, done by hand or with `bindgen`.

## Calling C from Rust

Declare the foreign functions in an `unsafe extern "C"` block. Edition 2024 requires the `unsafe` keyword on the block: you assert the signatures are correct.

```rust
use std::ffi::{c_char, c_int, CStr, CString};

unsafe extern "C" {
    // From the C standard library.
    fn strlen(s: *const c_char) -> usize;
    safe fn abs(x: c_int) -> c_int;
}

fn main() {
    let name = CString::new("deadlift").expect("no interior NUL bytes");
    // SAFETY: `name` is a valid NUL-terminated string that lives for the call.
    let len = unsafe { strlen(name.as_ptr()) };
    assert_eq!(len, 8);

    // Declared `safe fn`: any `c_int` is a valid argument, so no unsafe block.
    assert_eq!(abs(-5), 5);

    let borrowed: &CStr = name.as_c_str();
    assert_eq!(borrowed.to_str(), Ok("deadlift"));
}
```

Items inside the block are `unsafe` to call by default. You may mark one `safe fn` when every possible argument is fine.

Key types:

| Rust | C | Notes |
|---|---|---|
| `c_int`, `c_long`, `c_char` | `int`, `long`, `char` | Sizes vary by platform. Never assume `c_long` is 64 bits. |
| `*const T`, `*mut T` | `const T*`, `T*` | No lifetime. You document who owns it. |
| `CString` | owned `char*` | Rust-allocated, NUL-terminated, no interior NULs. |
| `&CStr` | borrowed `const char*` | Wraps a pointer you received. |
| `Option<extern "C" fn(...)>` | nullable function pointer | Uses the null niche. |
| `#[repr(C)] struct` | `struct` | Required for any struct crossing the boundary. |

> **Pitfall:** `CString::new(s).unwrap().as_ptr()` in one expression is a dangling pointer. The `CString` is a temporary and is dropped at the end of the statement. Bind it to a variable first, as above. Clippy has a lint for this (`temporary_cstring_as_ptr`).

## Ownership across the boundary

The hardest FFI bugs are ownership bugs. For every pointer, answer three questions:

1. **Who allocated it?** Memory must be freed by the same allocator. Never `free()` a Rust `Box`, never drop a C `malloc` pointer as a `Box`.
2. **How long is it valid?** Until the call returns? Until a matching `destroy` call?
3. **Can it be null?** Use `Option<NonNull<T>>` or check explicitly.

The standard pattern for an opaque C handle:

```rust
use std::ptr::NonNull;

#[repr(C)]
pub struct RawDb {
    _private: [u8; 0], // opaque: Rust never looks inside
}

unsafe extern "C" {
    fn db_open(path: *const std::ffi::c_char) -> *mut RawDb;
    fn db_close(db: *mut RawDb);
}

/// Safe owner of a C database handle.
pub struct Db {
    raw: NonNull<RawDb>,
}

impl Drop for Db {
    fn drop(&mut self) {
        // SAFETY: `raw` came from `db_open` and is closed exactly once, here.
        unsafe { db_close(self.raw.as_ptr()) }
    }
}
```

The safe wrapper turns the C rule "call `db_close` exactly once" into RAII. Rust's ownership now enforces a C contract. This is the main reason to wrap a C library rather than call it directly from business code.

## Calling Rust from C

Export a function with a stable symbol name and the C ABI:

```rust
/// Estimated one-rep max in kilograms (Epley), callable from C.
/// Takes the load in grams, like Liftlog's events.
#[unsafe(no_mangle)]
pub extern "C" fn liftlog_epley_1rm_kg(load_grams: u32, reps: u32) -> f64 {
    let kg = f64::from(load_grams) / 1000.0;
    match reps {
        0 => 0.0,
        1 => kg,
        _ => kg * (1.0 + f64::from(reps) / 30.0),
    }
}
```

`#[unsafe(no_mangle)]` keeps the symbol name. In edition 2024 it is an unsafe attribute, because two exported functions with the same name cause UB at link time. Build the crate as a `cdylib` or `staticlib` (`[lib] crate-type = ["cdylib"]`). `cbindgen` can generate the C header.

### Panics must not unwind into C

C code cannot handle a Rust panic unwinding through its stack frames. Since Rust 1.81, a panic that tries to leave an `extern "C"` function aborts the whole process. That is safe but brutal: one bad input kills the host program. Catch panics at the boundary and turn them into error codes:

```rust
use std::panic;

#[unsafe(no_mangle)]
pub extern "C" fn liftlog_parse_reps(input: u32) -> i32 {
    let result = panic::catch_unwind(|| {
        if input > 1_000 {
            panic!("absurd rep count");
        }
        input as i32
    });
    result.unwrap_or(-1)
}
```

The `"C-unwind"` ABI exists for the rare case where unwinding across the boundary is intended, for example with C++ exceptions.

## Binding generators and `-sys` crates

Writing declarations by hand is error-prone. The ecosystem convention:

- A **`foo-sys` crate** contains the raw `extern` declarations, usually generated by **`bindgen`** from the C headers in a `build.rs`. It also links the library (`cargo:rustc-link-lib=foo`). It contains no safe API.
- A **`foo` crate** depends on `foo-sys` and provides the safe, idiomatic API: RAII types, `Result` errors, `&str` instead of `*const c_char`.

The reverse direction uses **`cbindgen`** to generate a C header from your Rust code. For C++, look at `cxx`, which generates safe bindings on both sides.

## FFI safety checklist (for code review)

- Every struct crossing the boundary is `#[repr(C)]` (or `repr(transparent)`).
- Every string is NUL-terminated and its lifetime outlives the call.
- Allocation and deallocation happen on the same side.
- Null pointers are handled.
- Panics are caught at every exported function.
- Thread-safety of the C library matches the `Send`/`Sync` impls on the wrapper.
- Callbacks from C into Rust are `extern "C" fn` and also catch panics.

Further reading: [Rustonomicon — FFI](https://doc.rust-lang.org/nomicon/ffi.html), [`std::ffi`](https://doc.rust-lang.org/std/ffi/index.html), [bindgen user guide](https://rust-lang.github.io/rust-bindgen/), [cbindgen](https://github.com/mozilla/cbindgen).

## Key points

- Rust talks to other languages through the C ABI and `#[repr(C)]` types.
- `unsafe extern "C"` blocks declare foreign functions; you vouch for the signatures.
- For every pointer, know who allocates, who frees, how long it lives, and whether it is null.
- Wrap C handles in RAII types so Rust ownership enforces C's rules.
- Never let a panic cross into C. Catch it and return an error code.
- Use `-sys` crates with `bindgen` for raw bindings and a separate crate for the safe API.
