//! Module 5: iterators, adapters, and your own `Iterator` types.
//!
//! Lesson: `07-iterators.md`.
#![allow(unused_variables, dead_code)]

use std::collections::BTreeMap;

/// One set of an exercise in a session log.
#[derive(Debug, Clone, PartialEq)]
pub struct Set {
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: u32,
}

/// Exercise 5.1: group and sum with adapters.
///
/// Difficulty: ★☆☆
///
/// Return the training volume (`weight_kg * reps`) per exercise. A
/// `BTreeMap` keeps keys sorted, which makes output deterministic.
///
/// ```text
/// [squat 100x5, bench 60x10, squat 100x3] -> {"bench": 600.0, "squat": 800.0}
/// ```
///
/// Write it with `iter()` and `fold` (or a `for` loop over `iter()` with
/// `entry`). No indexing.
pub fn volume_by_exercise(sets: &[Set]) -> BTreeMap<String, f64> {
    todo!()
}

/// Exercise 5.2: a pipeline of adapters.
///
/// Difficulty: ★★☆
///
/// Split `text` into words: maximal runs of ASCII letters. Lowercase each
/// word. Count them. Return the `n` most frequent as `(word, count)`,
/// sorted by count descending, then by word ascending.
///
/// ```text
/// top_words("Squat, bench. SQUAT! row squat bench", 2)
///     == [("squat", 3), ("bench", 2)]
/// ```
///
/// Target: O(w log w) for w distinct words.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}

/// The Fibonacci sequence 0, 1, 1, 2, 3, 5, ... as an iterator.
#[derive(Debug, Clone)]
pub struct Fibonacci {
    curr: Option<u64>,
    next: Option<u64>,
}

/// Exercise 5.3 (part 1): a constructor.
///
/// Difficulty: ★☆☆
///
/// The first item is `0`, the second is `1`. Both fields are `Option`s:
/// `None` means "that value would overflow a `u64`", so the iterator can
/// end cleanly instead of panicking.
pub fn fibonacci() -> Fibonacci {
    todo!()
}

/// Exercise 5.3 (part 2): implement `Iterator`.
///
/// Yield every Fibonacci number that fits in a `u64`, then return `None`
/// forever. Use `checked_add` so you never overflow.
///
/// Once `next` exists, every adapter (`take`, `filter`, `sum`, ...) works
/// on `Fibonacci` for free.
impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

/// Exercise 5.4: return an iterator with `impl Iterator`.
///
/// Difficulty: ★★☆
///
/// Yield the largest value seen so far at each position.
///
/// ```text
/// running_max(&[3, 1, 4, 1, 5, 2]).collect::<Vec<_>>() == [3, 3, 4, 4, 5, 5]
/// ```
///
/// Use `scan`. Do not allocate. The iterator is lazy: it does nothing
/// until the caller pulls items.
pub fn running_max(values: &[i32]) -> impl Iterator<Item = i32> {
    // Replace this whole body. `todo!()` alone does not implement
    // `Iterator`, so the stub wraps it in `from_fn`.
    std::iter::from_fn(|| todo!())
}

/// An adapter that yields overlapping pairs: `a, b, c` -> `(a, b), (b, c)`.
#[derive(Debug, Clone)]
pub struct Pairwise<I: Iterator> {
    iter: I,
    prev: Option<I::Item>,
}

/// Exercise 5.5 (part 1): an iterator adapter.
///
/// Difficulty: ★★★
///
/// Pull from the inner iterator. Keep the previous item in `prev`. On
/// the first call, fill `prev` before you can form a pair.
///
/// ```text
/// [1, 2, 3].into_iter().pairwise() -> (1, 2), (2, 3)
/// [1].into_iter().pairwise()       -> nothing
/// ```
impl<I> Iterator for Pairwise<I>
where
    I: Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

/// Exercise 5.5 (part 2): an extension trait.
///
/// Give every iterator a `.pairwise()` method. The blanket `impl` below
/// does the "every iterator" part. You write the default method body.
pub trait PairwiseExt: Iterator + Sized {
    fn pairwise(self) -> Pairwise<Self> {
        todo!()
    }
}

impl<I: Iterator> PairwiseExt for I {}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(exercise: &str, weight_kg: f64, reps: u32) -> Set {
        Set {
            exercise: exercise.into(),
            weight_kg,
            reps,
        }
    }

    #[test]
    fn ex5_1_volume_by_exercise() {
        let sets = [
            set("squat", 100.0, 5),
            set("bench", 60.0, 10),
            set("squat", 100.0, 3),
        ];
        let v = volume_by_exercise(&sets);
        assert_eq!(v.len(), 2);
        assert_eq!(v["squat"], 800.0);
        assert_eq!(v["bench"], 600.0);
        assert_eq!(v.keys().collect::<Vec<_>>(), ["bench", "squat"]);
    }

    #[test]
    fn ex5_1_volume_empty() {
        assert!(volume_by_exercise(&[]).is_empty());
    }

    #[test]
    fn ex5_2_top_words() {
        let got = top_words("Squat, bench. SQUAT! row squat bench", 2);
        assert_eq!(got, vec![("squat".into(), 3), ("bench".into(), 2)]);
    }

    #[test]
    fn ex5_2_ties_sorted_by_word() {
        let got = top_words("b a c a b c d", 3);
        assert_eq!(got, vec![("a".into(), 2), ("b".into(), 2), ("c".into(), 2)]);
    }

    #[test]
    fn ex5_2_edge_cases() {
        assert!(top_words("", 3).is_empty());
        assert!(top_words("a b", 0).is_empty());
        assert_eq!(top_words("one2two", 5).len(), 2);
    }

    #[test]
    fn ex5_3_first_ten() {
        let first: Vec<u64> = fibonacci().take(10).collect();
        assert_eq!(first, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn ex5_3_adapters_work() {
        let even_sum: u64 = fibonacci()
            .take_while(|&n| n < 4_000_000)
            .filter(|n| n % 2 == 0)
            .sum();
        assert_eq!(even_sum, 4_613_732);
    }

    #[test]
    fn ex5_3_stops_before_overflow() {
        let mut fib = fibonacci();
        assert_eq!(fib.by_ref().count(), 94);
        assert_eq!(fib.next(), None);
        assert_eq!(fibonacci().last(), Some(12_200_160_415_121_876_738));
    }

    #[test]
    fn ex5_4_running_max() {
        let got: Vec<i32> = running_max(&[3, 1, 4, 1, 5, 2]).collect();
        assert_eq!(got, vec![3, 3, 4, 4, 5, 5]);
        assert_eq!(running_max(&[]).count(), 0);
        let negatives: Vec<i32> = running_max(&[-5, -7, -1]).collect();
        assert_eq!(negatives, vec![-5, -5, -1]);
    }

    #[test]
    fn ex5_5_pairwise() {
        let pairs: Vec<(i32, i32)> = vec![1, 2, 3, 4].into_iter().pairwise().collect();
        assert_eq!(pairs, vec![(1, 2), (2, 3), (3, 4)]);
    }

    #[test]
    fn ex5_5_pairwise_short_inputs() {
        assert_eq!(std::iter::empty::<i32>().pairwise().count(), 0);
        assert_eq!(std::iter::once(1).pairwise().count(), 0);
    }

    #[test]
    fn ex5_5_pairwise_composes() {
        // Count how many times the weight went up between sets.
        let weights = [60, 80, 80, 100, 90, 100];
        let increases = weights.iter().pairwise().filter(|(a, b)| b > a).count();
        assert_eq!(increases, 3);
    }
}
