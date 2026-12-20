//! Declarative macros with `macro_rules!`. Lesson: `lessons/07-declarative-macros.md`.
//!
//! Every macro below has a stub arm that expands to `todo!()` (or to items whose
//! bodies are `todo!()`). Replace the stub arms with real rules. Keep the
//! matcher shapes that the tests use.
//!
//! All macros are `#[macro_export]`, so they live at the crate root:
//! `week06::max_of!`, `week06::hashmap!`, and so on.
//!
//! Debug tip: `cargo expand` (an optional cargo plugin) shows what a macro produced.

/// Stub helper. It passes a value through and panics, so unfinished macros
/// still type-check. Delete it when every macro in this file is done.
#[doc(hidden)]
pub fn __unfinished<T>(_value: T) -> T {
    todo!("this macro is not implemented yet")
}

/// Exercise M1 — `max_of!`: the largest of one or more expressions.
///
/// Difficulty: ★☆☆
///
/// ```text
/// max_of!(3)          == 3
/// max_of!(3, 9, 4)    == 9
/// max_of!(1.5, -2.0)  == 1.5   (works for any PartialOrd + Copy type)
/// ```
///
/// Constraints:
/// - Recursive macro: a base case for one expression, a recursive case for more.
/// - Each argument expression is evaluated exactly once.
/// - Accept an optional trailing comma.
#[macro_export]
macro_rules! max_of {
    // Stub arm. Replace it with a base case and a recursive case.
    ($first:expr $(, $rest:expr)* $(,)?) => {{
        let first = $first;
        $( let _ = $rest; )*
        $crate::macros::__unfinished(first)
    }};
}

/// Exercise M2 — `hashmap!`: a `HashMap` literal.
///
/// Difficulty: ★☆☆
///
/// ```text
/// let m = hashmap! { "squat" => 140, "bench" => 100 };
/// let empty: HashMap<&str, i32> = hashmap! {};
/// ```
///
/// Constraints:
/// - Pre-size the map with the number of entries (no rehash while inserting).
///   Hint: count entries with a helper rule; see M3.
/// - Accept an optional trailing comma.
/// - Use `::std::collections::HashMap` (a fully qualified path) so the macro
///   works where the caller has not imported `HashMap`.
#[macro_export]
macro_rules! hashmap {
    // Stub arm. It builds the map without pre-sizing, then panics.
    ($($key:expr => $value:expr),* $(,)?) => {
        $crate::macros::__unfinished(
            <::std::collections::HashMap<_, _> as ::core::iter::FromIterator<_>>::from_iter(
                [$(($key, $value)),*],
            ),
        )
    };
}

/// Exercise M3 — `count_tts!`: count token trees at compile time.
///
/// Difficulty: ★★☆
///
/// ```text
/// count_tts!()          == 0
/// count_tts!(a b c)     == 3
/// count_tts!((a b) [c]) == 2   (a group counts as one token tree)
/// ```
///
/// Constraints:
/// - The expansion must be a constant expression of type `usize`
///   (it must work in `const N: usize = count_tts!(a b);`).
/// - Do not expand to `1 + 1 + 1 + ...` recursively for long inputs if you can
///   avoid it. A slice-length trick is fine: `<[()]>::len(&[...])`.
#[macro_export]
macro_rules! count_tts {
    // Stub: returns 0 so the `const` test compiles. Replace this arm.
    ($($tokens:tt)*) => {
        0usize
    };
}

/// Exercise M4 — `ensure!`: early-return an error when a condition is false.
///
/// Difficulty: ★☆☆
///
/// ```text
/// fn check(reps: u32) -> Result<u32, String> {
///     ensure!(reps > 0, "reps must be positive");
///     Ok(reps)
/// }
/// ```
///
/// Constraints:
/// - Expands to `if !(cond) { return Err(::core::convert::From::from(err)); }`
///   so the error converts like `?` does.
/// - Accept an optional trailing comma.
#[macro_export]
macro_rules! ensure {
    // Stub arm. It evaluates both expressions, then panics.
    ($cond:expr, $err:expr $(,)?) => {{
        let _ = (&$cond, &$err);
        $crate::macros::__unfinished(())
    }};
}

/// Exercise M5 — `newtype!`: generate a validated newtype.
///
/// Difficulty: ★★☆
///
/// ```text
/// newtype! {
///     /// Repetitions in one set.
///     pub struct Reps(u16) where |v| v > 0;
/// }
/// Reps::new(5)  == Some(Reps(5))
/// Reps::new(0)  == None
/// Reps::new(5).unwrap().get() == 5
/// format!("{}", Reps::new(5).unwrap()) == "5"
/// ```
///
/// The stub already generates the struct and the method signatures, so the
/// tests compile. Your job:
/// - Implement `new` with the predicate, `get`, and `Display`.
/// - Pass through doc comments and other attributes (`$(#[$meta:meta])*`).
/// - Keep the field private so `new` is the only constructor.
#[macro_export]
macro_rules! newtype {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident($inner:ty) where |$arg:ident| $check:expr;
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        $vis struct $name($inner);

        impl $name {
            #[allow(unused_variables)]
            $vis fn new(value: $inner) -> ::core::option::Option<Self> {
                todo!("newtype! new")
            }

            $vis fn get(self) -> $inner {
                todo!("newtype! get")
            }
        }

        impl ::core::fmt::Display for $name {
            #[allow(unused_variables)]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                todo!("newtype! Display")
            }
        }
    };
}

/// Exercise M6 — `event_names!`: an event enum that knows its wire names.
///
/// Difficulty: ★★★
///
/// ```text
/// event_names! {
///     pub enum SessionEventKind { SessionStarted, SetLogged, SessionCompleted }
/// }
/// SessionEventKind::SetLogged.name() == "SetLogged"
/// SessionEventKind::ALL == &[SessionStarted, SetLogged, SessionCompleted]
/// SessionEventKind::from_name("SetLogged") == Some(SessionEventKind::SetLogged)
/// SessionEventKind::from_name("Nope")      == None
/// ```
///
/// Constraints:
/// - `name` uses `stringify!`, so the wire name can never drift from the variant.
/// - `ALL` is an associated `const` slice in declaration order.
/// - `from_name` is a `match` on string literals (no allocation, no map).
#[macro_export]
macro_rules! event_names {
    ($vis:vis enum $name:ident { $($variant:ident),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $($variant),*
        }

        impl $name {
            $vis const ALL: &'static [$name] = &[];

            $vis fn name(self) -> &'static str {
                todo!("event_names! name")
            }

            #[allow(unused_variables)]
            $vis fn from_name(name: &str) -> ::core::option::Option<Self> {
                todo!("event_names! from_name")
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    // M1
    #[test]
    fn max_of_single() {
        assert_eq!(max_of!(3), 3);
    }

    #[test]
    fn max_of_many_with_trailing_comma() {
        assert_eq!(max_of!(3, 9, 4,), 9);
        assert_eq!(max_of!(1.5, -2.0), 1.5);
    }

    #[test]
    fn max_of_evaluates_each_argument_once() {
        let mut calls = 0;
        let mut next = |v: i32| {
            calls += 1;
            v
        };
        assert_eq!(max_of!(next(1), next(7), next(3)), 7);
        assert_eq!(calls, 3);
    }

    // M2
    #[test]
    fn hashmap_literal() {
        let m = hashmap! { "squat" => 140, "bench" => 100, };
        assert_eq!(m.len(), 2);
        assert_eq!(m["squat"], 140);
    }

    #[test]
    fn hashmap_empty() {
        let m: HashMap<&str, i32> = hashmap! {};
        assert!(m.is_empty());
    }

    #[test]
    fn hashmap_is_presized() {
        // Without pre-sizing, 20 inserts reallocate the table several times.
        let (m, allocations) = crate::alloc_count::count_allocations(|| {
            hashmap! {
                1 => 'a', 2 => 'b', 3 => 'c', 4 => 'd', 5 => 'e',
                6 => 'f', 7 => 'g', 8 => 'h', 9 => 'i', 10 => 'j',
                11 => 'k', 12 => 'l', 13 => 'm', 14 => 'n', 15 => 'o',
                16 => 'p', 17 => 'q', 18 => 'r', 19 => 's', 20 => 't',
            }
        });
        assert_eq!(m.get(&2), Some(&'b'));
        assert_eq!(allocations, 1);
    }

    // M3
    #[test]
    fn count_tts_basic() {
        assert_eq!(count_tts!(), 0);
        assert_eq!(count_tts!(a b c), 3);
        assert_eq!(count_tts!((a b) [c]), 2);
    }

    #[test]
    fn count_tts_is_const() {
        const N: usize = count_tts!(x y z w);
        let array = [0u8; N];
        assert_eq!(array.len(), 4);
    }

    // M4
    fn check_reps(reps: u32) -> Result<u32, String> {
        ensure!(reps > 0, "reps must be positive");
        ensure!(reps <= 100, format!("{reps} reps is not a set"),);
        Ok(reps)
    }

    #[test]
    fn ensure_passes_and_fails() {
        assert_eq!(check_reps(5), Ok(5));
        assert_eq!(check_reps(0), Err("reps must be positive".to_string()));
        assert_eq!(check_reps(500), Err("500 reps is not a set".to_string()));
    }

    // M5
    newtype! {
        /// Repetitions in one set.
        pub struct Reps(u16) where |v| v > 0;
    }

    #[test]
    fn newtype_validates() {
        assert!(Reps::new(0).is_none());
        let reps = Reps::new(5).expect("5 is valid");
        assert_eq!(reps.get(), 5);
    }

    #[test]
    fn newtype_displays_inner() {
        assert_eq!(Reps::new(12).unwrap().to_string(), "12");
    }

    // M6
    event_names! {
        pub enum SessionEventKind { SessionStarted, SetLogged, SessionCompleted, }
    }

    #[test]
    fn event_names_round_trip() {
        for kind in SessionEventKind::ALL {
            assert_eq!(SessionEventKind::from_name(kind.name()), Some(*kind));
        }
    }

    #[test]
    fn event_names_all_in_order() {
        assert_eq!(
            SessionEventKind::ALL,
            &[
                SessionEventKind::SessionStarted,
                SessionEventKind::SetLogged,
                SessionEventKind::SessionCompleted
            ]
        );
        assert_eq!(SessionEventKind::SetLogged.name(), "SetLogged");
        assert_eq!(SessionEventKind::from_name("Nope"), None);
    }
}
