//! Interior mutability: `Cell`, `RefCell`, `OnceCell`, and `Weak` observers.
//!
//! Lesson: `03-interior-mutability.md`.
#![allow(dead_code, unused_variables, unused_mut)]

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

// ---------------------------------------------------------------------------
// Exercise 3.5: a counter you can bump through `&self`
// ---------------------------------------------------------------------------

/// Exercise 3.5 — Counts calls through a shared reference.
///
/// All methods take `&self`. Use `Cell<u32>`: it moves `Copy` values in and
/// out and never hands out a reference to its contents.
///
/// Difficulty: ★☆☆
#[derive(Debug, Default)]
pub struct CallCounter {
    count: Cell<u32>,
}

impl CallCounter {
    /// Creates a counter at zero (given).
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one to the count.
    pub fn record(&self) {
        todo!()
    }

    /// Returns the current count.
    pub fn count(&self) -> u32 {
        todo!()
    }

    /// Sets the count to zero and returns the old value. One `Cell` method does both.
    pub fn reset(&self) -> u32 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.6: memoization behind `&self`
// ---------------------------------------------------------------------------

/// Exercise 3.6 — Caches the results of an expensive pure function.
///
/// `get` takes `&self`, so callers can share one `Memo` freely. The cache
/// lives in a `RefCell<HashMap<..>>`; the miss counter in a `Cell`.
///
/// ```text
/// let m = Memo::new(|n| n * n);
/// m.get(4) == 16   // miss: calls the function
/// m.get(4) == 16   // hit: no call
/// m.misses() == 1
/// ```
///
/// Pitfall: do not keep a `borrow()` guard alive while you call
/// `borrow_mut()` on the same cell. That panics at run time with
/// "RefCell already borrowed".
///
/// Difficulty: ★★☆
pub struct Memo<F> {
    f: F,
    cache: RefCell<HashMap<u64, u64>>,
    misses: Cell<u32>,
}

impl<F: Fn(u64) -> u64> Memo<F> {
    /// Wraps `f` with an empty cache (given).
    pub fn new(f: F) -> Self {
        Memo {
            f,
            cache: RefCell::new(HashMap::new()),
            misses: Cell::new(0),
        }
    }

    /// Returns `f(n)`, calling `f` only the first time each `n` is seen.
    pub fn get(&self, n: u64) -> u64 {
        todo!()
    }

    /// How many times `get` had to call `f`.
    pub fn misses(&self) -> u32 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.7: compute once, borrow forever (OnceCell)
// ---------------------------------------------------------------------------

/// Exercise 3.7 — A report that renders its text lazily, at most once.
///
/// `render` returns `&str` that borrows from `self`. A `RefCell<Option<String>>`
/// cannot do that (the `Ref` guard would be a temporary). `OnceCell<String>`
/// can: once set, its value never changes, so a plain `&str` into it is safe.
///
/// Format: `"# {title}\n"` then `"- {line}\n"` for each line.
///
/// Difficulty: ★☆☆
pub struct Report {
    title: String,
    lines: Vec<String>,
    rendered: OnceCell<String>,
    renders: Cell<u32>,
}

impl Report {
    /// Creates an unrendered report (given).
    pub fn new(title: &str, lines: &[&str]) -> Self {
        Report {
            title: title.to_string(),
            lines: lines.iter().map(|l| l.to_string()).collect(),
            rendered: OnceCell::new(),
            renders: Cell::new(0),
        }
    }

    /// Renders on first call; returns the cached text afterwards.
    pub fn render(&self) -> &str {
        todo!()
    }

    /// How many times the text was actually built.
    pub fn render_count(&self) -> u32 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.8: RefCell borrow failures as values, not panics
// ---------------------------------------------------------------------------

/// Why [`swap_contents`] refused to swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwapError {
    /// Both arguments are the same `RefCell`.
    SameCell,
    /// One of the cells is already borrowed somewhere else.
    Busy,
}

/// Exercise 3.8 — Swaps the contents of two cells without panicking.
///
/// - If `a` and `b` are the same cell, return `Err(SwapError::SameCell)`.
///   (Two `borrow_mut` calls on one cell would panic.) Compare addresses with
///   `std::ptr::eq`.
/// - If either cell is already borrowed, return `Err(SwapError::Busy)` and
///   change nothing. Use `try_borrow_mut`.
///
/// Difficulty: ★★☆
pub fn swap_contents(a: &RefCell<Vec<i32>>, b: &RefCell<Vec<i32>>) -> Result<(), SwapError> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.9: an event bus with Weak subscribers
// ---------------------------------------------------------------------------

/// Something that wants to hear about events.
pub trait Subscriber {
    fn notify(&self, event: &str);
}

/// Exercise 3.9 — An in-process event bus.
///
/// The bus must not keep subscribers alive. It stores `Weak<dyn Subscriber>`.
/// When a subscriber's last `Rc` is dropped, the bus skips it and prunes it.
///
/// Rules:
/// - `publish` returns how many live subscribers it notified.
/// - Subscribers that subscribe *during* a `publish` get only later events.
/// - A subscriber may call `subscribe` on the bus from inside `notify`
///   without a panic. Do not hold a `RefCell` borrow while you call `notify`.
///
/// Difficulty: ★★★
#[derive(Default)]
pub struct EventBus {
    subscribers: RefCell<Vec<Weak<dyn Subscriber>>>,
}

impl EventBus {
    /// Creates a bus with no subscribers (given).
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `subscriber` without taking ownership.
    pub fn subscribe<S: Subscriber + 'static>(&self, subscriber: &Rc<S>) {
        todo!()
    }

    /// Notifies every live subscriber. Returns how many were notified.
    pub fn publish(&self, event: &str) -> usize {
        todo!()
    }

    /// Number of subscribers that are still alive.
    pub fn subscriber_count(&self) -> usize {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- 3.5 CallCounter ---

    #[test]
    fn counter_starts_at_zero() {
        assert_eq!(CallCounter::new().count(), 0);
    }

    #[test]
    fn counter_records_through_shared_refs() {
        let c = CallCounter::new();
        let r1 = &c;
        let r2 = &c;
        r1.record();
        r2.record();
        r1.record();
        assert_eq!(c.count(), 3);
    }

    #[test]
    fn counter_reset_returns_old_value() {
        let c = Rc::new(CallCounter::new());
        let other = Rc::clone(&c);
        other.record();
        other.record();
        assert_eq!(c.reset(), 2);
        assert_eq!(c.count(), 0);
    }

    // --- 3.6 Memo ---

    #[test]
    fn memo_returns_function_results() {
        let m = Memo::new(|n| n * n);
        assert_eq!(m.get(4), 16);
        assert_eq!(m.get(5), 25);
    }

    #[test]
    fn memo_calls_function_once_per_key() {
        let calls = Cell::new(0);
        let m = Memo::new(|n| {
            calls.set(calls.get() + 1);
            n + 1
        });
        for _ in 0..3 {
            assert_eq!(m.get(10), 11);
        }
        assert_eq!(m.get(20), 21);
        assert_eq!(calls.get(), 2);
        assert_eq!(m.misses(), 2);
    }

    #[test]
    fn memo_works_through_shared_reference() {
        let m = Memo::new(|n| n * 2);
        let shared: &Memo<_> = &m;
        let total: u64 = [1, 2, 1, 2].iter().map(|&n| shared.get(n)).sum();
        assert_eq!(total, 12);
        assert_eq!(m.misses(), 2);
    }

    // --- 3.7 Report ---

    #[test]
    fn report_renders_format() {
        let r = Report::new("Leg day", &["Squat 5x5", "RDL 3x8"]);
        assert_eq!(r.render(), "# Leg day\n- Squat 5x5\n- RDL 3x8\n");
    }

    #[test]
    fn report_renders_once() {
        let r = Report::new("t", &["a"]);
        assert_eq!(r.render_count(), 0); // lazy: nothing built yet
        let first = r.render();
        let second = r.render();
        assert!(std::ptr::eq(first, second));
        assert_eq!(r.render_count(), 1);
    }

    #[test]
    fn report_without_lines() {
        let r = Report::new("Empty", &[]);
        assert_eq!(r.render(), "# Empty\n");
    }

    // --- 3.8 swap_contents ---

    #[test]
    fn swap_swaps() {
        let a = RefCell::new(vec![1, 2]);
        let b = RefCell::new(vec![3]);
        assert_eq!(swap_contents(&a, &b), Ok(()));
        assert_eq!(*a.borrow(), vec![3]);
        assert_eq!(*b.borrow(), vec![1, 2]);
    }

    #[test]
    fn swap_same_cell_is_an_error() {
        let a = RefCell::new(vec![1]);
        assert_eq!(swap_contents(&a, &a), Err(SwapError::SameCell));
        assert_eq!(*a.borrow(), vec![1]);
    }

    #[test]
    fn swap_busy_cell_is_an_error() {
        let a = RefCell::new(vec![1]);
        let b = RefCell::new(vec![2]);
        {
            let _reader = a.borrow();
            assert_eq!(swap_contents(&a, &b), Err(SwapError::Busy));
        }
        {
            let _writer = b.borrow_mut();
            assert_eq!(swap_contents(&a, &b), Err(SwapError::Busy));
        }
        assert_eq!(*a.borrow(), vec![1]);
        assert_eq!(*b.borrow(), vec![2]);
    }

    // --- 3.9 EventBus ---

    #[derive(Default)]
    struct Inbox {
        received: RefCell<Vec<String>>,
    }

    impl Subscriber for Inbox {
        fn notify(&self, event: &str) {
            self.received.borrow_mut().push(event.to_string());
        }
    }

    #[test]
    fn bus_delivers_to_all_subscribers() {
        let bus = EventBus::new();
        let a = Rc::new(Inbox::default());
        let b = Rc::new(Inbox::default());
        bus.subscribe(&a);
        bus.subscribe(&b);
        assert_eq!(bus.publish("SetLogged"), 2);
        assert_eq!(*a.received.borrow(), vec!["SetLogged"]);
        assert_eq!(*b.received.borrow(), vec!["SetLogged"]);
    }

    #[test]
    fn bus_does_not_keep_subscribers_alive() {
        let bus = EventBus::new();
        let a = Rc::new(Inbox::default());
        bus.subscribe(&a);
        assert_eq!(Rc::strong_count(&a), 1);
        assert_eq!(bus.subscriber_count(), 1);
    }

    #[test]
    fn bus_skips_dropped_subscribers() {
        let bus = EventBus::new();
        let a = Rc::new(Inbox::default());
        let b = Rc::new(Inbox::default());
        bus.subscribe(&a);
        bus.subscribe(&b);
        drop(b);
        assert_eq!(bus.subscriber_count(), 1);
        assert_eq!(bus.publish("x"), 1);
        assert_eq!(EventBus::new().publish("nobody"), 0);
    }

    struct Recruiter {
        bus: Rc<EventBus>,
        recruit: Rc<Inbox>,
        done: Cell<bool>,
    }

    impl Subscriber for Recruiter {
        fn notify(&self, _event: &str) {
            if !self.done.replace(true) {
                self.bus.subscribe(&self.recruit);
            }
        }
    }

    #[test]
    fn bus_allows_subscribe_during_publish() {
        let bus = Rc::new(EventBus::new());
        let recruit = Rc::new(Inbox::default());
        let recruiter = Rc::new(Recruiter {
            bus: Rc::clone(&bus),
            recruit: Rc::clone(&recruit),
            done: Cell::new(false),
        });
        bus.subscribe(&recruiter);
        assert_eq!(bus.publish("first"), 1);
        assert!(recruit.received.borrow().is_empty());
        assert_eq!(bus.publish("second"), 2);
        assert_eq!(*recruit.received.borrow(), vec!["second"]);
    }
}
