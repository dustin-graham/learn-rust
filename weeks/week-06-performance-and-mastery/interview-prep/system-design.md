# System Design Practice

## What you will learn

- To run a 45–60 minute design interview from a vague prompt to a defended design.
- To apply event sourcing where it fits, and to say where it does not.
- To reason about Rust-specific implementation choices inside a larger design.
- To know what interviewers listen for at the senior and staff level.

## How to practise

Use the seven-step framework from [fundamentals part 4](../fundamentals.md#part-4--system-design-interviews-applied-to-event-sourcing): requirements, estimates, API, data model, architecture, deep dives, failure modes and evolution.

For each prompt:

1. Set a 45-minute timer. Work on paper or a whiteboard app. Talk out loud.
2. Write requirements and numbers first. Do not draw boxes before minute 10.
3. When time is up, write a one-page summary: the design, three trade-offs, and what you would do with more time.
4. Then compare with "What interviewers look for" and the sketch. The sketch is one good answer, not the answer.
5. Score yourself with the rubric below. Be strict: a dimension you did not discuss scores "below bar".

## The evaluation rubric

Interviewers score each dimension separately, then look at the overall pattern. A senior hire meets the senior column almost everywhere. A staff hire meets the staff column in at least four dimensions, including trade-off communication.

| Dimension | Below bar | Senior | Staff |
|---|---|---|---|
| **Requirements and scoping** | Starts drawing at once. Misses the non-functional requirements. | Asks about scale, latency, consistency, and failure. Writes them down. | Challenges the problem itself. Separates must-have from nice-to-have. Names what is out of scope and why. |
| **Data model and consistency** | One big table or one global aggregate. Consistency never mentioned. | Finds the invariants and picks aggregates around them. States which reads are eventually consistent. | Explains why each boundary is where it is, what breaks if it moves, and how cross-aggregate rules work without distributed transactions. |
| **Failure modes** | Happy path only. | Names crashes, retries, duplicates, and slow dependencies, with mitigations. | Covers partial failure, poison messages, replays, and deploys. Says how each failure is *detected*, not only handled. |
| **Scalability** | "Add more servers." | Finds the real bottleneck with numbers (a hot stream, a round trip, a lock). | Quantifies headroom. Says what changes at 10× and 100×, and what does *not* need to scale. |
| **Operability** | Not mentioned. | Metrics, logs, alerts on lag and errors. Rebuild and migration steps. | SLOs, runbooks, safe rollout order (readers before writers), cost, and who is on call for what. |
| **Trade-off communication** | Presents one option as obvious. | Compares two options and picks one with a reason. | States the decision, the rejected options, the cost of being wrong, and what evidence would change the decision. Drives the session and summarizes at the end. |

## KurrentDB facts to state precisely

Interviewers who know event stores test these. Vague answers cost points.

- **Stream revisions** start at 0 and are contiguous within one stream. Appends name an expected state: `StreamState::NoStream`, `StreamExists`, `StreamRevision(n)`, or `Any`. A mismatch fails the whole append; nothing is written.
- **One append is atomic for one stream only.** There are no multi-stream transactions. Rules that span aggregates need a process manager (saga) with compensations, or a redesign of the boundary.
- **`$all` positions** (commit and prepare) are global and increase monotonically, but they are *not* contiguous. You cannot subtract two positions to count events. Use them as checkpoints and for "has the projection passed this write?" checks.
- **Catch-up subscriptions**: the client stores the checkpoint, events arrive in order, and resuming from a position is exclusive of that position. Liftlog's projections use these, with a filter on stream-name prefixes.
- **Persistent subscriptions**: the server stores the checkpoint and spreads events across competing consumers. Delivery is at least once, with acks and retries. Ordering is not guaranteed across consumers. Good for work queues; wrong for projections that need order.
- **Idempotent appends**: re-appending events with the same event ids is deduplicated when the expected revision matches the original append. With `Any`, deduplication relies on a bounded in-memory cache, so it is best effort. Never make it your only idempotency layer.
- **Reads after writes** on the same stream are consistent when you read from the leader. Read models built from subscriptions are eventually consistent.

---

## Worked example — Live PR notifications and gym leaderboards for Liftlog

Read this one before you try the prompts. It shows the depth a staff answer reaches on a system you know.

> "Liftlog now partners with 2,000 gyms. Athletes want a push notification within 5 seconds when they set a personal record. Each gym wants a screen showing this week's leaderboards: total volume, and best estimated 1RM per main lift. Design it."

### 1. Requirements (what to ask and write down)

- **PR definition.** Best e1RM per athlete and exercise. Epley: `w × (1 + reps/30)` for 2+ reps; a single rep counts as `w` exactly; zero reps or zero load never set a record. From `SetLogged` v2, warm-up sets (`kind = "warmup"`) do not count. Sets in abandoned sessions *do* count: the lift happened.
- **Corrections.** `SetCorrected` can lower a value. Do we retract a notification already sent? (Product decision. Ask.)
- **Leaderboard week.** Liftlog's weekly volume uses the ISO week in UTC. A gym in Sydney expects its local week. Ask which, and say the cost of each.
- **Privacy.** Only athletes who opt in appear on a gym screen.
- **Freshness.** Notifications ≤ 5 s p99. Leaderboards ≤ 30 s. Both may be eventually consistent; neither may be *wrong* for long.
- **Out of scope:** coach dashboards, cross-gym rankings.

### 2. Estimates

- 100 k daily active athletes, 20 sets each: 2 M `SetLogged` per day, peak about 250 per second.
- PRs are rare: maybe 1 in 50 sets. About 40 k notifications per day, peak 5 per second.
- Leaderboards: 2,000 gyms × 6 boards × top 20 rows. Tiny. Screens poll every 10 s: 2,000 × 6 / 10 = 1,200 reads per second, all cacheable.
- Conclusion to say out loud: throughput is not the hard part. Correctness under replay, corrections, and duplicates is.

### 3. API

- `PUT /athletes/{id}/gyms/{gym_id}/leaderboard-consent` (a command on a new `membership-<uuid>` stream, so consent is audited).
- `GET /gyms/{gym_id}/leaderboards?board=volume&week=2026-W49` returns rows plus `Liftlog-Position` and a `Cache-Control: max-age=10` header.
- Notifications go out through the existing push provider. No new public write API.

### 4. Data model

- PRs are a **read model**, not an aggregate invariant. No write needs to know the current PR to be valid. Making PRs an aggregate would put every set of an athlete on one hot stream for no gain.
- New Postgres read models, each with its own row in `projection_checkpoints(projection_name, commit_position, prepare_position, updated_at)`:
  - `gym_members(gym_id, athlete_id, consent)` from `membership-` events.
  - `gym_weekly_volume(gym_id, iso_year, iso_week, athlete_id, volume_grams BIGINT)`, where volume is Σ reps × `load_grams`. Show it in kg; store grams.
  - `gym_weekly_best(gym_id, iso_year, iso_week, exercise_id, athlete_id, e1rm_grams, set_id)`.
  - `pr_outbox(set_id PRIMARY KEY, athlete_id, exercise_id, e1rm_grams, created_at, sent_at)`.

### 5. Architecture

```text
KurrentDB ──$all, filtered──▶ leaderboard projector ──▶ Postgres (gym_* tables + checkpoint)
    │                                                         ▲
    └──$all, filtered──▶ PR detector projector ──▶ pr_outbox ─┘ (same transaction as its checkpoint)
                                                     │
                                  outbox sender ─────┴──▶ push provider (dedupe key = set_id)
gym screens ──GET──▶ api ──▶ cache (10 s) ──▶ Postgres
```

### 6. Deep dives

- **Exactly-once notifications are impossible; effectively-once is enough.** The PR detector writes the outbox row and its checkpoint in one transaction. `set_id` is the primary key, so a replayed `SetLogged` inserts nothing (`ON CONFLICT DO NOTHING`). The sender delivers at least once and passes `set_id` as the provider's dedupe key. Name the remaining gap: a crash after the provider accepts and before `sent_at` is written causes one duplicate, which the provider's dedupe absorbs.
- **Why not append a `PersonalRecordSet` event?** It is tempting: other consumers could react. But a PR is derived data that a correction can invalidate. If you do emit it, use a deterministic event id (UUID v5 of the `SetLogged` event id), set `$causationId` to that event id, and keep `$correlationId`. Then explain what happens on correction: a `PersonalRecordRevoked` event, or nothing. A staff answer makes the choice and states the cost.
- **Corrections lower records.** Keep per-set rows (`session_sets` already exists) and recompute the best from them when the corrected set held the record. The same applies to the gym boards.
- **Week boundaries.** Store `gym.time_zone`. Compute the leaderboard week in local time, but keep athlete weekly volume in UTC ISO weeks as the spec says. Two definitions of "week" in one product is a real cost; say it, then choose.
- **Rebuilds.** A new board version runs beside the old one under a new `projection_name`, replays `$all` from the start, and the API switches when it catches up. 220 GB per year replays in hours, not minutes. Plan for it.
- **Schema evolution.** The detector reads `SetLogged` through the shared upcaster. v1 events become `kind = "working"`. An unknown future version stops the projector and alerts; it never skips silently.

### 7. Failure modes

| Failure | Detection | Mitigation |
|---|---|---|
| Detector falls behind | Lag metric: head of `$all` vs checkpoint | Alert at 5 s; notifications are late, not lost |
| Push provider down | Outbox rows with `sent_at IS NULL` older than 1 min | Sender retries with jittered backoff; outbox holds the backlog |
| Poison event | Projector stops; health check fails | Fix the upcaster, redeploy; checkpoint did not move |
| Duplicate delivery after crash | None needed | Primary keys and transactional checkpoints make replays harmless |
| Screen traffic spike | Cache hit ratio | 10 s cache; screens poll, they do not hit Postgres directly |

### What made this a staff answer

- It questioned the definitions (PR, week, consent) before designing.
- It said throughput is not the problem, with numbers, and spent the time on correctness.
- It rejected a tempting design (a PR aggregate) with a reason, and treated "emit an event or not" as a real trade-off.
- It named the one remaining duplicate window instead of claiming exactly once.

---

## Prompt 1 — Event-sourced class booking and credits for a gym chain

> "Our gym chain has 300 locations. Members buy credit packs and book group classes (spin, yoga, lifting). Classes have limited spots and a waitlist. Popular classes open for booking at 06:00 seven days ahead and fill in seconds. Finance needs an exact audit trail of every credit. Design the booking and credits system."

### Clarifying questions to ask

- How many members, classes per day, and bookings per day? What is the peak at 06:00?
- Can members cancel? Up to when? Do they get credits back? Late-cancellation fees?
- How does the waitlist work: automatic promotion, or an offer the member must accept?
- Do credits expire? Can they be transferred or refunded to a card?
- What consistency does the member need: "you have spot 17" immediately, or "request received"?
- Which reports does finance need, and how fresh?

### Estimates to make

- 2 M members, 300 locations × 40 classes/day = 12,000 classes/day.
- Bookings: ~150,000/day; but a popular class gets 2,000 attempts for 30 spots within 5 seconds of opening.
- Credit events: purchases, debits, refunds, expiries: ~300,000/day. Small.

### What interviewers look for

- **Aggregate design.** The hard invariant is "no more than capacity bookings per class". That makes each **class instance** an aggregate (`classsession-<id>`). The credit balance invariant ("never below zero") makes each **member's credit account** an aggregate (`credits-<member-id>`). Booking touches both: a cross-aggregate process.
- **Handling the cross-aggregate operation without distributed transactions.** A process manager (saga): reserve a spot on the class, then debit credits; if the debit fails, release the spot. Or the reverse order. Discuss which order gives a better member experience and what compensations look like. Idempotency keys on every step.
- **Contention on hot aggregates.** 2,000 concurrent appends to one stream with optimistic concurrency means most fail and retry: a thundering herd. Options: a per-class command queue (single writer per hot aggregate, for example by partitioning commands by class id to one worker), a short admission queue ("you are in line"), or a pre-booking lottery. Staff candidates question the product requirement: is first-come-first-served at 06:00 what the business wants?
- **Ledger correctness.** Credits as an append-only ledger is a natural fit for event sourcing: balance = fold of events, audit trail for free. Money-like values in integer units, never floats.
- **Read models.** Class availability (eventually consistent, refreshed via subscription), member's bookings, finance reports. Availability may show "5 spots left" when it is 0: the command is the source of truth, and the UI must handle rejection.
- **Schema evolution.** Late-cancellation fees will arrive next year: how do events evolve?
- **When not to use event sourcing:** the class timetable itself (CRUD, managed by staff) does not need it.

### Common mistakes

- One `bookings` aggregate for all classes (a global bottleneck) or one per member (cannot enforce capacity).
- Two-phase commit across aggregates.
- Ignoring the 06:00 spike, or solving it only with "add more servers" (the bottleneck is one stream).
- Floating-point credits.

<details><summary>One possible sketch</summary>

- **Streams:** `classsession-<id>` (capacity, bookings, waitlist), `credits-<member>` (ledger), `booking-<id>` (process manager state).
- **Flow:** `RequestBooking(command_id)` → `BookingProcess` emits `SpotReservationRequested` → class aggregate appends `SpotReserved` or `AddedToWaitlist` → process requests `CreditsDebited` on the member's ledger → on `InsufficientCredits`, process requests `SpotReleased` and the booking becomes `Rejected`.
- **Hot classes:** commands for one class are routed to a single in-memory actor per class (tokio task owning the folded state), sharded by class id across instances with a lease. The actor appends with expected revision as a safety net; conflicts become rare. The API returns `202 Accepted` with a booking id; the client polls or receives a push.
- **Read models (Postgres):** `class_availability`, `member_bookings`, `credit_balances`, `finance_ledger` (append-only, reconciled daily against the event store).
- **Failure modes:** process manager crash → resumes from its stream; duplicate commands → idempotent by `command_id` stored in the process stream; actor instance dies → lease expires, another instance rehydrates (stream is short: one class).
- **Evolution:** fee rules as new events (`LateCancellationFeeCharged`), with upcasters for any shape changes.

</details>

---

## Prompt 2 — Ingesting wearable telemetry

> "Members wear heart-rate straps during sessions. We want live heart-rate zones on the gym's screens (under 2 seconds delay) and per-session summaries afterwards. Design the ingestion and processing system. Our backend team writes Rust."

### Clarifying questions to ask

- How many devices concurrently at peak? Sample rate? Message size?
- Do devices connect directly (BLE to a phone, then the internet) or through a gym hub?
- What happens when connectivity drops: buffer on device and upload later?
- How long do we keep raw samples? Is summary data enough after 30 days?
- Privacy: is heart-rate data health data under GDPR or HIPAA-like rules in our markets?

### Estimates to make

- 50,000 concurrent devices at peak × 1 sample/s = 50,000 messages/s, ~60 bytes each ≈ 3 MB/s raw ingress. Batching per device (5 samples per message) cuts message rate to 10,000/s.
- Raw storage: 50,000 × 86,400 × 60 bytes is the absolute daily worst case (~260 GB/day); real usage (sessions of an hour) is far lower. Retention policy matters more than throughput.

### What interviewers look for

- **Separating the hot path from the analytical path.** Live zones need low latency and can drop or approximate data; summaries need completeness and can wait.
- **Event sourcing is the wrong tool for raw samples.** One event per sample in KurrentDB is wasteful and the samples have no business invariants. Use a log (Kafka, Redpanda, NATS JetStream) or batched writes to a time-series store. The **session summary** can be an event (`HeartRateSummaryRecorded`) on the `session-<id>` stream. Strong candidates say this unprompted.
- **Back-pressure and overload.** What happens when the processing tier falls behind? Bounded queues, shedding live updates (keep only the latest sample per device for the screen), never blocking ingestion on analytics.
- **Late and out-of-order data.** Device buffers upload after reconnecting. Summaries must handle late samples: windows with watermarks, or recompute on late arrival.
- **Rust implementation details.** A `tokio` + `axum` (or raw WebSocket) ingestion service; per-connection tasks; batching with `Vec::with_capacity` and buffer reuse; zero-copy decoding of a compact binary format; avoiding per-message allocation; `bytes::Bytes` for cheap slicing (mention, even if not in the course's list). CPU-heavy aggregation off the async runtime.
- **Security and privacy.** Device authentication, encryption in transit, retention and deletion.

### Common mistakes

- Writing every sample to Postgres row by row.
- A single global ordering requirement that limits throughput.
- No answer for "the screen server is down for 30 seconds".

<details><summary>One possible sketch</summary>

- **Edge:** gym hubs (or phones) batch 1-second samples into 5-second messages over WebSocket/HTTP2 to an `ingest` service (stateless Rust, horizontally scaled).
- **Log:** `ingest` validates, authenticates, and appends to a partitioned log keyed by device id. Acknowledge after the log write.
- **Live path:** a `live-zones` consumer keeps the latest sample per device in memory and pushes zone changes to gym screens over WebSockets. If it falls behind, it skips to the latest offset (freshness over completeness).
- **Summary path:** a `sessionizer` consumer groups samples by session with event-time windows and a watermark (e.g. 10 minutes of lateness). On session close it appends `HeartRateSummaryRecorded` to `session-<id>` in KurrentDB, so the existing Liftlog projections pick it up.
- **Storage:** raw samples in object storage as compressed columnar files per hour per gym (cheap, analytics-friendly), deleted after 30 days.
- **Overload:** ingestion keeps accepting as long as the log accepts; consumers scale by partition; dashboards show consumer lag.

</details>

---

## Prompt 3 — A rate-limiting API gateway in Rust

> "Our public API is getting abused. Design a gateway that enforces per-API-key rate limits (for example 100 requests per minute, bursts of 20) across 20 gateway instances, adds under 1 ms of p99 latency, and keeps working if its backing store is down."

### Clarifying questions to ask

- How precise must limits be? Is 5% over the limit acceptable for a few seconds?
- How many API keys? How are limits configured and changed?
- What happens when a limit is hit: 429 with `Retry-After`? Any priority tiers?
- What is the traffic: total requests per second, and per key at peak?
- Fail open or fail closed when the shared store is unavailable?

### Estimates to make

- 200,000 requests/s across 20 instances = 10,000/s per instance.
- 1 M API keys, mostly idle; 10,000 active per minute.
- A network round trip to a shared store (Redis) costs ~0.2–0.5 ms: you cannot afford one per request at p99 < 1 ms with a margin. This is the key insight.

### What interviewers look for

- **Algorithm choice.** Token bucket (bursts) vs sliding window log (precise, memory-heavy) vs sliding window counter (approximate, cheap) vs GCRA. Explain why.
- **Local vs global state.** Pure local limiting (limit / 20 per instance) breaks when traffic is uneven across instances. A shared store per request is too slow. A hybrid: local token buckets that periodically sync usage with a shared store, accepting bounded overshoot. Quantify the overshoot.
- **Rust specifics.** A `tower` layer for the limiter; sharded concurrent map (`DashMap`-style or `N` mutex-protected shards keyed by hash) to avoid one global lock; atomics for counters; no allocation per request on the hot path; bounded memory via eviction of idle keys (an LRU or time-wheel). Discuss `std::sync::Mutex` vs atomics and contention under 10,000 requests/s.
- **Failure behaviour.** Store down → fall back to local-only limits (fail open with a stricter local limit), with alerts. Config changes propagate via push or polling with versioning.
- **Observability.** Per-key 429 rates, store sync lag, limiter latency histogram.
- **Staff angle.** Is a gateway the right place? Would per-tenant quotas, authentication hardening, or caching solve the abuse better? Build vs buy (Envoy, managed gateways) with reasons.

### Common mistakes

- A Redis call on every request without discussing latency.
- A single `Mutex<HashMap<Key, Bucket>>` with no thought about contention.
- Unbounded memory for keys.

<details><summary>One possible sketch</summary>

- **Per instance:** `tower::Layer` in front of the proxy. State: 64 shards of `Mutex<HashMap<ApiKey, LocalBucket>>`, shard chosen by key hash. Each bucket holds tokens as fixed-point integers and a last-refill timestamp. Critical sections are a few nanoseconds; no `.await` inside.
- **Global sync:** every 250 ms, each instance sends per-key consumption deltas to a shared store (Redis with a Lua script, or a small Rust coordination service) and receives each key's global usage. Local buckets adjust their refill share. Overshoot is bounded by one sync interval of traffic.
- **Eviction:** buckets idle for 10 minutes are removed by a background sweep that walks one shard per tick.
- **Failure:** if sync fails for 3 intervals, switch to `limit / N` local-only mode and alert.
- **Responses:** 429 with `Retry-After` and `RateLimit-*` headers. Limits configured in a config service, versioned, pushed to instances.

</details>

---

## Self-assessment after each prompt

| Question | Yes/No |
|---|---|
| Did I write requirements and numbers before drawing? | |
| Did I state the consistency boundary (aggregate) and justify it? | |
| Did I separate the write path from the read path? | |
| Did I discuss idempotency and duplicates without prompting? | |
| Did I name at least three failure modes and their mitigations? | |
| Did I say where my chosen technology is the wrong tool? | |
| Did I manage time and summarize at the end? | |
| Which rubric column did I reach in each dimension? | |

## Key points

- Requirements and numbers come first; they decide the design.
- Find the invariants; they define aggregates and consistency boundaries.
- Event sourcing fits ledgers and workflows with invariants, not raw telemetry.
- Quantify latency budgets; a network round trip per request is often the real constraint.
- Staff candidates question the problem, quantify trade-offs, and plan evolution and failure.
