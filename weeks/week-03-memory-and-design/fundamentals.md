# Week 3 Fundamentals — Graphs, heaps, tries, and arenas

**What you will learn**

- How to represent graphs in Rust, and how to run BFS and DFS without recursion limits.
- How to detect cycles and produce a topological order (Kahn's algorithm and DFS).
- How binary heaps work, how to use `BinaryHeap` as a min-heap, and how Dijkstra uses one.
- How tries store strings by prefix, and when they beat a `HashMap`.
- Why Rust programs model graphs with arenas and indices instead of pointers, including generational indices.

Exercises: `graphs` (3.24–3.30), `heaps_tries` (3.31–3.36), `arena` (3.37–3.39).

## 1. Graphs, BFS, and DFS

A **graph** is a set of nodes (vertices) and edges. Edges may be directed
(`a -> b`) or undirected, weighted or not. Many interview problems are graphs
in disguise: dependencies, grids, word ladders, social networks, state machines.

### Representations

| Representation | Memory | "Is there an edge u→v?" | "Neighbours of u" | Use when |
|---|---|---|---|---|
| Adjacency list `Vec<Vec<usize>>` | O(V + E) | O(deg u) | O(deg u) | Almost always |
| Adjacency matrix `Vec<Vec<bool>>` | O(V²) | O(1) | O(V) | Dense graphs, small V |
| Edge list `Vec<(usize, usize)>` | O(E) | O(E) | O(E) | Input format; Kruskal |
| `HashMap<K, Vec<K>>` | O(V + E) | O(deg u) | O(deg u) | Node keys are not 0..n |

In Rust, number your nodes `0..n` and use `Vec<Vec<usize>>`. It is compact,
cache-friendly, and has no ownership puzzles: a node "points to" another by
holding its index. If your input uses names, map each name to an index once
with a `HashMap<String, usize>`.

> **Coming from Java/Kotlin:** a textbook `class Node { List<Node> edges; }`
> translates badly to Rust. Nodes would need shared, mutable, possibly cyclic
> ownership: `Rc<RefCell<Node>>` with `Weak` back-edges. Indices avoid all of
> that. Section 5 explains why.

### Breadth-first search

BFS explores in rings: all nodes at distance 1, then 2, and so on. It uses a
FIFO queue (`VecDeque`). In an unweighted graph, BFS finds **shortest paths**
(fewest edges).

```rust
use std::collections::VecDeque;

/// Distance (in edges) from `start` to every node; None = unreachable.
fn bfs_distances(adj: &[Vec<usize>], start: usize) -> Vec<Option<usize>> {
    let mut dist = vec![None; adj.len()];
    let mut queue = VecDeque::new();
    dist[start] = Some(0);
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        let d = dist[u].expect("queued nodes have a distance");
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(d + 1); // mark when *enqueued*, not when popped
                queue.push_back(v);
            }
        }
    }
    dist
}

fn main() {
    // 0 -> 1 -> 3, 0 -> 2 -> 3, 4 is isolated
    let adj = vec![vec![1, 2], vec![3], vec![3], vec![], vec![]];
    println!("{:?}", bfs_distances(&adj, 0)); // [Some(0), Some(1), Some(1), Some(2), None]
}
```

**Complexity:** O(V + E) time, O(V) extra space.

> **Pitfall:** marking a node visited when you *pop* it (instead of when you
> *push* it) lets the same node enter the queue many times. The result is
> still correct, but the queue can grow to O(E) and the run slows down.

To recover the path, store each node's parent when you first reach it, then
walk back from the target (exercise 3.26). A grid is a graph with implicit
edges: each cell connects to its four neighbours (exercise 3.29).

### Depth-first search

DFS goes as deep as possible before backtracking. The recursive version is
short:

```rust
fn dfs(adj: &[Vec<usize>], u: usize, seen: &mut [bool], order: &mut Vec<usize>) {
    seen[u] = true;
    order.push(u);
    for &v in &adj[u] {
        if !seen[v] {
            dfs(adj, v, seen, order);
        }
    }
}

fn main() {
    let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    dfs(&adj, 0, &mut seen, &mut order);
    println!("{order:?}"); // [0, 1, 3, 2]
}
```

> **Pitfall:** recursion depth equals path length. A path of 1,000,000 nodes
> overflows an 8 MiB stack. Rust does not guarantee tail-call optimisation.
> For untrusted or large input, use an explicit `Vec` as the stack
> (exercise 3.25 asks for exactly the recursive order, iteratively).

DFS is the building block for cycle detection, topological sort, connected
components, and strongly connected components.

## 2. Cycles and topological sort

A **topological order** of a directed graph lists every node so that each
edge `a -> b` has `a` before `b`. It exists if and only if the graph is a
**DAG** (directed acyclic graph). Build systems, course schedules, and
migration runners all need one. If a Liftlog plan let you say "do A before
B", ordering its exercises would be a topological sort (see `challenges.md`).

### Kahn's algorithm (BFS-style)

1. Count each node's **in-degree** (incoming edges).
2. Put every node with in-degree 0 in a "ready" set.
3. Repeatedly remove a ready node, append it to the output, and decrement its
   neighbours' in-degrees. A neighbour that reaches 0 becomes ready.
4. If the output has fewer than V nodes, the rest are on a cycle.

```rust
use std::collections::VecDeque;

fn topo_order(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let mut indegree = vec![0; adj.len()];
    for edges in adj {
        for &v in edges {
            indegree[v] += 1;
        }
    }
    let mut ready: VecDeque<usize> = (0..adj.len()).filter(|&u| indegree[u] == 0).collect();
    let mut order = Vec::with_capacity(adj.len());
    while let Some(u) = ready.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                ready.push_back(v);
            }
        }
    }
    (order.len() == adj.len()).then_some(order)
}

fn main() {
    // warm-up(0) -> squat(1) -> deadlift(2); warm-up -> stretch(3)
    let adj = vec![vec![1, 3], vec![2], vec![], vec![]];
    println!("{:?}", topo_order(&adj)); // Some([0, 1, 3, 2])
    let cyclic = vec![vec![1], vec![0]];
    println!("{:?}", topo_order(&cyclic)); // None
}
```

**Complexity:** O(V + E). Many valid orders may exist. If you need one
specific order (for tests, or "smallest first"), replace the queue with a
min-heap: O((V + E) log V). Exercise 3.28 does this.

### DFS-based: three colours

DFS gives a second method, and the standard cycle check:

- **White**: not visited. **Grey**: on the current DFS path. **Black**: finished.
- An edge to a **grey** node is a back edge: a cycle.
- Appending each node when it turns black gives a *reverse* topological order.

An edge to a black node is not a cycle: that node was fully explored through
another path (a "cross edge"). Mixing up "visited" and "on the path" is the
classic bug. Exercise 3.27 has a test for it.

For undirected graphs, cycle detection is simpler: an edge to any visited
node other than your parent is a cycle. Union-find also works.

## 3. Binary heaps and priority queues

A **priority queue** gives you the highest-priority item first. The usual
implementation is a **binary heap**: a complete binary tree stored in an
array, where every parent is ≥ its children (max-heap).

For index `i`: parent `(i - 1) / 2`, children `2i + 1` and `2i + 2`. No
pointers, no allocation per node, good cache behaviour.

| Operation | Cost | How |
|---|---|---|
| `peek` | O(1) | Read index 0 |
| `push` | O(log n) | Append, then **sift up** while larger than parent |
| `pop` | O(log n) | Swap root with last, remove last, **sift down** |
| Build from n items | **O(n)** | Sift down every non-leaf, last to first |

The O(n) build surprises people. Most nodes are near the bottom and move only
a little. The sum of heights is O(n). Exercise 3.31 has you write all four.

### `std::collections::BinaryHeap`

`BinaryHeap<T: Ord>` is a **max-heap**. For a min-heap, wrap items in
`std::cmp::Reverse`, which flips the ordering.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut max = BinaryHeap::from(vec![3, 1, 4, 1, 5]);
    assert_eq!(max.pop(), Some(5));

    let mut min = BinaryHeap::new();
    for x in [3, 1, 4, 1, 5] {
        min.push(Reverse(x));
    }
    assert_eq!(min.pop(), Some(Reverse(1)));

    // Tuples compare left to right: (priority, tie-breaker, payload).
    let mut tasks = BinaryHeap::new();
    tasks.push((Reverse(2), "rebuild projection"));
    tasks.push((Reverse(1), "append event"));
    println!("{:?}", tasks.pop()); // Some((Reverse(1), "append event"))
}
```

For a custom priority, implement `Ord` (and `PartialOrd`, `Eq`, `PartialEq`)
on a small key type. Keep `Ord` consistent with `Eq`.

> **Pitfall:** `f64` is not `Ord` (because of NaN), so `BinaryHeap<f64>` does
> not compile. Use integer units (grams, milliseconds), or a wrapper whose
> `Ord` uses `f64::total_cmp`.

### Classic heap patterns

- **Top-k**: keep a heap of size k whose top is the *worst* of the current
  best k. Each new item costs O(log k). Total O(n log k) instead of O(n log n)
  (exercise 3.33).
- **Merge k sorted lists**: one cursor per list in a min-heap, O(N log k)
  (exercise 3.32).
- **Running median**: a max-heap for the lower half and a min-heap for the
  upper half (exercise 3.34).
- **Scheduling**: next timer, next retry, next job by deadline.

### Dijkstra's algorithm

Shortest paths with non-negative edge weights. It is BFS where the queue is
a min-heap ordered by distance.

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// adj[u] = list of (v, weight). Returns the shortest distance to each node.
fn dijkstra(adj: &[Vec<(usize, u64)>], start: usize) -> Vec<u64> {
    let mut dist = vec![u64::MAX; adj.len()];
    let mut heap = BinaryHeap::new();
    dist[start] = 0;
    heap.push(Reverse((0, start)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue; // stale entry: we already found a shorter way to u
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

fn main() {
    let adj = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2), (3, 5)], vec![]];
    println!("{:?}", dijkstra(&adj, 0)); // [0, 3, 1, 4]
}
```

`BinaryHeap` has no "decrease key", so you push a new entry and skip stale
ones when they surface ("lazy deletion"). **Complexity:** O((V + E) log V).
With negative weights Dijkstra is wrong; use Bellman–Ford.

## 4. Tries

A **trie** (prefix tree) stores strings by their characters. Each edge is
one character; each node marks whether a word ends there. Words that share a
prefix share a path.

| Operation | Trie | `HashSet<String>` |
|---|---|---|
| insert / contains | O(L) | O(L) to hash, expected O(1) lookup |
| "any word starts with p?" | **O(\|p\|)** | O(n · \|p\|) scan |
| all words with prefix p, sorted | **O(\|p\| + output)** | O(n log n) scan + sort |

L is the word length. Use a trie for autocomplete, prefix search, and
dictionary problems (word search, longest common prefix). Use a hash set for
plain membership.

```rust
use std::collections::BTreeMap;

#[derive(Default)]
struct Trie {
    children: BTreeMap<char, Trie>,
    is_word: bool,
}

impl Trie {
    fn insert(&mut self, word: &str) {
        let mut node = self;
        for ch in word.chars() {
            node = node.children.entry(ch).or_default();
        }
        node.is_word = true;
    }

    fn has_prefix(&self, prefix: &str) -> bool {
        let mut node = self;
        for ch in prefix.chars() {
            match node.children.get(&ch) {
                Some(next) => node = next,
                None => return false,
            }
        }
        true
    }
}

fn main() {
    let mut t = Trie::default();
    for name in ["squat", "squat jump", "split squat"] {
        t.insert(name);
    }
    println!("{} {}", t.has_prefix("squ"), t.has_prefix("bench")); // true false
}
```

Rust notes:

- `Trie` contains `Trie` without `Box`, because `BTreeMap` stores values on
  the heap already. A struct with a direct `Option<Trie>` field would need
  `Box` (lesson 2).
- `let mut node = self;` then `node = node.children.entry(..).or_default();`
  walks down with a `&mut` that is *moved* forward each step. The borrow
  checker accepts it because the old reference is not used again.
- Child map choices: `BTreeMap<char, _>` (sorted, compact), `HashMap<char, _>`
  (fast, unordered), or `[Option<Box<Node>>; 26]` (fastest for lowercase ASCII,
  but 208 bytes per node). Choose by alphabet size and whether you need order.

## 5. Arenas: the Rust answer to cyclic graphs

### The problem

In a GC language, a doubly linked list or a graph with back-edges is easy:
every node holds references to others, and the collector frees cycles.

In Rust, a reference `&T` must not outlive its target and cannot alias a
`&mut`. A graph with cycles has no single owner and needs mutation through
shared links. The pointer-based translation is:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    next: Vec<Rc<RefCell<Node>>>, // owning edges
    prev: Vec<Weak<RefCell<Node>>>, // back edges must be Weak, or the cycle leaks
}

fn main() {
    let a = Rc::new(RefCell::new(Node { name: "a".into(), next: vec![], prev: vec![] }));
    let b = Rc::new(RefCell::new(Node { name: "b".into(), next: vec![], prev: vec![] }));
    a.borrow_mut().next.push(Rc::clone(&b));
    b.borrow_mut().prev.push(Rc::downgrade(&a));
    let back = b.borrow().prev[0].upgrade().map(|n| n.borrow().name.clone());
    println!("{back:?}");
}
```

It works, but every access pays for a borrow check and a counter, every node
is a separate allocation, "which edge is `Weak`?" is a design question per
edge, and a mistake is a run-time panic or a leak.

### The solution: store nodes in a `Vec`, link them by index

An **arena** owns every node in one collection. Links are plain indices.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct NodeId(usize);

struct Node {
    name: String,
    next: Vec<NodeId>,
    prev: Vec<NodeId>, // a back edge is just another index: no Weak, no leak
}

#[derive(Default)]
struct Graph {
    nodes: Vec<Node>,
}

impl Graph {
    fn add(&mut self, name: &str) -> NodeId {
        self.nodes.push(Node { name: name.into(), next: vec![], prev: vec![] });
        NodeId(self.nodes.len() - 1)
    }
    fn link(&mut self, from: NodeId, to: NodeId) {
        self.nodes[from.0].next.push(to);
        self.nodes[to.0].prev.push(from);
    }
    fn name(&self, id: NodeId) -> &str {
        &self.nodes[id.0].name
    }
}

fn main() {
    let mut g = Graph::default();
    let a = g.add("a");
    let b = g.add("b");
    g.link(a, b);
    g.link(b, a); // a cycle: perfectly fine
    let back = g.nodes[b.0].prev[0];
    println!("{}", g.name(back));
}
```

Why this is the idiomatic answer:

- **Ownership is simple.** The `Graph` owns all nodes. Dropping it frees
  everything. Cycles cannot leak.
- **Borrowing is simple.** `&Graph` reads anything; `&mut Graph` changes
  anything. No `RefCell`, no run-time panics.
- **Fast.** One allocation (amortised), contiguous memory, 8-byte links.
  Indices can be `u32` to halve the size.
- **Serialisable.** Indices are data. You can `serde` the whole graph.

The costs:

- An index is not tied to its arena. Using a `NodeId` from graph A on graph B
  is a logic bug the compiler does not catch. The newtype (`NodeId`, not raw
  `usize`) at least stops mixing node ids with other numbers.
- **Removal is hard.** If you delete node 3 and later reuse slot 3, an old
  `NodeId(3)` silently points to the new node. This is the **ABA problem**.

### Generational indices

Fix ABA by storing a **generation** counter per slot. A handle holds
`(index, generation)`. Removing a value bumps the slot's generation. A lookup
with an old handle sees a mismatch and returns `None`.

```text
slot 3: Occupied { gen: 0, value: "squat" }     handle A = (3, 0)  -> "squat"
remove(A)
slot 3: Free     { gen: 1 }                     handle A = (3, 0)  -> None
insert("bench")
slot 3: Occupied { gen: 1, value: "bench" }     handle B = (3, 1)  -> "bench"
                                                handle A = (3, 0)  -> None (stale)
```

Freed slots form a **free list** threaded through the `Free` entries, so
insert and remove are O(1). This design powers entity-component systems in
game engines and crates such as `slotmap` and `generational-arena` (not on
this course's approved list; write your own in exercise 3.39).

### When to use what

| Shape | Use |
|---|---|
| Tree, children owned by parent, no back links | `Box` / `Vec<Node>` fields |
| Tree with parent links, few nodes, rarely changes | `Rc` + `Weak` (exercise 3.4) |
| Graph, DAG, or tree with back links | **Arena + indices** (exercises 3.37–3.38) |
| Graph with frequent removals | **Generational arena** (exercise 3.39) |
| Nodes borrowed for one phase, freed together | Typed arena handing out `&'arena T` (see challenges) |

> **Idiom:** when you are about to write `Rc<RefCell<Node>>` for a graph,
> stop and write `Vec<Node>` plus `NodeId(u32)` instead. Most of the time it
> is less code.

## Interview checklist

- State the representation and its complexity before coding.
- BFS for unweighted shortest paths; Dijkstra for non-negative weights.
- Mark BFS nodes when you enqueue them.
- Use an explicit stack when depth may be large.
- Topological sort: Kahn (in-degrees) or DFS post-order; both detect cycles.
- Min-heap in Rust: `BinaryHeap<Reverse<T>>`.
- Top-k: heap of size k, O(n log k).
- Explain why you chose indices over `Rc<RefCell<T>>`.

## Key points

- Number nodes `0..n` and use adjacency lists. Map names to indices once.
- BFS (queue) finds unweighted shortest paths; DFS (stack) underlies cycle detection and topological sort.
- `BinaryHeap` is a max-heap; `Reverse` makes a min-heap; heapify is O(n).
- Tries answer prefix queries in O(prefix length) and list matches in sorted order.
- Arenas own all nodes; links are indices. Generational indices make removal safe.
