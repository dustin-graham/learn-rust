//! Data parallelism with `rayon`.
//!
//! Lesson: `05-rayon.md`.
#![allow(unused_variables, unused_imports, dead_code)]

use std::collections::HashMap;

use rayon::prelude::*;

/// One logged set from a Liftlog session.
#[derive(Debug, Clone, PartialEq)]
pub struct LoggedSet {
    pub exercise: String,
    pub weight_kg: f64,
    pub reps: u32,
}

/// Estimated one-rep max with the Epley formula: `w * (1 + reps / 30)` for
/// two or more reps. One rep is already a true max, so it returns `w`.
///
/// Same rule as the capstone's personal-records read model. This helper is
/// done. Use it.
pub fn epley(weight_kg: f64, reps: u32) -> f64 {
    if reps == 1 {
        weight_kg
    } else {
        weight_kg * (1.0 + f64::from(reps) / 30.0)
    }
}

/// A finished session with its total volume (sum of weight × reps).
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSummary {
    pub id: u32,
    pub volume_kg: f64,
}

/// Exercise 1 — Word count with `fold` and `reduce`.
///
/// Count words across all lines in parallel. A word is a whitespace-separated
/// token, lowercased. Use `par_iter().fold(...).reduce(...)`: each rayon task
/// folds into its own `HashMap`, then the maps are merged.
///
/// - `["a b", "B c"]` → `{"a": 1, "b": 2, "c": 1}`
///
/// Difficulty: ★★☆
pub fn par_word_count(lines: &[String]) -> HashMap<String, usize> {
    todo!()
}

/// Exercise 2 — Best estimated 1RM per exercise, in parallel.
///
/// For each exercise name, return the highest `epley(weight, reps)` across
/// all its sets. Skip sets with `reps == 0`.
///
/// - `[("squat", 100.0, 5), ("squat", 110.0, 1)]` → `{"squat": 116.66..}` (110 × 1 rep is only 110.0)
///
/// Target: O(n) work, spread across threads.
///
/// Difficulty: ★★☆
pub fn best_e1rm(sets: &[LoggedSet]) -> HashMap<String, f64> {
    todo!()
}

/// Exercise 3 — Parallel sort.
///
/// Sort sessions by `volume_kg` descending. Break ties by `id` ascending.
/// Use `par_sort_unstable_by`. Compare `f64` with `total_cmp`.
///
/// Difficulty: ★☆☆
pub fn par_sort_by_volume(sessions: &mut [SessionSummary]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(ex: &str, w: f64, r: u32) -> LoggedSet {
        LoggedSet {
            exercise: ex.to_string(),
            weight_kg: w,
            reps: r,
        }
    }

    #[test]
    fn word_count_basic() {
        let lines = vec!["a b".to_string(), "B c".to_string()];
        let wc = par_word_count(&lines);
        assert_eq!(wc.get("a"), Some(&1));
        assert_eq!(wc.get("b"), Some(&2));
        assert_eq!(wc.get("c"), Some(&1));
        assert_eq!(wc.len(), 3);
    }

    #[test]
    fn word_count_empty() {
        assert!(par_word_count(&[]).is_empty());
        assert!(par_word_count(&["   ".to_string()]).is_empty());
    }

    #[test]
    fn word_count_large() {
        let lines: Vec<String> = (0..10_000).map(|i| format!("rep set{}", i % 3)).collect();
        let wc = par_word_count(&lines);
        assert_eq!(wc.get("rep"), Some(&10_000));
        assert_eq!(wc.get("set0"), Some(&3334));
    }

    #[test]
    fn e1rm_picks_best() {
        let best = best_e1rm(&[set("squat", 100.0, 5), set("squat", 110.0, 1)]);
        let squat = best["squat"];
        assert!((squat - 116.666_666).abs() < 1e-3, "got {squat}");
    }

    #[test]
    fn e1rm_many_exercises_and_zero_reps() {
        let best = best_e1rm(&[
            set("bench", 80.0, 0),
            set("bench", 60.0, 10),
            set("deadlift", 200.0, 1),
            set("press", 50.0, 0),
        ]);
        assert!((best["bench"] - 80.0).abs() < 1e-9);
        assert!((best["deadlift"] - 200.0).abs() < 1e-9);
        assert!(!best.contains_key("press"));
    }

    #[test]
    fn e1rm_large_input() {
        let sets: Vec<LoggedSet> = (0..50_000)
            .map(|i| set(if i % 2 == 0 { "a" } else { "b" }, f64::from(i % 100), 1))
            .collect();
        let best = best_e1rm(&sets);
        assert_eq!(best["a"], epley(98.0, 1));
        assert_eq!(best["b"], epley(99.0, 1));
    }

    #[test]
    fn sort_by_volume_desc_then_id() {
        let mut s = vec![
            SessionSummary {
                id: 3,
                volume_kg: 10.0,
            },
            SessionSummary {
                id: 1,
                volume_kg: 50.0,
            },
            SessionSummary {
                id: 2,
                volume_kg: 10.0,
            },
        ];
        par_sort_by_volume(&mut s);
        let ids: Vec<u32> = s.iter().map(|x| x.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn sort_empty_and_single() {
        let mut empty: Vec<SessionSummary> = Vec::new();
        par_sort_by_volume(&mut empty);
        assert!(empty.is_empty());

        let mut one = vec![SessionSummary {
            id: 9,
            volume_kg: 1.5,
        }];
        par_sort_by_volume(&mut one);
        assert_eq!(one[0].id, 9);
    }

    #[test]
    fn sort_large_is_sorted() {
        let mut s: Vec<SessionSummary> = (0..20_000)
            .map(|i| SessionSummary {
                id: i,
                volume_kg: f64::from((i * 7919) % 1000),
            })
            .collect();
        par_sort_by_volume(&mut s);
        assert!(s.windows(2).all(|w| w[0].volume_kg > w[1].volume_kg
            || (w[0].volume_kg == w[1].volume_kg && w[0].id < w[1].id)));
    }
}
