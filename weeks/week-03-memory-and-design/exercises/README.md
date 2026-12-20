# Week 3 Exercises — crate `week03`

**What you will learn**

- To use `Box`, `Rc`, `Weak`, `Cell`, `RefCell`, and `OnceCell` where each one fits.
- To control drop order, write RAII guards, and avoid clones with `mem::take` and `Cow`.
- To design small APIs that follow the Rust API Guidelines: newtypes, builders, typestate, collection traits.
- To choose between enums, trait objects, and generics in code.
- To implement graph, heap, trie, and arena algorithms with the target complexity.

## How to work

Each module in `src/` is a set of stubs. Every `todo!()` is yours to replace.
The doc comment above each item is the specification. The tests at the bottom
of each file define "done". Do not edit the tests.

From the repository root:

```text
cargo test -p week03 pointers        # one module
cargo test -p week03 graphs::tests::topo   # tests whose names contain a filter
cargo test -p week03                 # everything
cargo test -p week03 -- --ignored    # stretch tests (exercise 3.3 Drop)
cargo clippy -p week03 --all-targets -- -D warnings
```

Rules: type every line by hand. Read the lesson first. Try for 25 minutes
before you open a hint. After a test passes, re-read your code once and
delete anything you do not need.

Recommended order matches the daily schedule in the week `README.md`.

## Exercise list

| # | Module | Item | Topic | Difficulty |
|---|---|---|---|---|
| 3.1 | `pointers` | `eval` | `Box` recursion, borrowing through boxes | ★☆☆ |
| 3.2 | `pointers` | `simplify` | moving out of `Box` | ★★☆ |
| 3.3 | `pointers` | `Stack<T>` | `Rc` shared tails, manual `Clone`, iterative `Drop` | ★★☆ |
| 3.4 | `pointers` | `TreeNode` | `Weak` parent links | ★★☆ |
| 3.5 | `interior` | `CallCounter` | `Cell` | ★☆☆ |
| 3.6 | `interior` | `Memo` | `RefCell<HashMap>` cache behind `&self` | ★★☆ |
| 3.7 | `interior` | `Report` | `OnceCell` lazy value | ★☆☆ |
| 3.8 | `interior` | `swap_contents` | `try_borrow_mut`, aliasing | ★★☆ |
| 3.9 | `interior` | `EventBus` | `Weak<dyn Trait>`, re-entrancy | ★★★ |
| 3.10 | `memory` | `Noisy` | `Drop`, drop order | ★☆☆ |
| 3.11 | `memory` | `ScopeGuard` | RAII, `Option::take` in `drop` | ★★☆ |
| 3.12 | `memory` | `collapse_spaces` | `Cow<str>` | ★☆☆ |
| 3.13 | `memory` | `Client` | `mem::take`, `mem::replace` | ★★☆ |
| 3.14 | `memory` | `predicted_sizes` | layout, niches, fat pointers | ★☆☆ |
| 3.15 | `memory` | `describe` | `?Sized`, `size_of_val` | ★☆☆ |
| 3.16 | `api_design` | `Email` | newtype, `TryFrom`, `FromStr`, `AsRef` | ★☆☆ |
| 3.17 | `api_design` | `RequestBuilder` | consuming builder, validation | ★★☆ |
| 3.18 | `api_design` | `WorkoutBuilder` | typestate builder | ★★☆ |
| 3.19 | `api_design` | `Playlist` | `FromIterator`, `Extend`, `IntoIterator` | ★★☆ |
| 3.20 | `dispatch` | `Shape` | enum dispatch | ★☆☆ |
| 3.21 | `dispatch` | `Area`, `total_area`, `largest` | trait objects | ★☆☆–★★☆ |
| 3.22 | `dispatch` | forwarding impls, `sum_areas` | generics, `?Sized` blanket impls | ★★☆ |
| 3.23 | `dispatch` | `CommandRegistry` | `Box<dyn Fn>` | ★★☆ |
| 3.24 | `graphs` | `bfs_order` | BFS | ★☆☆ |
| 3.25 | `graphs` | `dfs_order` | iterative DFS | ★★☆ |
| 3.26 | `graphs` | `shortest_path` | BFS with parents | ★★☆ |
| 3.27 | `graphs` | `has_cycle` | three-colour DFS | ★★☆ |
| 3.28 | `graphs` | `topo_sort` | Kahn + min-heap | ★★☆ |
| 3.29 | `graphs` | `grid_shortest_path` | implicit graph BFS | ★★☆ |
| 3.30 | `graphs` | `dijkstra` | `BinaryHeap<Reverse<_>>` | ★★★ |
| 3.31 | `heaps_tries` | `MinHeap<T>` | sift up/down, O(n) heapify | ★★☆ |
| 3.32 | `heaps_tries` | `merge_k_sorted` | heap of cursors | ★★☆ |
| 3.33 | `heaps_tries` | `top_k_frequent` | bounded heap, custom order | ★★☆ |
| 3.34 | `heaps_tries` | `RunningMedian` | two heaps | ★★★ |
| 3.35 | `heaps_tries` | `Trie` basics | trie, `&mut` walking | ★★☆ |
| 3.36 | `heaps_tries` | `Trie::words_with_prefix` | DFS over a trie | ★★☆ |
| 3.37 | `arena` | `Arena<T>` | index handles | ★☆☆ |
| 3.38 | `arena` | `Tree<T>` | parent links without `Rc` | ★★☆ |
| 3.39 | `arena` | `GenArena<T>` | generational indices, free list | ★★★ |

39 exercises in 8 modules.

## Hints

### `pointers`

<details><summary>Hint 3.1 — eval</summary>

`match expr { Expr::Add(a, b) => ... }` binds `a: &Box<Expr>`. Passing `a`
to `eval(a, env)` works because `&Box<Expr>` auto-derefs to `&Expr`. Use `?`
on each `Option`, then `checked_add`, which also returns `Option`.
</details>

<details><summary>Hint 3.2 — simplify</summary>

Match on `expr` by value. In the `Add(a, b)` arm, `a` is a `Box<Expr>`; `*a`
moves the `Expr` out. Simplify both children first, then `match` on the
*pair* `(left, right)`. Or-patterns such as `(Expr::Num(0), e) | (e, Expr::Num(0))`
keep the rules short. Order the arms so that constant folding comes first.
</details>

<details><summary>Hint 3.3 — Stack</summary>

`push` builds `Node { value, next: self.head.clone() }`. Cloning an
`Option<Rc<Node>>` only bumps a count. For `peek`, `self.head.as_deref()`
turns `Option<Rc<Node<T>>>` into `Option<&Node<T>>`. The iterator holds
`Option<&'a Node<T>>` and advances with `node.next.as_deref()`.

For the stretch `Drop`: take the head, then loop. `Rc::into_inner(rc)`
returns `Some(node)` only if this was the last strong handle. If it returns
`None`, another stack still shares the rest: stop there.
</details>

<details><summary>Hint 3.4 — TreeNode</summary>

Two links must be set for each new child: the child's `parent` (a `Weak`, made
with `Rc::downgrade`) and the parent's `children` list (a strong `Rc`). Both
live in `RefCell`s, so you need `borrow_mut()` on each. For `path_to_root`,
think of a loop that keeps "the current node" and replaces it with its parent
until there is none.
</details>

### `interior`

<details><summary>Hint 3.5 — CallCounter</summary>

`Cell::get`, `Cell::set`, and `Cell::replace`. One line each.
</details>

<details><summary>Hint 3.6 — Memo</summary>

Check the cache with `self.cache.borrow().get(&n)` and return early on a hit.
That `Ref` guard is a temporary; it is dropped before you reach the
`borrow_mut()` below. Call `(self.f)(n)` (the parentheses are needed to call a
field). Then insert with `borrow_mut()`.
</details>

<details><summary>Hint 3.7 — Report</summary>

`self.rendered.get_or_init(|| { ... })` returns `&String`, which coerces to
`&str`. Bump `renders` inside the closure, so it counts real renders only.
</details>

<details><summary>Hint 3.8 — swap_contents</summary>

`std::ptr::eq(a, b)` compares addresses. `a.try_borrow_mut()` returns
`Result<RefMut<_>, BorrowMutError>`; map the error with
`.map_err(|_| SwapError::Busy)?`. Then `std::mem::swap(&mut *x, &mut *y)`.
Both guards must exist before you change anything, so a failure changes nothing.
</details>

<details><summary>Hint 3.9 — EventBus</summary>

`Rc::downgrade(subscriber)` gives `Weak<S>`. Assign it to a variable of type
`Weak<dyn Subscriber>` in a *separate* `let` so the compiler performs the
unsized coercion (an annotation on the same line makes it infer the wrong `T`).

The re-entrancy test is the hard part. If `publish` still holds a
`borrow_mut()` of the list while it calls `notify`, a subscriber that calls
`subscribe` panics. So split `publish` into two phases: first, under a short
borrow, prune dead entries and collect strong handles into a local `Vec`;
second, with no borrow alive, notify them.
</details>

### `memory`

<details><summary>Hint 3.10 — Noisy</summary>

`new` clones the `Rc` (`Rc::clone(log)`). `drop` pushes
`format!("drop {}", self.name)` through `self.log.borrow_mut()`. Then study
each test and say the order out loud before running it.
</details>

<details><summary>Hint 3.11 — ScopeGuard</summary>

`FnOnce` must be called by value, but `drop` only has `&mut self`. Which
`Option` method gives you the value and leaves `None` behind? For `defuse`,
remember that `self` will still be dropped when the method returns: make sure
`drop` finds nothing to run.
</details>

<details><summary>Hint 3.12 — collapse_spaces</summary>

Split the work in two. First, a cheap scan: does the input need any change at
all? (Think about the three ways it can be "dirty".) If not, borrow. Only
then build a new `String`. Pre-size it so it allocates once.
</details>

<details><summary>Hint 3.13 — Client</summary>

`retry` only edits a number inside the current state: matching on
`&mut self.state` is enough, no moving needed. `flush` must hand back the
whole outbox and leave an empty one: which `mem` function leaves a
`Default` behind? `close` must take the session string out of the state by
value while putting `Closed` in: which `mem` function lets you choose the
replacement?
</details>

<details><summary>Hint 3.14 — predicted_sizes</summary>

Think in terms of: alignment (a tuple's size is a multiple of its largest
alignment), niches (null pointers, invalid `bool` values), and fat pointers
(pointer + length, or pointer + vtable). `String` is pointer + capacity + length.
</details>

<details><summary>Hint 3.15 — describe</summary>

`std::mem::size_of_val(value)` works for `T: ?Sized`. Format with `{value:?}`.
</details>

### `api_design`

<details><summary>Hint 3.16 — Email</summary>

Trim first. `value.split('@')` yields the parts: take the first as the local
part, the second as the domain (missing → `MissingAt`), and check that there
is no third (`MultipleAt`). Store `value.to_lowercase()`. `FromStr::from_str`
can just call `Email::try_from(s)`.
</details>

<details><summary>Hint 3.17 — RequestBuilder</summary>

Each setter: `self.field = value; self`. `header` pushes `(name.into(), value.into())`.
In `build`, return errors in the documented order, then move every field into
`Request` (no clones). `Duration::is_zero()` exists.
</details>

<details><summary>Hint 3.18 — WorkoutBuilder</summary>

You cannot change the type of `self` in place. `athlete` must build and
return a *new* `WorkoutBuilder<HasAthlete>`, moving the exercises across.
Methods in the generic `impl<A> WorkoutBuilder<A>` block exist in both
states. `build` only exists on the `HasAthlete` state, so it can read the
name out of the marker.
</details>

<details><summary>Hint 3.19 — Playlist</summary>

`Playlist` wraps a `Vec<Song>`, and `Vec` already implements every trait you
need. Each method can delegate to the inner `Vec` (or to its iterator) in one
line. The associated `IntoIter` types in the stubs tell you which iterator to
return.
</details>

### `dispatch`

<details><summary>Hint 3.20 — Shape</summary>

`match *self { Shape::Circle { radius } => ... }` copies the `f64` fields out
(the enum is `Copy`). `std::f64::consts::PI`. `f64::sqrt`.
</details>

<details><summary>Hint 3.21 — trait objects</summary>

`shapes.iter().map(|s| s.area()).sum()`. For `largest`, use
`max_by(|a, b| a.area().total_cmp(&b.area()))`; `max_by` returns the last
maximum on ties. Convert `&Box<dyn Area>` to `&dyn Area` with `.as_ref()` or `&**b`.
</details>

<details><summary>Hint 3.22 — forwarding impls</summary>

Inside `impl<T: Area + ?Sized> Area for &T`, `self` has type `&&T`. Deref it
far enough to reach a `T` and call the method there. Be careful: calling
`self.area()` directly would pick the `&T` impl again and recurse forever.
`sum_areas` is a single iterator chain.
</details>

<details><summary>Hint 3.23 — CommandRegistry</summary>

`register` stores `Box::new(handler)`; the `'static` bound on `F` is what
lets it become `Box<dyn Fn(..)>` (which means `+ 'static`). In `run`, use
`split_whitespace()`, take the first word with `next()`, `collect()` the rest
into `Vec<&str>`, look up the handler, and call it with `handler(&args)`.
</details>

### `graphs`

<details><summary>Hint 3.24 — bfs_order</summary>

`VecDeque::from([start])`, a `seen: Vec<bool>`, mark on enqueue.
</details>

<details><summary>Hint 3.25 — dfs_order</summary>

The recursive version visits the *first* neighbour first. A stack pops the
*last* thing pushed. How must you push neighbours to get the same order?
Also decide *when* to mark a node as seen: on push or on pop. Only one choice
reproduces the recursive order on graphs where a node is reachable twice
(see `dfs_matches_recursive_order`).
</details>

<details><summary>Hint 3.26 — shortest_path</summary>

Keep `parent: Vec<Option<usize>>`. When you pop `to`, walk `parent` back to
`from`, push each node, and reverse the `Vec` at the end.
</details>

<details><summary>Hint 3.27 — has_cycle</summary>

A small `enum Color { White, Grey, Black }` inside the function. For an
iterative version, keep a stack of `(node, next_neighbour_index)`. When a node
has no more neighbours, colour it black and pop it. Remember to start a DFS
from every white node, not only node 0.
</details>

<details><summary>Hint 3.28 — topo_sort</summary>

Compute in-degrees. Seed a `BinaryHeap<Reverse<usize>>` with all zero
in-degree nodes. Pop, record, decrement neighbours, push new zeros. Compare
`order.len()` with `node_count()` at the end.
</details>

<details><summary>Hint 3.29 — grid_shortest_path</summary>

Convert rows to `&[u8]` with `as_bytes()`. A helper closure
`at(r, c) -> Option<u8>` using `.get()` handles both edges and ragged rows.
For "minus one" on `usize`, `r.wrapping_sub(1)` produces a huge index that
`get` rejects. Store distances in a `Vec<Vec<usize>>` initialised to `usize::MAX`.
</details>

<details><summary>Hint 3.30 — dijkstra</summary>

See fundamentals section 3. Store distances as `Vec<Option<u64>>`. The two
key comparisons are "is this popped entry stale?" and "is this candidate
better than what I know?". `Option::is_some_and` and `Option::is_none_or`
express both neatly.
</details>

### `heaps_tries`

<details><summary>Hint 3.31 — MinHeap</summary>

Write `sift_up(i)` and `sift_down(i)` first and test them in your head on a
small array. `sift_down` must compare a node with *both* children (when they
exist) and swap with the smaller one. For `pop`, think about which element is
cheap to remove from a `Vec`. For `from_vec`, the leaves are already valid
heaps: start from the last non-leaf.
</details>

<details><summary>Hint 3.32 — merge_k_sorted</summary>

Heap items: `Reverse((value, list_index, position))`. Seed with the first
element of each non-empty list.
</details>

<details><summary>Hint 3.33 — top_k_frequent</summary>

Count first. Then keep at most `k` candidates in a `BinaryHeap`, and pop
whenever it grows past `k`. The trick is the key: you want the heap's *top*
to be the candidate you would drop first (lowest count; on a tie, the word
that sorts last). `BinaryHeap` is a max-heap, so pick a tuple key, with
`Reverse` where needed, whose maximum is that candidate. Sort the survivors
at the end.
</details>

<details><summary>Hint 3.34 — RunningMedian</summary>

Push into `lower` if the value is `<=` the top of `lower` (or `lower` is
empty), else into `upper`. Then rebalance: keep `lower.len()` equal to
`upper.len()` or one more. The median is `lower`'s top, or the mean of both
tops. Convert with `f64::from(i32)` to avoid overflow when adding.
</details>

<details><summary>Hint 3.35 — Trie</summary>

Walk down with a `&mut TrieNode` that you *reassign* at each character
(fundamentals section 4 shows the pattern; the `entry` API creates missing
children). `insert` must report whether the word is new: check the terminal
flag before you set it. Write one private `find(&self, prefix) -> Option<&TrieNode>`
helper; `contains` and `starts_with` both build on it. Watch the empty-trie
case in `starts_with("")`.
</details>

<details><summary>Hint 3.36 — words_with_prefix</summary>

`find` the prefix node, then run a recursive DFS that carries a `String`
buffer: push a char before descending, pop it after. `BTreeMap` iterates
in key order, so the output is already sorted.
</details>

### `arena`

<details><summary>Hint 3.37 — Arena</summary>

An `Id` is just the position in the `Vec`. Every method is one or two lines
that delegate to `Vec`. For `iter`, replace the whole `from_fn(...)`
placeholder: the slice iterator plus `enumerate` and `map` gives you
`(Id, &T)` pairs.
</details>

<details><summary>Hint 3.38 — Tree</summary>

A private `push(value, parent) -> NodeId` helper keeps `add_root` and
`add_child` short. `add_child` also pushes the new id onto the parent's
`children`. `preorder` with a stack: pop a node, record it, push its children
in reverse.
</details>

<details><summary>Hint 3.39 — GenArena</summary>

Draw the slots on paper first. `remove` must check *both* that the slot is
occupied and that its generation matches the handle; then it swaps in a
`Free` slot (which `mem` function returns the old slot by value?) and links
that slot into the free list. `insert` has two cases: the free list is empty
(push a new slot), or it is not (pop the head of the free list and reuse that
slot, keeping its already-bumped generation).
</details>

## Key points

- Every exercise maps to a lesson or a fundamentals section; read it first.
- Tests are the specification. A green test suite with clean clippy output is "done".
- Prefer the simplest tool that passes: plain ownership before `Rc`, `Cell` before `RefCell`, indices before pointers.
