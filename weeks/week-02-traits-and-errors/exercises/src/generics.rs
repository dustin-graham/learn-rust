//! Module 1: traits, generics, `dyn Trait`, and associated types.
//!
//! Lessons: `01-traits.md`, `02-generics-and-dispatch.md`.
#![allow(unused_variables)]

/// A flat 2D shape.
pub trait Shape {
    /// A short lowercase name, such as `"circle"`.
    fn name(&self) -> &'static str;

    /// The area of the shape.
    fn area(&self) -> f64;

    /// The length of the outline of the shape.
    fn perimeter(&self) -> f64;

    /// Exercise 1.1 (part 2): a default method.
    ///
    /// Difficulty: ★☆☆
    ///
    /// Build a description from the three required methods. Format both
    /// numbers with two decimal places.
    ///
    /// ```text
    /// Rect { width: 2.0, height: 3.0 }.describe()
    ///     == "rect: area 6.00, perimeter 10.00"
    /// ```
    ///
    /// Every implementor gets this method for free. An implementor can
    /// still override it.
    fn describe(&self) -> String {
        todo!()
    }
}

/// A circle with a radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

/// An axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub width: f64,
    pub height: f64,
}

/// Exercise 1.1 (part 1): implement `Shape` for `Circle` and `Rect`.
///
/// Difficulty: ★☆☆
///
/// Use `std::f64::consts::PI`. Names are `"circle"` and `"rect"`.
impl Shape for Circle {
    fn name(&self) -> &'static str {
        "circle"
    }

    fn area(&self) -> f64 {
        todo!()
    }

    fn perimeter(&self) -> f64 {
        todo!()
    }
}

impl Shape for Rect {
    fn name(&self) -> &'static str {
        "rect"
    }

    fn area(&self) -> f64 {
        todo!()
    }

    fn perimeter(&self) -> f64 {
        todo!()
    }
}

/// Exercise 1.2: dynamic dispatch.
///
/// Difficulty: ★☆☆
///
/// Sum the areas of a mixed list of shapes. The slice holds trait
/// objects, so each `area` call goes through a vtable.
///
/// ```text
/// total_area(&[Box::new(Rect { width: 2.0, height: 3.0 }), Box::new(Circle { radius: 1.0 })])
///     ≈ 6.0 + PI
/// ```
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

/// Exercise 1.3: static dispatch with a trait bound.
///
/// Difficulty: ★★☆
///
/// Return the shape with the largest area. Return `None` for an empty
/// slice. On a tie, return the first one.
///
/// All elements have the same concrete type `T`. The compiler creates one
/// copy of this function per `T` you call it with (monomorphization).
///
/// Constraint: one pass, no sorting, no allocation.
pub fn largest<T: Shape>(shapes: &[T]) -> Option<&T> {
    todo!()
}

/// A fold over events: the core of every event-sourced aggregate.
///
/// `Event` and `State` are *associated types*. Each implementor picks
/// exactly one event type and one state type.
pub trait Projection {
    type Event;
    type State: Default;

    /// Apply one event to the state and return the new state.
    fn apply(state: Self::State, event: &Self::Event) -> Self::State;

    /// Exercise 1.4 (part 2): replay a history.
    ///
    /// Difficulty: ★★☆
    ///
    /// Start from `Self::State::default()` and apply every event in order.
    /// Use `Iterator::fold`.
    ///
    /// This is a default method with its own generic parameter `I`. It
    /// accepts a slice, a `Vec` iterator, or any other iterator of
    /// `&Self::Event`.
    fn replay<'a, I>(events: I) -> Self::State
    where
        I: IntoIterator<Item = &'a Self::Event>,
        Self::Event: 'a,
    {
        todo!()
    }
}

/// Events for a simple counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterEvent {
    Incremented(u32),
    Decremented(u32),
    Reset,
}

/// A marker type. It has no data. It only names the projection.
#[derive(Debug)]
pub struct Counter;

/// Exercise 1.4 (part 1): implement `Projection` for `Counter`.
///
/// Difficulty: ★☆☆
///
/// The state is an `i64`. `Incremented(n)` adds `n`, `Decremented(n)`
/// subtracts `n`, and `Reset` sets the state back to `0`.
impl Projection for Counter {
    type Event = CounterEvent;
    type State = i64;

    fn apply(state: i64, event: &CounterEvent) -> i64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn ex1_1_rect_area_and_perimeter() {
        let r = Rect {
            width: 2.0,
            height: 3.0,
        };
        assert!(close(r.area(), 6.0));
        assert!(close(r.perimeter(), 10.0));
    }

    #[test]
    fn ex1_1_circle_area_and_perimeter() {
        let c = Circle { radius: 2.0 };
        assert!(close(c.area(), 4.0 * PI));
        assert!(close(c.perimeter(), 4.0 * PI));
    }

    #[test]
    fn ex1_1_describe_uses_default_method() {
        let r = Rect {
            width: 2.0,
            height: 3.0,
        };
        assert_eq!(r.describe(), "rect: area 6.00, perimeter 10.00");
        let c = Circle { radius: 1.0 };
        assert_eq!(c.describe(), "circle: area 3.14, perimeter 6.28");
    }

    #[test]
    fn ex1_2_total_area_of_mixed_shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Rect {
                width: 2.0,
                height: 3.0,
            }),
            Box::new(Circle { radius: 1.0 }),
        ];
        assert!(close(total_area(&shapes), 6.0 + PI));
    }

    #[test]
    fn ex1_2_total_area_empty_is_zero() {
        assert!(close(total_area(&[]), 0.0));
    }

    #[test]
    fn ex1_3_largest_finds_biggest() {
        let rects = [
            Rect {
                width: 1.0,
                height: 1.0,
            },
            Rect {
                width: 3.0,
                height: 3.0,
            },
            Rect {
                width: 2.0,
                height: 2.0,
            },
        ];
        assert_eq!(largest(&rects), Some(&rects[1]));
    }

    #[test]
    fn ex1_3_largest_empty_is_none() {
        let none: [Circle; 0] = [];
        assert_eq!(largest(&none), None);
    }

    #[test]
    fn ex1_3_largest_tie_returns_first() {
        let rects = [
            Rect {
                width: 2.0,
                height: 3.0,
            },
            Rect {
                width: 3.0,
                height: 2.0,
            },
        ];
        let got = largest(&rects).unwrap();
        assert!(std::ptr::eq(got, &rects[0]));
    }

    #[test]
    fn ex1_4_apply_each_event() {
        assert_eq!(Counter::apply(5, &CounterEvent::Incremented(2)), 7);
        assert_eq!(Counter::apply(5, &CounterEvent::Decremented(7)), -2);
        assert_eq!(Counter::apply(5, &CounterEvent::Reset), 0);
    }

    #[test]
    fn ex1_4_replay_slice() {
        let history = [
            CounterEvent::Incremented(10),
            CounterEvent::Decremented(3),
            CounterEvent::Reset,
            CounterEvent::Incremented(4),
        ];
        assert_eq!(Counter::replay(&history), 4);
    }

    #[test]
    fn ex1_4_replay_empty_is_default() {
        assert_eq!(Counter::replay(&[]), 0);
    }

    #[test]
    fn ex1_4_replay_accepts_any_iterator() {
        let history = [CounterEvent::Incremented(1); 5];
        assert_eq!(Counter::replay(history.iter().skip(2)), 3);
    }
}
