//! An async, in-memory event store with the same semantics as KurrentDB:
//! expected revisions, idempotent appends, a global `$all` log, catch-up
//! subscriptions, correlation/causation metadata, async projections, and a
//! command handler that retries on conflicts.
//!
//! No database needed. Lessons: `10-event-sourcing-in-depth.md`,
//! `11-kurrentdb-with-rust.md`.
#![allow(unused_variables, unused_mut, dead_code)]

use std::sync::{Arc, Mutex};

use tokio::sync::{mpsc, watch};
use uuid::Uuid;

/// What the writer believes about the stream before it appends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedRevision {
    /// No check.
    Any,
    /// The stream must not exist yet.
    NoStream,
    /// The stream must have at least one event.
    StreamExists,
    /// The last event in the stream must have exactly this revision.
    Exact(u64),
}

/// Exercise 1 — The optimistic concurrency check.
///
/// `actual` is the revision of the stream's last event, or `None` if the
/// stream does not exist. Return `true` if the append may go ahead.
///
/// - `satisfies(Any, _)` → `true`
/// - `satisfies(NoStream, None)` → `true`, `satisfies(NoStream, Some(0))` → `false`
/// - `satisfies(StreamExists, Some(_))` → `true`
/// - `satisfies(Exact(3), Some(3))` → `true`, `satisfies(Exact(0), None)` → `false`
///
/// Difficulty: ★☆☆
pub fn satisfies(expected: ExpectedRevision, actual: Option<u64>) -> bool {
    todo!()
}

/// Correlation and causation ids. The Rust fields are snake_case. In the
/// capstone's JSON metadata they are written as `$correlationId` and
/// `$causationId` (KurrentDB's convention) with `#[serde(rename = "...")]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata {
    pub correlation_id: Uuid,
    pub causation_id: Uuid,
}

impl Metadata {
    /// Exercise 2a — Metadata for an event caused directly by a command.
    ///
    /// The command starts a new conversation: both ids are the command id.
    ///
    /// Difficulty: ★☆☆
    pub fn for_command(command_id: Uuid) -> Self {
        todo!()
    }

    /// Exercise 2b — Metadata for an event caused by another event
    /// (for example, a process manager reacting to `SessionCompleted`).
    ///
    /// Keep the parent's correlation id. The causation id is the parent's
    /// **event id**.
    ///
    /// Difficulty: ★☆☆
    pub fn caused_by(parent: &RecordedEvent) -> Self {
        todo!()
    }
}

/// An event to append. `id` is chosen by the writer, which makes retries idempotent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventData {
    pub id: Uuid,
    pub event_type: String,
    pub payload: String,
    pub metadata: Metadata,
}

impl EventData {
    /// Creates an event with a fresh random id. Done.
    pub fn new(event_type: &str, payload: &str, metadata: Metadata) -> Self {
        Self {
            id: Uuid::new_v4(),
            event_type: event_type.to_string(),
            payload: payload.to_string(),
            metadata,
        }
    }
}

/// An event as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEvent {
    pub stream: String,
    /// 0-based position inside its stream.
    pub revision: u64,
    /// 0-based position in the global `$all` log.
    pub position: u64,
    pub id: Uuid,
    pub event_type: String,
    pub payload: String,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppendError {
    EmptyBatch,
    WrongExpectedVersion {
        stream: String,
        expected: ExpectedRevision,
        actual: Option<u64>,
    },
}

/// A cheap-to-clone handle to an in-memory store. Clones share the same data.
///
/// Design notes:
/// - Keep all state behind one `std::sync::Mutex`. Never hold the guard across
///   an `.await`. The methods are `async` to match the real store's shape.
/// - For Exercise 5 you also need a `tokio::sync::broadcast::Sender` that
///   publishes every newly appended event.
#[derive(Clone)]
pub struct InMemoryEventStore {
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    // TODO: your fields. Suggestion: the global log `Vec<RecordedEvent>`,
    // a `HashMap<String, Vec<u64>>` from stream name to global positions,
    // and a broadcast sender.
}

impl Default for InMemoryEventStore {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryEventStore {
    pub fn new() -> Self {
        todo!()
    }

    /// Exercise 3 — Append with optimistic concurrency, and read back.
    ///
    /// - Empty `events` → `Err(EmptyBatch)`.
    /// - If `satisfies(expected, actual)` is false → `Err(WrongExpectedVersion)`.
    /// - Otherwise write all events atomically. Each gets the next stream
    ///   revision and the next global position.
    /// - Return the revision of the last written event.
    ///
    /// Exercise 4 — Idempotent appends (same method, extra rule).
    ///
    /// A client may resend a batch after a timeout, not knowing if the first
    /// try succeeded. Before the concurrency check, look at the events that
    /// would follow `expected`: from revision 0 for `NoStream`, from `n + 1`
    /// for `Exact(n)`. If the stored events there have the batch's ids, in
    /// order, write nothing and return `Ok` with the revision of the last
    /// matching event. (For `Any` and `StreamExists`, KurrentDB only tries its
    /// best; here, matching the batch anywhere in the stream is enough.)
    ///
    /// The same ids with a *different* expected revision are not a retry:
    /// the normal concurrency check applies.
    ///
    /// Difficulty: ★★☆ (Exercise 3), ★★☆ (Exercise 4)
    pub async fn append(
        &self,
        stream: &str,
        expected: ExpectedRevision,
        events: Vec<EventData>,
    ) -> Result<u64, AppendError> {
        todo!()
    }

    /// Part of Exercise 3. All events of one stream, oldest first. Unknown
    /// stream → empty `Vec`.
    pub async fn read_stream(&self, stream: &str) -> Vec<RecordedEvent> {
        todo!()
    }

    /// Part of Exercise 3. Up to `max` events from the global log, starting at
    /// position `from` (inclusive).
    pub async fn read_all(&self, from: u64, max: usize) -> Vec<RecordedEvent> {
        todo!()
    }

    /// Exercise 5 — A catch-up subscription to `$all`.
    ///
    /// Return a receiver that yields every event with `position >= from` (inclusive here;
    /// KurrentDB's start position is exclusive), in
    /// position order, with **no gaps and no duplicates**: first the history,
    /// then live events as they are appended. Keep going until the receiver is
    /// dropped.
    ///
    /// The hard parts:
    /// - The race between "read history" and "start listening". Subscribe to
    ///   the broadcast while holding the store lock, or de-duplicate by
    ///   position.
    /// - A slow subscriber. If the broadcast receiver reports `Lagged`, fall
    ///   back to `read_all` from the next position you expect, then continue.
    ///   Use a broadcast capacity of 1024 or less, so the lag test really lags.
    ///
    /// Must be called inside a tokio runtime (it spawns a task).
    ///
    /// Stretch: optional this week. The capstone uses KurrentDB's own
    /// subscription, so you can skip this and come back later.
    ///
    /// Difficulty: ★★★
    pub fn subscribe_all(&self, from: u64) -> mpsc::Receiver<RecordedEvent> {
        todo!()
    }
}

/// A read model fed by a subscription.
pub trait Projection {
    /// The position of the last event this projection applied.
    fn checkpoint(&self) -> Option<u64>;
    /// Apply one event and advance the checkpoint to `event.position`.
    fn apply(&mut self, event: &RecordedEvent);
}

/// Exercise 6 — An async projection runner.
///
/// Feed events from `events` into `projection` until one of these happens:
/// the channel closes, `shutdown` becomes `true`, or the shutdown sender is
/// dropped.
///
/// Delivery is at-least-once, so the runner must skip any event whose
/// position is at or below the projection's checkpoint.
///
/// Use `tokio::select!`. Both `mpsc::Receiver::recv` and
/// `watch::Receiver::changed` are cancellation safe.
///
/// Difficulty: ★★☆
pub async fn run_projection<P: Projection>(
    projection: &mut P,
    mut events: mpsc::Receiver<RecordedEvent>,
    mut shutdown: watch::Receiver<bool>,
) {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    /// `decide` refused the command (a domain rule).
    Rejected(String),
    /// Every attempt hit a concurrency conflict.
    Conflict { attempts: u32 },
}

/// Exercise 7 — The imperative shell: load, decide, append, retry.
///
/// For each attempt, up to `max_attempts` (treat `0` as `1`):
/// 1. Read the stream.
/// 2. Expected revision = the last event's revision, or `NoStream` if empty.
/// 3. Call `decide(&history)`. `Err(reason)` → return `Rejected(reason)`.
///    `Ok(vec![])` → return `Ok(None)` without writing.
/// 4. Turn each `(event_type, payload)` into an `EventData` with
///    `Metadata::for_command(command_id)`.
/// 5. Append. `Ok(rev)` → return `Ok(Some(rev))`. On `WrongExpectedVersion`,
///    try again from step 1.
///
/// After the last failed attempt, return `Conflict { attempts }`.
///
/// Difficulty: ★★★
pub async fn execute<D>(
    store: &InMemoryEventStore,
    stream: &str,
    command_id: Uuid,
    max_attempts: u32,
    decide: D,
) -> Result<Option<u64>, CommandError>
where
    D: Fn(&[RecordedEvent]) -> Result<Vec<(String, String)>, String>,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::time::Duration;
    use tokio::time::timeout;

    fn meta() -> Metadata {
        Metadata::for_command(Uuid::new_v4())
    }

    fn ev(t: &str) -> EventData {
        EventData::new(t, "{}", meta())
    }

    #[test]
    fn satisfies_table() {
        use ExpectedRevision::*;
        assert!(satisfies(Any, None));
        assert!(satisfies(Any, Some(9)));
        assert!(satisfies(NoStream, None));
        assert!(!satisfies(NoStream, Some(0)));
        assert!(satisfies(StreamExists, Some(0)));
        assert!(!satisfies(StreamExists, None));
        assert!(satisfies(Exact(3), Some(3)));
        assert!(!satisfies(Exact(3), Some(4)));
        assert!(!satisfies(Exact(0), None));
    }

    #[test]
    fn metadata_chain() {
        let cmd = Uuid::new_v4();
        let m = Metadata::for_command(cmd);
        assert_eq!(m.correlation_id, cmd);
        assert_eq!(m.causation_id, cmd);

        let parent = RecordedEvent {
            stream: "session-1".into(),
            revision: 4,
            position: 10,
            id: Uuid::new_v4(),
            event_type: "SessionCompleted".into(),
            payload: "{}".into(),
            metadata: m,
        };
        let child = Metadata::caused_by(&parent);
        assert_eq!(child.correlation_id, cmd);
        assert_eq!(child.causation_id, parent.id);
    }

    #[tokio::test]
    async fn append_and_read_stream() {
        let store = InMemoryEventStore::new();
        let rev = store
            .append(
                "session-a",
                ExpectedRevision::NoStream,
                vec![ev("SessionStarted"), ev("SetLogged")],
            )
            .await;
        assert_eq!(rev, Ok(1));
        let rev = store
            .append(
                "session-a",
                ExpectedRevision::Exact(1),
                vec![ev("SessionCompleted")],
            )
            .await;
        assert_eq!(rev, Ok(2));

        let events = store.read_stream("session-a").await;
        let types: Vec<&str> = events.iter().map(|e| e.event_type.as_str()).collect();
        assert_eq!(types, ["SessionStarted", "SetLogged", "SessionCompleted"]);
        let revs: Vec<u64> = events.iter().map(|e| e.revision).collect();
        assert_eq!(revs, [0, 1, 2]);
        assert!(events.iter().all(|e| e.stream == "session-a"));
        assert!(store.read_stream("session-missing").await.is_empty());
    }

    #[tokio::test]
    async fn append_rejects_wrong_expected_and_empty() {
        let store = InMemoryEventStore::new();
        store
            .append("s-1", ExpectedRevision::Any, vec![ev("A")])
            .await
            .unwrap();
        assert_eq!(
            store
                .append("s-1", ExpectedRevision::NoStream, vec![ev("B")])
                .await,
            Err(AppendError::WrongExpectedVersion {
                stream: "s-1".into(),
                expected: ExpectedRevision::NoStream,
                actual: Some(0),
            })
        );
        assert_eq!(
            store
                .append("s-2", ExpectedRevision::StreamExists, vec![ev("B")])
                .await,
            Err(AppendError::WrongExpectedVersion {
                stream: "s-2".into(),
                expected: ExpectedRevision::StreamExists,
                actual: None,
            })
        );
        assert_eq!(
            store.append("s-1", ExpectedRevision::Any, Vec::new()).await,
            Err(AppendError::EmptyBatch)
        );
        assert_eq!(store.read_stream("s-1").await.len(), 1);
    }

    #[tokio::test]
    async fn global_positions_span_streams() {
        let store = InMemoryEventStore::new();
        store
            .append("a-1", ExpectedRevision::Any, vec![ev("A1"), ev("A2")])
            .await
            .unwrap();
        store
            .append("b-1", ExpectedRevision::Any, vec![ev("B1")])
            .await
            .unwrap();
        store
            .append("a-1", ExpectedRevision::Any, vec![ev("A3")])
            .await
            .unwrap();

        let all = store.read_all(0, 100).await;
        let summary: Vec<(u64, &str, u64)> = all
            .iter()
            .map(|e| (e.position, e.stream.as_str(), e.revision))
            .collect();
        assert_eq!(
            summary,
            [(0, "a-1", 0), (1, "a-1", 1), (2, "b-1", 0), (3, "a-1", 2)]
        );

        let page = store.read_all(1, 2).await;
        assert_eq!(page.iter().map(|e| e.position).collect::<Vec<_>>(), [1, 2]);
        assert!(store.read_all(10, 5).await.is_empty());
    }

    #[tokio::test]
    async fn idempotent_retry_writes_nothing() {
        let store = InMemoryEventStore::new();
        let batch = vec![ev("PlanDrafted"), ev("PlannedExerciseAdded")];
        assert_eq!(
            store
                .append("workoutplan-1", ExpectedRevision::NoStream, batch.clone())
                .await,
            Ok(1)
        );
        // Same ids, same expected revision: a retry after a lost ack.
        assert_eq!(
            store
                .append("workoutplan-1", ExpectedRevision::NoStream, batch)
                .await,
            Ok(1)
        );
        assert_eq!(store.read_stream("workoutplan-1").await.len(), 2);
        assert_eq!(store.read_all(0, 10).await.len(), 2);
    }

    #[tokio::test]
    async fn idempotent_retry_in_the_middle_of_a_stream() {
        let store = InMemoryEventStore::new();
        store
            .append("p-1", ExpectedRevision::NoStream, vec![ev("A")])
            .await
            .unwrap();
        let second = vec![ev("B"), ev("C")];
        store
            .append("p-1", ExpectedRevision::Exact(0), second.clone())
            .await
            .unwrap();
        store
            .append("p-1", ExpectedRevision::Exact(2), vec![ev("D")])
            .await
            .unwrap();
        assert_eq!(
            store
                .append("p-1", ExpectedRevision::Exact(0), second)
                .await,
            Ok(2)
        );
        assert_eq!(store.read_stream("p-1").await.len(), 4);
    }

    #[tokio::test]
    async fn same_ids_with_another_expected_revision_conflict() {
        let store = InMemoryEventStore::new();
        let first = vec![ev("A")];
        store
            .append("p-3", ExpectedRevision::NoStream, first.clone())
            .await
            .unwrap();
        store
            .append("p-3", ExpectedRevision::Exact(0), vec![ev("B")])
            .await
            .unwrap();
        // `first` sits at revision 0, but `Exact(0)` asks about revision 1.
        assert_eq!(
            store.append("p-3", ExpectedRevision::Exact(0), first).await,
            Err(AppendError::WrongExpectedVersion {
                stream: "p-3".into(),
                expected: ExpectedRevision::Exact(0),
                actual: Some(1),
            })
        );
        assert_eq!(store.read_stream("p-3").await.len(), 2);
    }

    #[tokio::test]
    async fn new_ids_are_not_treated_as_duplicates() {
        let store = InMemoryEventStore::new();
        store
            .append("p-2", ExpectedRevision::NoStream, vec![ev("A")])
            .await
            .unwrap();
        assert!(matches!(
            store
                .append("p-2", ExpectedRevision::NoStream, vec![ev("A")])
                .await,
            Err(AppendError::WrongExpectedVersion { .. })
        ));
    }

    async fn collect(rx: &mut mpsc::Receiver<RecordedEvent>, n: usize) -> Vec<u64> {
        let mut out = Vec::with_capacity(n);
        timeout(Duration::from_secs(10), async {
            while out.len() < n {
                let e = rx.recv().await.expect("subscription ended early");
                out.push(e.position);
            }
        })
        .await
        .expect("timed out waiting for events");
        out
    }

    #[tokio::test]
    async fn catch_up_then_live() {
        let store = InMemoryEventStore::new();
        for _ in 0..3 {
            store
                .append("session-x", ExpectedRevision::Any, vec![ev("SetLogged")])
                .await
                .unwrap();
        }
        let mut rx = store.subscribe_all(0);
        store
            .append(
                "session-y",
                ExpectedRevision::Any,
                vec![ev("SetLogged"), ev("SetLogged")],
            )
            .await
            .unwrap();
        assert_eq!(collect(&mut rx, 5).await, [0, 1, 2, 3, 4]);
    }

    #[tokio::test]
    async fn catch_up_from_a_position() {
        let store = InMemoryEventStore::new();
        for _ in 0..5 {
            store
                .append("s-1", ExpectedRevision::Any, vec![ev("E")])
                .await
                .unwrap();
        }
        let mut rx = store.subscribe_all(3);
        assert_eq!(collect(&mut rx, 2).await, [3, 4]);
        let mut late = store.subscribe_all(10);
        for _ in 0..7 {
            store
                .append("s-1", ExpectedRevision::Any, vec![ev("E")])
                .await
                .unwrap();
        }
        assert_eq!(collect(&mut late, 2).await, [10, 11]);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn catch_up_has_no_gaps_under_concurrent_writes() {
        let store = InMemoryEventStore::new();
        let writer = {
            let store = store.clone();
            tokio::spawn(async move {
                for i in 0..600u32 {
                    let stream = format!("session-{}", i % 3);
                    store
                        .append(&stream, ExpectedRevision::Any, vec![ev("SetLogged")])
                        .await
                        .unwrap();
                    if i % 10 == 0 {
                        tokio::task::yield_now().await;
                    }
                }
            })
        };
        tokio::task::yield_now().await;
        let mut rx = store.subscribe_all(0);
        let got = collect(&mut rx, 600).await;
        writer.await.unwrap();
        assert_eq!(got, (0..600).collect::<Vec<u64>>());
    }

    #[tokio::test]
    async fn catch_up_survives_a_lagging_subscriber() {
        let store = InMemoryEventStore::new();
        let mut rx = store.subscribe_all(0);
        // No await points between appends that actually yield: on this
        // single-threaded runtime the subscriber cannot run until we are done.
        for _ in 0..5000 {
            store
                .append("session-z", ExpectedRevision::Any, vec![ev("SetLogged")])
                .await
                .unwrap();
        }
        assert_eq!(
            collect(&mut rx, 5000).await,
            (0..5000).collect::<Vec<u64>>()
        );
    }

    #[derive(Default)]
    struct SetsPerStream {
        counts: HashMap<String, u64>,
        checkpoint: Option<u64>,
        applied: u64,
    }

    impl Projection for SetsPerStream {
        fn checkpoint(&self) -> Option<u64> {
            self.checkpoint
        }

        fn apply(&mut self, event: &RecordedEvent) {
            if event.event_type == "SetLogged" {
                *self.counts.entry(event.stream.clone()).or_default() += 1;
            }
            self.applied += 1;
            self.checkpoint = Some(event.position);
        }
    }

    fn recorded(position: u64, stream: &str, event_type: &str) -> RecordedEvent {
        RecordedEvent {
            stream: stream.into(),
            revision: position,
            position,
            id: Uuid::new_v4(),
            event_type: event_type.into(),
            payload: "{}".into(),
            metadata: meta(),
        }
    }

    #[tokio::test]
    async fn projection_runs_until_channel_closes() {
        let (tx, rx) = mpsc::channel(16);
        let (_stop, shutdown) = watch::channel(false);
        tx.send(recorded(0, "session-1", "SetLogged"))
            .await
            .unwrap();
        tx.send(recorded(1, "session-1", "SessionCompleted"))
            .await
            .unwrap();
        tx.send(recorded(2, "session-2", "SetLogged"))
            .await
            .unwrap();
        drop(tx);
        let mut p = SetsPerStream::default();
        timeout(Duration::from_secs(5), run_projection(&mut p, rx, shutdown))
            .await
            .expect("runner did not stop when the channel closed");
        assert_eq!(p.counts["session-1"], 1);
        assert_eq!(p.counts["session-2"], 1);
        assert_eq!(p.checkpoint, Some(2));
    }

    #[tokio::test]
    async fn projection_skips_redelivered_events() {
        let (tx, rx) = mpsc::channel(16);
        let (_stop, shutdown) = watch::channel(false);
        for pos in [0, 1, 1, 0, 2, 2] {
            tx.send(recorded(pos, "session-1", "SetLogged"))
                .await
                .unwrap();
        }
        drop(tx);
        let mut p = SetsPerStream {
            checkpoint: Some(0),
            ..Default::default()
        };
        run_projection(&mut p, rx, shutdown).await;
        assert_eq!(p.applied, 2);
        assert_eq!(p.checkpoint, Some(2));
    }

    #[tokio::test(start_paused = true)]
    async fn projection_stops_on_shutdown() {
        let (tx, rx) = mpsc::channel(16);
        let (stop, shutdown) = watch::channel(false);
        tx.send(recorded(0, "session-1", "SetLogged"))
            .await
            .unwrap();
        let stopper = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            stop.send(true).unwrap();
        });
        let mut p = SetsPerStream::default();
        timeout(Duration::from_secs(5), run_projection(&mut p, rx, shutdown))
            .await
            .expect("runner ignored shutdown");
        stopper.await.unwrap();
        assert_eq!(p.applied, 1);
        drop(tx); // the sender stayed open the whole time
    }

    fn increment(history: &[RecordedEvent]) -> Result<Vec<(String, String)>, String> {
        let next = history.len() + 1;
        Ok(vec![("Incremented".to_string(), next.to_string())])
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn execute_has_no_lost_updates() {
        let store = InMemoryEventStore::new();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..20 {
            let store = store.clone();
            tasks.spawn(async move {
                let cmd = Uuid::new_v4();
                let rev = execute(&store, "counter-1", cmd, 100, increment)
                    .await
                    .unwrap();
                (cmd, rev)
            });
        }
        let mut commands = HashMap::new();
        while let Some(r) = tasks.join_next().await {
            let (cmd, rev) = r.unwrap();
            commands.insert(rev.unwrap(), cmd);
        }
        let events = store.read_stream("counter-1").await;
        let payloads: Vec<String> = events.iter().map(|e| e.payload.clone()).collect();
        let expected: Vec<String> = (1..=20).map(|n| n.to_string()).collect();
        assert_eq!(payloads, expected);
        for e in &events {
            assert_eq!(e.metadata.correlation_id, commands[&e.revision]);
        }
    }

    #[tokio::test]
    async fn execute_rejects_and_noops() {
        let store = InMemoryEventStore::new();
        let rejected = execute(&store, "plan-1", Uuid::new_v4(), 3, |_| {
            Err("plan is archived".to_string())
        })
        .await;
        assert_eq!(
            rejected,
            Err(CommandError::Rejected("plan is archived".into()))
        );
        let noop = execute(&store, "plan-1", Uuid::new_v4(), 3, |_| Ok(Vec::new())).await;
        assert_eq!(noop, Ok(None));
        assert!(store.read_stream("plan-1").await.is_empty());
    }

    #[tokio::test]
    async fn execute_gives_up_after_max_attempts() {
        let store = InMemoryEventStore::new();
        let interloper = store.clone();
        // Every time we decide, someone else writes first.
        let result = execute(&store, "plan-2", Uuid::new_v4(), 3, |history| {
            futures::executor::block_on(interloper.append(
                "plan-2",
                ExpectedRevision::Any,
                vec![ev("Interloper")],
            ))
            .unwrap();
            increment(history)
        })
        .await;
        assert_eq!(result, Err(CommandError::Conflict { attempts: 3 }));
        assert_eq!(store.read_stream("plan-2").await.len(), 3);
    }
}
