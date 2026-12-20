// Copy of book/ch09-smart-pointers/drills/tests/d05_dijkstra.rs, run against the solution crate.
use ch09_drills_solution::d05_dijkstra::*;

/// ```text
///   0 --4-- 1 --1-- 3
///   |       |       |
///   1       5       1
///   |       |       |
///   2 --1-- 4 --9-- 5        6 (isolated)
/// ```
fn map() -> Graph {
    undirected(
        7,
        &[
            (0, 1, 4),
            (1, 3, 1),
            (0, 2, 1),
            (2, 4, 1),
            (1, 4, 5),
            (4, 5, 9),
            (3, 5, 1),
        ],
    )
}

#[test]
fn finds_the_cheapest_not_the_shortest() {
    // 0-1-3-5 costs 6; 0-2-4-5 costs 11; 0-2-4-1-3-5 costs 9.
    assert_eq!(shortest_path(&map(), 0, 5), Some((6, vec![0, 1, 3, 5])));
    // 4 → 1: direct costs 5; via 2-0 costs 1+1+4 = 6.
    assert_eq!(shortest_path(&map(), 4, 1), Some((5, vec![4, 1])));
}

#[test]
fn a_detour_can_be_cheaper() {
    // 2 → 1: via 0 costs 5; via 4 costs 6.
    assert_eq!(shortest_path(&map(), 2, 1), Some((5, vec![2, 0, 1])));
}

#[test]
fn edge_cases() {
    assert_eq!(shortest_path(&map(), 3, 3), Some((0, vec![3])));
    assert_eq!(shortest_path(&map(), 0, 6), None, "unreachable");
    assert_eq!(shortest_path(&map(), 0, 99), None, "out of range");
    assert_eq!(shortest_path(&Vec::new(), 0, 0), None);
}

#[test]
fn costs_to_everything() {
    assert_eq!(
        all_costs(&map(), 0),
        [Some(0), Some(4), Some(1), Some(5), Some(2), Some(6), None]
    );
}

#[test]
fn large_graphs_are_fine() {
    // A 100×100 grid: 10,000 nodes, unit costs. Corner to corner is 198.
    let side = 100;
    let mut edges = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let n = y * side + x;
            if x + 1 < side {
                edges.push((n, n + 1, 1));
            }
            if y + 1 < side {
                edges.push((n, n + side, 1));
            }
        }
    }
    let grid = undirected(side * side, &edges);
    let (cost, path) = shortest_path(&grid, 0, side * side - 1).unwrap();
    assert_eq!(cost, 198);
    assert_eq!(path.len(), 199);
}
