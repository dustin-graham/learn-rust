//! Enums vs trait objects vs generics: three ways to model "many kinds of thing".
//!
//! Lesson: `08-enums-traits-generics.md`.
#![allow(dead_code, unused_variables, unused_mut)]

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Exercise 3.20: a closed set of variants -> enum
// ---------------------------------------------------------------------------

/// Exercise 3.20 — Shapes as an enum.
///
/// Implement `area` and `perimeter`. Use Heron's formula for the triangle:
/// `s = (a + b + c) / 2`, `area = sqrt(s(s-a)(s-b)(s-c))`.
///
/// An enum fits when you own the full list of variants. Adding a new
/// *operation* is easy (one more `match`). Adding a new *variant* forces you
/// to update every `match`, and the compiler finds them all for you.
///
/// Difficulty: ★☆☆
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    Triangle { a: f64, b: f64, c: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        todo!()
    }

    pub fn perimeter(&self) -> f64 {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.21: an open set of types -> trait objects
// ---------------------------------------------------------------------------

/// Anything with an area. Dyn compatible (formerly "object safe"): no generic
/// methods and no `Self` outside the receiver, so `dyn Area` exists.
pub trait Area {
    fn area(&self) -> f64;
    fn name(&self) -> &str;
}

/// A circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

/// A square.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    pub side: f64,
}

/// Exercise 3.21 (part 1) — `name` returns `"circle"`.
impl Area for Circle {
    fn area(&self) -> f64 {
        todo!()
    }

    fn name(&self) -> &str {
        todo!()
    }
}

/// Exercise 3.21 (part 2) — `name` returns `"square"`.
impl Area for Square {
    fn area(&self) -> f64 {
        todo!()
    }

    fn name(&self) -> &str {
        todo!()
    }
}

/// Exercise 3.21 (part 3) — Sum of all areas in a mixed list.
///
/// Difficulty: ★☆☆
pub fn total_area(shapes: &[Box<dyn Area>]) -> f64 {
    todo!()
}

/// Exercise 3.21 (part 4) — The shape with the largest area, or `None` if
/// the list is empty. If two areas tie, return the later one.
///
/// Return `&dyn Area`, not `&Box<dyn Area>`: callers should not care how
/// you store shapes. Compare `f64` with `total_cmp`.
///
/// Difficulty: ★★☆
pub fn largest(shapes: &[Box<dyn Area>]) -> Option<&dyn Area> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.22: generics plus forwarding impls
// ---------------------------------------------------------------------------

/// Exercise 3.22 (part 1) — Forward `Area` through references.
///
/// With this impl, `&Circle` and `&dyn Area` are `Area` too. The `?Sized`
/// bound is what makes `&dyn Area` work.
impl<T: Area + ?Sized> Area for &T {
    fn area(&self) -> f64 {
        todo!()
    }

    fn name(&self) -> &str {
        todo!()
    }
}

/// Exercise 3.22 (part 2) — Forward `Area` through `Box`.
impl<T: Area + ?Sized> Area for Box<T> {
    fn area(&self) -> f64 {
        todo!()
    }

    fn name(&self) -> &str {
        todo!()
    }
}

/// Exercise 3.22 (part 3) — Sums areas of any iterable of `Area` items.
///
/// Static dispatch: the compiler generates one copy per item type. With the
/// two forwarding impls above, all of these work:
///
/// ```text
/// sum_areas(vec![Circle { .. }, Circle { .. }])   // Item = Circle
/// sum_areas(&squares)                             // Item = &Square
/// sum_areas(boxed.iter())                         // Item = &Box<dyn Area>
/// ```
///
/// Difficulty: ★★☆
pub fn sum_areas<I>(shapes: I) -> f64
where
    I: IntoIterator,
    I::Item: Area,
{
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.23: a registry of boxed closures
// ---------------------------------------------------------------------------

/// A command handler: takes the arguments after the command name.
pub type Handler = Box<dyn Fn(&[&str]) -> Result<String, String>>;

/// Exercise 3.23 — A command registry for a tiny REPL.
///
/// `run` splits the line on whitespace. The first word is the command name;
/// the rest are its arguments.
///
/// - Empty or blank line → `Err("empty command")`.
/// - Unknown name → `Err("unknown command: <name>")`.
/// - Otherwise → whatever the handler returns.
///
/// Registering a name again replaces the old handler.
///
/// Difficulty: ★★☆
#[derive(Default)]
pub struct CommandRegistry {
    handlers: HashMap<String, Handler>,
}

impl CommandRegistry {
    /// Given.
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `handler` under `name`.
    pub fn register<F>(&mut self, name: &str, handler: F)
    where
        F: Fn(&[&str]) -> Result<String, String> + 'static,
    {
        todo!()
    }

    /// Parses and runs one line.
    pub fn run(&self, line: &str) -> Result<String, String> {
        todo!()
    }

    /// Registered names, sorted.
    pub fn names(&self) -> Vec<&str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    // --- 3.20 Shape ---

    #[test]
    fn shape_areas() {
        assert!(close(
            Shape::Rect {
                width: 2.0,
                height: 3.0
            }
            .area(),
            6.0
        ));
        assert!(close(
            Shape::Circle { radius: 1.0 }.area(),
            std::f64::consts::PI
        ));
        assert!(close(
            Shape::Triangle {
                a: 3.0,
                b: 4.0,
                c: 5.0
            }
            .area(),
            6.0
        ));
    }

    #[test]
    fn shape_perimeters() {
        assert!(close(
            Shape::Rect {
                width: 2.0,
                height: 3.0
            }
            .perimeter(),
            10.0
        ));
        assert!(close(
            Shape::Circle { radius: 0.5 }.perimeter(),
            std::f64::consts::PI
        ));
        assert!(close(
            Shape::Triangle {
                a: 3.0,
                b: 4.0,
                c: 5.0
            }
            .perimeter(),
            12.0
        ));
    }

    #[test]
    fn shape_degenerate_cases() {
        // A "triangle" whose sides lie on one line has zero area.
        let flat = Shape::Triangle {
            a: 1.0,
            b: 2.0,
            c: 3.0,
        };
        assert!(close(flat.area(), 0.0));
        assert!(close(flat.perimeter(), 6.0));
        let dot = Shape::Circle { radius: 0.0 };
        assert!(close(dot.area(), 0.0));
        assert!(close(dot.perimeter(), 0.0));
    }

    // --- 3.21 trait objects ---

    fn mixed() -> Vec<Box<dyn Area>> {
        vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 1.0 }),
            Box::new(Square { side: 1.0 }),
        ]
    }

    #[test]
    fn total_area_of_mixed_shapes() {
        assert!(close(total_area(&mixed()), 5.0 + std::f64::consts::PI));
        assert!(close(total_area(&[]), 0.0));
    }

    #[test]
    fn largest_shape() {
        let shapes = mixed();
        assert_eq!(largest(&shapes).map(|s| s.name()), Some("square"));
        assert!(largest(&[]).is_none());
    }

    #[test]
    fn largest_prefers_later_on_tie() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 0.1 }),
        ];
        let winner = largest(&shapes).unwrap();
        assert!(std::ptr::addr_eq(winner, shapes[1].as_ref()));
    }

    // --- 3.22 generics ---

    #[test]
    fn sum_areas_by_value() {
        let circles = vec![Circle { radius: 1.0 }, Circle { radius: 1.0 }];
        assert!(close(sum_areas(circles), 2.0 * std::f64::consts::PI));
    }

    #[test]
    fn sum_areas_by_reference() {
        let squares = vec![Square { side: 1.0 }, Square { side: 3.0 }];
        assert!(close(sum_areas(&squares), 10.0));
        assert_eq!(squares.len(), 2); // still usable
    }

    #[test]
    fn sum_areas_of_boxed_trait_objects() {
        let shapes = mixed();
        assert!(close(sum_areas(shapes.iter()), total_area(&shapes)));
        let refs: Vec<&dyn Area> = shapes.iter().map(|b| b.as_ref()).collect();
        assert!(close(sum_areas(refs), total_area(&shapes)));
    }

    // --- 3.23 CommandRegistry ---

    fn registry() -> CommandRegistry {
        let mut r = CommandRegistry::new();
        r.register("echo", |args| Ok(args.join(" ")));
        r.register("add", |args| {
            let mut total = 0i64;
            for a in args {
                total += a
                    .parse::<i64>()
                    .map_err(|e| format!("bad number {a}: {e}"))?;
            }
            Ok(total.to_string())
        });
        r
    }

    #[test]
    fn registry_runs_handlers() {
        let r = registry();
        assert_eq!(r.run("echo hello   world"), Ok("hello world".to_string()));
        assert_eq!(r.run("add 1 2 3"), Ok("6".to_string()));
        assert!(r.run("add 1 x").unwrap_err().starts_with("bad number x"));
    }

    #[test]
    fn registry_errors() {
        let r = registry();
        assert_eq!(r.run("   "), Err("empty command".to_string()));
        assert_eq!(r.run("squat 5"), Err("unknown command: squat".to_string()));
    }

    #[test]
    fn registry_handlers_can_capture_state() {
        let mut r = CommandRegistry::new();
        let hits = Rc::new(Cell::new(0));
        let counter = Rc::clone(&hits);
        r.register("ping", move |_| {
            counter.set(counter.get() + 1);
            Ok("pong".to_string())
        });
        r.run("ping").unwrap();
        r.run("ping").unwrap();
        assert_eq!(hits.get(), 2);
    }

    #[test]
    fn registry_replaces_and_lists_names() {
        let mut r = registry();
        r.register("echo", |_| Ok("replaced".to_string()));
        assert_eq!(r.run("echo hi"), Ok("replaced".to_string()));
        assert_eq!(r.names(), vec!["add", "echo"]);
    }
}
