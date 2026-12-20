//! Module 8: fundamentals. Stacks, queues, sorting, binary search,
//! recursion, and trees with `Box`.
//!
//! Lesson: `fundamentals.md`.
#![allow(unused_variables, dead_code)]

use thiserror::Error;

// ---------------------------------------------------------------------------
// Stacks and queues
// ---------------------------------------------------------------------------

/// Exercise 8.1: a stack with `Vec`.
///
/// Difficulty: ★☆☆
///
/// Return `true` if every `(`, `[`, and `{` is closed by the matching
/// bracket in the right order. Ignore all other characters.
///
/// ```text
/// balanced("f(a[1], {b})") == true
/// balanced("(]")           == false
/// balanced("((")           == false
/// balanced("")             == true
/// ```
///
/// Target: O(n) time, O(n) space.
pub fn balanced(s: &str) -> bool {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RpnError {
    #[error("unknown token `{0}`")]
    UnknownToken(String),
    #[error("not enough operands for `{0}`")]
    StackUnderflow(String),
    #[error("expression left {0} values on the stack, expected 1")]
    LeftoverValues(usize),
    #[error("division by zero")]
    DivisionByZero,
    #[error("arithmetic overflow")]
    Overflow,
}

/// Exercise 8.2: evaluate Reverse Polish Notation with a stack.
///
/// Difficulty: ★★☆
///
/// Tokens are separated by whitespace. A token is an `i64` or one of
/// `+ - * /`. For an operator, pop the right operand first, then the left.
/// Use checked arithmetic. Division truncates toward zero.
///
/// ```text
/// eval_rpn("3 4 + 2 *")  == Ok(14)
/// eval_rpn("10 3 -")     == Ok(7)
/// eval_rpn("1 +")        == Err(StackUnderflow("+"))
/// eval_rpn("1 2")        == Err(LeftoverValues(2))
/// eval_rpn("")           == Err(LeftoverValues(0))
/// ```
pub fn eval_rpn(expr: &str) -> Result<i64, RpnError> {
    todo!()
}

/// A FIFO queue built from two stacks.
///
/// `push` goes onto `inbox`. `pop` takes from `outbox`. When `outbox` is
/// empty, move everything from `inbox` to `outbox` (this reverses the
/// order). Each element moves at most twice, so `pop` is amortized O(1).
#[derive(Debug, Clone)]
pub struct TwoStackQueue<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> Default for TwoStackQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TwoStackQueue<T> {
    /// Exercise 8.3: a queue from two stacks.
    ///
    /// Difficulty: ★★☆
    ///
    /// Implement `new`, `push`, `pop`, `len`, and `is_empty`.
    /// Target: `push` O(1), `pop` amortized O(1).
    ///
    /// (In real code, use `std::collections::VecDeque`. This exercise is
    /// about amortized analysis.)
    pub fn new() -> Self {
        todo!()
    }

    pub fn push(&mut self, item: T) {
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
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
// Sorting and searching
// ---------------------------------------------------------------------------

/// Exercise 8.4: merge sort.
///
/// Difficulty: ★★☆
///
/// Return a new sorted `Vec`. Split the slice in half, sort each half
/// recursively, then merge. The sort must be *stable*: equal elements keep
/// their order. (A test checks this with tuples compared on one field.)
///
/// Target: O(n log n) time, O(n) extra space.
pub fn merge_sort<T: Ord + Clone>(items: &[T]) -> Vec<T> {
    todo!()
}

/// Exercise 8.5: in-place quicksort.
///
/// Difficulty: ★★★
///
/// Sort the slice in place. Use the Lomuto or Hoare partition scheme.
/// Pick the middle element as the pivot (swap it to the end for Lomuto)
/// so sorted input does not hit the O(n²) worst case.
///
/// `T: Ord` only: no `Clone`. Move elements with `slice.swap(i, j)`.
/// Recurse on sub-slices: `let (left, right) = items.split_at_mut(p);`.
///
/// Target: O(n log n) average time, O(log n) average stack depth.
///
/// Know the limit: with Lomuto, many *equal* keys still give O(n²),
/// because every key equal to the pivot lands on one side. Stretch: add a
/// three-way partition (`<`, `==`, `>`) and test it on `vec![7; 10_000]`.
pub fn quicksort<T: Ord>(items: &mut [T]) {
    todo!()
}

/// Exercise 8.6: binary search for the insertion point.
///
/// Difficulty: ★★☆
///
/// `sorted` is sorted ascending. Return the index of the first element
/// that is `>= target`. Return `sorted.len()` if there is none.
///
/// ```text
/// lower_bound(&[1, 3, 3, 5], &3) == 1
/// lower_bound(&[1, 3, 3, 5], &4) == 3
/// lower_bound(&[1, 3, 3, 5], &9) == 4
/// lower_bound(&[], &1)           == 0
/// ```
///
/// Use a half-open range `lo..hi`. Do not call `binary_search` or
/// `partition_point` (the tests use them to check you).
///
/// Target: O(log n).
pub fn lower_bound<T: Ord>(sorted: &[T], target: &T) -> usize {
    todo!()
}

// ---------------------------------------------------------------------------
// Trees and recursion
// ---------------------------------------------------------------------------

/// A binary search tree. Each node owns its children through `Box`.
///
/// `Option<Box<Node<T>>>` is the idiomatic "maybe a child" type. `Box`
/// gives the recursive type a known size: one pointer.
#[derive(Debug)]
pub struct Bst<T> {
    root: Option<Box<Node<T>>>,
    len: usize,
}

#[derive(Debug)]
struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T: Ord> Default for Bst<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> Bst<T> {
    /// Exercise 8.7 (part 1): insert and search.
    ///
    /// Difficulty: ★★☆
    ///
    /// `insert` returns `false` (and changes nothing) if the value is
    /// already present. No duplicates.
    ///
    /// Write `insert` iteratively: walk a `&mut Option<Box<Node<T>>>`
    /// cursor down the tree until it points at `None`. Then write
    /// `contains` either way.
    pub fn new() -> Self {
        todo!()
    }

    pub fn insert(&mut self, value: T) -> bool {
        todo!()
    }

    pub fn contains(&self, value: &T) -> bool {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Exercise 8.7 (part 2): recursive queries.
    ///
    /// Difficulty: ★★☆
    ///
    /// `height` is the number of nodes on the longest root-to-leaf path:
    /// 0 for an empty tree, 1 for a single node.
    ///
    /// Write a private recursive helper that takes
    /// `&Option<Box<Node<T>>>`.
    pub fn height(&self) -> usize {
        todo!()
    }

    /// The smallest value: follow `left` links.
    pub fn min(&self) -> Option<&T> {
        todo!()
    }

    /// All values in ascending order (in-order traversal: left, node,
    /// right). Returns references, so nothing is cloned.
    pub fn in_order(&self) -> Vec<&T> {
        todo!()
    }
}

/// An arithmetic expression tree.
///
/// `Box` is required: without it, `Expr` would contain itself and have
/// infinite size.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EvalError {
    #[error("division by zero")]
    DivisionByZero,
    #[error("arithmetic overflow")]
    Overflow,
}

impl Expr {
    /// Exercise 8.8 (part 1): recursion over a `Box` tree.
    ///
    /// Difficulty: ★★☆ (Stretch)
    ///
    /// Evaluate with checked arithmetic. `match` on `self`, and call
    /// `eval` on the children. `?` propagates errors up the tree.
    ///
    /// ```text
    /// Add(Num(2), Mul(Num(3), Num(4))).eval() == Ok(14)
    /// Div(Num(1), Num(0)).eval()             == Err(DivisionByZero)
    /// ```
    pub fn eval(&self) -> Result<i64, EvalError> {
        todo!()
    }

    /// Exercise 8.8 (part 2): count the nodes in the tree.
    ///
    /// `Num(1)` has 1 node. `Neg(Num(1))` has 2.
    pub fn size(&self) -> usize {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::VecDeque;

    #[test]
    fn ex8_1_balanced() {
        assert!(balanced("f(a[1], {b})"));
        assert!(balanced(""));
        assert!(balanced("no brackets"));
        assert!(balanced("{[()()]}"));
        assert!(!balanced("(]"));
        assert!(!balanced("(("));
        assert!(!balanced("))"));
        assert!(!balanced("([)]"));
    }

    #[test]
    fn ex8_2_rpn_ok() {
        assert_eq!(eval_rpn("3 4 + 2 *"), Ok(14));
        assert_eq!(eval_rpn("10 3 -"), Ok(7));
        assert_eq!(eval_rpn("-7 2 /"), Ok(-3));
        assert_eq!(eval_rpn("  42  "), Ok(42));
    }

    #[test]
    fn ex8_2_rpn_errors() {
        assert_eq!(eval_rpn("1 +"), Err(RpnError::StackUnderflow("+".into())));
        assert_eq!(eval_rpn("1 2"), Err(RpnError::LeftoverValues(2)));
        assert_eq!(eval_rpn(""), Err(RpnError::LeftoverValues(0)));
        assert_eq!(eval_rpn("1 0 /"), Err(RpnError::DivisionByZero));
        assert_eq!(eval_rpn("1 x +"), Err(RpnError::UnknownToken("x".into())));
        assert_eq!(eval_rpn("9223372036854775807 1 +"), Err(RpnError::Overflow));
        // i64::MIN / -1 does not fit in an i64.
        assert_eq!(
            eval_rpn("-9223372036854775808 -1 /"),
            Err(RpnError::Overflow)
        );
    }

    #[test]
    fn ex8_3_queue_is_fifo() {
        let mut q = TwoStackQueue::new();
        assert!(q.is_empty());
        q.push(1);
        q.push(2);
        assert_eq!(q.pop(), Some(1));
        q.push(3);
        assert_eq!(q.len(), 2);
        assert_eq!(q.pop(), Some(2));
        assert_eq!(q.pop(), Some(3));
        assert_eq!(q.pop(), None);
    }

    #[derive(Debug, Clone)]
    enum QueueOp {
        Push(u8),
        Pop,
    }

    proptest! {
        // Model-based test: the queue must behave exactly like `VecDeque`.
        #[test]
        fn ex8_3_queue_matches_model(ops in prop::collection::vec(
            prop_oneof![any::<u8>().prop_map(QueueOp::Push), Just(QueueOp::Pop)],
            0..100,
        )) {
            let mut queue = TwoStackQueue::new();
            let mut model = VecDeque::new();
            for op in ops {
                match op {
                    QueueOp::Push(x) => {
                        queue.push(x);
                        model.push_back(x);
                    }
                    QueueOp::Pop => prop_assert_eq!(queue.pop(), model.pop_front()),
                }
                prop_assert_eq!(queue.len(), model.len());
            }
        }
    }

    /// Compares only `.0`, so it can detect an unstable sort.
    #[derive(Debug, Clone)]
    struct Keyed(u8, usize);

    impl PartialEq for Keyed {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
    impl Eq for Keyed {}
    impl PartialOrd for Keyed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Keyed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.0.cmp(&other.0)
        }
    }

    #[test]
    fn ex8_4_merge_sort_examples() {
        assert_eq!(merge_sort(&[5, 2, 9, 1, 5]), vec![1, 2, 5, 5, 9]);
        assert_eq!(merge_sort::<i32>(&[]), Vec::<i32>::new());
        assert_eq!(merge_sort(&["b", "a"]), vec!["a", "b"]);
    }

    proptest! {
        #[test]
        fn ex8_4_merge_sort_matches_std(v in prop::collection::vec(any::<i32>(), 0..200)) {
            let mut expected = v.clone();
            expected.sort();
            prop_assert_eq!(merge_sort(&v), expected);
        }

        #[test]
        fn ex8_4_merge_sort_is_stable(keys in prop::collection::vec(0u8..4, 0..100)) {
            let items: Vec<Keyed> = keys.iter().enumerate().map(|(i, &k)| Keyed(k, i)).collect();
            let sorted = merge_sort(&items);
            for pair in sorted.windows(2) {
                if pair[0].0 == pair[1].0 {
                    prop_assert!(pair[0].1 < pair[1].1, "equal keys changed order");
                }
            }
        }

        #[test]
        fn ex8_5_quicksort_matches_std(mut v in prop::collection::vec(any::<i16>(), 0..300)) {
            let mut expected = v.clone();
            expected.sort();
            quicksort(&mut v);
            prop_assert_eq!(v, expected);
        }

        #[test]
        fn ex8_6_lower_bound_matches_partition_point(
            mut v in prop::collection::vec(0i32..50, 0..100),
            target in -5i32..55,
        ) {
            v.sort();
            prop_assert_eq!(lower_bound(&v, &target), v.partition_point(|x| *x < target));
        }
    }

    #[test]
    fn ex8_5_quicksort_examples() {
        let mut v = vec![3, 1, 2];
        quicksort(&mut v);
        assert_eq!(v, vec![1, 2, 3]);
        let mut sorted: Vec<u32> = (0..10_000).collect();
        quicksort(&mut sorted);
        assert!(sorted.is_sorted());
        let mut words = vec![String::from("b"), String::from("a")];
        quicksort(&mut words);
        assert_eq!(words, ["a", "b"]);
    }

    #[test]
    fn ex8_6_lower_bound_examples() {
        let v = [1, 3, 3, 5];
        assert_eq!(lower_bound(&v, &0), 0);
        assert_eq!(lower_bound(&v, &3), 1);
        assert_eq!(lower_bound(&v, &4), 3);
        assert_eq!(lower_bound(&v, &9), 4);
        assert_eq!(lower_bound::<i32>(&[], &1), 0);
    }

    #[test]
    fn ex8_7_insert_and_contains() {
        let mut tree = Bst::new();
        assert!(tree.is_empty());
        assert!(tree.insert(5));
        assert!(tree.insert(3));
        assert!(tree.insert(8));
        assert!(!tree.insert(3));
        assert_eq!(tree.len(), 3);
        assert!(tree.contains(&8));
        assert!(!tree.contains(&4));
    }

    #[test]
    fn ex8_7_height_min_in_order() {
        let mut tree = Bst::new();
        assert_eq!(tree.height(), 0);
        assert_eq!(tree.min(), None);
        for x in [5, 3, 8, 1, 4, 9] {
            tree.insert(x);
        }
        assert_eq!(tree.height(), 3);
        assert_eq!(tree.min(), Some(&1));
        assert_eq!(tree.in_order(), vec![&1, &3, &4, &5, &8, &9]);
    }

    #[test]
    fn ex8_7_sorted_input_makes_a_list() {
        let mut tree = Bst::new();
        for x in 0..100 {
            tree.insert(x);
        }
        assert_eq!(tree.height(), 100, "an unbalanced BST degrades to a list");
    }

    proptest! {
        #[test]
        fn ex8_7_in_order_is_sorted_and_unique(v in prop::collection::vec(any::<i8>(), 0..100)) {
            let mut tree = Bst::new();
            for &x in &v {
                tree.insert(x);
            }
            let mut expected = v.clone();
            expected.sort();
            expected.dedup();
            let got: Vec<i8> = tree.in_order().into_iter().copied().collect();
            prop_assert_eq!(tree.len(), expected.len());
            prop_assert_eq!(got, expected);
        }
    }

    fn num(n: i64) -> Box<Expr> {
        Box::new(Expr::Num(n))
    }

    #[test]
    fn ex8_8_eval() {
        let e = Expr::Add(num(2), Box::new(Expr::Mul(num(3), num(4))));
        assert_eq!(e.eval(), Ok(14));
        assert_eq!(Expr::Neg(num(5)).eval(), Ok(-5));
        assert_eq!(Expr::Div(num(7), num(2)).eval(), Ok(3));
    }

    #[test]
    fn ex8_8_eval_errors() {
        assert_eq!(
            Expr::Div(num(1), num(0)).eval(),
            Err(EvalError::DivisionByZero)
        );
        assert_eq!(
            Expr::Mul(num(i64::MAX), num(2)).eval(),
            Err(EvalError::Overflow)
        );
        assert_eq!(Expr::Neg(num(i64::MIN)).eval(), Err(EvalError::Overflow));
        let nested = Expr::Add(num(1), Box::new(Expr::Div(num(1), num(0))));
        assert_eq!(nested.eval(), Err(EvalError::DivisionByZero));
    }

    #[test]
    fn ex8_8_size() {
        assert_eq!(Expr::Num(1).size(), 1);
        assert_eq!(Expr::Neg(num(1)).size(), 2);
        let e = Expr::Add(num(2), Box::new(Expr::Mul(num(3), num(4))));
        assert_eq!(e.size(), 5);
    }
}
