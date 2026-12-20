//! # Drill 5: shortest paths with Dijkstra
//!
//! `cargo test -p ch09-drills --test d05_dijkstra`
//!
//! The graph is an **adjacency list** of plain indices: `graph[n]` lists
//! `(neighbour, cost)` pairs for node `n`. The milestone uses this exact
//! algorithm on Drift's lanes.
//!
//! Dijkstra, in brief:
//!
//! 1. `best[n]` = cheapest known cost to reach `n` (start: 0 for `from`,
//!    infinity for the rest). `previous[n]` = the node we came from.
//! 2. A priority queue of `(cost, node)`, cheapest first. Rust's
//!    `BinaryHeap` is a *max*-heap, so push `Reverse((cost, node))`.
//! 3. Pop the cheapest. If its cost is worse than `best[node]`, it's an
//!    outdated entry: skip it. Otherwise relax each edge: if going through
//!    `node` is cheaper than `best[neighbour]`, record it and push.
//! 4. Stop when `to` is popped. Walk `previous` back from `to` to get the path.
//!
//! The usual Java version uses `PriorityQueue` with a comparator. Here the
//! tuple's `Ord` does that work: cost first, node index second, which also
//! makes ties deterministic.

/// `(neighbour, cost)` lists, one per node.
pub type Graph = Vec<Vec<(usize, u32)>>;

/// Build an undirected graph from `(a, b, cost)` edges. Given.
pub fn undirected(nodes: usize, edges: &[(usize, usize, u32)]) -> Graph {
    let mut graph = vec![Vec::new(); nodes];
    for &(a, b, cost) in edges {
        graph[a].push((b, cost));
        graph[b].push((a, cost));
    }
    graph
}

/// The cheapest path from `from` to `to`: `(total cost, nodes including
/// both ends)`. `None` if unreachable or either index is out of range.
/// `from == to` is the path `[from]` with cost 0.
pub fn shortest_path(graph: &Graph, from: usize, to: usize) -> Option<(u32, Vec<usize>)> {
    todo!()
}

/// The cost from `from` to every node: `None` where unreachable. The same
/// algorithm, without stopping early.
pub fn all_costs(graph: &Graph, from: usize) -> Vec<Option<u32>> {
    todo!()
}
