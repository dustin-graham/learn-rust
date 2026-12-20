# Lesson 10 — Continuous integration with GitHub Actions

## What you will learn

- Which checks a Rust CI pipeline runs, in what order, and why.
- How to write a GitHub Actions workflow with caching and service containers.
- How to audit dependencies with `cargo-deny` and `cargo-audit`.
- How to run `sqlx` in offline mode and Miri in CI.
- How to keep CI fast enough that people do not route around it.

## The checks, cheapest first

A CI pipeline is a set of gates. Order them by cost so failures surface fast.

| Gate | Command | Catches | Typical time |
|---|---|---|---|
| Format | `cargo fmt --all --check` | Style drift, noisy diffs | seconds |
| Lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Bugs, non-idiomatic code | 1–3 min |
| Test | `cargo test --workspace` | Behaviour regressions | minutes |
| Docs | `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings` | Broken intra-doc links | 1 min |
| Supply chain | `cargo deny check` or `cargo audit` | Known vulnerabilities, bad licences, duplicate crates | seconds |
| Miri (unsafe crates only) | `cargo +nightly miri test -p <crate>` | Undefined behaviour | minutes |
| Benchmarks (optional) | `cargo bench --no-run` | Benchmarks that no longer compile | 1–2 min |

`-D warnings` turns every warning into an error. Without it, warnings pile up until nobody reads them. Set it in CI, not in `lib.rs`: a `#![deny(warnings)]` in source breaks your build every time a new compiler adds a lint.

> **Coming from Kotlin/Java:** `cargo fmt` plus `clippy` replaces ktlint/Spotless plus detekt/ErrorProne. `cargo deny` covers what OWASP Dependency-Check and a licence plugin do in Gradle or Maven. There is no build-tool plugin ecosystem to configure: one toolchain ships all of it.

## A complete workflow

Your capstone lives in `capstone/` inside the course repository. GitHub only reads workflows from `.github/workflows/` at the **repository root**. So save this as `.github/workflows/ci.yml` at the root, and run every command inside `capstone/`:

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

# Cancel older runs of the same branch when a new commit arrives.
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

env:
  CARGO_TERM_COLOR: always
  SQLX_OFFLINE: "true"

# Every `run:` step executes inside the capstone workspace.
defaults:
  run:
    working-directory: capstone

jobs:
  fmt:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt
      - run: cargo fmt --all --check

  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: capstone
      - run: cargo clippy --workspace --all-targets --all-features -- -D warnings

  test:
    runs-on: ubuntu-latest
    needs: [fmt, clippy]
    services:
      # Same image and settings as capstone/docker-compose.yml.
      kurrentdb:
        image: docker.kurrent.io/kurrent-lts/kurrentdb:26.0.4
        env:
          KURRENTDB_CLUSTER_SIZE: "1"
          KURRENTDB_NODE_PORT: "2113"
          KURRENTDB_INSECURE: "true"
          KURRENTDB_RUN_PROJECTIONS: "All"
          KURRENTDB_START_STANDARD_PROJECTIONS: "true"
          KURRENTDB_ENABLE_ATOM_PUB_OVER_HTTP: "true"
        ports:
          - 2113:2113
        options: >-
          --health-cmd "curl --fail --silent http://localhost:2113/health/live || exit 1"
          --health-interval 5s
          --health-timeout 5s
          --health-retries 24
      postgres:
        image: postgres:17
        env:
          POSTGRES_USER: liftlog
          POSTGRES_PASSWORD: liftlog
          POSTGRES_DB: liftlog
        ports:
          - 5432:5432
        options: >-
          --health-cmd "pg_isready -U liftlog -d liftlog"
          --health-interval 5s
          --health-timeout 5s
          --health-retries 12
    env:
      # The same names your M5 `Config::from_env` reads.
      KURRENTDB_URL: kurrentdb://localhost:2113?tls=false
      DATABASE_URL: postgres://liftlog:liftlog@localhost:5432/liftlog
      RUST_LOG: info
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: capstone
      # Runs the fast tests and the Docker-backed `#[ignore]` tests.
      - run: cargo test --workspace --all-features -- --include-ignored
      - run: cargo bench --workspace --no-run

  deny:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: EmbarkStudios/cargo-deny-action@v2
        with:
          manifest-path: capstone/Cargo.toml
```

Notes on the choices:

- **`defaults.run.working-directory`** points every `run` step at `capstone/`. Actions (`uses:`) ignore it, so `rust-cache` and `cargo-deny-action` get the path as an input instead.
- **`concurrency`** cancels stale runs. It saves minutes on every push to an open pull request.
- **`dtolnay/rust-toolchain`** installs a toolchain. Pin it with a `rust-toolchain.toml` file in `capstone/` so local and CI builds match.
- **`Swatinem/rust-cache`** caches `~/.cargo` and `target/` keyed on `Cargo.lock`. It often cuts build time in half.
- **Service containers** give each test job its own KurrentDB and Postgres. The image, its settings, and the Postgres credentials match `capstone/docker-compose.yml`. The variables match your M5 configuration (`KURRENTDB_URL`, `DATABASE_URL`). GitHub waits until each container's health check passes before it runs the steps. The KurrentDB image is built for `amd64`, which is what `ubuntu-latest` runs.
- **`-- --include-ignored`** runs the normal tests plus the tests you marked `#[ignore = "needs docker compose"]` in M5. Locally, plain `cargo test` still skips them.
- **`SQLX_OFFLINE=true`** makes `sqlx::query!` read the cached query metadata in `.sqlx/` instead of connecting to a database at compile time. It matters only if you did the M5 stretch goal with `query!` macros. Generate the metadata locally with `cargo sqlx prepare --workspace` and commit it. Add `cargo sqlx prepare --workspace --check` as a CI step to catch stale metadata (it needs `sqlx-cli` and a running database).
- **`needs: [fmt, clippy]`** stops the slow test job when cheap checks already failed.
- **No `RUSTFLAGS: -D warnings`** at the top level. Changing `RUSTFLAGS` invalidates the cache, and clippy already denies warnings.

> **Pitfall:** Committing `Cargo.lock` matters for applications. Without it, CI resolves fresh dependency versions on every run, and a new minor release of some crate can break your build overnight. Commit it for binaries and workspaces with binaries.

## Supply-chain checks

### `cargo-audit`

`cargo audit` checks `Cargo.lock` against the [RustSec advisory database](https://rustsec.org/). It reports crates with known vulnerabilities and crates marked unmaintained.

```bash
cargo install cargo-audit --locked
cargo audit
```

### `cargo-deny`

`cargo deny` does that and more, driven by a `deny.toml` file:

- **advisories:** the same RustSec checks.
- **licenses:** allow only licences your organisation accepts (for example MIT, Apache-2.0, BSD-3-Clause).
- **bans:** forbid specific crates, or flag multiple versions of the same crate (they bloat compile times and binaries).
- **sources:** allow crates only from crates.io, not from random git repositories.

A starting `deny.toml`:

```toml
[advisories]
yanked = "deny"

[licenses]
allow = ["MIT", "Apache-2.0", "BSD-3-Clause", "ISC", "Unicode-3.0", "Zlib"]
confidence-threshold = 0.9

[bans]
multiple-versions = "warn"
wildcards = "deny"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

Run `cargo deny init` to generate a fully commented template, then trim it. Some crates use less common licences; add them deliberately, not by habit.

Pick one tool. `cargo-deny` is the better default for teams. `cargo-audit` is fine for a small project.

## Miri in CI

Liftlog has no `unsafe` code, so it needs no Miri job. For a workspace with a crate that does (here called `my-unsafe-crate`), add:

```yaml
  miri:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@nightly
        with:
          components: miri
      - run: cargo miri test -p my-unsafe-crate
```

Run it only on the crates that contain `unsafe`. Miri cannot run tests that do network I/O.

## Keeping CI fast and trusted

CI that takes 40 minutes gets skipped or ignored. Targets that work well: under 10 minutes for a pull request, under 2 minutes to the first failure.

- Run cheap gates first and in parallel.
- Cache dependencies. Avoid `cargo clean`.
- Split slow integration tests into their own job so unit test failures show up first.
- Use `cargo nextest` for faster, more parallel test runs on large workspaces.
- Treat a flaky test as a bug with an owner and a deadline. A flaky pipeline teaches people to click "re-run" without reading.
- Make the pipeline reproducible locally. A `Makefile` or `justfile` target `ci` that runs the same commands helps a lot.

> **Idiom:** Protect `main` with required status checks. Code reaches `main` only through a pull request that passed CI. This is the cheapest quality control you will ever buy.

Further reading: [GitHub Actions — Rust](https://docs.github.com/en/actions/use-cases-and-examples/building-and-testing/building-and-testing-rust), [cargo-deny book](https://embarkstudios.github.io/cargo-deny/), [RustSec](https://rustsec.org/), [sqlx offline mode](https://docs.rs/sqlx/latest/sqlx/macro.query.html#offline-mode).

## Key points

- Gate in order of cost: fmt, clippy with `-D warnings`, tests, docs, supply chain.
- Use toolchain pinning, dependency caching, and `concurrency` cancellation.
- Run KurrentDB and Postgres as service containers for integration tests.
- Use `SQLX_OFFLINE=true` with committed `.sqlx` metadata.
- Check dependencies with `cargo-deny` (or `cargo-audit`) on every pull request.
- Keep CI under ten minutes and fix flaky tests immediately.
