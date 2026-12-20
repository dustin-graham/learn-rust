//! Box, Rc, and Weak: recursive types, shared ownership, and back-pointers.
//!
//! Lessons: `01-stack-heap-and-sizes.md`, `02-box-rc-weak.md`.
#![allow(dead_code, unused_variables, unused_mut)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

// ---------------------------------------------------------------------------
// Exercise 3.1 and 3.2: a boxed expression tree
// ---------------------------------------------------------------------------

/// An arithmetic expression. The recursive variants hold `Box<Expr>`,
/// because an enum cannot contain itself directly (its size would be infinite).
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Var(String),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Helper constructor (given).
pub fn num(n: i64) -> Expr {
    Expr::Num(n)
}

/// Helper constructor (given).
pub fn var(name: &str) -> Expr {
    Expr::Var(name.to_string())
}

/// Helper constructor (given).
pub fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}

/// Helper constructor (given).
pub fn add(a: Expr, b: Expr) -> Expr {
    Expr::Add(Box::new(a), Box::new(b))
}

/// Helper constructor (given).
pub fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Mul(Box::new(a), Box::new(b))
}

/// Exercise 3.1 — Evaluates `expr`. Variables are looked up in `env`.
///
/// Returns `None` if a variable is missing or if any operation overflows
/// (use `checked_neg`, `checked_add`, `checked_mul`).
///
/// ```text
/// eval(&add(num(2), mul(var("x"), num(3))), &{"x": 4})  == Some(14)
/// eval(&var("y"), &{})                                  == None
/// ```
///
/// Constraint: borrow the tree; do not clone it.
///
/// Difficulty: ★☆☆
pub fn eval(expr: &Expr, env: &HashMap<String, i64>) -> Option<i64> {
    todo!()
}

/// Exercise 3.2 — Simplifies `expr` bottom-up.
///
/// Simplify the children first, then apply these rules:
/// - `Num op Num` folds to one `Num` (use `wrapping_*` arithmetic).
/// - `Neg(Num(n))` becomes `Num(n.wrapping_neg())`. `Neg(Neg(x))` becomes `x`.
/// - `x + 0` and `0 + x` become `x`.
/// - `x * 0` and `0 * x` become `Num(0)`.
/// - `x * 1` and `1 * x` become `x`.
///
/// The function takes `expr` by value. Move the children out of their boxes
/// with `*boxed`; do not clone.
///
/// Difficulty: ★★☆
pub fn simplify(expr: Expr) -> Expr {
    todo!()
}

// ---------------------------------------------------------------------------
// Exercise 3.3: a persistent stack with shared tails (Rc)
// ---------------------------------------------------------------------------

type Link<T> = Option<Rc<Node<T>>>;

struct Node<T> {
    value: T,
    next: Link<T>,
}

/// Exercise 3.3 — A persistent (immutable) stack.
///
/// `push` does not change `self`. It returns a new stack whose head node
/// points at `self`'s head. Many stacks can share one tail. This is how
/// functional languages share list tails, and how you can keep cheap
/// "versions" of a value.
///
/// ```text
/// let a = Stack::new().push(1);   // a: [1]
/// let b = a.push(2);              // b: [2, 1]  (shares the node holding 1)
/// let c = a.push(3);              // c: [3, 1]  (shares it too)
/// ```
///
/// Tasks:
/// 1. Implement `push`, `peek`, `tail`, `len`, `is_empty`, and `iter`.
/// 2. Implement `Clone` by hand. `#[derive(Clone)]` would add a `T: Clone`
///    bound, but cloning a stack only clones an `Rc`.
/// 3. Stretch: implement `Drop` iteratively (see the ignored test). The
///    default drop is recursive and overflows the stack on long lists.
///    Hint: `Rc::into_inner`.
///
/// Targets: `push`, `peek`, `tail` are O(1).
///
/// Difficulty: ★★☆
pub struct Stack<T> {
    head: Link<T>,
    len: usize,
}

impl<T> Stack<T> {
    /// Creates an empty stack (given).
    pub fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    /// Returns a new stack with `value` on top. `self` is unchanged.
    pub fn push(&self, value: T) -> Self {
        todo!()
    }

    /// Returns the top value, if any.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    /// Returns the stack without its top value. The tail of an empty stack is empty.
    pub fn tail(&self) -> Self {
        todo!()
    }

    /// Number of values in the stack. O(1).
    pub fn len(&self) -> usize {
        todo!()
    }

    /// `true` if the stack holds no values.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Iterates from the top of the stack to the bottom.
    pub fn iter(&self) -> Iter<'_, T> {
        todo!()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Stack<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        // Stretch (optional): replace the default recursive drop with a loop.
    }
}

/// Borrowing iterator over a [`Stack`], top first.
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.4: a tree with Weak parent pointers
// ---------------------------------------------------------------------------

/// Exercise 3.4 — A tree node that knows its parent.
///
/// Parents own their children (`Rc`). Children point back with `Weak`, so
/// there is no reference cycle and the tree frees itself when the root goes.
/// `RefCell` lets you add children and set the parent through a shared `Rc`.
///
/// Tasks: implement `add_child`, `parent`, `children_values`, and `path_to_root`.
///
/// Difficulty: ★★☆
#[derive(Debug)]
pub struct TreeNode {
    pub value: i32,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    /// Creates a root node with no parent (given).
    pub fn new(value: i32) -> Rc<TreeNode> {
        Rc::new(TreeNode {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    /// Creates a node holding `value`, attaches it as the last child of
    /// `parent`, and returns it.
    pub fn add_child(parent: &Rc<TreeNode>, value: i32) -> Rc<TreeNode> {
        todo!()
    }

    /// Returns the parent if it is still alive.
    pub fn parent(&self) -> Option<Rc<TreeNode>> {
        todo!()
    }

    /// Values of the direct children, in insertion order.
    pub fn children_values(&self) -> Vec<i32> {
        todo!()
    }

    /// Values from `node` up to the root, inclusive: `[node, parent, ..., root]`.
    pub fn path_to_root(node: &Rc<TreeNode>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, i64)]) -> HashMap<String, i64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    // --- 3.1 eval ---

    #[test]
    fn eval_numbers_and_vars() {
        let e = add(num(2), mul(var("x"), num(3)));
        assert_eq!(eval(&e, &env(&[("x", 4)])), Some(14));
    }

    #[test]
    fn eval_negation() {
        assert_eq!(eval(&neg(add(num(1), num(2))), &env(&[])), Some(-3));
    }

    #[test]
    fn eval_missing_var_is_none() {
        assert_eq!(eval(&add(num(1), var("y")), &env(&[])), None);
    }

    #[test]
    fn eval_overflow_is_none() {
        assert_eq!(eval(&mul(num(i64::MAX), num(2)), &env(&[])), None);
        assert_eq!(eval(&neg(num(i64::MIN)), &env(&[])), None);
    }

    // --- 3.2 simplify ---

    #[test]
    fn simplify_folds_constants() {
        assert_eq!(simplify(add(num(2), mul(num(3), num(4)))), num(14));
    }

    #[test]
    fn simplify_identities() {
        assert_eq!(simplify(add(var("x"), num(0))), var("x"));
        assert_eq!(simplify(mul(num(1), var("y"))), var("y"));
        assert_eq!(simplify(mul(var("x"), add(num(1), num(-1)))), num(0));
    }

    #[test]
    fn simplify_double_negation() {
        assert_eq!(simplify(neg(neg(var("x")))), var("x"));
        assert_eq!(simplify(neg(num(5))), num(-5));
    }

    #[test]
    fn simplify_keeps_irreducible_parts() {
        let e = add(var("x"), var("y"));
        assert_eq!(simplify(e.clone()), e);
        assert_eq!(
            simplify(add(mul(var("x"), num(1)), neg(num(3)))),
            add(var("x"), num(-3))
        );
    }

    // --- 3.3 Stack ---

    #[test]
    fn stack_starts_empty() {
        let s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        assert_eq!(s.peek(), None);
    }

    #[test]
    fn stack_push_returns_new_version() {
        let a = Stack::new().push(1);
        let b = a.push(2);
        assert_eq!(a.peek(), Some(&1));
        assert_eq!(b.peek(), Some(&2));
        assert_eq!((a.len(), b.len()), (1, 2));
    }

    #[test]
    fn stack_versions_share_their_tail() {
        let a = Stack::new().push(1);
        let b = a.push(2);
        let c = a.push(3);
        let a_head = a.head.as_ref().unwrap();
        let b_next = b.head.as_ref().unwrap().next.as_ref().unwrap();
        let c_next = c.head.as_ref().unwrap().next.as_ref().unwrap();
        assert!(Rc::ptr_eq(a_head, b_next));
        assert!(Rc::ptr_eq(a_head, c_next));
        assert_eq!(Rc::strong_count(a_head), 3);
    }

    #[test]
    fn stack_tail_and_iter() {
        let s = Stack::new().push(1).push(2).push(3);
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(s.tail().iter().copied().collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(s.tail().len(), 2);
        assert_eq!(s.len(), 3); // `tail` does not change `s`
        let empty: Stack<i32> = Stack::new();
        assert!(empty.tail().is_empty());
    }

    #[test]
    fn stack_clone_does_not_need_t_clone() {
        struct NotClone;
        let s = Stack::new().push(NotClone);
        let t = s.clone();
        assert_eq!(t.len(), 1);
        assert!(Rc::ptr_eq(
            s.head.as_ref().unwrap(),
            t.head.as_ref().unwrap()
        ));
    }

    #[test]
    #[ignore = "stretch: implement Drop iteratively, then run with --ignored"]
    fn stack_drops_long_list_without_overflow() {
        let mut s = Stack::new();
        for i in 0..1_000_000 {
            s = s.push(i);
        }
        drop(s);
    }

    // --- 3.4 TreeNode ---

    #[test]
    fn tree_root_has_no_parent() {
        let root = TreeNode::new(1);
        assert!(root.parent().is_none());
    }

    #[test]
    fn tree_child_points_to_parent() {
        let root = TreeNode::new(1);
        let child = TreeNode::add_child(&root, 2);
        assert!(Rc::ptr_eq(&child.parent().unwrap(), &root));
        TreeNode::add_child(&root, 3);
        assert_eq!(root.children_values(), vec![2, 3]);
    }

    #[test]
    fn tree_path_to_root() {
        let root = TreeNode::new(1);
        let mid = TreeNode::add_child(&root, 2);
        let leaf = TreeNode::add_child(&mid, 3);
        assert_eq!(TreeNode::path_to_root(&leaf), vec![3, 2, 1]);
        assert_eq!(TreeNode::path_to_root(&root), vec![1]);
    }

    #[test]
    fn tree_has_no_strong_cycle() {
        let root = TreeNode::new(1);
        let a = TreeNode::add_child(&root, 2);
        let _b = TreeNode::add_child(&root, 3);
        assert_eq!(Rc::strong_count(&root), 1);
        assert_eq!(Rc::weak_count(&root), 2);
        assert_eq!(Rc::strong_count(&a), 2); // `a` and root's children vec
    }

    #[test]
    fn tree_child_outlives_dropped_root() {
        let root = TreeNode::new(1);
        let child = TreeNode::add_child(&root, 2);
        drop(root);
        assert!(child.parent().is_none());
        assert_eq!(Rc::strong_count(&child), 1);
    }
}
