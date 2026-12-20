# Glossary

## What you will learn

- One-line definitions of the Rust terms used in this course.
- One-line definitions of the event-sourcing and DDD terms used in Liftlog.
- The exact words to use in your code, notes, and interviews.

Terms are alphabetical within each section. Lessons use these words with these meanings.

## Rust terms

- **`'static`** — A lifetime that lasts for the whole program; as a bound (`T: 'static`) it means `T` holds no short-lived borrows.
- **Arc** — `Arc<T>`, an atomically reference-counted pointer for shared ownership across threads.
- **Associated type** — A type named inside a trait (`type Item;`) that each implementation fixes once.
- **async / await** — Syntax that turns a function into a `Future`; `.await` suspends until the future is ready.
- **Borrow** — A reference (`&T` or `&mut T`) that uses a value without taking ownership.
- **Borrow checker** — The compiler pass that enforces the borrowing rules and lifetimes.
- **Borrowing rules** — At any time, either many `&T` or exactly one `&mut T`, and references never outlive their value.
- **Box** — `Box<T>`, an owning pointer to a heap value.
- **Cargo** — Rust's build tool and package manager.
- **Clippy** — The official linter; `cargo clippy`.
- **Clone** — A trait for explicit, possibly expensive duplication with `.clone()`.
- **Closure** — An anonymous function that can capture variables from its scope.
- **Copy** — A marker trait for types duplicated by a plain bit copy on assignment, so they are not moved.
- **Cow** — `Cow<'a, T>`, clone-on-write: holds borrowed data and clones only when it must change it.
- **Crate** — A compilation unit: a library or a binary.
- **Deref** — A trait that lets a smart pointer act like a reference to its inner value (`*x`, auto-deref).
- **Derive** — `#[derive(...)]`, an attribute that generates trait implementations.
- **Drop** — A trait whose `drop` method runs when a value goes out of scope; the basis of RAII.
- **dyn Trait** — A trait object: a value of unknown concrete type used through a vtable at runtime.
- **Dyn compatibility** — The rules a trait must follow to be used as `dyn Trait`: no generic methods, no `Self` outside the receiver, no associated consts, no `-> impl Trait` methods. A method marked `where Self: Sized` is exempt. Formerly "object safety".
- **Edition** — A set of language rules chosen per crate (this course uses 2024); editions interoperate.
- **Executor** — The runtime part that polls futures to completion; `tokio` provides one.
- **Fat pointer** — A pointer plus extra data: a length for slices, a vtable for trait objects.
- **Feature (Cargo)** — A named, optional part of a crate, turned on in `Cargo.toml`.
- **Fn / FnMut / FnOnce** — Closure traits: call by shared borrow, by mutable borrow, or once by value.
- **Future** — A value that will produce a result later; lazy until polled.
- **Generic** — Code with type parameters (`fn f<T>(x: T)`), compiled once per concrete type.
- **impl Trait** — "Some type that implements this trait"; static dispatch, the caller does not name the type.
- **Interior mutability** — Changing data behind a shared reference using `Cell`, `RefCell`, `Mutex`, or atomics.
- **Iterator** — A trait with `fn next(&mut self) -> Option<Self::Item>`, plus many adapter methods.
- **Lifetime** — The region of code where a reference is valid; written `'a`.
- **Lifetime elision** — Rules that let you omit lifetime annotations in common function signatures.
- **Macro** — Code that writes code; declarative (`macro_rules!`) or procedural (derive, attribute, function-like).
- **Marker type** — A type with no fields (`struct Exercise;`) used only to select behaviour or carry a type, such as the Liftlog aggregates.
- **Match** — An expression that compares a value against patterns; must be exhaustive.
- **Miri** — An interpreter that detects undefined behaviour in Rust code, mostly used for `unsafe`.
- **Module** — A namespace inside a crate (`mod`), which controls visibility.
- **Monomorphization** — Compiling a generic function into a separate copy for each concrete type used.
- **Move** — Transfer of ownership; the old binding can no longer be used.
- **Mutex** — A lock giving one thread at a time `&mut` access to its data.
- **Newtype** — A one-field tuple struct (`struct Load(u32);`) that gives a value its own type.
- **Object safety** — The old name for dyn compatibility.
- **Option** — `Option<T>`, either `Some(T)` or `None`; Rust's replacement for null.
- **Orphan rule** — You may implement a trait for a type only if your crate owns the trait or the type.
- **Ownership** — Every value has one owner; when the owner goes out of scope, the value is dropped.
- **Pin** — `Pin<P>`, a pointer wrapper that promises the pointed-to value will not move again (unless it is `Unpin`); needed for self-referential futures.
- **Property-based test** — A test that checks a rule on many generated inputs (`proptest`) and shrinks failures to a minimal case.
- **RAII** — Resource Acquisition Is Initialization: tie a resource's lifetime to a value and release it in `Drop`.
- **Rc** — `Rc<T>`, a single-threaded reference-counted pointer.
- **RefCell** — Single-threaded interior mutability with borrow rules checked at runtime.
- **Result** — `Result<T, E>`, either `Ok(T)` or `Err(E)`; Rust's way to return errors.
- **rust-analyzer** — The language server that powers editor features.
- **rustfmt** — The official code formatter; `cargo fmt`.
- **rustup** — The toolchain installer and manager.
- **Send** — A marker trait: the value can move to another thread.
- **Shadowing** — Declaring a new variable with the same name, hiding the old one.
- **Sized** — A marker trait for types with a size known at compile time; `?Sized` relaxes it.
- **Slice** — A view into a sequence: `&[T]` or `&str`, a pointer plus a length.
- **Smart pointer** — A type that acts like a pointer and adds behaviour, such as `Box`, `Rc`, `Arc`.
- **Soundness** — Safe code can never cause undefined behaviour; an unsound API breaks this.
- **Stream (async)** — The async version of `Iterator`: many values over time.
- **Sync** — A marker trait: `&T` can be shared between threads.
- **Trait** — A set of methods a type can implement; like an interface with more power.
- **Trait bound** — A constraint on a generic, such as `T: Display`.
- **Trait object** — See `dyn Trait`.
- **Turbofish** — The `::<T>` syntax that names generic types at a call site: `parse::<u32>()`.
- **Typestate** — Encoding an object's state in its type so invalid transitions do not compile.
- **Undefined behaviour (UB)** — Code whose result the language does not define; `unsafe` code must avoid it.
- **unsafe** — A block or function where you take responsibility for invariants the compiler cannot check.
- **Unwrap** — `.unwrap()` takes the value out of `Option` or `Result` and panics on `None` or `Err`.
- **Workspace** — Several crates that share one `Cargo.lock` and one `target` folder.
- **Zero-cost abstraction** — An abstraction that compiles to code as fast as the hand-written version.

## Event-sourcing and DDD terms

- **`$all`** — KurrentDB's global, ordered log of every event in every stream.
- **Aggregate** — A cluster of domain objects that changes as one unit and protects its invariants; one stream each.
- **Append** — Writing new events to the end of a stream.
- **At-least-once delivery** — Every event reaches a subscriber, but some may arrive more than once.
- **Bounded context** — A part of the domain with its own model and language; Liftlog has Planning and Training.
- **Catch-up subscription** — A subscription that reads history from a position, then continues with live events.
- **Category stream** — A system stream (`$ce-session`) that links all events from streams of one category.
- **Causation id** — Metadata: the id of the command or event that directly caused this event.
- **Checkpoint** — The stored position of the last event a projection handled.
- **Command** — A request to change state, named in the imperative (`LogSet`); it may be rejected.
- **Command handler** — Shell code that loads an aggregate, calls `decide`, and appends the events.
- **Correlation id** — Metadata: an id shared by all commands and events from one original request.
- **CQRS** — Command Query Responsibility Segregation: separate models for writing and for reading.
- **decide** — The pure function `(state, command) -> Result<Vec<Event>, Error>`.
- **Domain event** — A fact that happened in the domain, named in the past tense (`SetLogged`).
- **Event metadata** — Data about an event (ids, actor, schema version), stored next to its payload.
- **Event sourcing** — Storing state as the sequence of events that produced it.
- **Event store** — A database built to append and read event streams; Liftlog uses KurrentDB.
- **Event type** — The stable string that names an event, such as `PlanPublished`.
- **Eventual consistency** — Read models catch up with writes after a short delay.
- **evolve** — The pure function `(state, event) -> state` used to fold a stream.
- **Expected revision** — The stream revision a writer expects when it appends; a mismatch is a conflict.
- **Functional core, imperative shell** — Pure decision logic inside; I/O and side effects outside.
- **Given-when-then** — A test style: given past events, when a command, then events or an error.
- **Golden test** — A test that compares serialized output with a fixed expected value, so a changed event shape fails loudly.
- **Hexagonal architecture** — Ports and adapters: the core defines traits (ports) and infrastructure implements them (adapters).
- **Idempotency** — Doing an operation twice has the same effect as doing it once.
- **Invariant** — A rule that must always be true for an aggregate.
- **KurrentDB** — An event-native database, formerly EventStoreDB.
- **Optimistic concurrency** — Detect conflicting writes at append time instead of locking first.
- **Persistent subscription** — A server-managed subscription that tracks position for a group of competing consumers.
- **Parse, don't validate** — Turn raw input into a type that can only hold valid values, once, at the edge.
- **Position** — A location in `$all` (commit and prepare positions), used for checkpoints.
- **Personal record (PR)** — An athlete's best e1RM for one exercise. e1RM uses Epley: `load × (1 + reps / 30)` for 2+ reps, `load` for a single.
- **Projection** — Code that folds events into a read model.
- **Read model** — A data shape built from events to answer one kind of query.
- **Rehydration** — Rebuilding an aggregate's state by folding its events.
- **Revision** — The 0-based number of an event within its stream.
- **Schema version** — Metadata number that says which shape an event's payload has.
- **Snapshot** — Saved aggregate state at a revision, so loading reads fewer events.
- **Stream** — An ordered sequence of events for one aggregate instance, such as `session-<uuid>`.
- **Ubiquitous language** — The shared words that domain experts and code both use.
- **Upcasting** — Converting an old event version to the current shape when reading it.

## Key points

- Use these terms with these meanings in code, notes, and interviews.
- Rust terms describe the language. Event-sourcing terms describe Liftlog's design.
- When a lesson uses a word you do not know, look here first, then follow the lesson's links.
