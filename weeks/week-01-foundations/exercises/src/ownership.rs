//! Module 2: ownership, moves, borrowing, and slices.
//!
//! Lessons: `03-ownership-and-moves.md`, `04-borrowing-and-slices.md`.
#![allow(unused_variables)]

/// Exercise 2.1: take ownership, change, give back.
///
/// Difficulty: ★☆☆
///
/// Take ownership of `name`, append `suffix`, and return the same
/// `String`. Do not allocate a new `String`.
///
/// ```text
/// append_suffix(String::from("squat"), " (low bar)") == "squat (low bar)"
/// ```
///
/// Hint: you may write `mut name` in the parameter list. That changes
/// the binding, not the function signature.
pub fn append_suffix(name: String, suffix: &str) -> String {
    todo!()
}

/// Exercise 2.2: move every element of `src` to the end of `dest`.
///
/// Difficulty: ★☆☆
///
/// `dest` is borrowed mutably. `src` is moved in and consumed.
///
/// ```text
/// dest = [1, 2], src = [3, 4]  =>  dest == [1, 2, 3, 4]
/// ```
///
/// Constraint: do not call `.clone()`.
// Clippy sees only `todo!()` and suggests `&mut [i32]`. Your solution
// needs `Vec` methods, so the lint will stop firing. Delete this allow then.
#[allow(clippy::ptr_arg)]
pub fn merge_into(dest: &mut Vec<i32>, src: Vec<i32>) {
    todo!()
}

/// Exercise 2.3: total training volume of a list of sets.
///
/// Difficulty: ★☆☆
///
/// Each set is `(weight_kg, reps)`. Volume is the sum of
/// `weight_kg * reps` over all sets. An empty slice has volume `0.0`.
///
/// ```text
/// total_volume(&[(100.0, 5), (80.0, 10)]) == 1300.0
/// ```
///
/// Target: O(n) time, O(1) extra space.
pub fn total_volume(sets: &[(f64, u32)]) -> f64 {
    todo!()
}

/// Exercise 2.4: split a slice around its first zero.
///
/// Difficulty: ★★☆
///
/// Return `(before, after)`. The zero itself is in neither part.
/// If there is no zero, return `(values, &[])`.
///
/// ```text
/// split_at_first_zero(&[1, 2, 0, 3, 0]) == (&[1, 2], &[3, 0])
/// split_at_first_zero(&[4, 5])          == (&[4, 5], &[])
/// ```
///
/// Constraints: return sub-slices of the input. Do not allocate.
pub fn split_at_first_zero(values: &[i32]) -> (&[i32], &[i32]) {
    todo!()
}

/// Exercise 2.5: the longest non-decreasing run.
///
/// Difficulty: ★★☆
///
/// Return the longest contiguous sub-slice where each element is `>=`
/// the one before it. On a tie, return the first one. An empty input
/// gives an empty slice.
///
/// ```text
/// longest_non_decreasing_run(&[5, 1, 2, 2, 3, 0, 9]) == &[1, 2, 2, 3]
/// longest_non_decreasing_run(&[3, 2, 1])             == &[3]
/// ```
///
/// Target: O(n) time, O(1) extra space. Track start indexes, then slice
/// once at the end.
pub fn longest_non_decreasing_run(values: &[i32]) -> &[i32] {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn append_suffix_appends() {
        let s = append_suffix(String::from("squat"), " (low bar)");
        assert_eq!(s, "squat (low bar)");
    }

    #[test]
    fn append_suffix_empty_suffix() {
        assert_eq!(append_suffix(String::from("row"), ""), "row");
    }

    #[test]
    fn append_suffix_reuses_buffer() {
        let mut name = String::with_capacity(64);
        name.push_str("press");
        let ptr = name.as_ptr();
        let out = append_suffix(name, "!");
        assert_eq!(out.as_ptr(), ptr, "you allocated a new String");
    }

    #[test]
    fn merge_into_appends_in_order() {
        let mut dest = vec![1, 2];
        merge_into(&mut dest, vec![3, 4]);
        assert_eq!(dest, [1, 2, 3, 4]);
    }

    #[test]
    fn merge_into_empty_cases() {
        let mut dest = Vec::new();
        merge_into(&mut dest, vec![7]);
        assert_eq!(dest, [7]);
        merge_into(&mut dest, Vec::new());
        assert_eq!(dest, [7]);
    }

    #[test]
    fn merge_into_large_input() {
        let mut dest = vec![0; 3];
        merge_into(&mut dest, (1..=1000).collect());
        assert_eq!(dest.len(), 1003);
        assert_eq!(dest[1002], 1000);
    }

    #[test]
    fn total_volume_empty() {
        assert!(close(total_volume(&[]), 0.0));
    }

    #[test]
    fn total_volume_two_sets() {
        assert!(close(total_volume(&[(100.0, 5), (80.0, 10)]), 1300.0));
    }

    #[test]
    fn total_volume_zero_reps() {
        assert!(close(total_volume(&[(100.0, 0), (20.5, 2)]), 41.0));
    }

    #[test]
    fn split_middle_zero() {
        let (a, b) = split_at_first_zero(&[1, 2, 0, 3, 0]);
        assert_eq!(a, [1, 2]);
        assert_eq!(b, [3, 0]);
    }

    #[test]
    fn split_no_zero() {
        let (a, b) = split_at_first_zero(&[4, 5]);
        assert_eq!(a, [4, 5]);
        assert!(b.is_empty());
    }

    #[test]
    fn split_zero_at_edges() {
        let (a, b) = split_at_first_zero(&[0, 1]);
        assert!(a.is_empty());
        assert_eq!(b, [1]);
        let (a, b) = split_at_first_zero(&[1, 0]);
        assert_eq!(a, [1]);
        assert!(b.is_empty());
    }

    #[test]
    fn split_returns_subslices_of_input() {
        let data = [9, 0, 8];
        let (a, b) = split_at_first_zero(&data);
        assert_eq!(a.as_ptr(), data.as_ptr());
        assert_eq!(b.as_ptr(), data[2..].as_ptr());
    }

    #[test]
    fn split_empty() {
        let (a, b) = split_at_first_zero(&[]);
        assert!(a.is_empty() && b.is_empty());
    }

    #[test]
    fn run_basic() {
        assert_eq!(
            longest_non_decreasing_run(&[5, 1, 2, 2, 3, 0, 9]),
            [1, 2, 2, 3]
        );
    }

    #[test]
    fn run_strictly_decreasing() {
        assert_eq!(longest_non_decreasing_run(&[3, 2, 1]), [3]);
    }

    #[test]
    fn run_empty_and_single() {
        assert!(longest_non_decreasing_run(&[]).is_empty());
        assert_eq!(longest_non_decreasing_run(&[42]), [42]);
    }

    #[test]
    fn run_tie_returns_first() {
        assert_eq!(longest_non_decreasing_run(&[1, 2, 0, 3, 1, 4]), [1, 2]);
    }

    #[test]
    fn run_at_end() {
        assert_eq!(longest_non_decreasing_run(&[9, 1, 2, 3]), [1, 2, 3]);
    }
}
