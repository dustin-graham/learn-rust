# Setup

## What you will learn

- How to install Rust with `rustup` on macOS, plus `rustfmt`, `clippy`, and `rust-analyzer`.
- How to set up RustRover or VS Code for hand coding.
- Which Cargo tools you need, and in which week.
- How to run KurrentDB and Postgres for Liftlog with Docker.
- How to check that everything works.

Do week 1 setup now. The later sections tell you when you need them. These steps target macOS. Linux steps are the same except where noted.

## 1. Rust toolchain (week 1)

Install the Xcode command line tools. Rust needs the system linker.

```bash
xcode-select --install
```

Install `rustup`, the toolchain manager. Use the official script, not Homebrew's `rust` formula. Homebrew's formula has no `rustup`, so you cannot add components or nightly later.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Accept the defaults. Then open a new terminal, or run:

```bash
. "$HOME/.cargo/env"
```

Add the components:

```bash
rustup default stable
rustup component add rustfmt clippy rust-analyzer
```

Check:

```bash
rustc --version
cargo --version
cargo fmt --version
cargo clippy --version
```

Update now and then:

```bash
rustup update
```

> **Coming from Java/Kotlin:** `rustup` is like SDKMAN plus the JDK. `cargo` is Gradle and Maven in one: build, test, dependencies, docs, and publishing.

The course uses **edition 2024** on the **stable** toolchain. Your `Cargo.toml` files say `edition = "2024"`.

## 2. Editor (week 1)

Pick one. Both work well.

### RustRover

JetBrains' Rust IDE. Free for non-commercial use. Feels like IntelliJ or Android Studio.

1. Install from <https://www.jetbrains.com/rust/>.
2. Open the `learn_rust` folder. It detects the Cargo workspace.
3. Settings → Rust → Rustfmt: turn on "Use rustfmt instead of built-in formatter" and format on save.
4. Settings → Rust → External Linters: choose Clippy and turn on "Run external linter on the fly".

### VS Code

1. Install from <https://code.visualstudio.com/>.
2. Install the extensions **rust-analyzer** (by rust-lang) and **CodeLLDB** (for debugging). **Even Better TOML** helps with `Cargo.toml`.
3. Add to your user `settings.json`:

```json
{
  "editor.formatOnSave": true,
  "rust-analyzer.check.command": "clippy"
}
```

### Turn off AI code completion

This course is hand-coding only. Turn off every AI feature in your editor.

- RustRover: disable the AI Assistant plugin and Settings → Editor → General → Inline Completion (full line completion).
- VS Code: disable or uninstall GitHub Copilot and any other AI extension. Check `"github.copilot.enable"` is off.

Normal completion from rust-analyzer is fine. It suggests names that exist. It does not write code for you.

## 3. Docker (week 4, used for Liftlog)

Install Docker Desktop for Mac: <https://www.docker.com/products/docker-desktop/>. OrbStack also works.

On Apple Silicon, turn on Rosetta: Docker Desktop → Settings → General → "Use Rosetta for x86_64/amd64 emulation on Apple Silicon". The KurrentDB image is amd64 only. Rosetta makes it run at near-native speed.

Check:

```bash
docker --version
docker compose version
```

## 4. KurrentDB and Postgres for Liftlog (week 4, Postgres from week 5)

The compose file is `capstone/docker-compose.yml`. It runs:

- **KurrentDB 26.0 (LTS)**, single node, insecure dev mode, on port 2113 (HTTP UI and gRPC).
- **Postgres 17** on port 5432. User, password, and database are all `liftlog`.

Start both:

```bash
cd capstone
docker compose up -d --wait
docker compose ps
```

`--wait` returns once both services are `healthy`. KurrentDB takes about 10–20 seconds on first start.

Check KurrentDB:

```bash
curl -i http://localhost:2113/health/live
```

Expect `HTTP/1.1 204 No Content`. Then open the UI at <http://localhost:2113>. There is no login in insecure mode. The stream browser shows your events from week 4 on.

Check Postgres:

```bash
docker compose exec postgres psql -U liftlog -d liftlog -c 'select version();'
```

Optional: install a local `psql` client with `brew install libpq`, then follow the `brew` hint to add it to your `PATH`.

Connection settings for your code. Liftlog reads them from these environment variables:

| Service | Variable | Value |
|---|---|---|
| KurrentDB | `KURRENTDB_URL` | `kurrentdb://localhost:2113?tls=false` |
| Postgres | `DATABASE_URL` | `postgres://liftlog:liftlog@localhost:5432/liftlog` |

The full list of Liftlog variables is in [capstone/docs/architecture.md](../capstone/docs/architecture.md#configuration).

Stop:

```bash
docker compose down        # keep data
docker compose down -v     # delete data
```

> **Pitfall:** If port 5432 is in use, you probably run a local Postgres (for example Postgres.app). Stop it, or change the left side of the port mapping to `"5433:5432"` and use port 5433 in your URL.

### Do I need `protoc`?

No. The `kurrentdb` crate (1.x) ships its generated gRPC code. Its build does not run `protoc`. If a future version needs it, install it with `brew install protobuf`.

## 5. Cargo tools

Install each tool when its week starts. `--locked` uses the tool's tested dependency versions.

| Tool | Week | Install | What it does |
|---|---|---|---|
| `bacon` | 1 | `cargo install --locked bacon` | Re-runs check, clippy, or tests when files change. |
| `cargo-nextest` | 2 (optional) | `cargo install --locked cargo-nextest` | Faster test runner with clearer output. Run `cargo nextest run`. |
| `sqlx-cli` | 5 | `cargo install --locked sqlx-cli --no-default-features --features rustls,postgres` | Runs migrations and prepares offline query data. |
| `cargo-deny` | 6 | `cargo install --locked cargo-deny` | Checks licenses, duplicate crates, and security advisories. |
| `samply` | 6 | `cargo install --locked samply` | Sampling profiler. Opens results in the Firefox Profiler. |
| `flamegraph` | 6 | `cargo install --locked flamegraph` | `cargo flamegraph` builds a flame graph SVG. Uses `dtrace` on macOS, so it needs `sudo`. |

`cargo-watch` is an alternative to `bacon`: `cargo install --locked cargo-watch`, then `cargo watch -x test`. The course uses `bacon` in examples. Pick one.

Using `bacon`:

```bash
bacon            # cargo check on every save
bacon clippy     # clippy on every save
bacon test       # tests on every save
```

## 6. Miri (week 6 only)

Miri runs your tests in an interpreter that detects undefined behaviour in `unsafe` code. It needs the nightly toolchain. Install nightly only as an extra toolchain. Keep stable as your default.

```bash
rustup toolchain install nightly --component miri
cargo +nightly miri setup
cargo +nightly miri test
```

The course never uses nightly features in its code. Miri is a checking tool only.

## 7. Verify everything

Run this in a scratch folder in week 1:

```bash
cargo new hello && cd hello
cargo run
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

All five commands must succeed. If `cargo run` prints `Hello, world!`, your toolchain works.

## Key points

- Install Rust with `rustup`, not Homebrew. Add `rustfmt`, `clippy`, and `rust-analyzer`.
- Use RustRover or VS Code with rust-analyzer. Turn off all AI completion.
- Docker runs KurrentDB (port 2113) and Postgres (port 5432) for Liftlog from week 4.
- On Apple Silicon, turn on Rosetta in Docker. The KurrentDB image is amd64.
- Install extra Cargo tools in the week that needs them. Miri needs nightly, week 6 only.
