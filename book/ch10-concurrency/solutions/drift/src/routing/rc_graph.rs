use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::rc::{Rc, Weak};

use super::{Route, lane_length};
use crate::domain::{SystemId, World};

/// One system in the pointer-based graph.
#[derive(Debug)]
struct Node {
    id: SystemId,
    /// Neighbours, held weakly. Lanes go both ways, so strong pointers
    /// would form cycles (Sol → Vega → Sol) and the nodes would never be
    /// freed. `RefCell` because lanes are added after the nodes are shared.
    lanes: RefCell<Vec<(Weak<Node>, u32)>>,
}

/// The lane graph as an object graph: what you'd write in Java.
///
/// Compare it with `IndexGraph`:
///
/// - The map owns the nodes (strong `Rc`s); lanes point between them
///   weakly. Every walk has to `upgrade()` and handle the `None` that can't
///   actually happen.
/// - Dijkstra still needs `best` and `previous` per node, now as hash maps.
/// - `Rc` and `RefCell` aren't `Send` or `Sync`, so this type can't live in
///   `World` (which crosses threads, Chapter 8) without switching to
///   `Arc<Mutex<..>>` everywhere.
#[derive(Debug, Default)]
pub struct RcGraph {
    nodes: BTreeMap<SystemId, Rc<Node>>,
}

impl RcGraph {
    pub fn from_world(world: &World) -> RcGraph {
        let nodes: BTreeMap<SystemId, Rc<Node>> = world
            .systems()
            .map(|s| {
                let node = Rc::new(Node {
                    id: s.id,
                    lanes: RefCell::new(Vec::new()),
                });
                (s.id, node)
            })
            .collect();
        for (a, b) in world.lanes() {
            let (Some(pa), Some(pb)) = (world.system(a), world.system(b)) else {
                continue;
            };
            let length = lane_length(pa.position, pb.position);
            let (na, nb) = (&nodes[&a], &nodes[&b]);
            na.lanes.borrow_mut().push((Rc::downgrade(nb), length));
            nb.lanes.borrow_mut().push((Rc::downgrade(na), length));
        }
        RcGraph { nodes }
    }

    pub fn route(&self, from: SystemId, to: SystemId) -> Option<Route> {
        if !self.nodes.contains_key(&from) || !self.nodes.contains_key(&to) {
            return None;
        }
        let mut best: HashMap<SystemId, u32> = HashMap::from([(from, 0)]);
        let mut previous: HashMap<SystemId, SystemId> = HashMap::new();
        let mut queue = BinaryHeap::from([Reverse((0u32, from))]);

        while let Some(Reverse((cost, id))) = queue.pop() {
            if best.get(&id).is_some_and(|&b| cost > b) {
                continue;
            }
            if id == to {
                break;
            }
            let node = &self.nodes[&id];
            for (neighbour, length) in node.lanes.borrow().iter() {
                // The map keeps every node alive, so this never fails.
                let Some(next) = neighbour.upgrade() else {
                    continue;
                };
                let through = cost + length;
                if best.get(&next.id).is_none_or(|&b| through < b) {
                    best.insert(next.id, through);
                    previous.insert(next.id, id);
                    queue.push(Reverse((through, next.id)));
                }
            }
        }

        let distance = *best.get(&to)?;
        let mut path: Vec<SystemId> =
            std::iter::successors(Some(to), |id| previous.get(id).copied()).collect();
        path.reverse();
        Some(Route {
            systems: path,
            distance,
        })
    }
}
