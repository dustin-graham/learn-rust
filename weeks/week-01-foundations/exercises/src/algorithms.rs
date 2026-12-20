//! Module 8: fundamentals track. Big-O, arrays, strings, hash maps,
//! two pointers, sliding windows.
//!
//! Lesson: `fundamentals.md`.
//!
//! State the time and space complexity of each solution in a comment
//! above your code. Interviewers ask for it every time.
#![allow(unused_variables)]

/// Exercise 8.1: reverse a slice in place.
///
/// Difficulty: ★☆☆
///
/// Constraints: do not call `.reverse()`. Use two indexes and
/// `values.swap(i, j)`.
/// Target: O(n) time, O(1) extra space.
pub fn reverse_in_place(values: &mut [i32]) {
    todo!()
}

/// Exercise 8.2: two-sum on a sorted slice.
///
/// Difficulty: ★☆☆
///
/// `nums` is sorted ascending. Return indexes `(i, j)` with `i < j` and
/// `nums[i] + nums[j] == target`, or `None`. If several pairs exist,
/// return the one with the smallest `i`. (The classic two-pointer walk
/// finds it.) Values may be close to `i32::MIN` or `i32::MAX`: the sum of
/// two of them must not overflow.
///
/// ```text
/// two_sum_sorted(&[1, 3, 4, 6, 9], 10) == Some((0, 4))
/// ```
///
/// Target: O(n) time, O(1) extra space.
pub fn two_sum_sorted(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    todo!()
}

/// Exercise 8.3: anagram check.
///
/// Difficulty: ★☆☆
///
/// Two strings are anagrams if they contain the same characters with the
/// same counts. Compare `char`s exactly (case-sensitive, spaces count).
///
/// ```text
/// is_anagram("listen", "silent") == true
/// is_anagram("rat", "car")       == false
/// ```
///
/// Target: O(n) time with a `HashMap<char, i32>`. Then think: what is the
/// cost of the "sort both and compare" solution?
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

/// Exercise 8.4: two-sum on an unsorted slice.
///
/// Difficulty: ★★☆
///
/// Return indexes `(i, j)` with `i < j` and `nums[i] + nums[j] == target`.
/// The tests have at most one answer. Return `None` if there is none.
///
/// ```text
/// two_sum(&[2, 7, 11, 15], 9) == Some((0, 1))
/// two_sum(&[3, 3], 6)         == Some((0, 1))
/// ```
///
/// Target: O(n) time, O(n) space. One pass with a `HashMap<i32, usize>`
/// from value to index. Watch out for overflow in `target - x`.
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    todo!()
}

/// Exercise 8.5: remove duplicates from a sorted vector, in place.
///
/// Difficulty: ★★☆
///
/// Keep the first of each run of equal values. Shrink the vector at the
/// end with `truncate`.
///
/// ```text
/// [1, 1, 2, 3, 3, 3]  =>  [1, 2, 3]
/// ```
///
/// Constraints: do not call `dedup`, do not allocate.
/// Target: O(n) time, O(1) extra space. Use a read index and a write index.
// Clippy sees only `todo!()` and suggests `&mut [i32]`. Your solution
// needs `Vec` methods, so the lint will stop firing. Delete this allow then.
#[allow(clippy::ptr_arg)]
pub fn dedup_sorted_in_place(values: &mut Vec<i32>) {
    todo!()
}

/// Exercise 8.6: maximum sum of a window of size `k`.
///
/// Difficulty: ★★☆
///
/// Return the largest sum of `k` consecutive values. Return `None` if
/// `k == 0` or `k > values.len()`.
///
/// ```text
/// max_window_sum(&[2, 1, 5, 1, 3, 2], 3) == Some(9)   // 5 + 1 + 3
/// ```
///
/// Target: O(n) time, O(1) extra space. Do not re-sum each window: add
/// the value that enters and subtract the value that leaves.
pub fn max_window_sum(values: &[i64], k: usize) -> Option<i64> {
    todo!()
}

/// Exercise 8.7: longest substring without a repeated character.
///
/// Difficulty: ★★★
///
/// Return the length, in `char`s, of the longest run of characters with
/// no repeats.
///
/// ```text
/// longest_unique_substring_len("abcabcbb") == 3   // "abc"
/// longest_unique_substring_len("pwwkew")   == 3   // "wke"
/// longest_unique_substring_len("")         == 0
/// ```
///
/// Target: O(n) time. Sliding window: a `HashMap<char, usize>` from a
/// character to the index where you last saw it. When you see a repeat
/// inside the window, move the window start past it.
pub fn longest_unique_substring_len(s: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_odd_and_even() {
        let mut a = [1, 2, 3];
        reverse_in_place(&mut a);
        assert_eq!(a, [3, 2, 1]);
        let mut b = [1, 2, 3, 4];
        reverse_in_place(&mut b);
        assert_eq!(b, [4, 3, 2, 1]);
    }

    #[test]
    fn reverse_tiny() {
        let mut empty: [i32; 0] = [];
        reverse_in_place(&mut empty);
        let mut one = [9];
        reverse_in_place(&mut one);
        assert_eq!(one, [9]);
    }

    #[test]
    fn reverse_sub_slice() {
        let mut a = [1, 2, 3, 4, 5];
        reverse_in_place(&mut a[1..4]);
        assert_eq!(a, [1, 4, 3, 2, 5]);
    }

    #[test]
    fn sorted_two_sum_found() {
        assert_eq!(two_sum_sorted(&[1, 3, 4, 6, 9], 10), Some((0, 4)));
        assert_eq!(two_sum_sorted(&[1, 2], 3), Some((0, 1)));
    }

    #[test]
    fn sorted_two_sum_missing() {
        assert_eq!(two_sum_sorted(&[1, 2, 4], 100), None);
        assert_eq!(two_sum_sorted(&[5], 10), None);
        assert_eq!(two_sum_sorted(&[], 0), None);
    }

    #[test]
    fn sorted_two_sum_negatives_and_duplicates() {
        assert_eq!(two_sum_sorted(&[-4, -1, 2, 2, 7], 4), Some((2, 3)));
        assert_eq!(two_sum_sorted(&[-4, -1, 2, 2, 7], 3), Some((0, 4)));
    }

    #[test]
    fn sorted_two_sum_extremes_do_not_overflow() {
        assert_eq!(two_sum_sorted(&[1, i32::MAX], i32::MAX), None);
        assert_eq!(two_sum_sorted(&[i32::MIN, -1, i32::MAX], -1), Some((0, 2)));
    }

    #[test]
    fn anagram_true() {
        assert!(is_anagram("listen", "silent"));
        assert!(is_anagram("", ""));
        assert!(is_anagram("ünï", "ïnü"));
    }

    #[test]
    fn anagram_false() {
        assert!(!is_anagram("rat", "car"));
        assert!(!is_anagram("aab", "abb"));
        assert!(!is_anagram("ab", "abc"));
    }

    #[test]
    fn anagram_case_sensitive() {
        assert!(!is_anagram("Abc", "abc"));
    }

    #[test]
    fn two_sum_found() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
    }

    #[test]
    fn two_sum_same_value_twice() {
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    }

    #[test]
    fn two_sum_does_not_use_one_element_twice() {
        assert_eq!(two_sum(&[3, 5], 6), None);
    }

    #[test]
    fn two_sum_extremes_do_not_overflow() {
        assert_eq!(two_sum(&[i32::MIN, 1, i32::MAX], -1), Some((0, 2)));
        assert_eq!(two_sum(&[i32::MAX, 5], i32::MIN), None);
    }

    #[test]
    fn dedup_runs() {
        let mut v = vec![1, 1, 2, 3, 3, 3];
        dedup_sorted_in_place(&mut v);
        assert_eq!(v, [1, 2, 3]);
    }

    #[test]
    fn dedup_edge_cases() {
        let mut empty: Vec<i32> = Vec::new();
        dedup_sorted_in_place(&mut empty);
        assert!(empty.is_empty());
        let mut same = vec![4, 4, 4];
        dedup_sorted_in_place(&mut same);
        assert_eq!(same, [4]);
        let mut unique = vec![-1, 0, 1];
        dedup_sorted_in_place(&mut unique);
        assert_eq!(unique, [-1, 0, 1]);
    }

    #[test]
    fn dedup_does_not_reallocate() {
        let mut v = vec![1, 1, 2, 2];
        let ptr = v.as_ptr();
        dedup_sorted_in_place(&mut v);
        assert_eq!(v, [1, 2]);
        assert_eq!(v.as_ptr(), ptr);
    }

    #[test]
    fn window_basic() {
        assert_eq!(max_window_sum(&[2, 1, 5, 1, 3, 2], 3), Some(9));
        assert_eq!(max_window_sum(&[2, 1, 5, 1, 3, 2], 1), Some(5));
    }

    #[test]
    fn window_whole_slice() {
        assert_eq!(max_window_sum(&[1, 2, 3], 3), Some(6));
    }

    #[test]
    fn window_invalid_k() {
        assert_eq!(max_window_sum(&[1, 2, 3], 0), None);
        assert_eq!(max_window_sum(&[1, 2, 3], 4), None);
        assert_eq!(max_window_sum(&[], 1), None);
    }

    #[test]
    fn window_all_negative() {
        assert_eq!(max_window_sum(&[-5, -1, -3, -2], 2), Some(-4));
    }

    #[test]
    fn unique_classic() {
        assert_eq!(longest_unique_substring_len("abcabcbb"), 3);
        assert_eq!(longest_unique_substring_len("bbbbb"), 1);
        assert_eq!(longest_unique_substring_len("pwwkew"), 3);
    }

    #[test]
    fn unique_edges() {
        assert_eq!(longest_unique_substring_len(""), 0);
        assert_eq!(longest_unique_substring_len("a"), 1);
        assert_eq!(longest_unique_substring_len("abcdef"), 6);
    }

    #[test]
    fn unique_repeat_outside_window() {
        assert_eq!(longest_unique_substring_len("abba"), 2);
        assert_eq!(longest_unique_substring_len("tmmzuxt"), 5);
    }

    #[test]
    fn unique_counts_chars_not_bytes() {
        assert_eq!(longest_unique_substring_len("ééa"), 2);
    }
}
