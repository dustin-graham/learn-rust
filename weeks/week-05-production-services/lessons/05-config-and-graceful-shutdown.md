# Lesson 05 — Configuration and graceful shutdown

**What you will learn**

- How to load typed configuration from environment variables and fail fast at startup.
- How to make configuration testable without touching the process environment.
- How to keep secrets out of `Debug` output and logs.
- How to shut down cleanly on Ctrl-C and `SIGTERM`: stop accepting, drain requests, stop workers, close pools.
- How to bound shutdown with a grace period.

## Configuration: parse once, at the edge

A service reads its settings from the environment (the [twelve-factor](https://12factor.net/config) rule). Docker Compose, Kubernetes, and CI all speak environment variables.

The rule in Rust is the same as for HTTP input: **parse, don't validate**. Read strings once in `main`, turn them into a typed `Config`, and pass that down. No other code calls `std::env::var`.

```rust
use std::net::SocketAddr;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing required environment variable {0}")]
    Missing(&'static str),
    #[error("invalid value for {name}: {reason}")]
    Invalid { name: &'static str, reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

#[derive(Clone)]
pub struct Config {
    pub http_addr: SocketAddr,
    pub database_url: String,
    pub kurrentdb_url: String,
    pub log_filter: String,
    pub log_format: LogFormat,
    pub shutdown_grace: Duration,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let required = |name: &'static str| {
            get(name)
                .filter(|v| !v.is_empty())
                .ok_or(ConfigError::Missing(name))
        };
        let http_addr = get("LIFTLOG_HTTP_ADDR")
            .unwrap_or_else(|| "0.0.0.0:8080".into())
            .parse()
            .map_err(|e: std::net::AddrParseError| ConfigError::Invalid {
                name: "LIFTLOG_HTTP_ADDR",
                reason: e.to_string(),
            })?;
        let grace_secs: u64 = get("LIFTLOG_SHUTDOWN_GRACE_SECS")
            .unwrap_or_else(|| "10".into())
            .parse()
            .map_err(|e: std::num::ParseIntError| ConfigError::Invalid {
                name: "LIFTLOG_SHUTDOWN_GRACE_SECS",
                reason: e.to_string(),
            })?;
        let log_format = match get("LIFTLOG_LOG_FORMAT").as_deref() {
            None | Some("pretty") => LogFormat::Pretty,
            Some("json") => LogFormat::Json,
            Some(other) => {
                return Err(ConfigError::Invalid {
                    name: "LIFTLOG_LOG_FORMAT",
                    reason: format!("expected `pretty` or `json`, got `{other}`"),
                });
            }
        };
        Ok(Config {
            http_addr,
            database_url: required("DATABASE_URL")?,
            kurrentdb_url: required("KURRENTDB_URL")?,
            log_filter: get("RUST_LOG").unwrap_or_else(|| "info".into()),
            log_format,
            shutdown_grace: Duration::from_secs(grace_secs),
        })
    }
}
```

Why `from_lookup`? The process environment is global, shared by all test threads. A test that calls `std::env::set_var` races with every other test. (In edition 2024, `set_var` is even `unsafe` for this reason.) Injecting the lookup function lets a test pass a `HashMap` instead.

The `Config` struct deliberately has no `#[derive(Debug)]`; the next section explains why.

Why fail at startup? A typo in `DATABASE_URL` should stop the process in the first second, with a clear message. It should not surface as a 500 on the first request an hour later.

> **Coming from Spring Boot:** this replaces `@ConfigurationProperties` with relaxed binding. You lose the magic and gain a single function you can read and test. Crates like `figment` and `config` add layered sources (files + env); for one service, plain env vars are enough.

### Secrets and `Debug`

`#[derive(Debug)]` on `Config` would print the database password the first time someone logs the config. Implement `Debug` by hand and redact:

```rust
use std::fmt;

pub struct DbConfig {
    pub url: String,
}

impl fmt::Debug for DbConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted = match (self.url.find("://"), self.url.find('@')) {
            (Some(scheme), Some(at)) if scheme < at => {
                format!("{}://***@{}", &self.url[..scheme], &self.url[at + 1..])
            }
            _ => self.url.clone(),
        };
        f.debug_struct("DbConfig").field("url", &redacted).finish()
    }
}
```

This version hides user and password. In the exercises you write a stricter `redact_url` that keeps the user name and only looks inside the authority part.

> **Idiom:** For secrets that travel through more code, wrap them in a newtype whose `Debug` and `Display` print `***`, and expose the value through one explicit method such as `expose()`. The `secrecy` crate does this; a ten-line newtype does too.

### Liftlog's variables

| Variable | Default | Example |
|---|---|---|
| `LIFTLOG_HTTP_ADDR` | `0.0.0.0:8080` | `127.0.0.1:8080` |
| `DATABASE_URL` | required | `postgres://liftlog:liftlog@localhost:5432/liftlog` |
| `KURRENTDB_URL` | required | `kurrentdb://localhost:2113?tls=false` |
| `RUST_LOG` | `info` | `info,liftlog=debug,sqlx=warn` |
| `LIFTLOG_LOG_FORMAT` | `pretty` | `json` |
| `LIFTLOG_SHUTDOWN_GRACE_SECS` | `10` | `30` |

`DATABASE_URL` is also the variable `sqlx` and `sqlx-cli` read. Reusing the name means one setting serves the app, migrations, and compile-time query checks.

## Graceful shutdown

Your orchestrator stops the service by sending `SIGTERM`, waiting a grace period, then sending `SIGKILL`. Docker's default grace is 10 seconds; Kubernetes' is 30. In that window you must:

1. **Stop accepting** new connections.
2. **Drain** in-flight HTTP requests.
3. **Stop background workers** (projections) at a safe point: after a committed batch, never halfway.
4. **Close** pools and clients so the database sees clean disconnects.
5. **Exit** before the grace period ends. If something hangs, give up on it and exit anyway.

A process killed mid-request loses that request. A projection killed mid-batch is safe **only** if its writes are transactional (lesson 07). Graceful shutdown is about not relying on that luck.

### Listening for signals

```rust
pub async fn os_shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl-C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}
```

`select!` waits for whichever comes first. On non-Unix targets there is no `SIGTERM`, so that branch waits forever.

### Fan out the signal with `watch`

One signal, many listeners: the HTTP server and every worker. A `tokio::sync::watch::channel(false)` fits: the sender flips it to `true` once, and every receiver sees the latest value. (Week 4 covered `watch`.) `tokio_util::sync::CancellationToken` is the other common choice; it is outside this course's crate list, and `watch` does the job.

### Putting it together in `main`

```rust
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{Instant, timeout_at};

async fn wait_for_shutdown(mut rx: watch::Receiver<bool>) {
    // `Err` means the sender is gone: also a reason to stop.
    let _ = rx.wait_for(|stop| *stop).await;
}

async fn projection_worker(name: &'static str, mut shutdown: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            biased;
            _ = shutdown.wait_for(|stop| *stop) => break,
            _ = tokio::time::sleep(Duration::from_millis(100)) => {
                // Real code: receive a batch, apply it in one transaction.
            }
        }
    }
    tracing::info!(name, "projection stopped");
}

async fn os_shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let grace = Duration::from_secs(10);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let mut workers = JoinSet::new();
    workers.spawn(projection_worker("workout_history", shutdown_rx.clone()));
    workers.spawn(projection_worker("personal_records", shutdown_rx.clone()));

    let app = Router::new().route("/health", get(|| async { "ok" }));
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    let mut server = tokio::spawn(
        axum::serve(listener, app)
            .with_graceful_shutdown(wait_for_shutdown(shutdown_rx.clone()))
            .into_future(),
    );

    tokio::select! {
        result = &mut server => {
            // The server stopped by itself: that is an error worth reporting.
            result??;
            anyhow::bail!("server exited unexpectedly");
        }
        _ = os_shutdown_signal() => {}
    }

    let _ = shutdown_tx.send(true);
    let deadline = Instant::now() + grace;

    match timeout_at(deadline, &mut server).await {
        Ok(result) => result??,
        Err(_) => {
            tracing::warn!("HTTP drain exceeded grace period");
            server.abort();
        }
    }
    let drain_workers = async { while workers.join_next().await.is_some() {} };
    if timeout_at(deadline, drain_workers).await.is_err() {
        tracing::warn!("workers exceeded grace period; aborting");
        workers.abort_all();
    }
    // Real code: pool.close().await;
    tracing::info!("bye");
    Ok(())
}
```

Points to notice:

- `with_graceful_shutdown(fut)` makes the server stop accepting when `fut` completes, then wait for open connections to finish. It waits **forever** if a client never finishes, so the outer `timeout_at` is essential.
- One shared `deadline` bounds the whole shutdown, not each step separately.
- `into_future()` turns axum's `WithGracefulShutdown` (an `IntoFuture`) into a future you can `spawn`.
- `result??` unwraps two layers: the `JoinError` from the task, then the `io::Error` from the server.
- Workers check shutdown with `biased;` first, so they never start a new batch after the signal.

> **Pitfall:** `tokio::spawn`ed tasks are not cancelled when `main` returns; the runtime is dropped and they stop at their next `.await`, mid-work. Always keep a `JoinHandle` or `JoinSet` and wait for workers explicitly.

### Readiness during shutdown

Behind a load balancer, fail your **readiness** check as soon as the signal arrives, then keep serving for a moment. The balancer stops routing new traffic before you stop accepting it. Liveness (`/health/live`) stays green: the process is fine, just leaving. In Liftlog, `GET /health/ready` returns 503 once `shutdown_rx` is `true`.

## Exercises

`exercises/src/runtime.rs` — `Config::from_lookup`, `redact_url`, `shutdown_signal`, `serve` (tested with a real socket and raw HTTP), and a shutdown-aware worker.

**Key points**

- Read the environment once in `main`, into a typed `Config`; fail fast with a precise error.
- Inject the lookup function so tests never mutate the global environment.
- Never derive `Debug` on types that hold secrets; redact by hand or use a secret newtype.
- Shutdown order: stop accepting, drain HTTP, stop workers at a batch boundary, close pools, exit.
- `with_graceful_shutdown` waits indefinitely; bound the whole sequence with one deadline.
- Fan the signal out with `watch`, and keep handles to every spawned worker.
