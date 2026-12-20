# Lesson 08 — Procedural macros: an overview

## What you will learn

- The three kinds of procedural macros: derive, attribute, and function-like.
- How a derive macro works: tokens in, tokens out, via `syn` and `quote`.
- How to read the macros you already use (`serde`, `thiserror`, `tokio`, `tracing`).
- The costs of procedural macros: compile time, error quality, and debugging.
- How to choose between a declarative macro, a procedural macro, and plain code.

You will not write a procedural macro in this course. You will read them, use them, and discuss the trade-offs in design reviews. The example below is for reading: it needs its own crate plus the `syn` and `quote` crates.

## Procedural macros are compiler plugins

A `macro_rules!` macro matches patterns. A procedural macro is a **Rust function that runs at compile time**. It receives a `TokenStream` and returns a `TokenStream`. Anything you can compute in Rust, it can compute.

There are three kinds:

| Kind | Syntax at the use site | Example |
|---|---|---|
| Derive | `#[derive(Serialize)]` on a struct or enum | `serde`, `thiserror`, `clap::Parser` |
| Attribute | `#[tokio::main]`, `#[instrument]` on an item | `tokio`, `tracing`, `axum::debug_handler` |
| Function-like | `sqlx::query!("SELECT ...")` | `sqlx`, `html!` in web frameworks |

A derive macro can only **add** items next to the type. It cannot change the type. An attribute macro **replaces** the item it is attached to, so it can rewrite a function body. That is how `#[tokio::main]` turns `async fn main` into a normal `main` that builds a runtime.

> **Coming from Java/Kotlin:** Derive macros are like annotation processors (or KSP) that generate companion code. Attribute macros are closer to bytecode weaving or compiler plugins, but they run on syntax, not bytecode. **Coming from Swift:** Swift's attached and freestanding macros map to attribute and function-like macros.

## The shape of a derive macro

A procedural macro must live in its own crate with `proc-macro = true`:

```toml
[package]
name = "liftlog-macros"
edition = "2024"

[lib]
proc-macro = true

[dependencies]
syn = "2"
quote = "1"
proc-macro2 = "1"
```

A derive that implements an `EventName` trait, returning the type's name:

```rust,ignore
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(EventName)]
pub fn derive_event_name(input: TokenStream) -> TokenStream {
    // 1. Parse tokens into a syntax tree.
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // 2. Build the output with quasi-quoting. `#name` splices a variable in.
    let expanded = quote! {
        impl #impl_generics ::liftlog_domain::EventName for #name #ty_generics #where_clause {
            fn event_name(&self) -> &'static str {
                stringify!(#name)
            }
        }
    };

    // 3. Return tokens to the compiler.
    expanded.into()
}
```

(This block is marked `ignore` because it only compiles inside a `proc-macro` crate with `syn` and `quote`.)

The use site:

```rust,ignore
#[derive(EventName)]
struct SetLogged { /* ... */ }
```

Three crates do the heavy lifting:

- **`syn`** parses a `TokenStream` into a typed syntax tree (`DeriveInput`, `ItemFn`, `Expr`, ...).
- **`quote`** builds a `TokenStream` from Rust-like source with `#var` splices and `#(...)*` repetition.
- **`proc-macro2`** is a wrapper around the compiler's token types that also works in unit tests.

### Errors

A good macro reports errors at the right span. `syn::Error::new_spanned(&field, "expected a named field").to_compile_error()` makes the compiler underline the user's field, not the macro call. Bad macros panic, which gives users "proc macro panicked" with no location. When you evaluate a crate, try a misuse and look at the error.

## What the macros you use generate

Read expansions to demystify them. `cargo expand` shows the code after all macros run.

- `#[derive(Serialize)]` writes an `impl Serialize` that calls `serializer.serialize_struct(...)` and `serialize_field` per field. `#[serde(rename_all = "camelCase")]` is an input to that code generator.
- `#[derive(thiserror::Error)]` writes `impl Display` from your `#[error("...")]` strings, `impl Error` with `source()`, and `impl From` for `#[from]` fields.
- `#[tokio::main]` rewrites `async fn main() { body }` into roughly `fn main() { Builder::new_multi_thread().enable_all().build().unwrap().block_on(async { body }) }`.
- `#[tracing::instrument]` wraps the function body in a span and records arguments as fields. That is why it needs arguments to implement `Debug` unless you `skip` them.
- `sqlx::query!` connects to the database (or reads `.sqlx` offline data) **at compile time** to check your SQL and infer column types.

## Costs

Procedural macros are powerful, and they cost real things:

- **Compile time.** `syn` with full features is a large dependency compiled before your code. Every macro invocation runs at build time. In large workspaces, derive-heavy crates dominate incremental build times.
- **Opaque code.** Generated code is invisible in your editor. Bugs in it are hard to step through.
- **Error messages.** Type errors in generated code may point at the derive line, not the field that caused it.
- **Hidden behaviour.** An attribute macro can rewrite a function in surprising ways. Reviewers must know what it does.
- **Supply chain.** A procedural macro runs arbitrary code on your build machine. So does `build.rs`. Audit what you depend on.

## Choosing a tool

1. **Plain code** (functions, generics, traits) whenever it works. It is the easiest to read and debug.
2. **`macro_rules!`** for small syntax conveniences, variadic calls, and repetitive impls within one crate.
3. **A derive macro** when many types need the same trait impl that depends on their fields, and users would otherwise write it by hand. Publish it as a separate crate, re-exported from your main crate.
4. **An attribute macro** rarely, and with clear documentation. It changes code the reader sees.

In Liftlog, a derive for `EventName` or for a `schema_version()` method is a reasonable candidate once you have twenty event types. With fourteen, a `macro_rules!` macro or a hand-written `match` is simpler. Senior engineers are expected to say "not yet" to a macro.

Further reading: [The Rust Reference — Procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html), [`syn` docs](https://docs.rs/syn), [`quote` docs](https://docs.rs/quote), David Tolnay's [proc-macro workshop](https://github.com/dtolnay/proc-macro-workshop).

## Key points

- Procedural macros are Rust functions from `TokenStream` to `TokenStream`, run at compile time.
- Derive macros add items; attribute macros replace the item; function-like macros look like calls.
- `syn` parses, `quote` generates, `proc-macro2` makes it testable.
- Use `cargo expand` to see what `serde`, `thiserror`, `tokio`, and `tracing` generate.
- Costs: compile time, opaque code, weaker errors, build-time code execution.
- Prefer plain code, then `macro_rules!`, then a derive. Use attribute macros sparingly.
