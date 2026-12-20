# Lesson 07 — Declarative macros with `macro_rules!`

## What you will learn

- When a macro is the right tool and when a function or generic is better.
- How `macro_rules!` matches token trees with fragment specifiers.
- How repetition (`$(...)*`, `$(...),+`) works, including nested repetition.
- How hygiene, `$crate`, and `#[macro_export]` affect macros used from other crates.
- How to debug a macro that does not expand the way you expect.

## Why macros exist

A function works on values. A generic works on types. A macro works on **syntax**. Reach for a macro when you need one of these:

- A variable number of arguments (`println!`, `vec!`).
- New items generated from a short description (one `impl` per type, one enum plus its lookup table).
- Code that must see the caller's tokens, such as an expression's source text (`assert!` prints the failed condition).
- An early `return` from the caller's function (`ensure!`, `?`-like control flow).

If a function or a generic can do the job, use it. Macros are harder to read, harder to debug, and give worse error messages.

> **Coming from Kotlin/Java:** There is no direct equivalent. Annotation processors and KSP generate code from declarations; that resembles procedural macros (lesson 08). **Coming from Swift:** Swift 5.9 macros are close to Rust's procedural macros. `macro_rules!` is a simpler, pattern-based system with no separate compile step.

## Anatomy of a macro

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    assert_eq!(square!(7), 49);
}
```

A macro is a list of **rules**: `(matcher) => { transcriber };`. The compiler tries each rule top to bottom. The first matcher that fits wins. The transcriber's tokens replace the macro call.

`$x:expr` is a **metavariable** with a **fragment specifier**. It matches one Rust expression. The common specifiers:

| Specifier | Matches | Example |
|---|---|---|
| `expr` | an expression | `a + b`, `f(x)` |
| `ident` | an identifier | `SetLogged`, `reps` |
| `ty` | a type | `Vec<u8>`, `&'a str` |
| `pat` | a pattern | `Some(x)`, `1..=5` |
| `tt` | one token tree (a token, or a `()`/`[]`/`{}` group) | anything |
| `literal` | a literal | `42`, `"kg"` |
| `vis` | a visibility, possibly empty | `pub`, `pub(crate)` |
| `meta` | the inside of an attribute | `derive(Debug)` |
| `lifetime`, `block`, `item`, `path`, `stmt` | as named | |

### A bug in `square!`

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn next(counter: &mut i32) -> i32 {
    *counter += 1;
    *counter
}

fn main() {
    let mut c = 0;
    let v = square!(next(&mut c));
    assert_eq!(v, 2); // 1 * 2, not 1 * 1!
}
```

The macro pastes the expression twice, so `next` runs twice. Bind it once:

```rust
macro_rules! square {
    ($x:expr) => {{
        let x = $x;
        x * x
    }};
}
```

The double braces make the expansion a block expression. This is the most common macro bug. Exercise M1 tests for it.

Note that `expr` fragments keep their grouping. `square!(1 + 2)` expands to `(1 + 2) * (1 + 2)`, not `1 + 2 * 1 + 2`. Unlike C macros, Rust macros work on parsed trees, not text.

## Repetition

`$( ... ) sep rep` repeats a pattern. `rep` is `*` (zero or more), `+` (one or more), or `?` (zero or one). `sep` is an optional separator token.

```rust
macro_rules! sum {
    ($($x:expr),* $(,)?) => {
        0 $(+ $x)*
    };
}

fn main() {
    assert_eq!(sum!(), 0);
    assert_eq!(sum!(1, 2, 3,), 6);
}
```

- `$($x:expr),*` matches comma-separated expressions.
- `$(,)?` accepts an optional trailing comma. Always add it; users expect it.
- In the transcriber, `$(+ $x)*` repeats once per captured `$x`.

Metavariables captured together repeat together:

```rust
use std::collections::HashMap;

macro_rules! map {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

fn main() {
    let loads = map! { "squat" => 140, "bench" => 100 };
    assert_eq!(loads["bench"], 100);
}
```

## Recursion and internal rules

Macros can call themselves. This handles "first element, then the rest" problems:

```rust
macro_rules! min_of {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let a = $x;
        let b = min_of!($($rest),+);
        if a <= b { a } else { b }
    }};
}

fn main() {
    assert_eq!(min_of!(4, 2, 8), 2);
}
```

Order matters: the more specific rule (a single expression) comes first.

A common convention is **internal rules**, marked with a leading `@` token. They are helper rules that callers should not use directly:

```rust
macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

macro_rules! labels {
    (@label $name:ident) => { concat!("lift:", stringify!($name)) };
    ($($name:ident),* $(,)?) => { [$(labels!(@label $name)),*] };
}

const N: usize = count!(a b c);

fn main() {
    assert_eq!(N, 3);
    assert_eq!(labels!(squat, bench), ["lift:squat", "lift:bench"]);
}
```

`count!` peels one token per call and adds 1. The result is a constant expression, so it works in `const`. `labels!` uses an internal `@label` rule as a helper for each element.

> **Pitfall:** Deep recursion hits the `recursion_limit` (128 by default). `count!` above fails on long inputs, and it builds a long `1 + 1 + ...` chain. Exercise M3 asks for a flat version that uses one repetition and no recursion.

## Generating items

Macros can produce whole items: structs, impls, enums. This removes boilerplate that would otherwise drift out of sync.

```rust
macro_rules! event_kinds {
    ($vis:vis enum $name:ident { $($variant:ident),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name { $($variant),* }

        impl $name {
            $vis fn name(self) -> &'static str {
                match self {
                    $( $name::$variant => stringify!($variant), )*
                }
            }
        }
    };
}

event_kinds! {
    pub enum PlanEventKind { PlanDrafted, PlanPublished, PlanArchived }
}

fn main() {
    assert_eq!(PlanEventKind::PlanPublished.name(), "PlanPublished");
}
```

`stringify!` turns tokens into a string literal at compile time. The wire name now cannot drift from the variant name. Exercise M6 extends this with `ALL` and `from_name`.

## Hygiene and `$crate`

Macro hygiene means **local variables** created inside a macro do not clash with the caller's variables. The `let x = $x;` in `square!` cannot shadow a caller's `x`.

Hygiene in `macro_rules!` covers local variables and labels only. Item names, types, and functions are looked up at the call site. If your macro writes `HashMap::new()`, it fails where the caller has not imported `HashMap`. Use absolute paths:

- `::std::collections::HashMap` for std items.
- `::core::option::Option::Some` if you want `no_std` support.
- `$crate::path::to::item` for items in **your** crate. `$crate` expands to the right crate name wherever the macro is used.

## Exporting macros

A `macro_rules!` macro is visible only after its definition, in textual order. To use it from other crates, add `#[macro_export]`. It then lives at the **crate root**: `week06::hashmap!`, not `week06::macros::hashmap!`. Callers import it with `use week06::hashmap;`.

## Debugging macros

- Read the error carefully. "no rules expected the token `,`" means no matcher fits. Check separators and trailing commas.
- Expand the macro. `cargo expand` (a separate cargo plugin: `cargo install cargo-expand`) prints the code after expansion.
- Test one rule at a time. Write a tiny test for each rule before combining them.
- Keep transcribers small. Call a normal generic function from the macro when you can. Errors in functions are much easier to read.

> **Idiom:** Make the macro a thin syntax layer over real functions and types. `vec![a, b]` is roughly `<[_]>::into_vec(Box::new([a, b]))`. The logic lives in normal code.

Further reading: [The Rust Book — Macros](https://doc.rust-lang.org/book/ch20-05-macros.html), [The Little Book of Rust Macros](https://veykril.github.io/tlborm/), [Reference — Macros by example](https://doc.rust-lang.org/reference/macros-by-example.html).

## Key points

- Use a macro only when a function or generic cannot do the job.
- Matchers use fragment specifiers (`expr`, `ident`, `ty`, `tt`, ...) on parsed token trees.
- Bind `expr` arguments once with `let` to avoid double evaluation.
- Use `$(...),* $(,)?` for lists with an optional trailing comma.
- Use absolute paths and `$crate` in exported macros; hygiene covers only local variables.
- Debug with `cargo expand` and small, per-rule tests.
