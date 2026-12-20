# Lesson 10 — Testing an event-sourced service

**What you will learn**

- What to test at each layer, and which tests need Docker.
- Given-when-then tests for deciders, and fixtures that keep them short.
- Contract tests: one test suite, run against the in-memory and the KurrentDB adapter.
- Integration tests against Docker Compose, and when `testcontainers` is the better choice.
- How to test eventually consistent code without `sleep`.

## The shape of the suite

Most tests should be fast and pure. A few must touch real infrastructure. Plan the split on purpose.

| Layer | What you test | Tool | Docker? | Speed |
|---|---|---|---|---|
| Domain | `decide` / `evolve` rules | given-when-then, `proptest` | no | µs |
| Projection logic | event → read-model change, idempotency | plain unit tests | no | µs |
| Application | load → decide → append, retries | in-memory adapters, fakes | no | ms |
| HTTP | routes, status codes, headers, JSON | `oneshot` + in-memory adapters | no | ms |
| Adapters | KurrentDB and Postgres behaviour | contract tests, `#[sqlx::test]` | yes | 10–100 ms |
| End to end | the binary, wired for real | a few smoke tests | yes | seconds |

> **Coming from Spring Boot:** the HTTP row replaces `@WebMvcTest` with `MockMvc`, and the adapter row replaces `@DataJpaTest` with Testcontainers. There is no application context to start: you build exactly the object graph each test needs, by hand, in a few lines.

## Domain: given-when-then

You already have the tool. In week 2 you wrote one generic helper on your `Aggregate` trait:

```rust
use std::fmt::Debug;

/// The parts of week 2's `Aggregate` trait this helper needs.
pub trait Aggregate {
    type Command;
    type Event;
    type Error;
    type State: Default;

    fn decide(state: &Self::State, command: Self::Command)
    -> Result<Vec<Self::Event>, Self::Error>;
    fn evolve(state: Self::State, event: &Self::Event) -> Self::State;
}

/// Week 2's helper: given history, when command, then this outcome.
pub fn given_when_then<A: Aggregate>(
    given: &[A::Event],
    when: A::Command,
    then: Result<Vec<A::Event>, A::Error>,
) where
    A::Event: PartialEq + Debug,
    A::Error: PartialEq + Debug,
{
    let state = given.iter().fold(A::State::default(), A::evolve);
    assert_eq!(A::decide(&state, when), then);
}
```

Week 5 adds nothing to the domain, so this helper still covers every rule. A test is one history, one command, one expected outcome. Continuing the same file:

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    SessionStarted,
    SetLogged { reps: u16 },
    SessionCompleted,
}

pub enum Command {
    LogSet { reps: u16 },
    Complete,
}

#[derive(Debug, PartialEq)]
pub enum SessionError {
    NotFound,
    NotInProgress,
}

#[derive(Default)]
pub struct State {
    started: bool,
    completed: bool,
}

pub struct WorkoutSession;

impl Aggregate for WorkoutSession {
    type Command = Command;
    type Event = Event;
    type Error = SessionError;
    type State = State;

    fn decide(s: &State, c: Command) -> Result<Vec<Event>, SessionError> {
        match (s.started, s.completed, c) {
            (false, _, _) => Err(SessionError::NotFound),
            (_, true, Command::Complete) => Ok(vec![]), // already done: no events
            (_, true, Command::LogSet { .. }) => Err(SessionError::NotInProgress),
            (_, _, Command::LogSet { reps }) => Ok(vec![Event::SetLogged { reps }]),
            (_, _, Command::Complete) => Ok(vec![Event::SessionCompleted]),
        }
    }

    fn evolve(mut s: State, e: &Event) -> State {
        match e {
            Event::SessionStarted => s.started = true,
            Event::SessionCompleted => s.completed = true,
            Event::SetLogged { .. } => {}
        }
        s
    }
}

#[test]
fn logs_a_set_in_a_started_session() {
    given_when_then::<WorkoutSession>(
        &[Event::SessionStarted],
        Command::LogSet { reps: 5 },
        Ok(vec![Event::SetLogged { reps: 5 }]),
    );
}

#[test]
fn rejects_sets_after_completion() {
    given_when_then::<WorkoutSession>(
        &[Event::SessionStarted, Event::SessionCompleted],
        Command::LogSet { reps: 5 },
        Err(SessionError::NotInProgress),
    );
}
```

No mocks, no async, no setup. Reps are already valid here: in Liftlog, `Reps::try_from` rejects zero before `decide` runs (week 2, "parse, don't validate").

The exercise `architecture::Scenario` is the same helper in fluent form: `given(..).when(..).then(..)`. Splitting the steps lets a failure say whether the history, the command, or the expectation was wrong, and lets you add `then_error` without wrapping errors in `Err(..)`. Port it to `liftlog-domain` if you prefer it; do not keep two helpers.

### Fixtures

Real events have many fields: ids, timestamps, names. Tests should only mention what matters to the rule. Use small builder functions with defaults:

```rust
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct SetLogged {
    pub session_id: Uuid,
    pub set_id: Uuid,
    pub exercise_id: Uuid,
    pub set_number: u16,
    pub reps: u16,
    pub load_grams: u32,
}

pub mod fixtures {
    use super::*;

    pub const SESSION: Uuid = Uuid::from_u128(0x5e55_1011);
    pub const SQUAT: Uuid = Uuid::from_u128(0x5_0a7);

    pub fn set(set_number: u16) -> SetLogged {
        SetLogged {
            session_id: SESSION,
            set_id: Uuid::from_u128(0x5e7_0000 + u128::from(set_number)),
            exercise_id: SQUAT,
            set_number,
            reps: 5,
            load_grams: 100_000,
        }
    }

    pub fn heavy_single(set_number: u16, load_grams: u32) -> SetLogged {
        SetLogged {
            reps: 1,
            load_grams,
            ..set(set_number)
        }
    }
}
```

Struct update syntax (`..set(set_number)`) keeps each variation to one line. Fixed ids (`Uuid::from_u128`) make failures readable and deterministic. Put fixtures in a `#[cfg(test)]` module, or in a `testing` module behind a Cargo feature when other crates need them.

## Projections: test idempotency explicitly

For every projection, test the property that lesson 07 relies on: **applying an event twice equals applying it once**, given the checkpoint guard. The exercise `projections::redelivery_after_crash_gives_the_same_result` is that test. With `proptest` (week 2), generate random event sequences and random redelivery points, and assert the final read model is identical.

## Application and HTTP: in-memory adapters

Build the real router with in-memory adapters and drive it with `oneshot`. This covers routing, extraction, error mapping, idempotency keys, and the command handler, in milliseconds.

For failure paths, write small **fakes**: an adapter that returns `Unavailable`, or one that injects a concurrency conflict once (see `RacyRepo` in the `architecture` exercise tests). A fake is a real implementation of the port with scripted behaviour. Prefer fakes to mocking libraries: they are plain Rust and survive refactors.

## Contract tests: one suite, two adapters

Your in-memory event store is only useful if it behaves like KurrentDB. Prove it: write the behaviour once, as a generic async function, and run it against both adapters.

```rust
use std::collections::HashMap;
use std::sync::Mutex;

pub trait Store {
    fn append(&self, stream: &str, expected: Option<u64>, n: usize) -> Result<u64, String>;
}

#[derive(Default)]
pub struct InMemory(Mutex<HashMap<String, u64>>);

impl Store for InMemory {
    fn append(&self, stream: &str, expected: Option<u64>, n: usize) -> Result<u64, String> {
        let mut streams = self.0.lock().unwrap();
        let actual = streams.get(stream).copied();
        if actual != expected {
            return Err(format!("expected {expected:?}, actual {actual:?}"));
        }
        let next = actual.map_or(n as u64 - 1, |r| r + n as u64);
        streams.insert(stream.to_owned(), next);
        Ok(next)
    }
}

/// The contract. Every adapter must pass it.
pub fn store_contract(store: &impl Store, stream: &str) {
    assert_eq!(
        store.append(stream, None, 2),
        Ok(1),
        "new stream starts at 0"
    );
    assert!(
        store.append(stream, None, 1).is_err(),
        "no-stream on existing stream"
    );
    assert!(store.append(stream, Some(0), 1).is_err(), "stale revision");
    assert_eq!(store.append(stream, Some(1), 1), Ok(2));
}

#[test]
fn in_memory_store_honours_the_contract() {
    store_contract(&InMemory::default(), "session-1");
}
```

In the capstone, the contract is `async` and generic over your `EventStore` port. The KurrentDB test calls the same function with a KurrentDB adapter and a **unique stream name** (`session-<new uuid>`), so runs never collide. When the two adapters disagree, the contract test tells you which one lies.

## Integration tests with Docker Compose

Integration tests live in `crates/<name>/tests/*.rs`. Cargo compiles each file as a separate crate that sees only your public API.

```rust,ignore
// crates/liftlog-api/tests/read_your_writes.rs
#[tokio::test]
#[ignore = "needs `docker compose up -d` (KurrentDB + Postgres)"]
async fn logged_set_appears_in_history() {
    let config = liftlog_api::Config::from_env().expect("DATABASE_URL and KURRENTDB_URL");
    let app = liftlog_api::build_app(&config).await.expect("app");   // real adapters
    let athlete = uuid::Uuid::new_v4();                                // isolates this test
    // POST /sessions, POST /sessions/{id}/sets, then
    // GET /athletes/{athlete}/sessions?min_position=<from the POST response>
    // ... assert the set is there
}
```

It is marked `ignore` here because it needs the capstone crates. The pattern:

- `#[ignore = "reason"]` keeps `cargo test` fast and Docker-free. Run the slow tests with `cargo test -- --ignored` after `docker compose up -d --wait`.
- Build the **real** app with real adapters, and still use `oneshot`. You test everything except the TCP socket, with no HTTP client crate.
- **Isolate by data, not by cleanup.** Each test creates its own athlete and session ids. Tests then run in parallel against one database without truncating tables.
- Use `min_position` (or poll the checkpoint) to wait for projections. Never `sleep(500ms)` and hope.

### `testcontainers` versus Compose

| | Docker Compose | `testcontainers` |
|---|---|---|
| Who starts containers | you, once (`docker compose up`) | each test run, from Rust code |
| Isolation | shared; isolate by unique ids | a fresh container per test or per suite |
| Speed | fast after first start | pays container start-up (seconds) |
| Same setup for local dev | yes | no |
| CI | a `services:` block or `compose up` step | needs a Docker socket |

The course uses Compose: the same `docker-compose.yml` serves development and tests. Reach for `testcontainers` when tests need a pristine server, a specific version, or to break the server on purpose (stop it mid-test to test reconnects).

## Testing time and eventual consistency

Two tools replace `sleep` in tests:

1. **Paused time.** `#[tokio::test(start_paused = true)]` (tokio feature `test-util`) freezes the clock. When every task is waiting on a timer, tokio jumps straight to the next one. A test of a 30-second backoff runs in microseconds and asserts exact durations. The `resilience` exercises use this.
2. **Polling with a deadline** for real infrastructure:

```rust
use std::future::Future;
use std::time::Duration;

/// Retry `check` until it returns `Some`, or panic after `timeout`.
pub async fn eventually<T, F, Fut>(timeout: Duration, mut check: F) -> T
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Option<T>>,
{
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        if let Some(value) = check().await {
            return value;
        }
        if tokio::time::Instant::now() >= deadline {
            panic!("condition not met within {timeout:?}");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
```

`eventually` returns as soon as the condition holds, so a fast projection makes a fast test. The timeout only bounds the failure case.

> **Pitfall:** A test that passes with `sleep(100ms)` on your laptop fails on a busy CI runner. Every sleep in a test is a future flaky test. Wait for a condition, never for a duration.

## Exercises

`exercises/src/architecture.rs` exercise 1 — `Scenario`, the fluent form of week 2's `given_when_then`. Every module in the exercises crate uses `oneshot` for HTTP tests, and `resilience` uses paused time.

**Key points**

- Most tests are pure: week 2's `given_when_then` for aggregates, plain unit tests for projection logic.
- Test the HTTP layer in-process with `oneshot` and in-memory adapters or fakes.
- Contract tests run one generic suite against every adapter of a port.
- Integration tests use real adapters, unique ids per test, and `#[ignore]` (or an env gate) to keep `cargo test` Docker-free.
- Replace `sleep` with paused time for timers and `eventually`-style polling for infrastructure.
