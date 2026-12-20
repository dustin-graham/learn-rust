# Fundamentals: stacks, queues, sorting, searching, recursion, and trees

## What you will learn

- Use `Vec` as a stack and `VecDeque` as a queue, and explain amortized O(1).
- Implement merge sort and quicksort, and explain stability and worst cases.
- Write binary search without off-by-one errors, using half-open ranges.
- Write recursive functions in Rust and know their limits.
- Build a binary search tree with `Option<Box<Node<T>>>` and walk it recursively and iteratively.

Exercises: module `dsa` (8.1 to 8.8). Type every example by hand.

## Stacks

A stack is last-in, first-out (LIFO). In Rust, a stack is a `Vec`. `push` and `pop` work at the end, in amortized O(1).

```rust
fn main() {
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    assert_eq!(stack.last(), Some(&2)); // peek
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.pop(), Some(1));
    assert_eq!(stack.pop(), None);
}
```

**Amortized O(1)** means: a single `push` is sometimes slow, but the average over many pushes is constant. When a `Vec` is full, it allocates a buffer twice as large and copies everything. Copying n elements costs O(n), but it happens only after n cheap pushes. So the total cost of n pushes is O(n), and each one is O(1) on average. If you know the final size, `Vec::with_capacity(n)` skips the regrowth.

Stacks fit any problem with nesting or "undo the most recent thing". The classic is bracket matching:

```rust
fn balanced(s: &str) -> bool {
    let mut open = Vec::new();
    for c in s.chars() {
        match c {
            '(' => open.push(')'),
            '[' => open.push(']'),
            ')' | ']' => {
                if open.pop() != Some(c) {
                    return false;
                }
            }
            _ => {}
        }
    }
    open.is_empty()
}

fn main() {
    assert!(balanced("f(a[1])"));
    assert!(!balanced("(]"));
    assert!(!balanced("(("));
}
```

The trick: push the *expected closer*, then compare. One pass, O(n) time, O(n) space in the worst case. Exercise 8.1 adds `{}`. Exercise 8.2 evaluates Reverse Polish Notation: numbers push, operators pop two and push one.

> **Coming from Kotlin/Java:** Java's `Stack` class is legacy and synchronized; you were told to use `ArrayDeque`. In Rust, `Vec` is the stack. There is no separate type.

## Queues

A queue is first-in, first-out (FIFO). `Vec::remove(0)` is O(n): it shifts every element left. Use `std::collections::VecDeque`, a growable ring buffer with O(1) push and pop at both ends.

```rust
use std::collections::VecDeque;

fn main() {
    let mut queue = VecDeque::new();
    queue.push_back("squat");
    queue.push_back("bench");
    assert_eq!(queue.pop_front(), Some("squat"));
    queue.push_front("warm-up");
    assert_eq!(queue.pop_front(), Some("warm-up"));
    assert_eq!(queue.len(), 1);
}
```

Queues drive breadth-first search (week 3), work scheduling, and producer/consumer pipelines (week 4).

### A queue from two stacks

A classic interview question, and Exercise 8.3. Keep an `inbox` and an `outbox`, both `Vec`s. `push` goes to `inbox`. `pop` takes from `outbox`. When `outbox` is empty, pop every element from `inbox` and push it onto `outbox`. That reverses the order, so the oldest element ends up on top.

Why is `pop` amortized O(1)? Each element is pushed onto `inbox` once, moved to `outbox` once, and popped once. Three operations per element in total, no matter how pushes and pops interleave. This "count the work per element" argument is the **accounting method**. Use it in interviews.

## Recursion

A recursive function calls itself on a smaller input until it reaches a base case.

```rust
fn sum_digits(n: u64) -> u64 {
    if n < 10 {
        n // base case
    } else {
        n % 10 + sum_digits(n / 10) // smaller input
    }
}

fn main() {
    assert_eq!(sum_digits(4096), 19);
}
```

Each call uses a stack frame. The main thread's stack is typically 8 MiB; spawned threads default to 2 MiB. Deep recursion (hundreds of thousands of levels) overflows it, and Rust aborts with `thread 'main' has overflowed its stack`.

> **Pitfall:** Rust does not guarantee tail-call optimization. Do not rely on it. If recursion depth depends on input size (a linked list, a degenerate tree), write a loop or keep an explicit stack (`Vec`) instead.

Recursion shines on recursive *data*: trees, nested expressions, divide-and-conquer. Its depth is then the tree height, often O(log n).

## Sorting

### What the standard library gives you

```rust
fn main() {
    let mut v = vec![5, 2, 9, 1];
    v.sort(); // stable, O(n log n), allocates a buffer
    assert_eq!(v, vec![1, 2, 5, 9]);

    v.sort_unstable_by(|a, b| b.cmp(a)); // in place, no allocation, usually faster
    assert_eq!(v, vec![9, 5, 2, 1]);

    let mut names = vec!["Row", "bench", "Squat"];
    names.sort_by_key(|s| s.to_lowercase());
    assert_eq!(names, vec!["bench", "Row", "Squat"]);

    let mut kgs: Vec<f64> = vec![2.5, -1.0, 0.0];
    kgs.sort_by(|a, b| a.total_cmp(b)); // f64 is not Ord
    assert_eq!(kgs, vec![-1.0, 0.0, 2.5]);
}
```

**Stable** means equal elements keep their original order. It matters when you sort by one key after another: sort by date, then stable-sort by exercise, and each exercise's sets stay in date order. `sort` is stable (a merge-sort variant). `sort_unstable` is a quicksort variant: faster and allocation-free, but equal elements may swap.

> **Idiom:** Use `sort_unstable` for primitives and whenever ties are indistinguishable. Use `sort` when order among equal keys matters.

### Merge sort

Split in half, sort each half recursively, merge the two sorted halves. Always O(n log n): there are log n levels of splitting, and each level does O(n) merge work. It needs O(n) extra space. It is stable if the merge takes from the *left* half on ties.

```rust
fn merge(left: &[i32], right: &[i32]) -> Vec<i32> {
    let mut out = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        if right[j] < left[i] {
            out.push(right[j]);
            j += 1;
        } else {
            out.push(left[i]); // ties go left: stable
            i += 1;
        }
    }
    out.extend_from_slice(&left[i..]);
    out.extend_from_slice(&right[j..]);
    out
}

fn main() {
    assert_eq!(merge(&[1, 4, 9], &[2, 4, 10]), vec![1, 2, 4, 4, 9, 10]);
}
```

Exercise 8.4 asks for the full generic version: `fn merge_sort<T: Ord + Clone>(items: &[T]) -> Vec<T>`. The `Clone` bound is needed because you copy elements out of a borrowed slice into new `Vec`s. `split_at(mid)` gives you the two halves as slices without copying.

### Quicksort

Pick a pivot. **Partition**: move smaller elements before it and larger ones after it. The pivot is now in its final place. Recurse on both sides. Average O(n log n), in place, not stable.

The worst case is O(n²): when the pivot is always the smallest or largest element, each partition removes only one element. Choosing the *first* element as pivot hits this on already-sorted input, which is common in practice. Choose the middle element, a random one, or the median of three.

Lomuto partition, with the pivot moved to the end first:

```rust
fn partition(items: &mut [i32]) -> usize {
    let last = items.len() - 1;
    items.swap(items.len() / 2, last); // middle element as pivot
    let mut store = 0;
    for i in 0..last {
        if items[i] < items[last] {
            items.swap(i, store);
            store += 1;
        }
    }
    items.swap(store, last);
    store // the pivot's final index
}

fn main() {
    let mut v = [7, 2, 9, 4, 1];
    let p = partition(&mut v);
    assert!(v[..p].iter().all(|&x| x < v[p]));
    assert!(v[p + 1..].iter().all(|&x| x >= v[p]));
}
```

To recurse in Rust, split the slice into two non-overlapping mutable halves:

```rust
fn main() {
    let mut v = [3, 1, 2, 5, 4];
    let p = 2;
    let (left, right) = v.split_at_mut(p);
    left.sort();          // v[..2]
    right[1..].sort();    // v[3..], skipping the pivot at v[2]
    assert_eq!(v, [1, 3, 2, 4, 5]);
}
```

The borrow checker will not let you hold `&mut v[..p]` and `&mut v[p + 1..]` from two separate indexing expressions. `split_at_mut` proves to it that the halves do not overlap. You will meet this pattern again whenever you need two mutable views into one buffer.

Exercise 8.5 is generic: `fn quicksort<T: Ord>(items: &mut [T])`. Note there is no `Clone` bound. You only *move* elements, with `swap`.

## Binary search

Binary search finds a value in a **sorted** slice in O(log n): compare with the middle element, then discard the half that cannot contain the target.

The bug-prone part is the boundaries. Use a **half-open range** `lo..hi`: `lo` is included, `hi` is excluded. The loop runs while the range is non-empty, `lo < hi`.

```rust
/// Index of the first element >= target (the "lower bound").
fn lower_bound(sorted: &[i32], target: i32) -> usize {
    let (mut lo, mut hi) = (0, sorted.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if sorted[mid] < target {
            lo = mid + 1; // answer is right of mid
        } else {
            hi = mid; // mid may be the answer
        }
    }
    lo
}

fn main() {
    let v = [10, 20, 20, 30];
    assert_eq!(lower_bound(&v, 20), 1);
    assert_eq!(lower_bound(&v, 25), 3);
    assert_eq!(lower_bound(&v, 99), 4);
    assert_eq!(lower_bound(&[], 1), 0);
}
```

Why `lo + (hi - lo) / 2` and not `(lo + hi) / 2`? When `lo + hi` exceeds the type's maximum, it overflows. In Rust that panics in debug builds and wraps in release. Slice lengths are at most `isize::MAX`, so for slice indices the sum happens to fit. But "binary search on the answer" over a `u32` or `i64` range can overflow. The subtraction form never does. Make it a habit.

The **invariant** makes the loop easy to trust: everything left of `lo` is `< target`, and everything at or right of `hi` is `>= target`. Each step keeps it true and shrinks the range. When `lo == hi`, that index is the answer.

The standard library has it all:

```rust
fn main() {
    let v = [10, 20, 20, 30];
    assert_eq!(v.binary_search(&30), Ok(3));
    assert_eq!(v.binary_search(&25), Err(3)); // where it would be inserted
    assert_eq!(v.partition_point(|&x| x < 20), 1); // lower bound
    assert_eq!(v.partition_point(|&x| x <= 20), 3); // upper bound
}
```

`partition_point` generalizes binary search: given a predicate that is `true` then `false` across the slice, it finds the boundary. "Binary search on the answer" uses the same idea on a range of numbers instead of a slice: for example, the smallest plate weight such that a program fits a target volume.

## Binary trees with `Box`

### Why `Box`

A recursive type that contains itself directly has infinite size:

```rust,compile_fail
struct Node {
    value: i32,
    left: Option<Node>,
    right: Option<Node>,
}

fn main() {}
```

```text
error[E0072]: recursive type `Node` has infinite size
```

`Box<T>` is an owning pointer to a heap allocation. Its size is one pointer, whatever `T` is. Put the child behind a `Box`, and `Node` gets a known size.

```rust
#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn main() {
    let tree = Node {
        value: 2,
        left: Some(Box::new(Node { value: 1, left: None, right: None })),
        right: None,
    };
    assert_eq!(tree.left.as_ref().map(|n| n.value), Some(1));
    // Option<Box<T>> is the same size as Box<T>: None uses the null pointer.
    assert_eq!(std::mem::size_of::<Option<Box<Node>>>(), std::mem::size_of::<usize>());
}
```

Each node *owns* its children. Dropping the root drops the whole tree. There is no parent pointer: a parent link would need shared ownership (`Rc`/`Weak`), which is week 3.

> **Coming from Java/Kotlin:** `class Node { Node left; }` works on the JVM because every object field is already a reference. In Rust a struct field is stored inline, so you choose the indirection explicitly. `Option<Box<Node>>` is the idiomatic "nullable child pointer".

### Recursive traversal

Recursion follows the shape of the data. Write a helper that takes `&Option<Box<Node>>` so the `None` case is the base case:

```rust
struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn leaf(value: i32) -> Option<Box<Node>> {
    Some(Box::new(Node { value, left: None, right: None }))
}

fn sum(node: &Option<Box<Node>>) -> i32 {
    match node {
        None => 0,
        Some(n) => n.value + sum(&n.left) + sum(&n.right),
    }
}

fn in_order<'a>(node: &'a Option<Box<Node>>, out: &mut Vec<&'a i32>) {
    if let Some(n) = node {
        in_order(&n.left, out);
        out.push(&n.value);
        in_order(&n.right, out);
    }
}

fn main() {
    let root = Some(Box::new(Node { value: 2, left: leaf(1), right: leaf(3) }));
    assert_eq!(sum(&root), 6);

    let mut values = Vec::new();
    in_order(&root, &mut values);
    assert_eq!(values, vec![&1, &2, &3]);
}
```

`in_order` returns references into the tree. The lifetime `'a` says so: the `Vec` may hold `&i32`s only as long as the tree lives. This is Lesson 8 applied.

### Binary search trees

A **binary search tree (BST)** keeps every value in the left subtree smaller than the node, and every value in the right subtree larger. An in-order traversal then visits values in sorted order. Search, insert, and delete take O(h), where h is the height.

A balanced tree has h = O(log n). But inserting sorted data into a plain BST builds a chain: every node has only a right child, and h = n. Real libraries balance the tree (red-black, AVL) or use a B-tree. Rust's `BTreeMap` is a B-tree: many keys per node, which is friendlier to CPU caches than one key per node.

### Insert without recursion: the cursor pattern

Insertion needs to *mutate* the place where the new node goes. Walk a mutable reference to an `Option<Box<Node>>` down the tree:

```rust
use std::cmp::Ordering;

struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

/// Returns false if the value was already present.
fn insert(root: &mut Option<Box<Node>>, value: i32) -> bool {
    let mut cursor = root;
    while let Some(node) = cursor {
        cursor = match value.cmp(&node.value) {
            Ordering::Less => &mut node.left,
            Ordering::Greater => &mut node.right,
            Ordering::Equal => return false,
        };
    }
    *cursor = Some(Box::new(Node { value, left: None, right: None }));
    true
}

fn main() {
    let mut root = None;
    for v in [5, 3, 8, 3] {
        insert(&mut root, v);
    }
    let r = root.as_ref().unwrap();
    assert_eq!(r.value, 5);
    assert_eq!(r.left.as_ref().unwrap().value, 3);
    assert!(r.left.as_ref().unwrap().left.is_none()); // the duplicate 3 was rejected
}
```

`cursor` always points at a slot: either an existing child or the empty `None` where the new node belongs. When the loop ends, `cursor` points at a `None`. Assigning to `*cursor` fills that slot. The borrow checker accepts this because each step *moves* the mutable borrow one level down. No two `&mut` to the same slot exist at once.

This is one of the patterns that makes "Rust is hard for linked structures" less true than it sounds. Exercise 8.7 uses it inside a `Bst<T: Ord>` with `len`, `height`, `min`, and `in_order`.

### Expression trees

A tree need not be a search tree. An arithmetic expression is a tree too, and an enum models it well:

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    use Expr::*;
    let e = Add(Box::new(Num(2)), Box::new(Mul(Box::new(Num(3)), Box::new(Num(4)))));
    assert_eq!(eval(&e), 14);
}
```

`eval(a)` works although `a` is a `&Box<Expr>`: deref coercion turns it into `&Expr`. Exercise 8.8 adds negation, division, and checked arithmetic with a `Result` that `?` propagates up the tree.

## Complexity summary

| Operation | Structure | Time |
|---|---|---|
| push / pop | `Vec` (stack) | amortized O(1) |
| push_back / pop_front | `VecDeque` | amortized O(1) |
| pop | two-stack queue | amortized O(1), worst O(n) |
| sort | merge sort | O(n log n) always, O(n) space, stable |
| sort | quicksort | O(n log n) average, O(n²) worst, in place |
| search | binary search | O(log n), needs sorted input |
| insert / contains | BST | O(h): O(log n) balanced, O(n) degenerate |
| traversal | any tree | O(n) |

## Further reading

- [std::collections](https://doc.rust-lang.org/std/collections/index.html): read "When should you use which collection?"
- [slice::sort](https://doc.rust-lang.org/std/primitive.slice.html#method.sort) and [slice::partition_point](https://doc.rust-lang.org/std/primitive.slice.html#method.partition_point)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/): chapters 1 and 2 pair well with this lesson.

## Key points

- `Vec` is the stack. `VecDeque` is the queue. Both give amortized O(1) at their ends.
- Merge sort: O(n log n) always, stable, O(n) space. Quicksort: in place, O(n²) worst case unless you choose the pivot well.
- Write binary search with a half-open range and an explicit invariant. Compute `mid` as `lo + (hi - lo) / 2`.
- Recursive types need indirection. `Option<Box<Node<T>>>` is the idiomatic owned child pointer.
- Recurse on trees with a helper over `&Option<Box<Node>>`. Mutate with a `&mut Option<Box<Node>>` cursor.
