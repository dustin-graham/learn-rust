//! Drop and RAII, `Cow`, `mem::take` / `mem::replace`, sizes and `?Sized`.
//!
//! Lessons: `01-stack-heap-and-sizes.md`, `04-drop-raii-and-cow.md`.
#![allow(dead_code, unused_variables, unused_mut)]

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt::Debug;
use std::rc::Rc;

/// A shared log that tests read after values are dropped.
pub type Log = Rc<RefCell<Vec<String>>>;

/// Creates an empty [`Log`] (given).
pub fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// ---------------------------------------------------------------------------
// Exercise 3.10: observe drop order
// ---------------------------------------------------------------------------

/// Exercise 3.10 — A value that writes `"drop <name>"` to a log when dropped.
///
/// Implement `new` and `Drop`. Then read every test below and predict the
/// order *before* you run it. The tests are the lesson.
///
/// Difficulty: ★☆☆
pub struct Noisy {
    name: String,
    log: Log,
}

impl Noisy {
    /// Creates a `Noisy` that shares `log`.
    pub fn new(name: &str, log: &Log) -> Self {
        todo!()
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.11: a scope guard
// ---------------------------------------------------------------------------

/// Exercise 3.11 — Runs a closure when the guard goes out of scope.
///
/// This is RAII for "undo" or "cleanup" logic. The closure runs on normal
/// scope exit, on early `return`, on `?`, and during panic unwinding.
/// `defuse` consumes the guard and cancels the action.
///
/// Hint: `Drop::drop` gets `&mut self`, but `FnOnce` must be called by
/// value. Store the closure in an `Option` and `take()` it.
///
/// Difficulty: ★★☆
pub struct ScopeGuard<F: FnOnce()> {
    action: Option<F>,
}

impl<F: FnOnce()> ScopeGuard<F> {
    /// Arms a guard that runs `action` on drop.
    pub fn new(action: F) -> Self {
        todo!()
    }

    /// Cancels the action. The guard is consumed; nothing runs.
    pub fn defuse(mut self) {
        todo!()
    }
}

impl<F: FnOnce()> Drop for ScopeGuard<F> {
    fn drop(&mut self) {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.12: clone on write
// ---------------------------------------------------------------------------

/// Exercise 3.12 — Collapses each run of spaces (`' '`) into one space and
/// trims spaces at both ends.
///
/// Return `Cow::Borrowed(input)` when the input already has that form. Only
/// allocate when you must change something.
///
/// ```text
/// "bench press"      -> Borrowed("bench press")
/// "  bench   press " -> Owned("bench press")
/// ""                 -> Borrowed("")
/// ```
///
/// Target: O(n), at most one allocation.
///
/// Difficulty: ★☆☆
pub fn collapse_spaces(input: &str) -> Cow<'_, str> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.13: moving out of `&mut` with mem::take and mem::replace
// ---------------------------------------------------------------------------

/// Connection states. `Connected` owns a session string.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Conn {
    #[default]
    Idle,
    Connecting {
        attempts: u32,
    },
    Connected {
        session: String,
    },
    Closed,
}

/// Exercise 3.13 — A client state machine that never clones its strings.
///
/// You only have `&mut self`, so you cannot move a field out directly.
/// `std::mem::take` and `std::mem::replace` swap in a placeholder and give
/// you the old value by move.
///
/// Difficulty: ★★☆
#[derive(Debug, Default)]
pub struct Client {
    state: Conn,
    outbox: Vec<String>,
}

impl Client {
    /// Creates an idle client with an empty outbox (given).
    pub fn new() -> Self {
        Self::default()
    }

    /// Current state (given).
    pub fn state(&self) -> &Conn {
        &self.state
    }

    /// Queues a message for the next `flush` (given).
    pub fn queue(&mut self, msg: &str) {
        self.outbox.push(msg.to_string());
    }

    /// `Idle` becomes `Connecting { attempts: 1 }`. `Connecting { n }` becomes
    /// `Connecting { n + 1 }`. Other states do not change.
    pub fn retry(&mut self) {
        todo!()
    }

    /// From `Idle` or `Connecting`, moves to `Connected { session }` and
    /// returns `true`. From any other state, changes nothing and returns `false`.
    pub fn connect(&mut self, session: &str) -> bool {
        todo!()
    }

    /// When `Connected`, takes every queued message and leaves the outbox
    /// empty. Otherwise returns an empty `Vec` and keeps the queue.
    pub fn flush(&mut self) -> Vec<String> {
        todo!()
    }

    /// Always moves to `Closed`. Returns the session string if the client was
    /// `Connected`. Do not clone the session.
    pub fn close(&mut self) -> Option<String> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.14: layout quiz
// ---------------------------------------------------------------------------

/// Exercise 3.14 — Predict `std::mem::size_of` for each type on a 64-bit target.
///
/// Write the numbers from your head first. Then run the test. For every miss,
/// write one sentence that explains the real size.
///
/// | index | type                  |
/// |-------|-----------------------|
/// | 0     | `u8`                  |
/// | 1     | `(u8, u32)`           |
/// | 2     | `[u16; 3]`            |
/// | 3     | `()`                  |
/// | 4     | `&u64`                |
/// | 5     | `&str`                |
/// | 6     | `Box<dyn Fn()>`       |
/// | 7     | `Option<Box<i32>>`    |
/// | 8     | `Option<u32>`         |
/// | 9     | `Option<Option<bool>>`|
/// | 10    | `String`              |
/// | 11    | `Rc<str>`             |
///
/// Difficulty: ★☆☆
pub fn predicted_sizes() -> [usize; 12] {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.15: functions that accept unsized types
// ---------------------------------------------------------------------------

/// Exercise 3.15 — Returns `"<value:?> takes <n> bytes"`, where `n` is the
/// size of the value behind the reference (not the size of the reference).
///
/// The `?Sized` bound lets callers pass `&str`, `&[T]`, and `&dyn Debug`.
/// `std::mem::size_of::<T>()` needs `T: Sized`; find the function that reads
/// the size from the value instead.
///
/// ```text
/// describe(&5u32)           == "5 takes 4 bytes"
/// describe("hi")            == "\"hi\" takes 2 bytes"
/// describe(&[1u16, 2][..])  == "[1, 2] takes 4 bytes"
/// ```
///
/// Difficulty: ★☆☆
pub fn describe<T: ?Sized + Debug>(value: &T) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(log: &Log) -> Vec<String> {
        log.borrow().clone()
    }

    // --- 3.10 Noisy ---

    #[test]
    fn locals_drop_in_reverse_order() {
        let log = new_log();
        {
            let _a = Noisy::new("a", &log);
            let _b = Noisy::new("b", &log);
            let _c = Noisy::new("c", &log);
        }
        assert_eq!(entries(&log), ["drop c", "drop b", "drop a"]);
    }

    #[test]
    fn struct_fields_drop_in_declaration_order() {
        struct Pair {
            _first: Noisy,
            _second: Noisy,
        }
        let log = new_log();
        drop(Pair {
            _first: Noisy::new("first", &log),
            _second: Noisy::new("second", &log),
        });
        assert_eq!(entries(&log), ["drop first", "drop second"]);
    }

    #[test]
    fn vec_elements_drop_front_to_back() {
        let log = new_log();
        let v = vec![Noisy::new("x", &log), Noisy::new("y", &log)];
        drop(v);
        assert_eq!(entries(&log), ["drop x", "drop y"]);
    }

    #[test]
    fn explicit_drop_and_moves() {
        let log = new_log();
        {
            let a = Noisy::new("a", &log);
            let _b = Noisy::new("b", &log);
            drop(a);
            log.borrow_mut().push("marker".to_string());
            let c = Noisy::new("c", &log);
            let consume = |n: Noisy| drop(n);
            consume(c);
            log.borrow_mut().push("end of scope".to_string());
        }
        assert_eq!(
            entries(&log),
            ["drop a", "marker", "drop c", "end of scope", "drop b"]
        );
    }

    #[test]
    fn underscore_pattern_drops_immediately() {
        let log = new_log();
        {
            let _ = Noisy::new("ignored", &log);
            let _kept = Noisy::new("kept", &log);
            log.borrow_mut().push("body".to_string());
        }
        assert_eq!(entries(&log), ["drop ignored", "body", "drop kept"]);
    }

    // --- 3.11 ScopeGuard ---

    #[test]
    fn guard_runs_on_scope_exit() {
        let ran = std::cell::Cell::new(false);
        {
            let _g = ScopeGuard::new(|| ran.set(true));
            assert!(!ran.get());
        }
        assert!(ran.get());
    }

    #[test]
    fn guard_can_be_defused() {
        let ran = std::cell::Cell::new(false);
        let g = ScopeGuard::new(|| ran.set(true));
        g.defuse();
        assert!(!ran.get());
    }

    #[test]
    fn guard_runs_on_early_return() {
        fn work(log: &Log, fail: bool) -> Result<(), String> {
            let _g = ScopeGuard::new(|| log.borrow_mut().push("cleanup".to_string()));
            if fail {
                return Err("failed".to_string());
            }
            log.borrow_mut().push("done".to_string());
            Ok(())
        }
        let log = new_log();
        assert!(work(&log, true).is_err());
        assert!(work(&log, false).is_ok());
        assert_eq!(entries(&log), ["cleanup", "done", "cleanup"]);
    }

    #[test]
    fn guard_runs_during_panic() {
        let ran = std::cell::Cell::new(false);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _g = ScopeGuard::new(|| ran.set(true));
            panic!("boom");
        }));
        assert!(result.is_err());
        assert!(ran.get());
    }

    // --- 3.12 collapse_spaces ---

    #[test]
    fn collapse_borrows_clean_input() {
        assert!(matches!(
            collapse_spaces("bench press"),
            Cow::Borrowed("bench press")
        ));
        assert!(matches!(collapse_spaces(""), Cow::Borrowed("")));
    }

    #[test]
    fn collapse_owns_changed_input() {
        let out = collapse_spaces("  bench   press ");
        assert!(matches!(out, Cow::Owned(_)));
        assert_eq!(out, "bench press");
    }

    #[test]
    fn collapse_only_spaces() {
        assert_eq!(collapse_spaces("    "), "");
        assert_eq!(collapse_spaces("a  b  c"), "a b c");
    }

    #[test]
    fn collapse_single_leading_or_trailing_space() {
        let trailing = collapse_spaces("squat ");
        assert!(matches!(trailing, Cow::Owned(_)));
        assert_eq!(trailing, "squat");
        assert_eq!(collapse_spaces(" squat"), "squat");
        assert!(matches!(collapse_spaces("a b"), Cow::Borrowed("a b")));
    }

    // --- 3.13 Client ---

    #[test]
    fn client_retry_counts_attempts() {
        let mut c = Client::new();
        c.retry();
        c.retry();
        assert_eq!(c.state(), &Conn::Connecting { attempts: 2 });
        assert!(c.connect("s1"));
        assert_eq!(
            c.state(),
            &Conn::Connected {
                session: "s1".to_string()
            }
        );
    }

    #[test]
    fn client_connect_rules() {
        let mut c = Client::new();
        assert!(c.connect("s1"));
        assert!(!c.connect("s2"));
        assert_eq!(
            c.state(),
            &Conn::Connected {
                session: "s1".to_string()
            }
        );
        c.retry();
        assert!(matches!(c.state(), Conn::Connected { .. }));
    }

    #[test]
    fn client_flush_only_when_connected() {
        let mut c = Client::new();
        c.queue("a");
        c.queue("b");
        assert!(c.flush().is_empty());
        c.connect("s");
        assert_eq!(c.flush(), ["a", "b"]);
        assert!(c.flush().is_empty());
    }

    #[test]
    fn client_close_returns_session() {
        let mut c = Client::new();
        c.connect("abc");
        assert_eq!(c.close(), Some("abc".to_string()));
        assert_eq!(c.state(), &Conn::Closed);
        assert_eq!(c.close(), None);
        assert!(!c.connect("again"));
        c.retry();
        assert_eq!(c.state(), &Conn::Closed);
        let mut idle = Client::new();
        assert_eq!(idle.close(), None);
        assert_eq!(idle.state(), &Conn::Closed);
    }

    // --- 3.14 layout quiz ---

    /// Compares the predictions at `indices` with the real sizes.
    fn check_layout(indices: &[usize]) {
        use std::mem::size_of;
        let actual = [
            size_of::<u8>(),
            size_of::<(u8, u32)>(),
            size_of::<[u16; 3]>(),
            size_of::<()>(),
            size_of::<&u64>(),
            size_of::<&str>(),
            size_of::<Box<dyn Fn()>>(),
            size_of::<Option<Box<i32>>>(),
            size_of::<Option<u32>>(),
            size_of::<Option<Option<bool>>>(),
            size_of::<String>(),
            size_of::<Rc<str>>(),
        ];
        let predicted = predicted_sizes();
        for &i in indices {
            let (p, a) = (predicted[i], actual[i]);
            assert_eq!(p, a, "index {i}: you predicted {p}, actual is {a}");
        }
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn layout_plain_values_and_padding() {
        check_layout(&[0, 1, 2, 3]);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn layout_thin_and_fat_pointers() {
        check_layout(&[4, 5, 6, 11]);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn layout_niches_and_owning_types() {
        check_layout(&[7, 8, 9, 10]);
    }

    // --- 3.15 describe ---

    #[test]
    fn describe_sized_values() {
        assert_eq!(describe(&5u32), "5 takes 4 bytes");
        assert_eq!(describe(&(1u8, 2u64)), "(1, 2) takes 16 bytes");
    }

    #[test]
    fn describe_str_and_slices() {
        assert_eq!(describe("hi"), "\"hi\" takes 2 bytes");
        assert_eq!(describe(&[1u16, 2, 3][..]), "[1, 2, 3] takes 6 bytes");
    }

    #[test]
    fn describe_trait_object() {
        let value: &dyn Debug = &'x';
        assert_eq!(describe(value), "'x' takes 4 bytes");
    }
}
