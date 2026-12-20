# Fundamentals — Concurrent data structures, caches, rate limiting, and deadlocks

**What you will learn**

- Design an O(1) LRU cache, and make it safe to share between threads.
- Reduce lock contention with sharding (lock striping).
- Implement and compare rate-limiting algorithms: token bucket, fixed window, sliding log.
- Build producer/consumer queues with back-pressure.
- Recognize the four conditions for deadlock, and prevent it with lock ordering.

Exercises: `concurrent_ds` (all six) and `sync::Bank::transfer`.

Sections marked **Stretch** are optional. Read them if you have time left this week, or come back before interviews.

## 1. The LRU cache

A cache holds a bounded number of entries. When it is full, it evicts one. **Least recently used** (LRU) evicts the entry that was read or written longest ago. It is the default answer in interviews and the default policy in many systems.

### Requirements

- `get(key)` → value, and mark the key as most recently used. O(1).
- `put(key, value)` → insert or update, mark as most recently used, evict the LRU entry if over capacity. O(1).

### The classic design: hash map + doubly linked list

```text
 HashMap<K, NodeRef>                     recency list (most recent at head)
 ┌────────┬─────┐
 │ "squat"│  ●──┼──────┐      head ─► [bench] ◄─► [squat] ◄─► [press] ◄─ tail
 │ "bench"│  ●──┼──┐   │                 ▲            ▲            ▲
 │ "press"│  ●──┼┐ │   └─────────────────┼────────────┘            │
 └────────┴─────┘│ └─────────────────────┘                         │
                 └─────────────────────────────────────────────────┘
```

- The map finds a node in O(1).
- The list orders nodes by recency. Moving a node to the head is O(1) **because it is doubly linked**: you can unlink it without walking the list.
- Evict = remove the tail node, and remove its key from the map. That is why each node stores its key.

### The Rust problem, and the Rust answer

In Java you write `Node { prev, next }` with object references. In Rust, a doubly linked list of `Box`es does not work: each node would need two owners. `Rc<RefCell<Node>>` with `Weak` back-pointers works, but it is noisy and slow.

The idiomatic answer is an **index-based list** (an arena, from week 3):

```rust,ignore
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize, // index into `nodes`, or NIL
    next: usize,
}

struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>, // key -> index in `nodes`
    nodes: Vec<Node<K, V>>, // the arena
    head: usize,            // most recently used
    tail: usize,            // least recently used
}
```

Links are `usize` indices, so there is no ownership puzzle. When the cache is full, you do not free the tail node; you **reuse its slot** for the new entry. The `Vec` never grows past `capacity`, and you never allocate on the steady-state path.

You need two private helpers: `unlink(i)` (connect `i`'s neighbours to each other, fix `head`/`tail` if `i` was at an end) and `push_front(i)`. Everything else is a few lines on top. Draw the four pointer updates on paper before you type them.

> **Pitfall:** Off-by-one at the ends. Unlinking the only node must set both `head` and `tail` to `NIL`. Test capacity 1.

`HashMap` lookups need `K: Hash + Eq`. The node stores the key too, so `put` needs one clone of `K` (or you store keys in an `Rc<K>`). The exercise allows `K: Clone`.

### Other policies, briefly

| Policy | Evicts | Note |
|---|---|---|
| LRU | least recently used | great default; a one-off scan can flush hot entries |
| LFU | least frequently used | resists scans; needs aging |
| FIFO | oldest inserted | trivial; surprisingly good with "second chance" (CLOCK) |
| TTL | expired entries | often combined with LRU |
| W-TinyLFU | admission filter + LRU | what Caffeine (Java) and `moka` (Rust) use |

### Making it concurrent

A cache in a web service is shared by many tasks. Three options, simplest first:

1. **`Mutex<LruCache<K, V>>`.** Correct. `get` mutates (it moves the node), so even reads need the exclusive lock — an `RwLock` does not help. Fine for low traffic.
2. **Sharded LRU.** N independent `Mutex<LruCache>`s, picked by `hash(key) % N`. Contention drops roughly N times. Recency becomes per shard, which is approximate LRU. Good enough nearly always.
3. **A purpose-built crate** (`moka`, `quick_cache`). Lock-free reads, batched recency updates. Use in production; understand options 1 and 2 for interviews.

## 2. Sharding (lock striping)

One lock around a big map serializes every writer. Split the map into shards, each with its own lock:

```text
key ──hash──► shard = h % 4
             ┌───────────────┬───────────────┬───────────────┬───────────────┐
             │ RwLock<Map> 0 │ RwLock<Map> 1 │ RwLock<Map> 2 │ RwLock<Map> 3 │
             └───────────────┴───────────────┴───────────────┴───────────────┘
```

Writers to different shards never wait for each other. Choose N as a small multiple of the core count (for example, 4 × cores). Java's old `ConcurrentHashMap` (before Java 8) worked exactly this way; the Rust crate `dashmap` does too.

Costs: operations across all shards (`len`, iteration, "clear") must visit every lock. Never hold two shard locks at once unless you lock them in index order (section 5).

Choosing the shard uses the standard hasher:

```rust
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn shard_for<K: Hash>(key: &K, shards: usize) -> usize {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    (h.finish() % shards as u64) as usize
}

fn main() {
    for k in ["squat", "bench", "press"] {
        println!("{k} -> shard {}", shard_for(&k, 8));
    }
}
```

> **Pitfall:** If shard count and hash share a pattern (for example, a power-of-two shard count with a weak hash), keys cluster in a few shards. `DefaultHasher` (SipHash) mixes well; a bad custom hash does not.

## 3. Rate limiting

A rate limiter protects a service from overload and abuse: "at most 100 requests per minute per user". Interviewers love it because the algorithms trade memory, accuracy, and burst behaviour.

### Token bucket

A bucket holds up to `capacity` tokens. It refills at `rate` tokens per second. Each request takes one token (or `n` for expensive requests). No token, no request.

```text
capacity = 5, rate = 1/s

t=0.0  ●●●●●   5 requests arrive → all allowed (burst)     ○○○○○
t=0.0  ○○○○○   6th request → rejected
t=2.5  ●●○○○   2.5 tokens refilled → 2 requests allowed
```

You do not need a timer thread. Refill **lazily** when a request arrives:

```text
elapsed = now - last
tokens  = min(capacity, tokens + elapsed * rate)
last    = now
if tokens >= n: tokens -= n; allow  else: reject
```

Properties: allows bursts up to `capacity`, then a steady `rate`. O(1) time, O(1) memory. Two numbers per user. This is what most API gateways use.

Make time an **input** (`now: Instant`) instead of calling `Instant::now()` inside. Then tests are deterministic, and the same code works with tokio's paused clock. Exercise `TokenBucket` does this.

### Fixed window counter

Count requests per calendar window (for example, per minute). Reset at the window boundary.

```rust
use std::time::{Duration, Instant};

struct FixedWindow {
    max: u32,
    window: Duration,
    window_start: Instant,
    count: u32,
}

impl FixedWindow {
    fn allow(&mut self, now: Instant) -> bool {
        if now.duration_since(self.window_start) >= self.window {
            self.window_start = now;
            self.count = 0;
        }
        if self.count < self.max {
            self.count += 1;
            true
        } else {
            false
        }
    }
}

fn main() {
    let t0 = Instant::now();
    let mut fw = FixedWindow { max: 2, window: Duration::from_secs(60), window_start: t0, count: 0 };
    let results: Vec<bool> = (0..3).map(|_| fw.allow(t0)).collect();
    println!("{results:?}"); // [true, true, false]
}
```

Cheapest of all, but it has the **boundary problem**: `max` requests at 0:59 and `max` more at 1:00 means 2 × `max` in two seconds.

### Sliding window log

Keep the timestamp of every allowed request in a `VecDeque`. On each request, pop timestamps older than `now - window` from the front, then allow if fewer than `max` remain.

Exact, no boundary problem. Memory is O(`max`) per user. Amortised O(1) per call: each timestamp is pushed once and popped once. Exercise `SlidingWindowLimiter`.

### Sliding window counter (Stretch)

A memory-cheap approximation: keep the counts of the current and previous fixed windows, and weight the previous one by how much of it still overlaps the sliding window. `estimate = prev * (1 - elapsed_fraction) + current`. Cloudflare published this approach. Two counters per user, small error.

| Algorithm | Memory per key | Bursts | Accuracy |
|---|---|---|---|
| Token bucket | 2 numbers | allowed up to capacity | exact for its model |
| Fixed window | 2 numbers | 2× at boundaries | poor at edges |
| Sliding log | O(max) timestamps | none | exact |
| Sliding counter | 3 numbers | small | approximate |

### Distributed rate limiting (Stretch)

With many service instances, per-process limiters each allow the full rate. Options: sticky routing (each user hits one instance), a shared store (Redis `INCR` with expiry, or a Lua script implementing a token bucket), or a sidecar/gateway that owns the limit. Each adds latency and a failure mode: decide whether the limiter **fails open** (allow when Redis is down) or **fails closed**.

## 4. Producer/consumer and back-pressure

Producers create work; consumers process it; a queue sits between them. The queue absorbs bursts. Its **bound** decides what happens when consumers fall behind:

| Queue | When full |
|---|---|
| unbounded | grows until the process runs out of memory |
| bounded, blocking `push` | producer waits → **back-pressure** propagates upstream |
| bounded, `try_push` | caller gets the item back → **load shedding** (reject with 503 / 429) |

A blocking bounded queue is a `Mutex<VecDeque<T>>` plus two condition variables:

```text
push(item):                      pop():
  lock                             lock
  while full: wait(not_full)       while empty: wait(not_empty)
  push_back(item)                  item = pop_front()
  notify_one(not_empty)            notify_one(not_full)
  unlock                           unlock; return item
```

Two condition variables, so a `push` wakes only a consumer and a `pop` wakes only a producer. Always wait in a `while` loop (or `Condvar::wait_while`): wake-ups can be spurious, and another thread may have taken the item first. Exercise `BoundedQueue` builds it.

In practice you use a channel that already does this: `std::sync::mpsc::sync_channel(n)`, `crossbeam::channel::bounded(n)`, or `tokio::sync::mpsc::channel(n)`. The capstone's subscription → projection pipeline uses a bounded tokio channel, so a slow projection slows the subscription instead of buffering millions of events in memory.

### Worker pools

N workers pull jobs from one shared queue. That needs a **multi-consumer** queue: `crossbeam::channel` (both ends clone), or a `Mutex<Receiver>` (works, but the lock becomes the bottleneck). To keep results in input order, send `(index, job)` and put results back by index. Exercise `run_pool`.

**Little's law** sizes the system: `items in the system = arrival rate × time in system`. If 200 events per second arrive and each takes 20 ms to project, you need on average 4 in flight — so at least 4 workers, and a queue sized for your burst tolerance.

## 5. Deadlocks and lock ordering

A deadlock is a cycle of threads, each waiting for a lock another one holds.

```rust,no_run
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let a = Arc::new(Mutex::new(100)); // account A
    let b = Arc::new(Mutex::new(100)); // account B

    let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
    let t1 = thread::spawn(move || {
        let _ga = a1.lock().unwrap(); // T1 holds A ...
        thread::yield_now();
        let _gb = b1.lock().unwrap(); // ... waits for B
    });

    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let t2 = thread::spawn(move || {
        let _gb = b2.lock().unwrap(); // T2 holds B ...
        thread::yield_now();
        let _ga = a2.lock().unwrap(); // ... waits for A  → cycle
    });

    t1.join().unwrap();
    t2.join().unwrap(); // may never return
}
```

It compiles. Rust's type system prevents data races, not deadlocks.

### The four Coffman conditions

A deadlock needs **all four**. Break any one and deadlock is impossible.

1. **Mutual exclusion** — a resource has one holder at a time.
2. **Hold and wait** — a thread holds one lock while waiting for another.
3. **No preemption** — nobody can take a lock away.
4. **Circular wait** — a cycle exists in the wait-for graph.

### Prevention strategies

- **Lock ordering (breaks 4).** Give every lock a global rank and always acquire in increasing rank. Two accounts → lock the lower id first. No cycle can form. Rank by a stable id or index; ranking by memory address also works if the objects never move. This is the standard answer, and exercise `Bank::transfer` asks for it.
- **One lock (breaks 2).** Coarser locking: one mutex for all accounts. Simple and slower.
- **`try_lock` and back off (breaks 3, in effect).** If the second lock is busy, release the first, wait a random moment, retry. Risks livelock under contention.
- **No nested locks at all.** Copy data out, release, then lock the next. Or use an actor that owns all the state (lesson 08).

> **Pitfall:** Hidden lock nesting. You call a method that locks internally while you hold your own lock; or a callback you run under a lock tries to lock the same mutex. `std::sync::Mutex` is not reentrant: locking it twice on one thread deadlocks (or panics). Do not call unknown code while holding a lock.

### Async deadlocks

Async code can deadlock too: a task holds a `tokio::sync::Mutex` guard and awaits a channel whose sender waits for the same mutex. Bounded channels in a cycle can also deadlock: A waits to send to B while B waits to send to A, both full. Keep data flow acyclic, or make one edge unbounded or `try_send`.

### Related failures

- **Livelock:** threads keep reacting to each other and make no progress (two people stepping aside in a corridor).
- **Starvation:** a thread never gets the lock because others always win. Fair locks (tokio's `Mutex` is FIFO-fair) prevent it at some throughput cost.
- **Priority inversion:** a low-priority thread holds a lock a high-priority one needs, while a medium-priority thread runs.

### Detecting deadlocks (Stretch)

- A hung process: dump all thread stacks (`gdb -p <pid>`, then `thread apply all bt`; or `lldb` on macOS). Two threads parked in `lock()` is the signature.
- The `parking_lot` crate offers an optional deadlock detector.
- Tests: run concurrent operations with a timeout (the `Bank` tests use `recv_timeout`), and run them many times.

## Key points

- LRU = hash map + doubly linked list; in Rust, use an index-based list in a `Vec` and reuse the evicted slot.
- `get` on an LRU mutates, so concurrency needs a `Mutex` or sharding, not an `RwLock`.
- Sharding divides contention by N; cross-shard operations cost N locks.
- Token bucket: bursts up to capacity, steady rate, O(1). Sliding log: exact, O(max) memory. Fixed window: cheap, leaky at edges.
- Bounded queues turn overload into back-pressure (block) or load shedding (reject). Unbounded queues turn it into memory exhaustion.
- Deadlock needs all four Coffman conditions; global lock ordering removes circular wait.
