//! Route planning along jump lanes.
//!
//! The lane graph is built two ways, as the chapter asks:
//!
//! - [`RcGraph`]: nodes are `Rc<Node>`s that point at each other, like an
//!   object graph in Java. Kept for comparison, and used only by tests.
//! - [`IndexGraph`]: nodes are indices into `Vec`s. This is the one `World`
//!   uses. The chapter README and `index_graph.rs` explain the choice.
//!
//! Both run the same Dijkstra and must agree.

mod index_graph;
mod rc_graph;

pub use index_graph::IndexGraph;
pub use rc_graph::RcGraph;

use crate::domain::{Coord, SystemId};

/// A planned route: every system from start to finish, both included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub systems: Vec<SystemId>,
    /// The sum of the lane lengths along the way.
    pub distance: u32,
}

impl Route {
    /// The number of jumps: one less than the number of systems.
    pub fn hops(&self) -> usize {
        self.systems.len().saturating_sub(1)
    }
}

/// A lane's length: the distance between its ends, rounded up to a whole
/// number so path costs are exact integers (floats aren't `Ord`, so they
/// can't go in a `BinaryHeap` without help).
pub fn lane_length(a: Coord, b: Coord) -> u32 {
    a.distance_to(b).ceil() as u32
}
