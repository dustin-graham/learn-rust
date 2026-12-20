//! Configuration from the environment, graceful shutdown, and a
//! shutdown-aware background worker.
//!
//! Lesson: `lessons/05-config-and-graceful-shutdown.md`.
// Remove this `allow` when you finish the module.
#![allow(unused_variables, unused_mut, dead_code)]

use std::fmt;
use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use thiserror::Error;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};

/// Service configuration. Built once at startup, then passed down.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub http_addr: SocketAddr,
    pub database_url: String,
    pub kurrentdb_url: String,
    pub log_filter: String,
    pub log_format: LogFormat,
    pub shutdown_grace: Duration,
}

/// How `tracing-subscriber` formats output. Provided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    /// Human-readable, for local development.
    Pretty,
    /// One JSON object per line, for log platforms.
    Json,
}

/// Why configuration failed to load.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    #[error("missing required environment variable {0}")]
    Missing(&'static str),
    #[error("invalid value for {name}: {reason}")]
    Invalid { name: &'static str, reason: String },
}

impl Config {
    /// Exercise 1 — load configuration through a lookup function.
    ///
    /// Difficulty: ★★☆
    ///
    /// | Variable                      | Required | Default        | Rule                         |
    /// |-------------------------------|----------|----------------|------------------------------|
    /// | `LIFTLOG_HTTP_ADDR`           | no       | `0.0.0.0:8080` | parses as `SocketAddr`       |
    /// | `DATABASE_URL`                | yes      |                | starts with `postgres://`    |
    /// | `KURRENTDB_URL`               | yes      |                | starts with `kurrentdb://`   |
    /// | `RUST_LOG`                    | no       | `info`         | any string                   |
    /// | `LIFTLOG_LOG_FORMAT`          | no       | `pretty`       | `pretty` or `json`           |
    /// | `LIFTLOG_SHUTDOWN_GRACE_SECS` | no       | `10`           | integer in `1..=300`         |
    ///
    /// - A missing required variable → `ConfigError::Missing(name)`.
    /// - A bad value → `ConfigError::Invalid { name, reason }`. Any reason text is fine.
    /// - An empty string counts as missing for required variables.
    ///
    /// Why a lookup function: tests pass a `HashMap` instead of mutating
    /// the process environment, which is global and racy across tests.
    pub fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        todo!()
    }

    /// Load from the real process environment. Provided.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }
}

/// Exercise 2 — hide the password in a connection URL.
///
/// Difficulty: ★☆☆
///
/// Replace the password between `user:` and `@` with `***`. Leave URLs
/// without a password unchanged.
///
/// ```text
/// postgres://liftlog:secret@localhost:5432/liftlog -> postgres://liftlog:***@localhost:5432/liftlog
/// kurrentdb://localhost:2113?tls=false            -> unchanged
/// postgres://user@host/db                          -> unchanged
/// ```
///
/// Only look for credentials between the `://` and the first `/` after it.
pub fn redact_url(url: &str) -> String {
    todo!()
}

/// `Debug` never prints secrets. Provided; it uses your `redact_url`.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("http_addr", &self.http_addr)
            .field("database_url", &redact_url(&self.database_url))
            .field("kurrentdb_url", &redact_url(&self.kurrentdb_url))
            .field("log_filter", &self.log_filter)
            .field("log_format", &self.log_format)
            .field("shutdown_grace", &self.shutdown_grace)
            .finish()
    }
}

/// Exercise 3 — a shutdown future driven by a `watch` channel.
///
/// Difficulty: ★☆☆
///
/// Resolve when the channel value becomes `true`, or when the sender is
/// dropped (a dropped sender means "nobody can ever cancel us", which in
/// practice means the process is going away).
///
/// In `main`, the sender is flipped by a Ctrl-C / SIGTERM listener. Here it
/// is a plain channel so you can test it.
///
/// Hint: `watch::Receiver::wait_for`.
pub async fn shutdown_signal(mut rx: watch::Receiver<bool>) {
    todo!()
}

/// Exercise 4 — serve until shutdown, letting in-flight requests finish.
///
/// Difficulty: ★★☆
///
/// Use `axum::serve(listener, app)` with `.with_graceful_shutdown(shutdown)`.
/// Return any I/O error.
pub async fn serve<F>(listener: TcpListener, app: Router, shutdown: F) -> std::io::Result<()>
where
    F: Future<Output = ()> + Send + 'static,
{
    todo!()
}

/// How a worker stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The shutdown signal fired.
    Shutdown,
    /// The event channel closed (all senders dropped).
    ChannelClosed,
}

/// Exercise 5 — a projection worker that stops cleanly.
///
/// Difficulty: ★★☆
///
/// Loop:
/// - If shutdown is signalled (`*shutdown.borrow()` is `true`, or it changes
///   to `true`), stop with `StopReason::Shutdown`.
/// - Otherwise take the next event from `events` and call `apply(event)`.
/// - If `events` is closed, stop with `StopReason::ChannelClosed`.
/// - If the shutdown **sender** is dropped, treat it as a shutdown signal
///   (`StopReason::Shutdown`), just like `shutdown_signal` does.
///
/// Return `(processed_count, reason)`.
///
/// Rules:
/// - Check shutdown **first** on every iteration (`tokio::select!` with
///   `biased;`). A worker must not start new work after shutdown.
/// - Never abandon an event half-applied: `apply` is synchronous, so once
///   you received an event, apply it before looking at shutdown again.
pub async fn run_worker<F>(
    mut events: mpsc::Receiver<u64>,
    mut shutdown: watch::Receiver<bool>,
    mut apply: F,
) -> (u64, StopReason)
where
    F: FnMut(u64),
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;
    use std::collections::HashMap;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    const DB: &str = "postgres://liftlog:liftlog@localhost:5432/liftlog";
    const ES: &str = "kurrentdb://localhost:2113?tls=false";

    #[test]
    fn config_uses_defaults() {
        let cfg = Config::from_lookup(env(&[("DATABASE_URL", DB), ("KURRENTDB_URL", ES)])).unwrap();
        assert_eq!(cfg.http_addr, "0.0.0.0:8080".parse().unwrap());
        assert_eq!(cfg.log_filter, "info");
        assert_eq!(cfg.log_format, LogFormat::Pretty);
        assert_eq!(cfg.shutdown_grace, Duration::from_secs(10));
        assert_eq!(cfg.database_url, DB);
    }

    #[test]
    fn config_reads_overrides() {
        let cfg = Config::from_lookup(env(&[
            ("DATABASE_URL", DB),
            ("KURRENTDB_URL", ES),
            ("LIFTLOG_HTTP_ADDR", "127.0.0.1:3000"),
            ("RUST_LOG", "liftlog=debug,tower_http=info"),
            ("LIFTLOG_LOG_FORMAT", "json"),
            ("LIFTLOG_SHUTDOWN_GRACE_SECS", "30"),
        ]))
        .unwrap();
        assert_eq!(cfg.http_addr.port(), 3000);
        assert_eq!(cfg.log_format, LogFormat::Json);
        assert_eq!(cfg.log_filter, "liftlog=debug,tower_http=info");
        assert_eq!(cfg.shutdown_grace, Duration::from_secs(30));
    }

    #[test]
    fn config_reports_missing_required() {
        let err = Config::from_lookup(env(&[("KURRENTDB_URL", ES)])).unwrap_err();
        assert_eq!(err, ConfigError::Missing("DATABASE_URL"));
        let err =
            Config::from_lookup(env(&[("DATABASE_URL", DB), ("KURRENTDB_URL", "")])).unwrap_err();
        assert_eq!(err, ConfigError::Missing("KURRENTDB_URL"));
    }

    #[test]
    fn config_reports_invalid_values() {
        let cases = [
            ("LIFTLOG_HTTP_ADDR", "not-an-addr"),
            ("LIFTLOG_SHUTDOWN_GRACE_SECS", "0"),
            ("LIFTLOG_SHUTDOWN_GRACE_SECS", "301"),
            ("LIFTLOG_SHUTDOWN_GRACE_SECS", "ten"),
            ("LIFTLOG_LOG_FORMAT", "xml"),
            ("DATABASE_URL", "mysql://x"),
        ];
        for (name, value) in cases {
            let mut pairs = vec![("DATABASE_URL", DB), ("KURRENTDB_URL", ES)];
            pairs.retain(|(k, _)| *k != name);
            pairs.push((name, value));
            match Config::from_lookup(env(&pairs)) {
                Err(ConfigError::Invalid { name: n, .. }) => assert_eq!(n, name),
                other => panic!("{name}={value}: expected Invalid, got {other:?}"),
            }
        }
    }

    #[test]
    fn redact_hides_the_password() {
        assert_eq!(
            redact_url("postgres://liftlog:secret@localhost:5432/liftlog"),
            "postgres://liftlog:***@localhost:5432/liftlog"
        );
    }

    #[test]
    fn redact_leaves_urls_without_password_alone() {
        assert_eq!(redact_url(ES), ES);
        assert_eq!(
            redact_url("postgres://user@host/db"),
            "postgres://user@host/db"
        );
        assert_eq!(redact_url("not a url"), "not a url");
    }

    #[test]
    fn redact_only_looks_at_the_authority() {
        assert_eq!(
            redact_url("postgres://host/db?note=a:b@c"),
            "postgres://host/db?note=a:b@c"
        );
    }

    #[test]
    fn debug_output_has_no_password() {
        let cfg = Config::from_lookup(env(&[
            ("DATABASE_URL", "postgres://u:hunter2@db/liftlog"),
            ("KURRENTDB_URL", ES),
        ]))
        .unwrap();
        let printed = format!("{cfg:?}");
        assert!(!printed.contains("hunter2"), "{printed}");
    }

    #[tokio::test]
    async fn shutdown_signal_waits_for_true() {
        let (tx, rx) = watch::channel(false);
        let handle = tokio::spawn(shutdown_signal(rx));
        tokio::task::yield_now().await;
        assert!(!handle.is_finished());
        tx.send(true).unwrap();
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .expect("resolved")
            .unwrap();
    }

    #[tokio::test]
    async fn shutdown_signal_resolves_when_sender_dropped() {
        let (tx, rx) = watch::channel(false);
        drop(tx);
        tokio::time::timeout(Duration::from_secs(1), shutdown_signal(rx))
            .await
            .expect("resolved");
    }

    async fn raw_get(addr: SocketAddr, path: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let req = format!("GET {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n");
        stream.write_all(req.as_bytes()).await.unwrap();
        let mut buf = String::new();
        stream.read_to_string(&mut buf).await.unwrap();
        buf
    }

    #[tokio::test]
    async fn serve_handles_requests_then_stops() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new().route("/health", get(|| async { "ok" }));
        let (tx, rx) = watch::channel(false);
        let server = tokio::spawn(serve(listener, app, shutdown_signal(rx)));

        let resp = raw_get(addr, "/health").await;
        assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");

        tx.send(true).unwrap();
        tokio::time::timeout(Duration::from_secs(2), server)
            .await
            .expect("server stopped")
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn serve_lets_in_flight_requests_finish() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new().route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                "done"
            }),
        );
        let (tx, rx) = watch::channel(false);
        let server = tokio::spawn(serve(listener, app, shutdown_signal(rx)));

        let request = tokio::spawn(async move { raw_get(addr, "/slow").await });
        tokio::time::sleep(Duration::from_millis(100)).await;
        tx.send(true).unwrap();

        let resp = request.await.unwrap();
        assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
        assert!(resp.ends_with("done"), "{resp}");
        tokio::time::timeout(Duration::from_secs(2), server)
            .await
            .expect("server stopped")
            .unwrap()
            .unwrap();
    }

    #[tokio::test]
    async fn worker_processes_until_channel_closes() {
        let (tx, rx) = mpsc::channel(8);
        let (_stop_tx, stop_rx) = watch::channel(false);
        for n in 1..=3 {
            tx.send(n).await.unwrap();
        }
        drop(tx);
        let mut seen = Vec::new();
        let (count, reason) = run_worker(rx, stop_rx, |n| seen.push(n)).await;
        assert_eq!((count, reason), (3, StopReason::ChannelClosed));
        assert_eq!(seen, vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn worker_stops_on_shutdown_before_new_work() {
        let (tx, rx) = mpsc::channel(8);
        let (stop_tx, stop_rx) = watch::channel(false);
        stop_tx.send(true).unwrap();
        tx.send(1).await.unwrap();
        let (count, reason) = run_worker(rx, stop_rx, |_| {}).await;
        assert_eq!((count, reason), (0, StopReason::Shutdown));
    }

    #[tokio::test]
    async fn worker_treats_dropped_shutdown_sender_as_shutdown() {
        let (tx, rx) = mpsc::channel::<u64>(8);
        let (stop_tx, stop_rx) = watch::channel(false);
        drop(stop_tx);
        let result = tokio::time::timeout(Duration::from_secs(1), run_worker(rx, stop_rx, |_| {}))
            .await
            .expect("worker must not hang or spin");
        assert_eq!(result.1, StopReason::Shutdown);
        drop(tx);
    }

    #[tokio::test]
    async fn worker_stops_when_signalled_while_idle() {
        let (tx, rx) = mpsc::channel::<u64>(8);
        let (stop_tx, stop_rx) = watch::channel(false);
        let worker = tokio::spawn(run_worker(rx, stop_rx, |_| {}));
        tx.send(7).await.unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        stop_tx.send(true).unwrap();
        let (count, reason) = tokio::time::timeout(Duration::from_secs(1), worker)
            .await
            .expect("stopped")
            .unwrap();
        assert_eq!((count, reason), (1, StopReason::Shutdown));
        drop(tx);
    }
}
