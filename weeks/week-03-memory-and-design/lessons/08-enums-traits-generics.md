# Lesson 8 — Enums vs trait objects vs generics: a design choice

**What you will learn**

- Three ways to model "one of several kinds": enums, generics, and trait objects.
- What each costs at run time, at compile time, and in API flexibility.
- How to choose, using the "closed vs open set" question.
- How these choices show up in the Liftlog capstone: events, the event store, and projections.

You have used all three tools. This lesson is about *choosing*. Interviewers
for senior roles ask this question often, because the answer shows whether
you understand both the machine and the codebase.

## The running example

Liftlog sends notifications when a personal record (PR) is set. There are
several channels. Here are three designs.

### 1. Enum: a closed set of variants

```rust
#[derive(Debug, Clone)]
enum Channel {
    Email { address: String },
    Push { device_id: u64 },
    Log,
}

impl Channel {
    fn send(&self, msg: &str) -> String {
        match self {
            Channel::Email { address } => format!("email {address}: {msg}"),
            Channel::Push { device_id } => format!("push {device_id}: {msg}"),
            Channel::Log => format!("log: {msg}"),
        }
    }
}

fn main() {
    let channels = vec![
        Channel::Email { address: "sam@liftlog.dev".into() },
        Channel::Push { device_id: 42 },
        Channel::Log,
    ];
    for c in &channels {
        println!("{}", c.send("New PR: Back Squat 140 kg"));
    }
}
```

- **Dispatch:** a `match` on a tag. Usually compiled to a jump table or
  branches. The compiler can inline each arm.
- **Memory:** values live inline in the `Vec`. No allocation per item. Each
  value is as big as the largest variant plus a tag.
- **Extending:** a new *operation* is easy: write one more `match`. A new
  *variant* forces you to touch every `match`. The compiler lists them all.
  Code outside your crate cannot add a variant.
- **Bonus:** exhaustive matching, easy `serde`, easy equality, pattern matching.

### 2. Generics: one concrete type per call site

```rust
trait Channel {
    fn send(&self, msg: &str) -> String;
}

struct Email {
    address: String,
}
struct Log;

impl Channel for Email {
    fn send(&self, msg: &str) -> String {
        format!("email {}: {msg}", self.address)
    }
}
impl Channel for Log {
    fn send(&self, msg: &str) -> String {
        format!("log: {msg}")
    }
}

struct Notifier<C: Channel> {
    channel: C,
}

impl<C: Channel> Notifier<C> {
    fn notify_pr(&self, exercise: &str, kg: f32) -> String {
        self.channel.send(&format!("New PR: {exercise} {kg} kg"))
    }
}

fn main() {
    let email = Notifier { channel: Email { address: "sam@liftlog.dev".into() } };
    let log = Notifier { channel: Log };
    println!("{}", email.notify_pr("Deadlift", 200.0));
    println!("{}", log.notify_pr("Bench", 100.0));
}
```

- **Dispatch:** static. The compiler **monomorphizes**: it generates
  `Notifier<Email>` and `Notifier<Log>` as separate code. Calls can be inlined.
  This is "zero-cost abstraction".
- **Memory:** no indirection. `Notifier<Log>` is zero-sized.
- **Cost:** more machine code and longer compile times for each new type.
  Generic parameters spread: anything that holds a `Notifier<C>` must also be
  generic or pick a `C`.
- **Limit:** one `Notifier<C>` uses one channel type. You cannot put an
  `Email` and a `Log` in the same `Vec<C>`.
- **Extending:** anyone, in any crate, can implement `Channel`.

### 3. Trait objects: many types behind one pointer

```rust
trait Channel {
    fn send(&self, msg: &str) -> String;
}

struct Email {
    address: String,
}
struct Log;

impl Channel for Email {
    fn send(&self, msg: &str) -> String {
        format!("email {}: {msg}", self.address)
    }
}
impl Channel for Log {
    fn send(&self, msg: &str) -> String {
        format!("log: {msg}")
    }
}

struct Notifier {
    channels: Vec<Box<dyn Channel>>,
}

impl Notifier {
    fn notify_pr(&self, exercise: &str, kg: f32) -> Vec<String> {
        let msg = format!("New PR: {exercise} {kg} kg");
        self.channels.iter().map(|c| c.send(&msg)).collect()
    }
}

fn main() {
    let n = Notifier {
        channels: vec![Box::new(Email { address: "sam@liftlog.dev".into() }), Box::new(Log)],
    };
    for line in n.notify_pr("Overhead Press", 70.0) {
        println!("{line}");
    }
}
```

- **Dispatch:** dynamic. Each call loads a function pointer from the vtable
  (lesson 1) and calls it. The call cannot be inlined across the boundary.
- **Memory:** one heap allocation per `Box`, plus 16-byte fat pointers.
- **Benefit:** a single type (`Notifier`) handles any mix of channels. Code
  compiles once. Plugins and test doubles can be added from other crates.
- **Limit:** the trait must be **dyn compatible** (formerly "object safe").
  Methods must not be generic, must not use `Self` outside the receiver (no
  `fn clone_me(&self) -> Self`), and must not be `async fn` or return
  `impl Trait`. Every function needs a receiver (`&self`, `Box<Self>`, ...).
  No associated constants, and no `Sized` supertrait. Mark an offending
  method `where Self: Sized` to keep it off the trait object.

> **Coming from Java/Kotlin:** Java interfaces are always trait objects:
> dynamic dispatch, heap allocation, one code path. Kotlin `sealed` classes
> are close to Rust enums. Rust makes you choose per use site, and the
> idiomatic default is *not* `dyn`.

## How to choose

Ask one question first: **who owns the list of kinds?**

| Situation | Choose |
|---|---|
| You own a fixed list, and you want exhaustive `match` (events, commands, states, errors) | **enum** |
| Callers pick one implementation per use, and speed matters (an iterator adaptor, a hasher, a store in a hot loop) | **generics** |
| You need a mixed collection, a plugin point, or run-time selection (from config) | **trait object** |
| You need to cut compile time or binary size in a big generic codebase | **trait object** at the boundary |

Rules of thumb:

1. **Data with a known shape is an enum.** Liftlog events (`SetLogged`,
   `PlanPublished`, ...) are an enum per aggregate. You want `match` to break
   when someone adds an event, so every `evolve` arm gets updated.
2. **Behaviour with many implementations is a trait.** Then decide generic vs
   `dyn` at each *use site*, not at the trait.
3. **Start generic inside, `dyn` at the edges.** A library function can be
   generic. An application's wiring (`main`) often holds `Box<dyn Trait>` or
   `Arc<dyn Trait>` chosen from config.

> **Pitfall:** "enum vs trait" is not about performance first. A `match` and
> a vtable call cost a few nanoseconds either way. Choose for *correctness and
> change*: who adds new kinds, and must the compiler find every place that
> handles them?

## The same choice in the capstone

This week you write an `EventStore` trait and a command handler. You have a
real choice:

```rust
trait EventStore {
    fn append(&self, stream: &str, events: Vec<String>) -> Result<u64, String>;
}

struct MemoryStore;

impl EventStore for MemoryStore {
    fn append(&self, _stream: &str, events: Vec<String>) -> Result<u64, String> {
        Ok(events.len() as u64)
    }
}

// Option A: generic. Static dispatch, one handler type per store type.
struct GenericHandler<S: EventStore> {
    store: S,
}

// Option B: trait object. One handler type; store chosen at run time.
struct DynHandler {
    store: Box<dyn EventStore>,
}

fn main() {
    let a = GenericHandler { store: MemoryStore };
    let b = DynHandler { store: Box::new(MemoryStore) };
    println!("{:?}", a.store.append("session-1", vec!["SetLogged".into()]));
    println!("{:?}", b.store.append("session-1", vec!["SetLogged".into()]));
}
```

Option A is the usual library choice: the compiler checks everything and
tests can use a different store type. Option B suits the CLI's `main`, which
might pick a store from a flag. Both work; the capstone asks for A and lets
you add B where it helps.

Projections are a different case. You run *several different* projections
over the same events, so a `Vec<Box<dyn Projection>>` is natural.

Week 4 adds a twist: a trait with `async fn` methods works well with
generics, but (at the time of writing) is not dyn compatible without extra
boxing. That is one more reason to start generic. In week 4 the CLI then
picks its store at run time with an enum (`AnyStore { Memory(..), Kurrent(..) }`)
instead of `Box<dyn EventStore>`. A closed set of stores is an enum's job.

## `impl Trait` in two positions

- **Argument position**: `fn total(shapes: impl IntoIterator<Item = Shape>)`
  is shorthand for a generic parameter. The *caller* picks the type.
- **Return position**: `fn evens() -> impl Iterator<Item = u32>` hides one
  concrete type the *function* picks. It is still static dispatch. You cannot
  return two different types from two branches; for that you need an enum or
  `Box<dyn Iterator>`.

## Further reading

- [The Book, ch. 18.2: Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [The Reference: Dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- *Rust for Rustaceans* (Jon Gjengset), chapters 2 and 3: types, dispatch, and interface design.

## Key points

- Enums model a closed set you own. You get exhaustive `match`, inline storage, and no allocation.
- Generics give static dispatch and inlining, at the price of code size and spreading type parameters.
- Trait objects give mixed collections and run-time choice, at the price of a vtable call and usually an allocation.
- Decide by "who adds new kinds?" first, performance second.
- Events and commands are enums. Stores are traits used generically. Collections of projections are trait objects.
