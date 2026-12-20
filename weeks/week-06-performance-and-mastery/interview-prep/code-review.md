# Code Review Exercise

## What you will learn

- To review Rust code the way a senior or staff interviewer expects: by risk, not by line order.
- To spot soundness bugs, async blocking, error-handling gaps, wasted allocation, and API design problems.
- To write review comments that are specific, prioritized, and actionable.

## How interviews run this round

You get 100–200 lines of plausible code and 30–45 minutes. You talk through problems while the interviewer watches. They score:

- **Prioritization.** Do you find the undefined behaviour and the data-loss bug before the naming nits?
- **Depth.** Do you explain *why* it is wrong and what happens in production?
- **Fixes.** Do you propose a concrete alternative, with its trade-off?
- **Tone.** Would a colleague want to receive your comments?

## Your task

The code below compiles. Its problems are about soundness, correctness, and design, not syntax. It is a personal-records projection for Liftlog: it consumes `SetLogged` events from a KurrentDB subscription and keeps each athlete's best estimated one-rep max.

1. Set a timer for 35 minutes. Do not run Clippy first. (Clippy finds two of the issues. Interviewers rarely give you a compiler.)
2. Write review comments as you would on a pull request. Tag each one **blocking**, **should fix**, or **nit**.
3. Order your comments by severity. Then open the answer key.

Assume: the subscription delivers events at least once, in order; the HTTP API calls `top_records` and `sample_key` from other tasks on a multi-threaded `tokio` runtime; the metrics endpoint reads `STATS` from another thread.

```rust
//! Personal-records projection for Liftlog.
//!
//! Subscribes to `SetLogged` events and keeps the best estimated
//! one-rep max (Epley) per athlete and exercise. A metrics endpoint
//! reads `STATS`, and the HTTP API reads `top_records`.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SetLogged {
    pub athlete_id: String,
    pub exercise_id: String,
    pub reps: u32,
    pub weight_kg: f64,
}

/// An event as delivered by the subscription.
#[derive(Debug, Clone)]
pub struct RawEvent {
    pub event_type: String,
    pub position: u64,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Record {
    pub best_1rm: f64,
    pub set_count: u64,
}

pub struct RecordsProjection {
    pub records: Arc<Mutex<HashMap<String, Record>>>,
    pub checkpoint: u64,
    pub checkpoint_file: String,
}

/// Number of events processed, exported as a metric.
pub struct Stats {
    processed: Cell<u64>,
}

// Required so that `Stats` can live in a `static`.
unsafe impl Sync for Stats {}

pub static STATS: Stats = Stats {
    processed: Cell::new(0),
};

impl Stats {
    pub fn incr(&self) {
        self.processed.set(self.processed.get() + 1);
    }

    pub fn get(&self) -> u64 {
        self.processed.get()
    }
}

/// Epley estimate of a one-rep max.
pub fn epley(weight_kg: f64, reps: u32) -> f64 {
    weight_kg * (1.0 + reps as f64 / 30.0)
}

fn key(athlete: &String, exercise: &String) -> String {
    athlete.clone() + ":" + &exercise.clone()
}

impl RecordsProjection {
    pub fn new(checkpoint_file: String) -> RecordsProjection {
        let checkpoint = std::fs::read_to_string(&checkpoint_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        RecordsProjection {
            records: Arc::new(Mutex::new(HashMap::new())),
            checkpoint,
            checkpoint_file,
        }
    }

    /// Applies a batch of events from the subscription.
    pub async fn handle_batch(&mut self, events: Vec<RawEvent>) -> Result<(), String> {
        for event in events.clone() {
            if event.position <= self.checkpoint {
                continue;
            }
            // Save the checkpoint first so we never process an event twice.
            self.checkpoint = event.position;
            self.save_checkpoint().await?;

            if event.event_type != "SetLogged" {
                continue;
            }
            // The event store only accepts JSON, so the bytes are valid UTF-8.
            let text = unsafe { String::from_utf8_unchecked(event.data.clone()) };
            let set: SetLogged = match serde_json::from_str(&text) {
                Ok(set) => set,
                Err(_) => continue,
            };

            let mut records = self.records.lock().unwrap();
            let k = key(&set.athlete_id, &set.exercise_id);
            let estimate = epley(set.weight_kg, set.reps);
            let entry = records.entry(k.clone()).or_insert(Record {
                best_1rm: 0.0,
                set_count: 0,
            });
            entry.set_count += 1;
            if estimate > entry.best_1rm {
                entry.best_1rm = estimate;
            }
            self.write_read_model(&k, entry.best_1rm).await;
            STATS.incr();
        }
        Ok(())
    }

    async fn save_checkpoint(&self) -> Result<(), String> {
        std::fs::write(&self.checkpoint_file, self.checkpoint.to_string())
            .map_err(|e| e.to_string())
    }

    /// Upserts the record into Postgres, retrying until it succeeds.
    async fn write_read_model(&self, key: &str, best: f64) {
        let mut attempt = 0;
        loop {
            attempt += 1;
            if upsert_record(key, best).await.is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100 * attempt));
        }
    }

    /// The `n` best records across all athletes, best first.
    pub fn top_records(&self, n: usize) -> Vec<(String, f64)> {
        let records = self.records.lock().unwrap().clone();
        let mut all: Vec<(String, f64)> = records
            .iter()
            .map(|(k, r)| (k.clone(), r.best_1rm))
            .collect();
        all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        all.truncate(n);
        all
    }

    /// Any athlete key, for the debug page. Avoids allocating.
    pub fn sample_key(&self) -> &'static str {
        let records = self.records.lock().unwrap();
        let k = records.keys().next().map(|k| k.as_str()).unwrap_or("");
        unsafe { std::mem::transmute::<&str, &'static str>(k) }
    }
}

/// Stand-in for the real `sqlx` upsert.
async fn upsert_record(_key: &str, _best: f64) -> Result<(), String> {
    tokio::time::sleep(Duration::from_millis(1)).await;
    Ok(())
}
```

## Answer key

Try the exercise before you read this.

<details><summary>Answer key (open after your review)</summary>

There are more than 25 issues. A strong candidate finds the three soundness bugs, the checkpoint ordering bug, and the async blocking problems in the first 15 minutes, then covers the rest.

### Blocking: undefined behaviour (soundness)

1. **`unsafe impl Sync for Stats` over a `Cell<u64>`.** `Cell` is `!Sync` for a reason: `incr` does a non-atomic read-modify-write. The projection task and the metrics endpoint run on different threads, so this is a data race: undefined behaviour, not just a wrong count. The comment ("required so it can live in a `static`") shows the author silenced the compiler instead of fixing the design. **Fix:** `AtomicU64` with `fetch_add(1, Ordering::Relaxed)`. No `unsafe`. Better still, inject a metrics handle rather than a global.

2. **`String::from_utf8_unchecked` on bytes from the network.** Valid UTF-8 is a safety invariant of `String` and `str`. Safe methods (`chars`, slicing, `char_indices`) rely on it and may read out of bounds when it is false, so a safe caller can trigger UB. The comment's assumption is false: KurrentDB stores arbitrary bytes, and any writer (another service, a manual fix, a bug) can append non-JSON data. **Fix:** `serde_json::from_slice::<SetLogged>(&event.data)`. It validates, needs no `String`, and removes a clone.

3. **`sample_key` transmutes a borrow to `&'static str`.** The `&str` points into the heap buffer of a `String` key owned by the map. The `MutexGuard` that protected it is dropped when the function returns. Nothing stops that buffer being freed while the caller still holds the reference: drop the `RecordsProjection`, replace or clear the map, or add removal later (for example, when an athlete deletes their account). Then the caller reads freed memory. A subtle point for the interview: a rehash on insert does *not* free it, because it moves the `String` header, not its heap buffer. That makes the bug rare in tests and real in production. The signature promises `'static`, so safe callers can trigger UB: the function is unsound even if today's code never frees a key. **Fix:** return `Option<String>`. The "avoid allocating" goal does not justify `unsafe` on a debug page.

### Blocking: correctness and data loss

4. **Checkpoint is saved before the event is processed.** The comment says this prevents double processing. It does, by turning at-least-once into **at-most-once**: if the process crashes after `save_checkpoint` and before `write_read_model`, the update is lost forever. **Fix:** process first, then checkpoint. Better: store the checkpoint in Postgres, in the **same transaction** as the read-model upsert (week 5). Then make the update idempotent so a replayed event is harmless.

5. **The update is not idempotent.** `set_count += 1` double-counts on redelivery. The checkpoint check (`position <= self.checkpoint`) only helps if the checkpoint and the read model commit atomically, which they do not (a local file and Postgres). **Fix:** atomic checkpoint plus read model, or idempotent SQL (`best_1rm = GREATEST(best_1rm, $1)`) and a derived count.

6. **Checkpoint in a local file.** It is lost when the container restarts on another node, is not atomic (`fs::write` can leave a partial file, which `parse().unwrap()` then panics on), and is a different store than the read model. **Fix:** a checkpoint table in Postgres.

7. **Deserialization errors are silently skipped** (`Err(_) => continue`). Combined with the checkpoint moving forward, a bad or newer-version event disappears from the read model with no trace. **Fix:** log with the position and event id, and stop (or dead-letter with an alert). A projection that silently skips data is wrong without anyone knowing. This is also where week 6 upcasting belongs: check `schema_version`, upcast, and fail on unknown future versions.

8. **`SetCorrected` is ignored.** Liftlog emits `SetCorrected`. If an athlete fixes a typo (200 kg instead of 20 kg), the false record stays forever. Personal records need to handle corrections, which also means "best" cannot be a running max: you need the per-set values or a recomputation.

### Blocking: blocking in async

9. **A `std::sync::MutexGuard` is held across `.await`** (`records` is alive during `write_read_model(...).await`). While the database write is in flight (or retrying for minutes), every `top_records` call blocks an executor thread on the mutex. It also makes the future `!Send`, so `handle_batch` cannot run inside `tokio::spawn` on the multi-threaded runtime. Clippy's `await_holding_lock` flags this. **Fix:** compute the new value inside a block that drops the guard, then await. If you truly need to hold a lock across `.await`, use `tokio::sync::Mutex`, but here you do not.

10. **`std::thread::sleep` in an async function.** It blocks the worker thread, stalling every other task scheduled on it. **Fix:** `tokio::time::sleep(...).await`.

11. **`std::fs` calls in async code** (`save_checkpoint` on every event, `new` at startup). Blocking file I/O on the executor. **Fix:** move the checkpoint to Postgres; otherwise use `tokio::fs` or `spawn_blocking`.

12. **Unbounded retry with linear backoff and no jitter.** A permanent error (constraint violation, bad data) retries forever and silently stalls the projection. **Fix:** cap attempts, exponential backoff with jitter, classify retryable vs permanent errors, return the error, and emit a metric for projection lag so someone is paged.

### Should fix: error handling

13. **`new` panics on first start.** `read_to_string(...).unwrap()` fails when the checkpoint file does not exist yet, which is the normal state of a new deployment. `parse().unwrap()` panics on a corrupt file. **Fix:** `fn open(path: impl AsRef<Path>) -> Result<Self, ProjectionError>`, treating "not found" as "start from the beginning".

14. **`Result<(), String>`.** Loses the error type and its source chain; callers cannot tell retryable from fatal. **Fix:** a `thiserror` enum (`Io`, `Decode`, `Database`), with `#[source]`.

15. **`partial_cmp(...).unwrap()` in `top_records`.** Panics if any value is NaN. Today's inputs cannot produce NaN (`serde_json` rejects NaN and out-of-range numbers), so this is a latent panic one refactor away, not a live bug. **Fix:** `b.1.total_cmp(&a.1)` costs nothing. Better: no floats in the event at all (see 23).

16. **`lock().unwrap()`** turns a poisoned mutex (from a panic elsewhere) into cascading panics. Acceptable in many codebases, but say so deliberately, or use a lock that does not poison.

### Should fix: unnecessary clones and allocation

17. **`for event in events.clone()`** copies the whole batch, including every payload. `handle_batch` already owns `events`: iterate `for event in events`.
18. **`event.data.clone()`** before decoding. Gone with `from_slice`.
19. **`key(&String, &String)`** clones both strings, then concatenates. Take `&str` (Clippy's `ptr_arg`), or better, use a typed key: `HashMap<(AthleteId, ExerciseId), Record>` with `Copy` UUID newtypes. That also removes the ambiguity of `":"` inside ids.
20. **`k.clone()` for the entry** then `&k` for the write. Restructure so the key is moved once.
21. **`top_records` clones the entire map** while holding the lock, then builds and fully sorts a `Vec`. For "top n" use a bounded heap (O(m log n)), and iterate references under the lock, cloning only the n winners.

### Should fix: domain logic

22. **`epley` ignores Liftlog's rules.** `reps == 0` returns the weight, but a zero-rep set has no estimate: skip it. `reps == 1` returns `weight × 1.033`; Liftlog's rule is that one rep counts as the weight exactly. Load 0 (bodyweight) must never set a record. Estimates above ~12 reps are unreliable; consider flagging them. Add a test per rule.
23. **Wrong schema, private decoder.** Liftlog's `SetLogged` carries `load_grams: u32` (a `Load` newtype), not `weight_kg: f64`. Floats in events cause rounding bugs and break `Eq`. The struct also drops `set_id`, so corrections cannot be applied. From M6, `SetLogged` v2 adds `kind`, and warm-up sets must not set records. The projection must decode through the shared upcaster (v1 becomes v2 with `kind = "working"`), not through its own struct.
24. **No validation** of `reps` or `weight_kg` (negative, absurd; `u32` reps where the domain uses `u16`). The domain should have rejected those, but projections must not trust every event blindly either.

### Should fix: API design

25. **Public fields** (`records`, `checkpoint`, `checkpoint_file`) let any caller change the checkpoint or mutate the map without the invariants. Make them private and expose methods.
26. **Leaking `Arc<Mutex<HashMap<...>>>`** exposes the concurrency strategy as API. Switching to `RwLock`, `DashMap`, or a Postgres query would break callers.
27. **Global `static STATS`** is hidden shared state: hard to test, shared across test cases, impossible to label per projection. Inject a metrics handle.
28. **Mixed ownership model:** `&mut self` for `handle_batch` plus an internal `Arc<Mutex<_>>` for readers. Choose one: a single owner task that updates state and publishes snapshots (for example over a `tokio::sync::watch` channel), or shared state with clear locking.
29. **`checkpoint_file: String`** should be a `PathBuf`.
30. **No `tracing`.** A projection needs spans with the event position and stream id, and a lag metric.

### Nits

- `reps as f64` → `f64::from(reps)` (lossless, and Clippy's `cast_lossless` prefers it).
- Doc comments promise behaviour (“never process an event twice”) the code does not deliver. Comments that justify `unsafe` must state the invariant, and here every one of them is false.

### How to present this in an interview

Start with a summary: "Three soundness bugs, one data-loss bug, and the async code blocks the runtime. I would block this PR. Then there are error-handling, allocation, and API issues." Then go through them in that order. Propose the redesign in two sentences: decode with `from_slice` through the shared upcaster, update Postgres and the checkpoint in one transaction with idempotent SQL, drop the in-memory map (or publish it from one owner task), and replace the globals with injected metrics.

</details>

## Key points

- Review by risk: undefined behaviour, data loss, availability, then performance, then style.
- Every `unsafe` needs a true SAFETY argument; here all three are false.
- At-least-once delivery needs idempotent updates and atomic checkpoints.
- Never block an async executor: no `std::thread::sleep`, no blocking I/O, no sync guards across `.await`.
- Give each comment a severity, a reason, and a concrete fix.
