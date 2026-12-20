# Lesson 01: The Toolchain and Cargo

**What you will learn**

- What `rustup`, `cargo`, `rustc`, `rustfmt`, `clippy`, and `rust-analyzer` each do.
- How to create, build, run, and test a project with Cargo.
- What `Cargo.toml`, `Cargo.lock`, editions, and the `target/` folder are.
- The tight feedback loop Rust developers use every day.

Install the toolchain first: follow [docs/setup.md](../../../docs/setup.md). Then come back here.

## The tools

| Tool | Job | Closest thing you know |
|---|---|---|
| `rustup` | Installs and updates toolchains and components. | SDKMAN, `xcode-select`, FVM |
| `rustc` | The compiler. You rarely call it directly. | `kotlinc`, `swiftc`, `javac` |
| `cargo` | Build tool, package manager, test runner. | Gradle + Maven Central, SwiftPM, `dart pub` |
| `rustfmt` | The one official formatter. | `ktlint --format`, `swift-format`, `dart format` |
| `clippy` | A linter with 700+ lints. Teaches idioms. | Detekt, SwiftLint, Error Prone |
| `rust-analyzer` | The language server for your editor. | IntelliJ's Kotlin plugin, SourceKit-LSP |

Check that they work:

```bash
rustup --version
cargo --version
rustc --version
cargo fmt --version
cargo clippy --version
```

`rustup update` moves you to the newest stable release. Rust ships a new stable version every six weeks. Upgrades are almost always painless because of the stability promise.

> **Coming from Kotlin/Swift/Java:** Rust has one build tool, one formatter, one linter, and one package registry ([crates.io](https://crates.io)). There is no Gradle-vs-Maven debate. Every Rust project you meet builds with `cargo build`.

## Your first project

```bash
cargo new hello
cd hello
```

Cargo creates this layout:

```text
hello/
  Cargo.toml
  src/
    main.rs
```

`src/main.rs` holds the program:

```rust
fn main() {
    println!("Hello, world!");
}
```

`println!` ends with `!` because it is a **macro**, not a function. Macros can take a variable number of arguments and check the format string at compile time. You will write your own in week 6.

Run it:

```bash
cargo run
```

`cargo run` builds the program and then runs it. The first build is slow. Later builds are incremental.

## Binary crates and library crates

A **crate** is the unit of compilation in Rust. It is one tree of modules that `rustc` compiles in one go.

- A **binary crate** has `src/main.rs` and a `main` function. It produces an executable.
- A **library crate** has `src/lib.rs`. Other crates use it. It produces no executable.

```bash
cargo new liftlog-domain --lib
```

This creates `src/lib.rs` with a sample test. The weekly exercises in this course are library crates. So is the capstone's domain crate.

A **package** is what a `Cargo.toml` describes. It can contain one library crate and any number of binary crates. In daily talk, people say "crate" for both.

## Cargo.toml

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
```

- `name` is the package name. Inside Rust code, dashes become underscores: `liftlog-domain` is `liftlog_domain`.
- `edition` selects the language edition. This course uses **2024**. Editions let Rust make small breaking changes to syntax without breaking old code. Crates of different editions link together fine.
- `[dependencies]` lists crates from crates.io. You will add `uuid` and `chrono` in the capstone this week.

Add a dependency from the command line:

```bash
cargo add uuid
```

This edits `Cargo.toml` for you. Version requirements follow semantic versioning. `uuid = "1.10"` means "any 1.x version at or above 1.10".

## Cargo.lock

The first build writes `Cargo.lock`. It records the exact version of every dependency. This makes builds reproducible.

The convention changed in 2023. Commit `Cargo.lock` for every project, binaries and libraries alike. The [Cargo FAQ](https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control) explains the reasoning.

> **Pitfall:** Do not edit `Cargo.lock` by hand. Run `cargo update` to move dependencies to newer compatible versions.

## The daily commands

| Command | What it does | When to use it |
|---|---|---|
| `cargo check` | Type-checks without producing a binary. | Constantly. It is the fastest feedback. |
| `cargo build` | Compiles a debug build into `target/debug/`. | When you need the binary. |
| `cargo run` | Builds and runs the binary. | Trying a program. |
| `cargo test` | Builds and runs all tests, including doc tests. | After every change. |
| `cargo fmt` | Formats all code in place. | Before every commit. |
| `cargo clippy` | Runs the linter. | Before every commit. |
| `cargo doc --open` | Builds HTML docs for your crate and its dependencies. | Reading APIs offline. |
| `cargo build --release` | Optimized build into `target/release/`. | Benchmarks and shipping. |

Debug builds are slow at runtime. They also check integer overflow and panic on it. Release builds are fast and wrap on overflow by default. Never measure performance with a debug build.

Pass arguments to a test filter after the command:

```bash
cargo test parse          # runs tests whose path contains "parse"
cargo test -- --nocapture # shows println! output from passing tests
```

Everything after `--` goes to the test binary, not to Cargo.

## The target folder

Cargo puts all build output in `target/`. It can grow to several gigabytes. Never commit it. `cargo new` creates a `.gitignore` that already excludes it. `cargo clean` deletes it.

## rustfmt

Rust has one style. `rustfmt` enforces it. Teams do not argue about brace placement.

```bash
cargo fmt           # format in place
cargo fmt --check   # fail if anything would change (use in CI)
```

Set your editor to format on save. You will stop thinking about layout within a week.

## Clippy

The compiler checks that your code is valid. Clippy checks that it is *idiomatic*. It catches needless clones, awkward loops, and subtle bugs.

```bash
cargo clippy --all-targets -- -D warnings
```

`--all-targets` includes tests and examples. `-D warnings` turns every warning into an error. This course's CI-style checks use exactly this command.

Here is a typical Clippy catch. The code compiles and runs correctly:

```rust
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for i in 0..values.len() {
        sum += values[i];
    }
    sum
}

fn main() {
    println!("{}", total(&[1, 2, 3]));
}
```

Clippy reports:

```text
warning: the loop variable `i` is only used to index `values`
 --> src/main.rs:3:14
  |
3 |     for i in 0..values.len() {
  |              ^^^^^^^^^^^^^^^
  = help: consider using an iterator: `for <item> in values`
```

The idiomatic form is `values.iter().sum()`, or at least `for v in values`. Read every Clippy message. Each one links to an explanation.

> **Idiom:** Treat Clippy as a free code reviewer. When you disagree with a lint, allow it locally with `#[allow(clippy::lint_name)]` and a comment explaining why. Do not silence it globally.

## rust-analyzer

Set up rust-analyzer in your editor. VS Code needs the rust-analyzer extension. Zed and Neovim support it out of the box. RustRover uses its own engine with similar features. You get:

- Inline types for every `let` binding. Turn these on. They teach you what the compiler infers.
- Go to definition into the standard library source.
- Quick fixes for many compiler errors.
- "Run test" buttons above every `#[test]`.

You write every line by hand in this course. Autocomplete of names is fine. Code generation is not.

## Reading compiler errors

Rust's error messages are among the best of any compiler. Read them top to bottom. Each has a code such as `E0382`. Look up any code with:

```bash
rustc --explain E0382
```

This prints a full explanation with examples. Use it often this week. Ownership errors become easier once you see the same five codes a few times.

## The feedback loop

Your inner loop for this course:

1. Write a few lines.
2. `cargo check` (or let rust-analyzer show errors as you type).
3. Read the error. Fix it. Repeat.
4. `cargo test <module>` for the exercise you are on.
5. `cargo clippy` and `cargo fmt` before you move on.

Fighting the compiler feels slow at first. It replaces a large share of the debugging you would do at runtime in Kotlin or Swift. "If it compiles, it usually works" is a real effect, not a slogan.

Read more: [The Cargo Book](https://doc.rust-lang.org/cargo/), [The Rust Book, chapter 1](https://doc.rust-lang.org/book/ch01-00-getting-started.html), [Clippy lint list](https://rust-lang.github.io/rust-clippy/master/).

## Key points

- `rustup` manages toolchains. `cargo` builds, tests, and manages dependencies. You rarely call `rustc` directly.
- A crate is a unit of compilation: binary (`main.rs`) or library (`lib.rs`).
- `cargo check` is your fastest feedback. Use it constantly.
- Commit `Cargo.lock`. Never commit `target/`.
- `cargo fmt` and `cargo clippy -- -D warnings` are non-negotiable. Treat Clippy as a reviewer.
- `rustc --explain EXXXX` explains any error code.
