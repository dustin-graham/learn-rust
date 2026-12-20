//! Module 4: closures and the `Fn`, `FnMut`, and `FnOnce` traits.
//!
//! Lesson: `06-closures.md`.
#![allow(unused_variables, dead_code)]

/// Exercise 4.1: return a closure that keeps state.
///
/// Difficulty: ★☆☆
///
/// Each call returns the current value, then adds `step`.
///
/// ```text
/// let mut next = make_counter(10, 5);
/// next() == 10
/// next() == 15
/// next() == 20
/// ```
///
/// The closure changes its captured state, so it is `FnMut`, not `Fn`.
/// You need a `move` closure: the counter must own its state after this
/// function returns.
pub fn make_counter(start: u32, step: u32) -> impl FnMut() -> u32 {
    // Replace this whole body. A closure is needed here only so the stub
    // compiles: `todo!()` alone does not implement `FnMut`.
    move || todo!()
}

/// A boxed handler. A type alias keeps signatures readable.
pub type Handler = Box<dyn Fn(&str) -> String>;

/// A tiny command router: the first route whose prefix matches handles
/// the input.
///
/// Each handler has a different closure type, so the routes store them as
/// trait objects: `Box<dyn Fn(&str) -> String>`.
#[derive(Default)]
pub struct Router {
    routes: Vec<(String, Handler)>,
}

impl Router {
    pub fn new() -> Self {
        Self::default()
    }

    /// Exercise 4.2 (part 1): register a handler.
    ///
    /// Difficulty: ★★☆
    ///
    /// Box the handler and store it with its prefix. The `'static` bound
    /// means the closure may not borrow short-lived data. It must own
    /// what it captures (use `move`).
    pub fn on(&mut self, prefix: impl Into<String>, handler: impl Fn(&str) -> String + 'static) {
        todo!()
    }

    /// Exercise 4.2 (part 2): dispatch.
    ///
    /// Find the first route (in registration order) whose prefix starts
    /// `input`. Call its handler with the rest of the input after the
    /// prefix, trimmed. Return `None` if no route matches.
    ///
    /// ```text
    /// router.on("log ", |rest| format!("logged {rest}"));
    /// router.dispatch("log 100kg x 5") == Some("logged 100kg x 5")
    /// router.dispatch("delete 3")      == None
    /// ```
    pub fn dispatch(&self, input: &str) -> Option<String> {
        todo!()
    }
}

/// Exercise 4.3: a generic higher-order function.
///
/// Difficulty: ★★☆
///
/// Call `op` until it returns `Ok`, at most `max_attempts` times. Pass the
/// attempt number to `op`, starting at 1. Return the first `Ok`, or the
/// last `Err` if every attempt fails.
///
/// Panics if `max_attempts == 0` (there is no error to return).
///
/// ```text
/// retry(3, |n| if n < 3 { Err(n) } else { Ok("done") }) == Ok("done")
/// retry(2, |n| Err::<(), _>(n)) == Err(2)
/// ```
///
/// Why `FnMut` and not `Fn`? Callers often count or log inside `op`.
/// Why not `FnOnce`? You call it more than once.
pub fn retry<T, E>(max_attempts: usize, op: impl FnMut(usize) -> Result<T, E>) -> Result<T, E> {
    todo!()
}

/// A value computed on first access, then cached.
///
/// `F: FnOnce() -> T` because the initializer runs at most once. That
/// lets it move captured values into the result.
pub struct Lazy<T, F> {
    value: Option<T>,
    init: Option<F>,
}

impl<T, F: FnOnce() -> T> Lazy<T, F> {
    /// Exercise 4.4: `FnOnce` in a struct.
    ///
    /// Difficulty: ★★★ (Stretch)
    ///
    /// `new` stores the initializer. Do not call it yet.
    pub fn new(init: F) -> Self {
        todo!()
    }

    /// Returns `true` once the value has been computed.
    pub fn is_ready(&self) -> bool {
        todo!()
    }

    /// Compute the value on the first call. Return the cached value after.
    ///
    /// You cannot call an `FnOnce` through `&mut F`: calling it consumes
    /// it. Take it out of the `Option` first with `Option::take`.
    pub fn get(&mut self) -> &T {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn ex4_1_counter_steps() {
        let mut next = make_counter(10, 5);
        assert_eq!(next(), 10);
        assert_eq!(next(), 15);
        assert_eq!(next(), 20);
    }

    #[test]
    fn ex4_1_counters_are_independent() {
        let mut a = make_counter(0, 1);
        let mut b = make_counter(100, 0);
        assert_eq!(a(), 0);
        assert_eq!(a(), 1);
        assert_eq!(b(), 100);
        assert_eq!(b(), 100);
        assert_eq!(a(), 2);
    }

    #[test]
    fn ex4_2_router_dispatches_to_first_match() {
        let mut router = Router::new();
        let unit = String::from("kg");
        router.on("log ", move |rest| format!("logged {rest} ({unit})"));
        router.on("l", |_| "too late".to_string());
        router.on("echo", |rest| rest.to_uppercase());
        assert_eq!(
            router.dispatch("log 100 x 5").as_deref(),
            Some("logged 100 x 5 (kg)")
        );
        assert_eq!(router.dispatch("echo   hi  ").as_deref(), Some("HI"));
        assert_eq!(router.dispatch("delete 3"), None);
    }

    #[test]
    fn ex4_2_empty_router() {
        assert_eq!(Router::new().dispatch("anything"), None);
    }

    #[test]
    fn ex4_3_retry_succeeds_eventually() {
        let mut calls = Vec::new();
        let result = retry(5, |n| {
            calls.push(n);
            if n < 3 { Err(n) } else { Ok("done") }
        });
        assert_eq!(result, Ok("done"));
        assert_eq!(calls, vec![1, 2, 3]);
    }

    #[test]
    fn ex4_3_retry_returns_last_error() {
        assert_eq!(retry(2, |n| Err::<(), _>(n * 10)), Err(20));
    }

    #[test]
    fn ex4_3_retry_first_try() {
        assert_eq!(retry(1, |_| Ok::<_, ()>(42)), Ok(42));
    }

    #[test]
    #[should_panic]
    fn ex4_3_retry_zero_attempts_panics() {
        let _ = retry(0, |_| Ok::<_, ()>(()));
    }

    #[test]
    fn ex4_4_lazy_runs_once() {
        let runs = Cell::new(0);
        let mut lazy = Lazy::new(|| {
            runs.set(runs.get() + 1);
            vec![1, 2, 3]
        });
        assert!(!lazy.is_ready());
        assert_eq!(runs.get(), 0);
        assert_eq!(lazy.get(), &vec![1, 2, 3]);
        assert_eq!(lazy.get().len(), 3);
        assert!(lazy.is_ready());
        assert_eq!(runs.get(), 1);
    }

    #[test]
    fn ex4_4_lazy_can_move_captured_values() {
        let name = String::from("squat");
        // This closure moves `name` out of itself, so it is only `FnOnce`.
        let mut lazy = Lazy::new(move || name);
        assert_eq!(lazy.get(), "squat");
    }
}
