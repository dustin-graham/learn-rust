# Lesson 6 — Modules, crates, workspaces, and features

**What you will learn**

- The difference between a package, a crate, and a module.
- How the module tree maps to files, and how paths (`crate::`, `self::`, `super::`) resolve.
- Every visibility level: private, `pub`, `pub(crate)`, `pub(super)`, `pub(in path)`.
- How to design a public surface with `pub use` re-exports (the facade pattern).
- How Cargo workspaces share a lockfile, a target directory, and dependency versions.
- How Cargo features work, and why they must be additive.

## Package, crate, module

- A **crate** is one compilation unit. It is either a library (`lib.rs` root)
  or a binary (`main.rs` root, or each file in `src/bin/`).
- A **package** is a `Cargo.toml` plus its crates: at most one library and
  any number of binaries.
- A **module** is a namespace *inside* a crate. Modules control naming and
  privacy. They do not affect compilation units.

A package with both `src/lib.rs` and `src/main.rs` has two crates with the
same name. The binary uses the library like any other dependency:
`use liftlog_cli::...`. Many CLIs keep `main.rs` tiny for this reason: the
logic in the library is testable.

> **Coming from Java/Kotlin:** a crate is closer to a Gradle module or a JAR
> than to a package. Rust modules are like Java packages, but you declare
> them explicitly, and privacy is per module, not per file.

## The module tree

You build the tree with `mod` declarations. The compiler does **not** scan
the directory. A file that no `mod` declares is not compiled.

```text
src/
  lib.rs            mod domain; mod store;
  domain.rs         pub mod plan; pub mod session;
  domain/
    plan.rs
    session.rs
  store.rs
```

`mod domain;` in `lib.rs` loads `src/domain.rs` (or the older style
`src/domain/mod.rs`). Inside `domain.rs`, `pub mod plan;` loads
`src/domain/plan.rs`.

> **Idiom:** prefer `domain.rs` + `domain/` over `domain/mod.rs`. Editors
> then show useful file names instead of many tabs called `mod.rs`.

Paths inside a crate:

- `crate::domain::plan::Plan` — absolute from the crate root.
- `self::plan::Plan` — relative to the current module.
- `super::Plan` — the parent module. Common in `#[cfg(test)] mod tests { use super::*; }`.

## Visibility

Everything is **private to its module** by default. Child modules can see
their ancestors' private items. Parents cannot see their children's.

| Marker | Visible to |
|---|---|
| (none) | this module and its descendants |
| `pub(super)` | the parent module (and its descendants) |
| `pub(in crate::domain)` | that module and its descendants (the path must be an ancestor) |
| `pub(crate)` | the whole crate, but not other crates |
| `pub` | everyone who can reach the path |

Struct fields are private by default even in a `pub struct`. Enum variants
and their fields are public if the enum is public.

The example uses inline modules (`mod name { ... }`) so it fits in one file.
File modules behave the same way.

```rust
mod domain {
    pub mod plan {
        #[derive(Debug)]
        pub struct Plan {
            pub name: String,
            pub(crate) revision: u64, // any module in this crate may read it
            exercises: Vec<String>,   // private: only this module
        }

        impl Plan {
            pub fn draft(name: &str) -> Self {
                Plan { name: name.into(), revision: 0, exercises: Vec::new() }
            }
            pub fn add(&mut self, exercise: &str) {
                validate(exercise);
                self.exercises.push(exercise.into());
            }
            pub fn len(&self) -> usize {
                self.exercises.len()
            }
            pub fn is_empty(&self) -> bool {
                self.exercises.is_empty()
            }
        }

        fn validate(exercise: &str) {
            assert!(!exercise.is_empty(), "exercise name must not be empty");
        }

        pub(super) fn helper_for_domain() -> &'static str {
            "only `domain` can call me"
        }
    }

    pub fn describe() -> &'static str {
        plan::helper_for_domain() // allowed: we are the parent
    }
}

// Facade: re-export so callers write `crate::Plan`, not the full path.
pub use domain::plan::Plan;

fn main() {
    let mut p = Plan::draft("Upper A");
    p.add("Bench Press");
    println!("{} has {} exercises, rev {}", p.name, p.len(), p.revision);
    println!("{}", domain::describe());
}
```

Calling a private item from outside fails at compile time:

```rust,compile_fail
mod domain {
    fn validate(name: &str) -> bool {
        !name.is_empty()
    }
}

fn main() {
    println!("{}", domain::validate("Squat"));
}
```

```text
error[E0603]: function `validate` is private
```

> **Pitfall:** `pub` on an item inside a private module does not make it
> reachable. Visibility is the *intersection* along the path. Use `pub use`
> to expose it, or `pub(crate)` to say what you mean.

## Designing the public surface

Your internal module layout is an implementation detail. Your public paths
are an API. Keep them separate:

1. Keep most modules private: `mod store;`, not `pub mod store;`.
2. Re-export the types users need at the crate root: `pub use store::MemoryEventStore;`.
3. Use `pub(crate)` for helpers shared across modules inside the crate.

Now you can move code between files without a breaking change. The standard
library does this: `std::collections::HashMap` is defined in a private module
and re-exported.

> **Idiom:** a `prelude` module (`pub mod prelude { pub use crate::{...}; }`)
> is useful for crates with many traits users must import. Do not create one
> for a small crate.

## Workspaces

A **workspace** is a set of packages built together. They share one
`Cargo.lock` (one version of each dependency) and one `target/` directory
(each dependency compiles once). The capstone uses one:

```toml
# capstone/Cargo.toml (workspace root; no [package] section)
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
edition = "2024"
version = "0.1.0"
license = "MIT"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
clap = { version = "4", features = ["derive"] }
liftlog-domain = { path = "crates/liftlog-domain" }
liftlog-store = { path = "crates/liftlog-store" }
```

A member inherits from the root:

```toml
# capstone/crates/liftlog-app/Cargo.toml
[package]
name = "liftlog-app"
edition.workspace = true
version.workspace = true
license.workspace = true

[dependencies]
liftlog-domain.workspace = true
liftlog-store.workspace = true
serde_json.workspace = true
thiserror.workspace = true
```

Useful commands from the workspace root:

```text
cargo build                       # every member
cargo test -p liftlog-store       # one package
cargo run -p liftlog-cli -- --help
cargo tree -p liftlog-cli         # dependency tree
```

`resolver = "3"` is the default for edition 2024 packages. It resolves
features like resolver 2 and adds MSRV-aware version selection. In a virtual
workspace (no root `[package]`), there is no edition to infer it from, so set
it explicitly. Without it, Cargo falls back to resolver 1 and warns.

## Features

A **feature** is a named compile-time switch. Features can turn on optional
dependencies and `#[cfg]` code.

```toml
[features]
default = ["memory"]
memory = []                    # the in-memory store
json = ["dep:serde_json"]      # enables an optional dependency

[dependencies]
serde_json = { version = "1", optional = true }
```

```rust
#[cfg(feature = "memory")]
pub mod memory {
    pub struct MemoryEventStore;
}

pub fn backends() -> Vec<&'static str> {
    let mut list = Vec::new();
    if cfg!(feature = "memory") {
        list.push("memory");
    }
    list
}

fn main() {
    println!("{:?}", backends());
}
```

Build with `cargo build --no-default-features --features json`.

**Features must be additive.** Cargo unifies features: your crate is
compiled once per build, with the union of all features that any dependent
asks for. If one crate enables `json`, every user of your crate in that build
gets `json`. So a feature may only *add* items. It must never remove an API or
change behaviour another user relies on.

Resolver 2 and 3 limit unification a little. Features enabled only by
build-dependencies, proc-macros, dev-dependencies (when not building tests),
or dependencies for another target platform do not leak into your normal
build. Inside one normal build, unification still applies.

> **Pitfall:** mutually exclusive features (`backend-a` *or* `backend-b`)
> break under unification. Use separate crates, or runtime configuration,
> instead.

> **Idiom:** keep heavy or optional integrations (a database client, a
> `clap` dependency) behind features or in separate crates, so the core
> library stays small. The capstone puts KurrentDB and Postgres in their own
> crates for this reason.

## Further reading

- [The Book, ch. 7: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Book, ch. 14.3: Cargo Workspaces](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)
- [The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Reference: Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)

## Key points

- A crate is a compilation unit; a module is a namespace inside it; a package bundles crates.
- Modules exist only if declared with `mod`. Prefer `name.rs` + `name/` over `mod.rs`.
- Items are private by default. `pub(crate)` and `pub(super)` say exactly who may use an item.
- Keep modules private and re-export the public API with `pub use`.
- Workspaces share a lockfile, a target directory, and `[workspace.dependencies]`.
- Features are unified across the build, so they must only add functionality.
