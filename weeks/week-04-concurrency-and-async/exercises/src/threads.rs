//! Threads, `move` closures, scoped threads, `Arc<Mutex<T>>`, and `std::sync::mpsc`.
//!
//! Lessons: `01-threads-and-move.md`, `03-shared-state-and-channels.md`.
#![allow(unused_variables, dead_code)]

use std::collections::HashMap;

/// Exercise 1 — Sum a slice in parallel with scoped threads.
///
/// Split `data` into `n_threads` chunks of roughly equal size. Sum each chunk
/// on its own thread inside `std::thread::scope`. Add the partial sums.
///
/// - `parallel_sum(&[1, 2, 3, 4], 2)` → `10`
/// - `parallel_sum(&[], 4)` → `0`
/// - Treat `n_threads == 0` as `1`.
/// - Do not clone or copy `data`. Scoped threads can borrow it.
///
/// Difficulty: ★☆☆
pub fn parallel_sum(data: &[u64], n_threads: usize) -> u64 {
    todo!()
}

/// Exercise 2 — Move owned data into `'static` threads.
///
/// For each input string, start one thread with `std::thread::spawn`. The
/// thread returns the number of `char`s in its string. Join all threads and
/// return the counts in input order.
///
/// - `char_counts_on_threads(vec!["héllo".into(), "".into()])` → `[5, 0]`
/// - Use `std::thread::spawn`, not `scope`. You need a `move` closure.
///
/// Difficulty: ★☆☆
pub fn char_counts_on_threads(inputs: Vec<String>) -> Vec<usize> {
    todo!()
}

/// Exercise 3 — A shared counter with `Arc<Mutex<u64>>`.
///
/// Start `n_threads` threads with `std::thread::spawn`. Each thread adds 1 to a
/// shared counter `increments` times. Return the final value.
///
/// - `shared_counter(4, 1000)` → `4000`
/// - `shared_counter(0, 1000)` → `0`
///
/// Difficulty: ★☆☆
pub fn shared_counter(n_threads: usize, increments: usize) -> u64 {
    todo!()
}

/// Exercise 4 — A two-stage pipeline with `std::sync::mpsc`.
///
/// - Stage 1 (its own thread): parse each line as `i64` after trimming
///   whitespace. Skip lines that do not parse. Send the numbers on.
/// - Stage 2 (its own thread): keep only even numbers and multiply them by 10.
/// - The calling thread collects stage 2's output and returns it.
///
/// Output order matches input order.
///
/// - `pipeline(vec!["1", "2", "x", " 4 "])` (as `String`s) → `[20, 40]`
/// - `"-2"` becomes `-20`.
///
/// Make sure every thread ends. A stage ends when its input channel closes.
///
/// Difficulty: ★★☆
pub fn pipeline(lines: Vec<String>) -> Vec<i64> {
    todo!()
}

/// Exercise 5 — Map-reduce word frequencies with thread-local maps.
///
/// Split `texts` across `n_threads` scoped threads (treat `0` as `1`). Each
/// thread counts words into its **own** `HashMap`. Merge the maps at the end.
///
/// A word is a whitespace-separated token, lowercased, with leading and trailing
/// ASCII punctuation removed. Skip tokens that become empty.
///
/// - `["Squat squat!", "bench"]` → `{"squat": 2, "bench": 1}`
///
/// Do not share one `Mutex<HashMap>` between threads. Write a short comment in
/// your solution that says why local maps scale better.
///
/// Difficulty: ★★☆
pub fn parallel_word_freq(texts: &[&str], n_threads: usize) -> HashMap<String, usize> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_sum_basic() {
        assert_eq!(parallel_sum(&[1, 2, 3, 4], 2), 10);
    }

    #[test]
    fn parallel_sum_empty() {
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn parallel_sum_more_threads_than_items() {
        assert_eq!(parallel_sum(&[5, 6], 8), 11);
    }

    #[test]
    fn parallel_sum_zero_threads_means_one() {
        assert_eq!(parallel_sum(&[1, 1, 1], 0), 3);
    }

    #[test]
    fn parallel_sum_large() {
        let data: Vec<u64> = (1..=10_000).collect();
        assert_eq!(parallel_sum(&data, 7), 50_005_000);
    }

    #[test]
    fn char_counts_in_order() {
        let input = vec!["héllo".to_string(), String::new(), "squat".to_string()];
        assert_eq!(char_counts_on_threads(input), vec![5, 0, 5]);
    }

    #[test]
    fn char_counts_many_threads_keep_order() {
        let input: Vec<String> = (0..50).map(|n| "x".repeat(n)).collect();
        let expected: Vec<usize> = (0..50).collect();
        assert_eq!(char_counts_on_threads(input), expected);
    }

    #[test]
    fn char_counts_empty_input() {
        assert!(char_counts_on_threads(Vec::new()).is_empty());
    }

    #[test]
    fn shared_counter_counts_all() {
        assert_eq!(shared_counter(4, 1000), 4000);
    }

    #[test]
    fn shared_counter_no_threads() {
        assert_eq!(shared_counter(0, 1000), 0);
    }

    #[test]
    fn shared_counter_many_threads() {
        assert_eq!(shared_counter(32, 500), 16_000);
    }

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn pipeline_basic() {
        assert_eq!(pipeline(lines(&["1", "2", "x", " 4 "])), vec![20, 40]);
    }

    #[test]
    fn pipeline_negative_and_zero() {
        assert_eq!(pipeline(lines(&["-2", "0", "-3"])), vec![-20, 0]);
    }

    #[test]
    fn pipeline_empty_and_invalid() {
        assert!(pipeline(Vec::new()).is_empty());
        assert!(pipeline(lines(&["a", "b", ""])).is_empty());
    }

    #[test]
    fn pipeline_keeps_order() {
        let input: Vec<String> = (0..1000).map(|n| n.to_string()).collect();
        let expected: Vec<i64> = (0..1000).filter(|n| n % 2 == 0).map(|n| n * 10).collect();
        assert_eq!(pipeline(input), expected);
    }

    #[test]
    fn word_freq_basic() {
        let freq = parallel_word_freq(&["Squat squat!", "bench"], 2);
        assert_eq!(freq.get("squat"), Some(&2));
        assert_eq!(freq.get("bench"), Some(&1));
        assert_eq!(freq.len(), 2);
    }

    #[test]
    fn word_freq_strips_punctuation_and_skips_empty() {
        let freq = parallel_word_freq(&["...", "(deadlift), DEADLIFT."], 3);
        assert_eq!(freq.get("deadlift"), Some(&2));
        assert_eq!(freq.len(), 1);
    }

    #[test]
    fn word_freq_same_result_for_any_thread_count() {
        let texts = ["a b c", "b c", "c", "a a a", "d"];
        let one = parallel_word_freq(&texts, 1);
        for n in [0, 2, 3, 8] {
            assert_eq!(parallel_word_freq(&texts, n), one);
        }
        assert_eq!(one.get("a"), Some(&4));
        assert_eq!(one.get("c"), Some(&3));
    }

    #[test]
    fn word_freq_empty() {
        assert!(parallel_word_freq(&[], 4).is_empty());
    }
}
