use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub type Graph = Vec<Vec<(usize, u32)>>;

pub fn undirected(nodes: usize, edges: &[(usize, usize, u32)]) -> Graph {
    let mut graph = vec![Vec::new(); nodes];
    for &(a, b, cost) in edges {
        graph[a].push((b, cost));
        graph[b].push((a, cost));
    }
    graph
}

/// The shared core: costs and back-pointers from `from`, stopping early
/// once `stop_at` is settled (if given).
fn dijkstra(
    graph: &Graph,
    from: usize,
    stop_at: Option<usize>,
) -> (Vec<Option<u32>>, Vec<Option<usize>>) {
    let mut best: Vec<Option<u32>> = vec![None; graph.len()];
    let mut previous: Vec<Option<usize>> = vec![None; graph.len()];
    let mut queue = BinaryHeap::new();
    best[from] = Some(0);
    queue.push(Reverse((0u32, from)));

    while let Some(Reverse((cost, node))) = queue.pop() {
        // A cheaper route to `node` was found after this entry was pushed.
        if best[node].is_some_and(|b| cost > b) {
            continue;
        }
        if Some(node) == stop_at {
            break;
        }
        for &(next, step) in &graph[node] {
            let through = cost.saturating_add(step);
            if best[next].is_none_or(|b| through < b) {
                best[next] = Some(through);
                previous[next] = Some(node);
                queue.push(Reverse((through, next)));
            }
        }
    }
    (best, previous)
}

pub fn shortest_path(graph: &Graph, from: usize, to: usize) -> Option<(u32, Vec<usize>)> {
    if from >= graph.len() || to >= graph.len() {
        return None;
    }
    let (best, previous) = dijkstra(graph, from, Some(to));
    let cost = best[to]?;
    // Walk back from `to`, then reverse. `successors` follows the chain
    // until `previous` is None, which happens at `from`.
    let mut path: Vec<usize> = std::iter::successors(Some(to), |&n| previous[n]).collect();
    path.reverse();
    Some((cost, path))
}

pub fn all_costs(graph: &Graph, from: usize) -> Vec<Option<u32>> {
    if from >= graph.len() {
        return vec![None; graph.len()];
    }
    dijkstra(graph, from, None).0
}
