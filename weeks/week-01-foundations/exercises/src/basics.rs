//! Module 1: variables, types, functions, and control flow.
//!
//! Lessons: `02-variables-types-functions.md`.
#![allow(unused_variables)]

/// Exercise 1.1: convert Celsius to Fahrenheit.
///
/// Difficulty: ★☆☆
///
/// Formula: `F = C × 9 / 5 + 32`.
///
/// ```text
/// celsius_to_fahrenheit(0.0)    == 32.0
/// celsius_to_fahrenheit(100.0)  == 212.0
/// celsius_to_fahrenheit(-40.0)  == -40.0
/// ```
///
/// Constraint: write the body as one expression. Do not use `return`.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

/// Exercise 1.2: describe the sign of a number.
///
/// Difficulty: ★☆☆
///
/// Return `"negative"`, `"zero"`, or `"positive"`.
///
/// ```text
/// sign_label(-3) == "negative"
/// sign_label(0)  == "zero"
/// sign_label(7)  == "positive"
/// ```
///
/// Constraint: use `if` as an expression. Do not use `return`.
pub fn sign_label(n: i32) -> &'static str {
    todo!()
}

/// Exercise 1.3: FizzBuzz for a single number.
///
/// Difficulty: ★☆☆
///
/// Return `"FizzBuzz"` if `n` is divisible by 15, `"Fizz"` if divisible
/// by 3, `"Buzz"` if divisible by 5, else the number as text.
///
/// ```text
/// fizzbuzz(3)  == "Fizz"
/// fizzbuzz(10) == "Buzz"
/// fizzbuzz(30) == "FizzBuzz"
/// fizzbuzz(7)  == "7"
/// ```
///
/// Try it with `match` on a tuple: `match (n % 3, n % 5) { ... }`.
pub fn fizzbuzz(n: u32) -> String {
    todo!()
}

/// Exercise 1.4: count Collatz steps.
///
/// Difficulty: ★★☆
///
/// Start at `n`. If the value is even, halve it. If it is odd, compute
/// `3 * value + 1`. Count the steps until the value is `1`.
///
/// ```text
/// collatz_steps(1) == 0
/// collatz_steps(6) == 8   // 6 3 10 5 16 8 4 2 1
/// ```
///
/// Constraints: `n >= 1` (panic with `assert!` if `n == 0`).
/// Use a `while` loop or a `loop` with `break`. Use `let mut` only where
/// you need it.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn celsius_freezing_and_boiling() {
        assert!(close(celsius_to_fahrenheit(0.0), 32.0));
        assert!(close(celsius_to_fahrenheit(100.0), 212.0));
    }

    #[test]
    fn celsius_minus_forty_is_the_same() {
        assert!(close(celsius_to_fahrenheit(-40.0), -40.0));
    }

    #[test]
    fn celsius_fraction() {
        assert!(close(celsius_to_fahrenheit(37.5), 99.5));
    }

    #[test]
    fn sign_label_all_cases() {
        assert_eq!(sign_label(-3), "negative");
        assert_eq!(sign_label(0), "zero");
        assert_eq!(sign_label(7), "positive");
    }

    #[test]
    fn sign_label_extremes() {
        assert_eq!(sign_label(i32::MIN), "negative");
        assert_eq!(sign_label(i32::MAX), "positive");
    }

    #[test]
    fn fizzbuzz_multiples() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
    }

    #[test]
    fn fizzbuzz_plain_numbers() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn fizzbuzz_zero_is_divisible_by_everything() {
        assert_eq!(fizzbuzz(0), "FizzBuzz");
    }

    #[test]
    fn collatz_one_needs_no_steps() {
        assert_eq!(collatz_steps(1), 0);
    }

    #[test]
    fn collatz_small_values() {
        assert_eq!(collatz_steps(2), 1);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(7), 16);
    }

    #[test]
    fn collatz_27_is_long() {
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    #[should_panic]
    fn collatz_zero_panics() {
        collatz_steps(0);
    }
}
