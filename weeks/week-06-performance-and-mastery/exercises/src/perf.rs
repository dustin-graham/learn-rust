//! Allocation-aware code. Lessons: `lessons/03-data-layout-and-allocation.md`
//! and `lessons/02-profiling.md`.
//!
//! Several tests count heap allocations with a test-only global allocator
//! (`src/alloc_count.rs`). A test like "exactly one allocation" is a
//! performance contract you can check in CI. Benchmarks for this module live in
//! `benches/week06.rs`.

// `ptr_arg` fires only while the bodies are `todo!()`: your code will call `Vec`
// methods (`clear`, `truncate`). Remove this whole `allow` when you finish.
#![allow(unused_variables, dead_code, clippy::ptr_arg)]

use std::collections::HashMap;

/// Exercise P1 — join with one allocation.
///
/// Difficulty: ★☆☆
///
/// ```text
/// join_with(&["squat", "bench"], ", ") == "squat, bench"
/// join_with(&[], ", ")                 == ""
/// ```
///
/// Constraints: compute the exact output length first, then allocate once.
/// Zero allocations for an empty input. Do not call `slice::join`.
pub fn join_with(parts: &[&str], sep: &str) -> String {
    todo!("P1")
}

/// Exercise P2 — split into a reused buffer.
///
/// Difficulty: ★☆☆
///
/// Clear `out`, then push each field of `line` split on `sep`.
/// The fields borrow from `line`; nothing is copied. When `out` already has
/// enough capacity, this function performs zero allocations. This "pass in a
/// buffer" pattern is how hot loops avoid allocating per iteration.
///
/// ```text
/// "a,b,,c" split on ',' -> ["a", "b", "", "c"]
/// ```
pub fn split_fields_into<'a>(line: &'a str, sep: char, out: &mut Vec<&'a str>) {
    todo!("P2")
}

/// Exercise P3 — remove duplicates from a sorted vector in place.
///
/// Difficulty: ★☆☆
///
/// Two pointers: a read index and a write index. Then `truncate`.
/// O(n) time, zero allocations. Do not call `Vec::dedup`.
///
/// ```text
/// [1, 1, 2, 3, 3, 3] -> [1, 2, 3]
/// ```
pub fn dedup_sorted(values: &mut Vec<u32>) {
    todo!("P3")
}

/// Exercise P4 — the k largest values, largest first.
///
/// Difficulty: ★★☆
///
/// Target: O(n log k) time and O(k) extra memory. Keep a min-heap of size k
/// (`BinaryHeap<Reverse<u32>>`). Do not sort the whole input.
///
/// ```text
/// top_k(&[5, 1, 9, 3, 9], 2) == [9, 9]
/// top_k(&[5, 1], 10)         == [5, 1]
/// top_k(&[5, 1], 0)          == []
/// ```
pub fn top_k(values: &[u32], k: usize) -> Vec<u32> {
    todo!("P4")
}

/// A handle to an interned string. Cheap to copy, compare, and hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol(u32);

/// Exercise P5 — a string interner. **Stretch.**
///
/// Difficulty: ★★☆
///
/// Store each distinct string once. Return the same `Symbol` for equal strings.
/// Interning a string that is already present must not allocate.
///
/// Design hint: keep `strings: Vec<Box<str>>` (index = symbol) and
/// `lookup: HashMap<Box<str>, Symbol>`. That stores each string twice; it is
/// fine here. A stretch goal is to store it once (look up "arena interner").
/// `HashMap<Box<str>, _>` can be queried with a `&str` because
/// `Box<str>: Borrow<str>`.
#[derive(Debug, Default)]
pub struct Interner {
    strings: Vec<Box<str>>,
    lookup: HashMap<Box<str>, Symbol>,
}

impl Interner {
    pub fn new() -> Interner {
        Interner::default()
    }

    pub fn intern(&mut self, s: &str) -> Symbol {
        todo!("P5")
    }

    /// Panics if `symbol` did not come from this interner.
    pub fn resolve(&self, symbol: Symbol) -> &str {
        todo!("P5")
    }

    pub fn len(&self) -> usize {
        self.strings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }
}

/// Storage for [`InlineVec`]: inline in the struct until it spills to the heap.
#[derive(Debug, Clone)]
enum Storage<T, const N: usize> {
    Inline { items: [T; N], len: usize },
    Heap(Vec<T>),
}

/// Exercise P6 — a small vector with inline storage (the `SmallVec` idea). **Stretch.**
///
/// Difficulty: ★★★
///
/// Holds up to `N` items with no heap allocation. Pushing item `N + 1` moves
/// everything into a `Vec` (one allocation) and stays there.
///
/// Most workout sessions have under 32 sets. A `InlineVec<Set, 32>` would make
/// the common case allocation-free. The cost: the struct is always big, and
/// every access branches on the variant. Measure before you choose this.
///
/// `T: Copy + Default` keeps this exercise in safe code (`[T::default(); N]`).
/// The real `smallvec` crate uses `MaybeUninit` to drop that bound.
#[derive(Debug, Clone)]
pub struct InlineVec<T, const N: usize> {
    storage: Storage<T, N>,
}

impl<T: Copy + Default, const N: usize> InlineVec<T, N> {
    pub fn new() -> Self {
        todo!("P6")
    }

    pub fn push(&mut self, value: T) {
        todo!("P6")
    }

    pub fn as_slice(&self) -> &[T] {
        todo!("P6")
    }

    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_inline(&self) -> bool {
        matches!(self.storage, Storage::Inline { .. })
    }
}

impl<T: Copy + Default, const N: usize> Default for InlineVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alloc_count::count_allocations;

    #[test]
    fn p1_join() {
        assert_eq!(join_with(&["squat", "bench"], ", "), "squat, bench");
        assert_eq!(join_with(&["one"], "-"), "one");
        assert_eq!(join_with(&["a", "", "b"], "/"), "a//b");
    }

    #[test]
    fn p1_allocation_budget() {
        let parts = ["squat", "bench", "deadlift", "press"];
        let (s, allocations) = count_allocations(|| join_with(&parts, ", "));
        assert_eq!(s, "squat, bench, deadlift, press");
        assert_eq!(allocations, 1);
        let (s, allocations) = count_allocations(|| join_with(&[], ", "));
        assert!(s.is_empty());
        assert_eq!(allocations, 0);
    }

    #[test]
    fn p2_split_reuses_buffer() {
        let mut out = Vec::with_capacity(8);
        split_fields_into("a,b,,c", ',', &mut out);
        assert_eq!(out, vec!["a", "b", "", "c"]);
        let ((), allocations) = count_allocations(|| split_fields_into("x,y", ',', &mut out));
        assert_eq!(out, vec!["x", "y"]);
        assert_eq!(allocations, 0);
    }

    #[test]
    fn p3_dedup() {
        let mut v = vec![1, 1, 2, 3, 3, 3];
        let ((), allocations) = count_allocations(|| dedup_sorted(&mut v));
        assert_eq!(v, vec![1, 2, 3]);
        assert_eq!(allocations, 0);
    }

    #[test]
    fn p3_dedup_edges() {
        let mut empty: Vec<u32> = vec![];
        dedup_sorted(&mut empty);
        assert!(empty.is_empty());
        let mut same = vec![7; 5];
        dedup_sorted(&mut same);
        assert_eq!(same, vec![7]);
    }

    #[test]
    fn p4_top_k() {
        assert_eq!(top_k(&[5, 1, 9, 3, 9], 2), vec![9, 9]);
        assert_eq!(top_k(&[5, 1], 10), vec![5, 1]);
        assert_eq!(top_k(&[5, 1], 0), Vec::<u32>::new());
        assert_eq!(top_k(&[], 3), Vec::<u32>::new());
    }

    #[test]
    fn p4_matches_full_sort() {
        let values: Vec<u32> = (0..500u32)
            .map(|i| i.wrapping_mul(2_654_435_761) % 1000)
            .collect();
        let mut sorted = values.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        sorted.truncate(17);
        assert_eq!(top_k(&values, 17), sorted);
    }

    #[test]
    fn p5_interner() {
        let mut interner = Interner::new();
        let squat = interner.intern("squat");
        let bench = interner.intern("bench");
        assert_ne!(squat, bench);
        assert_eq!(interner.intern("squat"), squat);
        assert_eq!(interner.resolve(bench), "bench");
        assert_eq!(interner.len(), 2);
    }

    #[test]
    fn p5_reinterning_does_not_allocate() {
        let mut interner = Interner::new();
        let first = interner.intern("deadlift");
        let (again, allocations) = count_allocations(|| interner.intern("deadlift"));
        assert_eq!(first, again);
        assert_eq!(allocations, 0);
    }

    #[test]
    fn p6_inline_until_full() {
        let mut v: InlineVec<u16, 4> = InlineVec::new();
        let ((), allocations) = count_allocations(|| {
            for i in 0..4 {
                v.push(i);
            }
        });
        assert_eq!(allocations, 0);
        assert!(v.is_inline());
        assert_eq!(v.as_slice(), &[0, 1, 2, 3]);
    }

    #[test]
    fn p6_spills_to_heap() {
        let mut v: InlineVec<u16, 2> = InlineVec::new();
        for i in 0..5 {
            v.push(i);
        }
        assert!(!v.is_inline());
        assert_eq!(v.as_slice(), &[0, 1, 2, 3, 4]);
        assert_eq!(v.len(), 5);
    }

    #[test]
    fn p6_empty() {
        let v: InlineVec<u8, 8> = InlineVec::default();
        assert!(v.is_empty());
        assert!(v.is_inline());
    }
}
