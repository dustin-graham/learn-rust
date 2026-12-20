//! Module 7: `Vec`, `HashMap`, and `HashSet`.
//!
//! Lesson: `09-modules-tests-and-collections.md`.
#![allow(unused_variables)]

use std::collections::HashMap;

/// Exercise 7.1: word frequencies.
///
/// Difficulty: ★☆☆
///
/// Split on whitespace. Lowercase each word. Trim characters that are not
/// alphanumeric from both ends of the word. Skip words that become empty.
///
/// ```text
/// word_frequencies("Squat, squat. BENCH!") == {"squat": 2, "bench": 1}
/// ```
///
/// Use the entry API: `*map.entry(key).or_insert(0) += 1;`
/// Target: O(n) time, where n is the length of the text.
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Exercise 7.2: remove duplicates, keep first occurrences.
///
/// Difficulty: ★☆☆
///
/// ```text
/// dedup_preserving_order(&[3, 1, 3, 2, 1]) == vec![3, 1, 2]
/// ```
///
/// Target: O(n) time. Use a `HashSet` to remember what you have seen.
/// (`HashSet::insert` returns `false` if the value was already there.)
pub fn dedup_preserving_order(values: &[i32]) -> Vec<i32> {
    todo!()
}

/// Exercise 7.3: group exercises by primary muscle.
///
/// Difficulty: ★★☆
///
/// Input pairs are `(exercise_name, muscle)`. Output maps each muscle to
/// the exercise names that train it, in input order.
///
/// ```text
/// group_by_muscle(&[("Squat", "quads"), ("Bench", "chest"), ("Lunge", "quads")])
///   == {"quads": ["Squat", "Lunge"], "chest": ["Bench"]}
/// ```
///
/// Use `entry(...).or_default()`. Convert `&str` to `String` only when
/// you store it.
pub fn group_by_muscle(exercises: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
    todo!()
}

/// Exercise 7.4: heaviest weight per exercise.
///
/// Difficulty: ★★☆
///
/// Input is a log of `(exercise_name, weight_kg)`. Return the highest
/// weight seen for each exercise.
///
/// ```text
/// personal_records(&[("Squat", 100.0), ("Bench", 80.0), ("Squat", 120.0)])
///   == {"Squat": 120.0, "Bench": 80.0}
/// ```
///
/// Try two versions: one with `match map.get_mut(name)`, one with the
/// entry API and `and_modify(...).or_insert(...)`.
pub fn personal_records(log: &[(&str, f64)]) -> HashMap<String, f64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequencies_basic() {
        let f = word_frequencies("Squat, squat. BENCH!");
        assert_eq!(f.len(), 2);
        assert_eq!(f["squat"], 2);
        assert_eq!(f["bench"], 1);
    }

    #[test]
    fn frequencies_empty_and_punctuation_only() {
        assert!(word_frequencies("").is_empty());
        assert!(word_frequencies(" -- ... !! ").is_empty());
    }

    #[test]
    fn frequencies_keep_inner_punctuation() {
        let f = word_frequencies("pull-up pull-up chin-up");
        assert_eq!(f["pull-up"], 2);
        assert_eq!(f["chin-up"], 1);
    }

    #[test]
    fn dedup_basic() {
        assert_eq!(dedup_preserving_order(&[3, 1, 3, 2, 1]), [3, 1, 2]);
    }

    #[test]
    fn dedup_empty_and_unique() {
        assert!(dedup_preserving_order(&[]).is_empty());
        assert_eq!(dedup_preserving_order(&[1, 2, 3]), [1, 2, 3]);
    }

    #[test]
    fn dedup_all_same() {
        assert_eq!(dedup_preserving_order(&[7, 7, 7, 7]), [7]);
    }

    #[test]
    fn group_basic() {
        let g = group_by_muscle(&[("Squat", "quads"), ("Bench", "chest"), ("Lunge", "quads")]);
        assert_eq!(g.len(), 2);
        assert_eq!(g["quads"], ["Squat", "Lunge"]);
        assert_eq!(g["chest"], ["Bench"]);
    }

    #[test]
    fn group_empty() {
        assert!(group_by_muscle(&[]).is_empty());
    }

    #[test]
    fn group_keeps_duplicates() {
        let g = group_by_muscle(&[("Row", "back"), ("Row", "back")]);
        assert_eq!(g["back"], ["Row", "Row"]);
    }

    #[test]
    fn records_basic() {
        let r = personal_records(&[("Squat", 100.0), ("Bench", 80.0), ("Squat", 120.0)]);
        assert_eq!(r.len(), 2);
        assert_eq!(r["Squat"], 120.0);
        assert_eq!(r["Bench"], 80.0);
    }

    #[test]
    fn records_lower_later_weight_does_not_replace() {
        let r = personal_records(&[("Deadlift", 200.0), ("Deadlift", 150.0)]);
        assert_eq!(r["Deadlift"], 200.0);
    }

    #[test]
    fn records_empty() {
        assert!(personal_records(&[]).is_empty());
    }

    #[test]
    fn records_case_sensitive_names() {
        let r = personal_records(&[("squat", 1.0), ("Squat", 2.0)]);
        assert_eq!(r.len(), 2);
    }
}
