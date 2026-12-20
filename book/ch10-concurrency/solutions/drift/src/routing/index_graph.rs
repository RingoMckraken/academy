use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::{Route, lane_length};
use crate::domain::{SystemId, World};

/// The lane graph as plain data: system `i` is `ids[i]`, and `edges[i]`
/// lists `(neighbour index, length)`.
///
/// Why this one is kept:
///
/// - **It's `Send + Sync`.** `World` must be (Chapter 8), and `Rc` and
///   `RefCell` are neither. An `RcGraph` can't even be stored in `World`.
/// - **Dijkstra wants indices anyway**: `best` and `previous` are `Vec`s
///   indexed by node, not hash maps keyed by id.
/// - **No runtime borrow checks, no weak pointers to upgrade.** Building it
///   is a loop; reading it is slicing.
/// - **It's cheap to rebuild.** `World` caches it and throws it away when
///   systems or lanes change.
#[derive(Debug, Clone, Default)]
pub struct IndexGraph {
    ids: Vec<SystemId>,
    index_of: HashMap<SystemId, usize>,
    edges: Vec<Vec<(usize, u32)>>,
}

impl IndexGraph {
    pub fn from_world(world: &World) -> IndexGraph {
        let ids: Vec<SystemId> = world.systems().map(|s| s.id).collect();
        let index_of: HashMap<SystemId, usize> =
            ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        let mut edges = vec![Vec::new(); ids.len()];
        for (a, b) in world.lanes() {
            let (Some(pa), Some(pb)) = (world.system(a), world.system(b)) else {
                continue; // World::add_lane guarantees both exist
            };
            let length = lane_length(pa.position, pb.position);
            edges[index_of[&a]].push((index_of[&b], length));
            edges[index_of[&b]].push((index_of[&a], length));
        }
        IndexGraph {
            ids,
            index_of,
            edges,
        }
    }

    /// The shortest route by total lane length. `None` if either system is
    /// unknown or there's no way through.
    pub fn route(&self, from: SystemId, to: SystemId) -> Option<Route> {
        let (&start, &goal) = (self.index_of.get(&from)?, self.index_of.get(&to)?);
        let mut best: Vec<Option<u32>> = vec![None; self.ids.len()];
        let mut previous: Vec<Option<usize>> = vec![None; self.ids.len()];
        let mut queue = BinaryHeap::new();
        best[start] = Some(0);
        queue.push(Reverse((0u32, start)));

        while let Some(Reverse((cost, node))) = queue.pop() {
            if best[node].is_some_and(|b| cost > b) {
                continue;
            }
            if node == goal {
                break;
            }
            for &(next, length) in &self.edges[node] {
                let through = cost + length;
                if best[next].is_none_or(|b| through < b) {
                    best[next] = Some(through);
                    previous[next] = Some(node);
                    queue.push(Reverse((through, next)));
                }
            }
        }

        let distance = best[goal]?;
        let mut path: Vec<SystemId> = std::iter::successors(Some(goal), |&n| previous[n])
            .map(|n| self.ids[n])
            .collect();
        path.reverse();
        Some(Route {
            systems: path,
            distance,
        })
    }
}
