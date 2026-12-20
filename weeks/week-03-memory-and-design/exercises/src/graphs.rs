//! Graphs: BFS, DFS, shortest paths, cycle detection, topological sort, Dijkstra.
//!
//! Lesson: `fundamentals.md` (sections 1 and 2).
#![allow(dead_code, unused_variables, unused_mut)]

/// A directed graph over nodes `0..n`, stored as adjacency lists (given).
///
/// Neighbours are kept in insertion order. Every exercise that says
/// "in order" means this order.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    adj: Vec<Vec<usize>>,
}

impl Graph {
    /// A graph with `n` nodes and no edges.
    pub fn new(n: usize) -> Self {
        Graph {
            adj: vec![Vec::new(); n],
        }
    }

    /// Builds a directed graph from an edge list.
    pub fn from_edges(n: usize, edges: &[(usize, usize)]) -> Self {
        let mut g = Graph::new(n);
        for &(a, b) in edges {
            g.add_edge(a, b);
        }
        g
    }

    /// Builds an undirected graph: each pair becomes two directed edges.
    pub fn undirected(n: usize, edges: &[(usize, usize)]) -> Self {
        let mut g = Graph::new(n);
        for &(a, b) in edges {
            g.add_edge(a, b);
            g.add_edge(b, a);
        }
        g
    }

    /// Adds a directed edge `from -> to`.
    pub fn add_edge(&mut self, from: usize, to: usize) {
        self.adj[from].push(to);
    }

    pub fn node_count(&self) -> usize {
        self.adj.len()
    }

    pub fn neighbors(&self, node: usize) -> &[usize] {
        &self.adj[node]
    }
}

/// The graph has a cycle, so no topological order exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CycleError;

/// Exercise 3.24 — Breadth-first order from `start`.
///
/// Visit neighbours in order. Each reachable node appears once.
///
/// ```text
/// 0 -> 1, 0 -> 2, 1 -> 3, 2 -> 3     bfs_order(g, 0) == [0, 1, 2, 3]
/// ```
///
/// Target: O(V + E).
///
/// Difficulty: ★☆☆
pub fn bfs_order(g: &Graph, start: usize) -> Vec<usize> {
    todo!()
}

/// Exercise 3.25 — Depth-first preorder from `start`, **without recursion**.
///
/// The result must equal what this recursive version returns:
///
/// ```text
/// fn visit(u) { mark u; push u; for v in neighbours(u) in order { if !marked(v) { visit(v) } } }
/// ```
///
/// Use an explicit `Vec` as a stack. Recursion depth is limited by the thread
/// stack (often 2–8 MiB); an explicit stack lives on the heap.
///
/// Hint: push neighbours in *reverse* order and mark a node when you pop it.
///
/// Target: O(V + E).
///
/// Difficulty: ★★☆
pub fn dfs_order(g: &Graph, start: usize) -> Vec<usize> {
    todo!()
}

/// Exercise 3.26 — A shortest path (fewest edges) from `from` to `to`.
///
/// Return the nodes on the path, both ends included, or `None` if `to` is
/// unreachable. `from == to` gives `Some(vec![from])`. When several shortest
/// paths exist, return the one BFS finds first (visiting neighbours in order).
///
/// Hint: record each node's BFS parent, then walk back from `to`.
///
/// Target: O(V + E).
///
/// Difficulty: ★★☆
pub fn shortest_path(g: &Graph, from: usize, to: usize) -> Option<Vec<usize>> {
    todo!()
}

/// Exercise 3.27 — Does the directed graph contain a cycle?
///
/// A self-loop (`u -> u`) is a cycle. The graph may be disconnected.
///
/// Hint: three colours. White = unvisited, grey = on the current DFS path,
/// black = finished. An edge to a grey node closes a cycle.
///
/// Target: O(V + E).
///
/// Difficulty: ★★☆
pub fn has_cycle(g: &Graph) -> bool {
    todo!()
}

/// Exercise 3.28 — Topological order (Kahn's algorithm).
///
/// Every edge `a -> b` puts `a` before `b`. When several nodes are ready at
/// once, take the **smallest index** first, so the answer is unique. Return
/// `Err(CycleError)` if the graph has a cycle.
///
/// ```text
/// 4 nodes, edges 3->0, 3->1, 1->0, 2->1     topo_sort == Ok([2, 3, 1, 0])
/// ```
///
/// Hint: a `BinaryHeap<Reverse<usize>>` is a min-heap of ready nodes.
///
/// Target: O((V + E) log V).
///
/// Difficulty: ★★☆
pub fn topo_sort(g: &Graph) -> Result<Vec<usize>, CycleError> {
    todo!()
}

/// Exercise 3.29 — Fewest steps from `'S'` to `'E'` on a grid.
///
/// Cells: `'S'` start, `'E'` end, `'.'` open, `'#'` wall. Move up, down,
/// left, or right. Return `None` if `'E'` is unreachable or either marker is
/// missing. Rows may have different lengths; treat missing cells as walls.
///
/// ```text
/// S.#
/// .##      ->  Some(4): down, down, right, right
/// ..E
/// ```
///
/// The grid *is* the graph: nodes are cells, edges are implicit.
///
/// Target: O(rows * cols).
///
/// Difficulty: ★★☆
pub fn grid_shortest_path(grid: &[&str]) -> Option<usize> {
    todo!()
}

/// Exercise 3.30 — Dijkstra's shortest distances from `start`.
///
/// `adj[u]` lists `(v, weight)` for each edge `u -> v`. Weights are
/// non-negative. Return one entry per node: `Some(distance)` or `None` if
/// unreachable.
///
/// Hint: `BinaryHeap<Reverse<(u64, usize)>>`. Skip a popped entry when its
/// distance is larger than the best one you already know ("lazy deletion").
///
/// Target: O((V + E) log V).
///
/// Difficulty: ★★★
pub fn dijkstra(adj: &[Vec<(usize, u64)>], start: usize) -> Vec<Option<u64>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diamond() -> Graph {
        Graph::from_edges(4, &[(0, 1), (0, 2), (1, 3), (2, 3)])
    }

    // --- 3.24 BFS ---

    #[test]
    fn bfs_diamond() {
        assert_eq!(bfs_order(&diamond(), 0), vec![0, 1, 2, 3]);
    }

    #[test]
    fn bfs_only_reachable_nodes() {
        let g = Graph::from_edges(5, &[(1, 2), (2, 0), (3, 4)]);
        assert_eq!(bfs_order(&g, 1), vec![1, 2, 0]);
        assert_eq!(bfs_order(&g, 4), vec![4]);
    }

    #[test]
    fn bfs_level_by_level() {
        let g = Graph::undirected(6, &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 5)]);
        assert_eq!(bfs_order(&g, 0), vec![0, 1, 2, 3, 4, 5]);
    }

    // --- 3.25 DFS ---

    #[test]
    fn dfs_diamond() {
        assert_eq!(dfs_order(&diamond(), 0), vec![0, 1, 3, 2]);
    }

    #[test]
    fn dfs_matches_recursive_order() {
        // 0 -> 1, 0 -> 2, 1 -> 2, 2 -> 3, 1 -> 4
        let g = Graph::from_edges(5, &[(0, 1), (0, 2), (1, 2), (2, 3), (1, 4)]);
        assert_eq!(dfs_order(&g, 0), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn dfs_handles_cycles_and_deep_chains() {
        let g = Graph::from_edges(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(dfs_order(&g, 1), vec![1, 2, 0]);
        let n = 200_000;
        let chain: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
        let long = Graph::from_edges(n, &chain);
        assert_eq!(dfs_order(&long, 0).len(), n);
    }

    // --- 3.26 shortest_path ---

    #[test]
    fn shortest_path_found() {
        let g = Graph::from_edges(5, &[(0, 1), (1, 2), (2, 4), (0, 3), (3, 4)]);
        assert_eq!(shortest_path(&g, 0, 4), Some(vec![0, 3, 4]));
    }

    #[test]
    fn shortest_path_trivial_and_missing() {
        let g = diamond();
        assert_eq!(shortest_path(&g, 2, 2), Some(vec![2]));
        assert_eq!(shortest_path(&g, 3, 0), None);
    }

    #[test]
    fn shortest_path_prefers_first_discovered() {
        assert_eq!(shortest_path(&diamond(), 0, 3), Some(vec![0, 1, 3]));
    }

    // --- 3.27 has_cycle ---

    #[test]
    fn dag_has_no_cycle() {
        assert!(!has_cycle(&diamond()));
        assert!(!has_cycle(&Graph::new(3)));
    }

    #[test]
    fn detects_cycles() {
        assert!(has_cycle(&Graph::from_edges(3, &[(0, 1), (1, 2), (2, 0)])));
        assert!(has_cycle(&Graph::from_edges(1, &[(0, 0)])));
    }

    #[test]
    fn detects_cycle_in_second_component() {
        let g = Graph::from_edges(5, &[(0, 1), (2, 3), (3, 4), (4, 3)]);
        assert!(has_cycle(&g));
    }

    #[test]
    fn cross_edge_is_not_a_cycle() {
        // 0 -> 1 -> 2 and 0 -> 2: node 2 is finished (black) when reached again.
        assert!(!has_cycle(&Graph::from_edges(3, &[(0, 1), (1, 2), (0, 2)])));
    }

    // --- 3.28 topo_sort ---

    #[test]
    fn topo_sort_example() {
        let g = Graph::from_edges(4, &[(3, 0), (3, 1), (1, 0), (2, 1)]);
        assert_eq!(topo_sort(&g), Ok(vec![2, 3, 1, 0]));
    }

    #[test]
    fn topo_sort_breaks_ties_by_index() {
        let g = Graph::from_edges(5, &[(0, 2), (1, 2), (2, 3)]);
        assert_eq!(topo_sort(&g), Ok(vec![0, 1, 2, 3, 4]));
    }

    #[test]
    fn topo_sort_rejects_cycles() {
        let g = Graph::from_edges(3, &[(0, 1), (1, 2), (2, 1)]);
        assert_eq!(topo_sort(&g), Err(CycleError));
    }

    #[test]
    fn topo_sort_empty_graph() {
        assert_eq!(topo_sort(&Graph::new(0)), Ok(vec![]));
    }

    // --- 3.29 grid ---

    #[test]
    fn grid_open_path() {
        assert_eq!(grid_shortest_path(&["S..", "...", "..E"]), Some(4));
    }

    #[test]
    fn grid_walls_force_detour() {
        let grid = ["S.#", ".##", "..E"];
        assert_eq!(grid_shortest_path(&grid), Some(4));
        let maze = ["S#...", ".#.#.", "...#E"];
        assert_eq!(grid_shortest_path(&maze), Some(10));
    }

    #[test]
    fn grid_unreachable_or_missing() {
        assert_eq!(grid_shortest_path(&["S#E"]), None);
        assert_eq!(grid_shortest_path(&["S.."]), None);
        assert_eq!(grid_shortest_path(&[]), None);
    }

    #[test]
    fn grid_ragged_rows() {
        assert_eq!(grid_shortest_path(&["S....", ".", "E"]), Some(2));
    }

    // --- 3.30 dijkstra ---

    #[test]
    fn dijkstra_prefers_cheaper_longer_path() {
        // 0 -> 1 (10), 0 -> 2 (1), 2 -> 1 (2), 1 -> 3 (1)
        let adj = vec![vec![(1, 10), (2, 1)], vec![(3, 1)], vec![(1, 2)], vec![]];
        assert_eq!(dijkstra(&adj, 0), vec![Some(0), Some(3), Some(1), Some(4)]);
    }

    #[test]
    fn dijkstra_unreachable_is_none() {
        let adj = vec![vec![(1, 5)], vec![], vec![(0, 1)]];
        assert_eq!(dijkstra(&adj, 0), vec![Some(0), Some(5), None]);
    }

    #[test]
    fn dijkstra_zero_weights_and_cycles() {
        let adj = vec![vec![(1, 0)], vec![(2, 0), (0, 0)], vec![(0, 7)]];
        assert_eq!(dijkstra(&adj, 0), vec![Some(0), Some(0), Some(0)]);
    }
}
