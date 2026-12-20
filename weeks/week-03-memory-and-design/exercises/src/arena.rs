//! Arenas and index-based structures: the Rust answer to pointer-heavy graphs.
//!
//! Lesson: `fundamentals.md` (section 5).
#![allow(dead_code, unused_variables, unused_mut)]

// ---------------------------------------------------------------------------
// Exercise 3.37: a typed arena
// ---------------------------------------------------------------------------

/// A handle into an [`Arena`]. It is `Copy`: pass it around freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(usize);

impl Id {
    /// The slot index (given).
    pub fn index(self) -> usize {
        self.0
    }
}

/// Exercise 3.37 — An append-only arena.
///
/// Values live in one `Vec`. Callers hold `Id`s instead of references, so
/// they can keep many handles and still mutate the arena. An `Id` from one
/// arena is meaningless in another; the type system does not stop that
/// mistake here (see `challenges.md` for a fix).
///
/// Difficulty: ★☆☆
#[derive(Debug, Clone)]
pub struct Arena<T> {
    items: Vec<T>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    /// Given.
    pub fn new() -> Self {
        Arena { items: Vec::new() }
    }

    /// Stores `value` and returns its handle.
    pub fn alloc(&mut self, value: T) -> Id {
        todo!()
    }

    pub fn get(&self, id: Id) -> Option<&T> {
        todo!()
    }

    pub fn get_mut(&mut self, id: Id) -> Option<&mut T> {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// All `(Id, &T)` pairs in allocation order.
    ///
    /// The `from_fn` body below is only a placeholder that type-checks.
    /// Replace the whole expression.
    pub fn iter(&self) -> impl Iterator<Item = (Id, &T)> {
        std::iter::from_fn(|| todo!())
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.38: a tree with parent links, no Rc, no RefCell
// ---------------------------------------------------------------------------

/// A handle to a node in a [`Tree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug)]
struct Node<T> {
    value: T,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

/// Exercise 3.38 — A forest stored in a `Vec`.
///
/// Compare with exercise 3.4 (`TreeNode` with `Rc` and `Weak`). Here a parent
/// link is a plain `NodeId`. There are no reference counts, no runtime borrow
/// checks, and one allocation for the whole tree. The price: you must pass
/// the `Tree` to read a node, and a bad `NodeId` panics.
///
/// Methods that take a `NodeId` may panic if the id did not come from this tree.
///
/// Difficulty: ★★☆
#[derive(Debug)]
pub struct Tree<T> {
    nodes: Vec<Node<T>>,
}

impl<T> Default for Tree<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Tree<T> {
    /// Given.
    pub fn new() -> Self {
        Tree { nodes: Vec::new() }
    }

    /// Adds a node with no parent. A tree may have several roots (a forest).
    pub fn add_root(&mut self, value: T) -> NodeId {
        todo!()
    }

    /// Adds `value` as the last child of `parent`.
    pub fn add_child(&mut self, parent: NodeId, value: T) -> NodeId {
        todo!()
    }

    pub fn value(&self, id: NodeId) -> &T {
        todo!()
    }

    pub fn value_mut(&mut self, id: NodeId) -> &mut T {
        todo!()
    }

    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        todo!()
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        todo!()
    }

    /// Number of edges from `id` up to its root. A root has depth 0.
    pub fn depth(&self, id: NodeId) -> usize {
        todo!()
    }

    /// Ancestors of `id`, nearest first, not including `id` itself.
    pub fn ancestors(&self, id: NodeId) -> Vec<NodeId> {
        todo!()
    }

    /// The subtree rooted at `id` in preorder (node, then children in order).
    /// Use an explicit stack, not recursion.
    pub fn preorder(&self, id: NodeId) -> Vec<NodeId> {
        todo!()
    }
}

// ---------------------------------------------------------------------------
// Exercise 3.39: generational indices
// ---------------------------------------------------------------------------

/// A handle into a [`GenArena`]: a slot index plus the slot's generation
/// when the handle was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GenId {
    index: usize,
    generation: u32,
}

impl GenId {
    /// Given.
    pub fn index(self) -> usize {
        self.index
    }

    /// Given.
    pub fn generation(self) -> u32 {
        self.generation
    }
}

#[derive(Debug)]
enum Slot<T> {
    Occupied {
        generation: u32,
        value: T,
    },
    Free {
        generation: u32,
        next_free: Option<usize>,
    },
}

/// Exercise 3.39 — An arena that supports removal and detects stale handles.
///
/// Removing a value frees its slot and bumps the slot's generation. A later
/// `insert` may reuse the slot. Old `GenId`s still carry the old generation,
/// so `get` returns `None` for them instead of returning the wrong value.
/// This prevents the "ABA" bug that plain indices have. ECS game engines
/// and many graph libraries use this design.
///
/// Rules:
/// - New slots start at generation 0.
/// - `remove` sets the slot to `Free` with generation + 1 and pushes it on
///   the free list.
/// - `insert` reuses the most recently freed slot first (a LIFO free list).
///
/// Targets: every operation O(1).
///
/// Difficulty: ★★★
#[derive(Debug)]
pub struct GenArena<T> {
    slots: Vec<Slot<T>>,
    free_head: Option<usize>,
    len: usize,
}

impl<T> Default for GenArena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> GenArena<T> {
    /// Given.
    pub fn new() -> Self {
        GenArena {
            slots: Vec::new(),
            free_head: None,
            len: 0,
        }
    }

    pub fn insert(&mut self, value: T) -> GenId {
        todo!()
    }

    pub fn get(&self, id: GenId) -> Option<&T> {
        todo!()
    }

    pub fn get_mut(&mut self, id: GenId) -> Option<&mut T> {
        todo!()
    }

    /// Removes and returns the value. `None` if `id` is stale or invalid.
    pub fn remove(&mut self, id: GenId) -> Option<T> {
        todo!()
    }

    pub fn contains(&self, id: GenId) -> bool {
        todo!()
    }

    /// Number of live values.
    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- 3.37 Arena ---

    #[test]
    fn arena_alloc_and_get() {
        let mut a = Arena::new();
        let x = a.alloc("squat");
        let y = a.alloc("bench");
        assert_ne!(x, y);
        assert_eq!(a.get(x), Some(&"squat"));
        assert_eq!(a.get(y), Some(&"bench"));
        assert_eq!(a.len(), 2);
    }

    #[test]
    fn arena_mutation_through_ids() {
        let mut a = Arena::new();
        let ids: Vec<Id> = (0..3).map(|i| a.alloc(i * 10)).collect();
        for &id in &ids {
            *a.get_mut(id).unwrap() += 1;
        }
        let values: Vec<i32> = a.iter().map(|(_, v)| *v).collect();
        assert_eq!(values, vec![1, 11, 21]);
        assert_eq!(a.iter().map(|(id, _)| id).collect::<Vec<_>>(), ids);
    }

    #[test]
    fn arena_unknown_id() {
        let mut big = Arena::new();
        big.alloc(1);
        let far = big.alloc(2);
        let small: Arena<i32> = Arena::new();
        assert!(small.is_empty());
        assert_eq!(small.get(far), None);
    }

    // --- 3.38 Tree ---

    fn sample() -> (Tree<&'static str>, [NodeId; 5]) {
        let mut t = Tree::new();
        let root = t.add_root("plan");
        let a = t.add_child(root, "day 1");
        let b = t.add_child(root, "day 2");
        let a1 = t.add_child(a, "squat");
        let a2 = t.add_child(a, "bench");
        (t, [root, a, b, a1, a2])
    }

    #[test]
    fn tree_parent_and_children() {
        let (t, [root, a, b, a1, a2]) = sample();
        assert_eq!(t.parent(root), None);
        assert_eq!(t.parent(a1), Some(a));
        assert_eq!(t.children(root), &[a, b]);
        assert_eq!(t.children(a), &[a1, a2]);
        assert!(t.children(b).is_empty());
    }

    #[test]
    fn tree_depth_and_ancestors() {
        let (t, [root, a, _b, a1, _a2]) = sample();
        assert_eq!(t.depth(root), 0);
        assert_eq!(t.depth(a1), 2);
        assert_eq!(t.ancestors(a1), vec![a, root]);
        assert!(t.ancestors(root).is_empty());
    }

    #[test]
    fn tree_preorder() {
        let (t, [root, a, b, a1, a2]) = sample();
        assert_eq!(t.preorder(root), vec![root, a, a1, a2, b]);
        let names: Vec<&str> = t.preorder(a).into_iter().map(|id| *t.value(id)).collect();
        assert_eq!(names, vec!["day 1", "squat", "bench"]);
    }

    #[test]
    fn tree_mutate_while_holding_ids() {
        let (mut t, [root, a, ..]) = sample();
        *t.value_mut(a) = "day one";
        assert_eq!(*t.value(a), "day one");
        let other = t.add_root("second root");
        assert_eq!(t.depth(other), 0);
        assert_eq!(t.preorder(root).len(), 5);
    }

    // --- 3.39 GenArena ---

    #[test]
    fn gen_insert_get_remove() {
        let mut g = GenArena::new();
        let a = g.insert("a");
        let b = g.insert("b");
        assert_eq!(g.get(a), Some(&"a"));
        assert_eq!(g.len(), 2);
        assert_eq!(g.remove(a), Some("a"));
        assert_eq!(g.get(a), None);
        assert!(!g.contains(a));
        assert!(g.contains(b));
        assert_eq!(g.len(), 1);
    }

    #[test]
    fn gen_reuses_slot_and_rejects_stale_id() {
        let mut g = GenArena::new();
        let old = g.insert(1);
        g.remove(old);
        let new = g.insert(2);
        assert_eq!(new.index(), old.index());
        assert_eq!(new.generation(), old.generation() + 1);
        assert_eq!(g.get(old), None);
        assert_eq!(g.get(new), Some(&2));
        assert_eq!(g.remove(old), None);
        assert_eq!(g.get(new), Some(&2));
    }

    #[test]
    fn gen_double_remove_is_none() {
        let mut g = GenArena::new();
        let a = g.insert(String::from("x"));
        assert_eq!(g.remove(a).as_deref(), Some("x"));
        assert_eq!(g.remove(a), None);
        assert!(g.is_empty());
    }

    #[test]
    fn gen_free_list_is_lifo() {
        let mut g = GenArena::new();
        let ids: Vec<GenId> = (0..4).map(|i| g.insert(i)).collect();
        g.remove(ids[1]);
        g.remove(ids[3]);
        assert_eq!(g.insert(10).index(), 3);
        assert_eq!(g.insert(11).index(), 1);
        assert_eq!(g.insert(12).index(), 4);
    }

    #[test]
    fn gen_get_mut() {
        let mut g = GenArena::new();
        let a = g.insert(5);
        *g.get_mut(a).unwrap() *= 2;
        assert_eq!(g.get(a), Some(&10));
        g.remove(a);
        assert!(g.get_mut(a).is_none());
    }
}
