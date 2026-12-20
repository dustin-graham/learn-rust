# 0002. Use KurrentDB as the event store

- Status: Accepted
- Date: 2026-01-05
- Deciders: Liftlog course authors

## Context

ADR 0001 chose event sourcing. We need a store that:

- Appends events to a stream with an expected revision (optimistic concurrency).
- Reads one stream in order, fast.
- Offers a global ordered log (`$all`) with positions, for projections.
- Pushes new events to subscribers, from a saved position (catch-up).
- Has a maintained Rust client.
- Runs locally in Docker with one command.

## Decision

We will use KurrentDB (formerly EventStoreDB) with the official `kurrentdb` Rust crate.

- Local development runs a single insecure node from `capstone/docker-compose.yml`.
- The connection string is `kurrentdb://localhost:2113?tls=false`.
- Projections use catch-up subscriptions to `$all` with a stream-prefix filter. Checkpoints live in Postgres next to the read models.
- We do not use KurrentDB's server-side projections for read models. They stay in Rust so the student writes and tests them.

## Options considered

### KurrentDB (chosen)

- Good: built for event sourcing. Streams, expected revision, `$all`, and subscriptions are native.
- Good: official Rust client on gRPC, async with `tokio`.
- Good: admin UI at `http://localhost:2113` to browse streams while learning.
- Bad: one more service to run and operate.
- Bad: the official image is amd64 only. Apple Silicon runs it through Rosetta.

### Postgres as an event store (an `events` table)

- Good: one database for events and read models. Transactions across both.
- Bad: we must build expected-revision checks, global ordering, and subscriptions ourselves. Gap-free global ordering under concurrent writes is hard to get right.
- Bad: teaches less about real event-store semantics.

### Kafka

- Good: high-throughput log, wide adoption.
- Bad: no per-aggregate stream with expected revision. Topics with millions of keys do not give "append if revision is n".
- Bad: it is a message broker, not an event store. Loading one aggregate means scanning or a separate store.

## Consequences

- Week 4 teaches the `kurrentdb` crate and catch-up subscriptions.
- The infrastructure crate owns all `kurrentdb` types. The domain and application crates never see them.
- Checkpoints in Postgres mean read model and checkpoint commit together. KurrentDB and Postgres never share a transaction, so projections must be idempotent.
- Integration tests need Docker.
- Revisit if hosting constraints rule out running KurrentDB. The `EventStore` port keeps a switch to another store cheap.
