# 11 — KurrentDB with Docker and the `kurrentdb` crate

**What you will learn**

- Run KurrentDB locally with Docker Compose and connect from Rust.
- Append events with an expected `StreamState`, a chosen event id, and JSON metadata.
- Read a stream, and handle a missing stream.
- Map `WrongExpectedVersion` to your own port error.
- Run a filtered catch-up subscription to `$all` and stop it cleanly.

This lesson documents **`kurrentdb` 1.2.0** (the current release on crates.io; source at `github.com/kurrent-io/KurrentDB-Client-Rust`). It needs no `protoc` or other system packages: the gRPC code is pre-generated in the crate. Every snippet here was compiled against 1.2.0.

## Run the server

The capstone ships a `docker-compose.yml`. From the `capstone/` folder:

```bash
docker compose up -d
docker compose ps          # kurrentdb should be "healthy"
open http://localhost:2113 # the web UI (stream browser)
```

The server runs in **insecure** mode: no TLS, no authentication. That is fine on your laptop and wrong anywhere else. The connection string is:

```text
kurrentdb://localhost:2113?tls=false
```

The crate also accepts the older `esdb://` scheme, and `kurrentdb+discover://` for cluster discovery via DNS. In secure mode you add credentials (`kurrentdb://admin:changeit@host:2113`) and TLS settings.

> **Pitfall:** In secure mode, only admin users can read or subscribe to `$all`. Your insecure dev server hides that. Production projection workers need a user with the right ACLs.

## Dependencies

```toml
[dependencies]
kurrentdb = "1.2"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4", "v7", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
thiserror = "2"
```

## The client

```rust,ignore
let settings: kurrentdb::ClientSettings = "kurrentdb://localhost:2113?tls=false".parse()?;
let client = kurrentdb::Client::new(settings)?;
```

- `Client::new` grabs `tokio::runtime::Handle::current()`. Call it **inside** a tokio runtime, or it panics.
- `Client` is `Clone`, `Send`, and `Sync`. Clones share one gRPC connection pool. Create one client at startup and clone it into tasks. Do not create a client per request.
- `Client::new` does not connect. The first operation does. A wrong port shows up as an error on your first append or read.
- `Client::new` returns `eyre::Result`. `?` converts its error into `Box<dyn std::error::Error>`, but **not** into `anyhow::Error` (`eyre::Report` does not implement `std::error::Error`). With `anyhow`, write `Client::new(settings).map_err(|e| anyhow::anyhow!(e))?`.

## Append

```rust
use chrono::{DateTime, Utc};
use kurrentdb::{
    AppendToStreamOptions, Client, ClientSettings, CurrentRevision, EventData, ReadStreamOptions,
    StreamState,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
struct ExerciseCreated {
    exercise_id: Uuid,
    name: String,
}

/// The metadata schema from `capstone/docs/event-catalog.md`.
#[derive(Debug, Serialize, Deserialize)]
struct EventMetadata {
    #[serde(rename = "$correlationId")]
    correlation_id: Uuid,
    #[serde(rename = "$causationId")]
    causation_id: Uuid,
    actor: String,
    schema_version: u32,
    occurred_at: DateTime<Utc>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings: ClientSettings = "kurrentdb://localhost:2113?tls=false".parse()?;
    let client = Client::new(settings)?;

    let exercise_id = Uuid::now_v7();
    let stream = format!("exercise-{exercise_id}");
    let command_id = Uuid::now_v7();

    let payload = ExerciseCreated {
        exercise_id,
        name: "Back Squat".to_string(),
    };
    let metadata = EventMetadata {
        correlation_id: command_id,
        causation_id: command_id,
        actor: "system:cli".to_string(),
        schema_version: 1,
        occurred_at: Utc::now(),
    };
    let event = EventData::json("ExerciseCreated", &payload)?
        .id(Uuid::now_v7())
        .metadata_as_json(&metadata)?;

    let options = AppendToStreamOptions::default().stream_state(StreamState::NoStream);
    let result = client
        .append_to_stream(stream.as_str(), &options, event)
        .await?;
    println!("next revision: {}", result.next_expected_version);

    let mut read = client
        .read_stream(stream.as_str(), &ReadStreamOptions::default())
        .await?;
    while let Some(resolved) = read.next().await? {
        let recorded = resolved.get_original_event();
        let data: ExerciseCreated = recorded.as_json()?;
        let meta: EventMetadata = serde_json::from_slice(&recorded.custom_metadata)?;
        println!(
            "{} rev={} {:?} corr={}",
            recorded.event_type, recorded.revision, data, meta.correlation_id
        );
    }

    // A second NoStream append must fail.
    let again = EventData::json("ExerciseCreated", &payload)?;
    match client.append_to_stream(stream.as_str(), &options, again).await {
        Err(kurrentdb::Error::WrongExpectedVersion { expected, current }) => {
            let actual = match current {
                CurrentRevision::Current(r) => Some(r),
                CurrentRevision::NoStream => None,
            };
            println!("conflict: expected {expected}, actual {actual:?}");
        }
        other => println!("unexpected: {other:?}"),
    }
    Ok(())
}
```

Walk through the API:

- **`EventData::json(event_type, &payload)`** serializes with `serde_json` and sets the content type to JSON. It returns `serde_json::Result`. The event type string is what you match on when reading (`recorded.event_type`). Use the strings from `capstone/docs/event-catalog.md`: `ExerciseCreated`, `SetLogged`, ...
- **`.id(uuid)`** sets the event id. Without it, the client generates one per `EventData`. Set it yourself when you want idempotent network retries (lesson 10).
- **`.metadata_as_json(&m)`** stores user metadata. Liftlog's metadata keys (event catalog) are `$correlationId`, `$causationId`, `actor`, `schema_version`, `occurred_at`. The `#[serde(rename)]` attributes produce the `$` keys (lesson 10). On read it comes back as raw bytes in `recorded.custom_metadata` (a `bytes::Bytes`; it derefs to `&[u8]`). It is empty if you wrote none. (`recorded.metadata`, a `HashMap<String, String>`, holds *system* metadata such as `type` and `content-type`. Do not confuse the two.)
- **`AppendToStreamOptions::default().stream_state(..)`** sets the expected state. The default is `StreamState::Any`, so **always set it** for aggregate streams.
- **`append_to_stream(name, &options, events)`** takes one `EventData` or a `Vec<EventData>`. A `Vec` is written atomically: all events or none.
- **`WriteResult::next_expected_version`** is the revision of the last event written. Pass it as `StreamState::StreamRevision(n)` on your next append to the same stream. `WriteResult::position` is its `$all` position.

> **Idiom:** Stream names accept `&str`, `String`, or `Bytes`. Pass `stream.as_str()` to keep your `String`.

## Read a stream

```rust,ignore
let options = ReadStreamOptions::default()       // forwards from the start
    .max_count(500);                              // default: everything
let mut read = client.read_stream("session-...", &options).await?;
while let Some(resolved) = read.next().await? { /* ... */ }
```

Options: `.forwards()` / `.backwards()`, `.position(StreamPosition::Start | End | Position(rev))`, `.max_count(n)`, `.resolve_link_tos()` (needed when reading `$ce-` category streams, which contain links).

A missing stream is **not** an empty stream. The read returns `Err(kurrentdb::Error::ResourceNotFound)` — in 1.2.0 it arrives on the first `read.next()`. For an aggregate, a missing stream means "new aggregate", so map it to an empty `Vec`:

```rust,ignore
loop {
    match read.next().await {
        Ok(Some(resolved)) => events.push(convert(resolved.get_original_event())?),
        Ok(None) => break,
        Err(kurrentdb::Error::ResourceNotFound) => break, // no stream yet
        Err(e) => return Err(StoreError::Backend(e.to_string())),
    }
}
```

`ResolvedEvent::get_original_event()` returns the `RecordedEvent` you want in almost every case. (When you read with `resolve_link_tos`, `event` is the target and `link` is the link record.) Useful `RecordedEvent` fields: `id`, `revision`, `event_type`, `data` (bytes), `custom_metadata` (bytes), `position`, `created` (a `chrono::DateTime<Utc>`), and the method `stream_id()`. `as_json::<T>()` deserializes `data`.

## Errors

`kurrentdb::Error` is a `thiserror` enum. The variants you handle on purpose:

| Variant | Meaning | Your mapping |
|---|---|---|
| `WrongExpectedVersion { expected, current }` | optimistic concurrency failed | your `StoreError::WrongExpectedRevision { stream, expected, actual }`; the handler retries the command |
| `ResourceNotFound` | stream does not exist (on read) | empty history |
| `ResourceDeleted` | stream was tombstoned | domain "not found" or an error |
| `DeadlineExceeded`, `GrpcConnectionError(..)`, `ConnectionClosed` | transient | retry with backoff, then fail |
| `AccessDenied` | credentials/ACL | configuration error; do not retry |

`current` is `CurrentRevision::Current(u64)` or `CurrentRevision::NoStream`. Keep `kurrentdb` types inside your infrastructure module. The domain and the command handler should see only your own `StoreError`, so the in-memory store and the KurrentDB store are interchangeable.

## An async `EventStore` backed by KurrentDB

This is the shape the capstone asks for. The port types are the ones you wrote in M3: `ExpectedRevision`, `EventData`, `RecordedEvent`, `AppendResult`, `StoreError`. The trait uses `-> impl Future + Send` (lesson 09); the impl uses `async fn`.

Two of your type names clash with the crate's: both have an `EventData` and a `RecordedEvent`. Do not rename yours. Import the crate under a short alias (`use kurrentdb as kdb;`) and write `kdb::EventData` in the adapter. The clash then stays in one file.

```rust
use std::future::Future;

use chrono::{DateTime, Utc};
use kurrentdb as kdb;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---- The port (in the capstone: `liftlog-store`, from M3) ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedRevision {
    Any,
    NoStream,
    StreamExists,
    Exact(u64),
}

/// A global position in `$all`. KurrentDB needs both numbers to resume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Position {
    pub commit: u64,
    pub prepare: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventMetadata {
    #[serde(rename = "$correlationId")]
    pub correlation_id: Uuid,
    #[serde(rename = "$causationId")]
    pub causation_id: Uuid,
    pub actor: String,
    pub schema_version: u32,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct EventData {
    pub event_id: Uuid,
    pub event_type: String,
    pub data: serde_json::Value,
    pub metadata: EventMetadata,
}

#[derive(Debug, Clone)]
pub struct RecordedEvent {
    pub stream: String, // `StreamName` in the capstone
    pub revision: u64,
    pub position: Position,
    pub event_id: Uuid,
    pub event_type: String,
    pub data: serde_json::Value,
    pub metadata: Option<EventMetadata>,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppendResult {
    pub next_expected_revision: u64,
    pub position: Position,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("wrong expected revision on {stream}: expected {expected:?}, actual {actual:?}")]
    WrongExpectedRevision {
        stream: String,
        expected: ExpectedRevision,
        actual: Option<u64>,
    },
    #[error("serialization: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("event store unavailable: {0}")]
    Backend(String),
}

pub trait EventStore: Send + Sync {
    fn read_stream(
        &self,
        stream: &str,
    ) -> impl Future<Output = Result<Vec<RecordedEvent>, StoreError>> + Send;

    fn append(
        &self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<EventData>,
    ) -> impl Future<Output = Result<AppendResult, StoreError>> + Send;
}

// ---- The adapter (in the capstone: `liftlog-store`, module `kurrent`) ----

#[derive(Clone)]
pub struct KurrentEventStore {
    client: kdb::Client,
}

impl KurrentEventStore {
    pub fn new(client: kdb::Client) -> Self {
        Self { client }
    }
}

fn to_stream_state(expected: ExpectedRevision) -> kdb::StreamState {
    match expected {
        ExpectedRevision::Any => kdb::StreamState::Any,
        ExpectedRevision::NoStream => kdb::StreamState::NoStream,
        ExpectedRevision::StreamExists => kdb::StreamState::StreamExists,
        ExpectedRevision::Exact(r) => kdb::StreamState::StreamRevision(r),
    }
}

fn to_position(p: kdb::Position) -> Position {
    Position {
        commit: p.commit,
        prepare: p.prepare,
    }
}

/// One conversion, used by `read_stream` and by the subscription.
pub fn to_recorded(e: &kdb::RecordedEvent) -> Result<RecordedEvent, StoreError> {
    let metadata = if e.custom_metadata.is_empty() {
        None
    } else {
        Some(serde_json::from_slice(&e.custom_metadata)?)
    };
    Ok(RecordedEvent {
        stream: e.stream_id().to_string(),
        revision: e.revision,
        position: to_position(e.position),
        event_id: e.id,
        event_type: e.event_type.clone(),
        data: serde_json::from_slice(&e.data)?,
        metadata,
        recorded_at: e.created,
    })
}

impl EventStore for KurrentEventStore {
    async fn read_stream(&self, stream: &str) -> Result<Vec<RecordedEvent>, StoreError> {
        let options = kdb::ReadStreamOptions::default();
        let mut read = match self.client.read_stream(stream, &options).await {
            Ok(read) => read,
            Err(kdb::Error::ResourceNotFound) => return Ok(Vec::new()),
            Err(e) => return Err(StoreError::Backend(e.to_string())),
        };
        let mut out = Vec::new();
        loop {
            match read.next().await {
                Ok(Some(resolved)) => out.push(to_recorded(resolved.get_original_event())?),
                Ok(None) => break,
                Err(kdb::Error::ResourceNotFound) => break, // no stream yet
                Err(e) => return Err(StoreError::Backend(e.to_string())),
            }
        }
        Ok(out)
    }

    async fn append(
        &self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<EventData>,
    ) -> Result<AppendResult, StoreError> {
        let mut batch = Vec::with_capacity(events.len());
        for e in events {
            let data = kdb::EventData::json(&e.event_type, &e.data)?
                .id(e.event_id)
                .metadata_as_json(&e.metadata)?;
            batch.push(data);
        }
        let options = kdb::AppendToStreamOptions::default().stream_state(to_stream_state(expected));
        match self.client.append_to_stream(stream, &options, batch).await {
            Ok(result) => Ok(AppendResult {
                next_expected_revision: result.next_expected_version,
                position: to_position(result.position),
            }),
            Err(kdb::Error::WrongExpectedVersion { current, .. }) => {
                Err(StoreError::WrongExpectedRevision {
                    stream: stream.to_string(),
                    expected,
                    actual: match current {
                        kdb::CurrentRevision::Current(r) => Some(r),
                        kdb::CurrentRevision::NoStream => None,
                    },
                })
            }
            Err(e) => Err(StoreError::Backend(e.to_string())),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = kdb::Client::new("kurrentdb://localhost:2113?tls=false".parse()?)?;
    let store = KurrentEventStore::new(client);
    let events = store.read_stream("session-does-not-exist").await?;
    println!("{} events", events.len());
    Ok(())
}
```

Notes on the mapping:

- `kdb::Position` holds two numbers, `commit` and `prepare`. To resume a subscription you need both. So M4 changes M3's `position: u64` into your own `Position { commit, prepare }`, ordered by `commit` first. The in-memory store sets both to its log index.
- `actual` comes from `CurrentRevision`. `None` means the stream does not exist, exactly as in M3.
- `Serialization` is a bug or a schema mismatch, not an outage. Keep it apart from `Backend`, so the caller does not retry it.

Your capstone types will differ in details (`StreamName` instead of `&str`, for example). Keep the shape: convert at the edge, map errors at the edge.

## Catch-up subscription to `$all`

```rust
use std::time::Duration;

use kurrentdb::{
    Client, Position, RetryOptions, StreamPosition, SubscribeToAllOptions, SubscriptionEvent,
    SubscriptionFilter,
};
use tokio::sync::{mpsc, watch};

#[derive(Debug)]
pub struct Envelope {
    pub stream: String,
    pub event_type: String,
    pub revision: u64,
    pub position: Position,
    pub data: Vec<u8>,
}

pub async fn run_subscription(
    client: Client,
    from: Option<Position>,
    tx: mpsc::Sender<Envelope>,
    mut shutdown: watch::Receiver<bool>,
) -> Result<(), kurrentdb::Error> {
    let filter = SubscriptionFilter::on_stream_name()
        .add_prefix("exercise-")
        .add_prefix("workoutplan-")
        .add_prefix("session-");
    let start = match from {
        Some(p) => StreamPosition::Position(p), // exclusive: resumes after p
        None => StreamPosition::Start,
    };
    let options = SubscribeToAllOptions::default()
        .position(start)
        .filter(filter)
        .retry_options(RetryOptions::default().retry_forever());
    let mut sub = client.subscribe_to_all(&options).await;

    loop {
        tokio::select! {
            _ = shutdown.changed() => break,
            msg = sub.next_subscription_event() => match msg? {
                SubscriptionEvent::EventAppeared(resolved) => {
                    let e = resolved.get_original_event();
                    let env = Envelope {
                        stream: e.stream_id().to_string(),
                        event_type: e.event_type.clone(),
                        revision: e.revision,
                        position: e.position,
                        data: e.data.to_vec(),
                    };
                    if tx.send(env).await.is_err() {
                        break; // the projection side is gone
                    }
                }
                SubscriptionEvent::CaughtUp(_) => println!("caught up, now live"),
                SubscriptionEvent::Checkpoint(p) => println!("checkpoint {p}"),
                _ => {}
            },
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new("kurrentdb://localhost:2113?tls=false".parse()?)?;
    let (tx, mut rx) = mpsc::channel(256);
    let (stop_tx, stop_rx) = watch::channel(false);

    let sub = tokio::spawn(run_subscription(client, None, tx, stop_rx));
    let projector = tokio::spawn(async move {
        let mut n = 0u64;
        while let Some(env) = rx.recv().await {
            n += 1;
            println!("{} {} {}", env.stream, env.event_type, env.revision);
        }
        n
    });

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = tokio::time::sleep(Duration::from_secs(5)) => {}
    }
    let _ = stop_tx.send(true);
    sub.await??;
    let n = projector.await?; // ends when `tx` was dropped by run_subscription
    println!("projected {n}");
    Ok(())
}
```

In the capstone, send your port's `RecordedEvent` (built with `to_recorded` from the previous section) instead of this raw `Envelope`. Then projections see the same type as in M3.

What each piece does:

- **`subscribe_to_all(&options).await`** returns a `Subscription` at once. Like the client, it connects lazily on the first `next…` call.
- **`SubscriptionFilter::on_stream_name().add_prefix(..)`** filters on the server. Only matching events cross the network. `on_event_type()` filters by event type instead; `.regex(..)` takes a regular expression; `.exclude_system_events()` drops `$`-prefixed types. Server-side filters work only on `$all`.
- **`.position(StreamPosition::Position(p))`** resumes after checkpoint `p`. The start is **exclusive**.
- **`.retry_options(RetryOptions::default().retry_forever())`** makes the subscription reconnect after a dropped connection, from the last position it saw. Without it, a dropped connection ends the loop with an error.
- **`next_subscription_event()`** yields `SubscriptionEvent`s: `EventAppeared(ResolvedEvent)`, `CaughtUp(..)` (history replay done; needs server 23.10+), `Checkpoint(Position)` (sent periodically when a filter skips many events — save it so a restart does not rescan them), `Confirmed(..)`, and others. `next()` is a shortcut that returns only events.
- **The `select!` with shutdown** ends the loop. Dropping the subscription closes the gRPC stream. As lesson 08 warned, `next_subscription_event` is not documented as cancellation safe; here that is fine because we drop the subscription right after.
- **The bounded `mpsc`** between subscription and projection gives back-pressure. If projections are slow, the subscription stops pulling, and KurrentDB buffers on its side.

To subscribe to one stream instead, use `client.subscribe_to_stream(name, &SubscribeToStreamOptions::default().start_from(StreamPosition::Start))`. Its default start is `End` (live only), unlike `$all`'s default of `Start`.

## Persistent subscriptions, briefly

```rust,ignore
client.create_persistent_subscription_to_all("pr-notifier", &Default::default()).await?;
let mut sub = client
    .subscribe_to_persistent_subscription_to_all("pr-notifier", &Default::default())
    .await?;
loop {
    let event = sub.next().await?;
    // side effect...
    sub.ack(&event).await?;            // or sub.nack(&event, NakAction::Retry, "reason")
}
```

The server tracks the group's position and redelivers un-acked events. Use them for side effects that can run in parallel, not for ordered read models (lesson 10).

## Testing against a real server

Unit tests use the in-memory store. A few integration tests should hit KurrentDB, because only a real server proves your error mapping and serialization. Gate them so `cargo test` stays green without Docker:

```rust,ignore
#[tokio::test]
#[ignore = "needs KurrentDB: docker compose up -d, then cargo test -- --ignored"]
async fn appends_and_conflicts_against_kurrentdb() { /* ... */ }
```

Use a fresh UUID in every stream name, so tests never collide and never need cleanup.

Further reading: [docs.rs/kurrentdb](https://docs.rs/kurrentdb/1.2.0/kurrentdb/), [Rust client: catch-up subscriptions](https://docs.kurrent.io/clients/rust/v1.2/subscriptions), [Rust client: persistent subscriptions](https://docs.kurrent.io/clients/rust/v1.0/persistent-subscriptions), [client source on GitHub](https://github.com/kurrent-io/KurrentDB-Client-Rust).

## Key points

- `kurrentdb` 1.2.0: create one `Client` inside the tokio runtime and clone it; it connects lazily.
- Append with `AppendToStreamOptions::default().stream_state(..)`; always set it for aggregate streams. Set event ids with `.id(..)`, metadata with `.metadata_as_json(..)`.
- `next_expected_version` is the last written revision; feed it to the next `StreamRevision`.
- A missing stream reads as `Error::ResourceNotFound`; map it to empty history. Map `WrongExpectedVersion` to your port's `StoreError::WrongExpectedRevision`.
- `subscribe_to_all` with a stream-prefix filter, `retry_forever`, and an exclusive resume position feeds projections; stop it with `select!` on a shutdown signal.
- Gate real-server tests with `#[ignore]` and unique stream names.
