//! Binary heaps, priority queues, and tries.
//!
//! Lesson: `fundamentals.md` (sections 3 and 4).
#![allow(dead_code, unused_variables, unused_mut)]

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

// ---------------------------------------------------------------------------
// Exercise 3.31: your own binary heap
// ---------------------------------------------------------------------------

/// Exercise 3.31 — A min-heap stored in a `Vec`.
///
/// For the node at index `i`: parent `(i - 1) / 2`, children `2i + 1` and
/// `2i + 2`. Every parent is `<=` its children.
///
/// - `push`: append, then sift up. O(log n).
/// - `pop`: swap the root with the last item, remove it, sift the new root
///   down. O(log n).
/// - `from_vec`: sift down every non-leaf, from the last one to the root.
///   O(n), not O(n log n).
///
/// Write private `sift_up` and `sift_down` helpers.
///
/// Difficulty: ★★☆
#[derive(Debug, Clone)]
pub struct MinHeap<T> {
    data: Vec<T>,
}

impl<T: Ord> Default for MinHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> MinHeap<T> {
    /// Given.
    pub fn new() -> Self {
        MinHeap { data: Vec::new() }
    }

    pub fn from_vec(data: Vec<T>) -> Self {
        todo!()
    }

    pub fn push(&mut self, value: T) {
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.32: merge k sorted lists
// ---------------------------------------------------------------------------

/// Exercise 3.32 — Merges `k` ascending lists into one ascending list.
///
/// Keep one "cursor" per list in a min-heap: `(value, list index, position)`.
/// Pop the smallest, then push the next item from the same list.
///
/// Target: O(N log k), where N is the total number of items.
///
/// Difficulty: ★★☆
pub fn merge_k_sorted(lists: Vec<Vec<i32>>) -> Vec<i32> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.33: top-k with a custom ordering
// ---------------------------------------------------------------------------

/// Exercise 3.33 — The `k` most frequent words, most frequent first.
///
/// Break ties alphabetically (`"bench"` before `"squat"`). If there are fewer
/// than `k` distinct words, return all of them.
///
/// ```text
/// top_k_frequent(&["squat", "bench", "squat", "row", "bench", "squat"], 2)
///     == ["squat", "bench"]
/// ```
///
/// Target: O(n log k). Keep a heap of size `k` whose top is the *worst* of
/// the current best `k`. You may need a key like `(Reverse(count), word)`.
///
/// Difficulty: ★★☆
pub fn top_k_frequent(words: &[&str], k: usize) -> Vec<String> {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.34: running median with two heaps
// ---------------------------------------------------------------------------

/// Exercise 3.34 — Median of a stream of numbers.
///
/// Keep the lower half in a max-heap and the upper half in a min-heap.
/// Rebalance so their sizes differ by at most one. The median is the top of
/// the larger heap, or the mean of both tops when sizes are equal.
///
/// Targets: `add` O(log n), `median` O(1).
///
/// Difficulty: ★★★
#[derive(Debug, Default)]
pub struct RunningMedian {
    lower: BinaryHeap<i32>,
    upper: BinaryHeap<Reverse<i32>>,
}

impl RunningMedian {
    /// Given.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, value: i32) {
        todo!()
    }

    /// `None` before the first `add`.
    pub fn median(&self) -> Option<f64> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercises 3.35 and 3.36: a trie
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
struct TrieNode {
    children: BTreeMap<char, TrieNode>,
    terminal: bool,
}

/// Exercises 3.35 and 3.36 — A prefix tree of words.
///
/// Each node maps a `char` to a child node. `terminal` marks the end of a word.
/// `TrieNode` contains itself inside a `BTreeMap` without a `Box`: the map
/// already stores its values on the heap. A `BTreeMap` also keeps children
/// sorted, which makes 3.36 easy.
///
/// Exercise 3.35 (★★☆): `insert`, `contains`, `starts_with`, `len`, `is_empty`.
/// Exercise 3.36 (★★☆): `words_with_prefix` — every stored word that starts
/// with `prefix`, sorted. Target: O(p + output size).
#[derive(Debug, Default)]
pub struct Trie {
    root: TrieNode,
    len: usize,
}

impl Trie {
    /// Given.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `word`. Returns `true` if it was not already present.
    pub fn insert(&mut self, word: &str) -> bool {
        todo!()
    }

    /// `true` if `word` was inserted.
    pub fn contains(&self, word: &str) -> bool {
        todo!()
    }

    /// `true` if any stored word starts with `prefix`. The empty prefix
    /// matches when the trie is not empty.
    pub fn starts_with(&self, prefix: &str) -> bool {
        todo!()
    }

    /// Number of distinct words.
    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// All stored words that start with `prefix`, in sorted order.
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic pseudo-random numbers (no external crates).
    fn lcg(seed: &mut u64) -> i32 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((*seed >> 33) % 1000) as i32 - 500
    }

    // --- 3.31 MinHeap ---

    #[test]
    fn heap_push_pop_in_order() {
        let mut h = MinHeap::new();
        for v in [5, 1, 4, 1, 3] {
            h.push(v);
        }
        assert_eq!(h.len(), 5);
        assert_eq!(h.peek(), Some(&1));
        let out: Vec<i32> = std::iter::from_fn(|| h.pop()).collect();
        assert_eq!(out, vec![1, 1, 3, 4, 5]);
        assert!(h.is_empty());
        assert_eq!(h.pop(), None);
    }

    #[test]
    fn heap_from_vec_heapifies() {
        let mut h = MinHeap::from_vec(vec![9, 8, 7, 6, 5, 4, 3, 2, 1]);
        let out: Vec<i32> = std::iter::from_fn(|| h.pop()).collect();
        assert_eq!(out, (1..=9).collect::<Vec<_>>());
    }

    #[test]
    fn heap_matches_sort_on_random_input() {
        let mut seed = 42;
        let input: Vec<i32> = (0..1000).map(|_| lcg(&mut seed)).collect();
        let mut h = MinHeap::from_vec(input[..500].to_vec());
        for &v in &input[500..] {
            h.push(v);
        }
        let out: Vec<i32> = std::iter::from_fn(|| h.pop()).collect();
        let mut expected = input;
        expected.sort();
        assert_eq!(out, expected);
    }

    #[test]
    fn heap_works_for_any_ord() {
        let mut h = MinHeap::new();
        h.push("squat".to_string());
        h.push("bench".to_string());
        h.push("row".to_string());
        assert_eq!(h.pop().as_deref(), Some("bench"));
    }

    // --- 3.32 merge_k_sorted ---

    #[test]
    fn merge_k_basic() {
        let lists = vec![vec![1, 4, 7], vec![2, 5, 8], vec![0, 3, 6, 9]];
        assert_eq!(merge_k_sorted(lists), (0..=9).collect::<Vec<_>>());
    }

    #[test]
    fn merge_k_empty_lists_and_duplicates() {
        assert_eq!(merge_k_sorted(vec![]), Vec::<i32>::new());
        assert_eq!(merge_k_sorted(vec![vec![], vec![]]), Vec::<i32>::new());
        assert_eq!(
            merge_k_sorted(vec![vec![1, 1], vec![], vec![1, 2]]),
            vec![1, 1, 1, 2]
        );
    }

    #[test]
    fn merge_k_negative_numbers() {
        assert_eq!(
            merge_k_sorted(vec![vec![-5, 0], vec![-10, 10]]),
            vec![-10, -5, 0, 10]
        );
    }

    // --- 3.33 top_k_frequent ---

    #[test]
    fn top_k_example() {
        let words = ["squat", "bench", "squat", "row", "bench", "squat"];
        assert_eq!(top_k_frequent(&words, 2), vec!["squat", "bench"]);
    }

    #[test]
    fn top_k_breaks_ties_alphabetically() {
        let words = ["row", "dip", "curl", "dip", "row", "curl"];
        assert_eq!(top_k_frequent(&words, 2), vec!["curl", "dip"]);
    }

    #[test]
    fn top_k_larger_than_distinct() {
        let words = ["a", "b", "a"];
        assert_eq!(top_k_frequent(&words, 10), vec!["a", "b"]);
        assert!(top_k_frequent(&words, 0).is_empty());
        assert!(top_k_frequent(&[], 3).is_empty());
    }

    // --- 3.34 RunningMedian ---

    #[test]
    fn median_empty() {
        assert_eq!(RunningMedian::new().median(), None);
    }

    #[test]
    fn median_odd_and_even() {
        let mut m = RunningMedian::new();
        m.add(5);
        assert_eq!(m.median(), Some(5.0));
        m.add(15);
        assert_eq!(m.median(), Some(10.0));
        m.add(1);
        assert_eq!(m.median(), Some(5.0));
        m.add(3);
        assert_eq!(m.median(), Some(4.0));
    }

    #[test]
    fn median_matches_sorting() {
        let mut seed = 7;
        let mut m = RunningMedian::new();
        let mut seen = Vec::new();
        for _ in 0..301 {
            let v = lcg(&mut seed);
            m.add(v);
            seen.push(v);
            let mut sorted = seen.clone();
            sorted.sort();
            let n = sorted.len();
            let expected = if n % 2 == 1 {
                f64::from(sorted[n / 2])
            } else {
                (f64::from(sorted[n / 2 - 1]) + f64::from(sorted[n / 2])) / 2.0
            };
            assert_eq!(m.median(), Some(expected));
        }
    }

    // --- 3.35 Trie basics ---

    #[test]
    fn trie_insert_and_contains() {
        let mut t = Trie::new();
        assert!(t.insert("squat"));
        assert!(t.insert("squad"));
        assert!(!t.insert("squat"));
        assert_eq!(t.len(), 2);
        assert!(t.contains("squat"));
        assert!(!t.contains("squ"));
        assert!(!t.contains("squats"));
    }

    #[test]
    fn trie_starts_with() {
        let mut t = Trie::new();
        assert!(!t.starts_with(""));
        t.insert("bench");
        assert!(t.starts_with(""));
        assert!(t.starts_with("ben"));
        assert!(t.starts_with("bench"));
        assert!(!t.starts_with("benches"));
    }

    #[test]
    fn trie_unicode_and_empty_word() {
        let mut t = Trie::new();
        t.insert("über");
        t.insert("");
        assert!(t.contains("über"));
        assert!(t.contains(""));
        assert_eq!(t.len(), 2);
    }

    // --- 3.36 words_with_prefix ---

    #[test]
    fn prefix_search_sorted() {
        let mut t = Trie::new();
        for w in [
            "squat",
            "split squat",
            "squat jump",
            "sumo",
            "squeeze",
            "bench",
        ] {
            t.insert(w);
        }
        assert_eq!(
            t.words_with_prefix("squ"),
            vec!["squat", "squat jump", "squeeze"]
        );
        assert_eq!(t.words_with_prefix("x"), Vec::<String>::new());
    }

    #[test]
    fn prefix_search_empty_prefix_lists_all() {
        let mut t = Trie::new();
        for w in ["c", "a", "b"] {
            t.insert(w);
        }
        assert_eq!(t.words_with_prefix(""), vec!["a", "b", "c"]);
    }

    #[test]
    fn prefix_equal_to_word_includes_it() {
        let mut t = Trie::new();
        t.insert("row");
        t.insert("rower");
        assert_eq!(t.words_with_prefix("row"), vec!["row", "rower"]);
    }
}
