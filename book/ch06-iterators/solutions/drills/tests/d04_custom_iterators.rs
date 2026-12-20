// Copy of book/ch06-iterators/drills/tests/d04_custom_iterators.rs, run against the solution crate.
use ch06_drills_solution::d04_custom_iterators::*;

#[test]
fn grid_paths() {
    let path: Vec<_> = GridPath::new((0, 0), (2, 1)).collect();
    assert_eq!(path, [(0, 0), (1, 0), (2, 0), (2, 1)]);

    let backwards: Vec<_> = GridPath::new((1, 1), (-1, -1)).collect();
    assert_eq!(backwards, [(1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)]);

    let still: Vec<_> = GridPath::new((3, 3), (3, 3)).collect();
    assert_eq!(still, [(3, 3)]);
}

#[test]
fn adapters_work_for_free() {
    // Implementing `next` was enough to get count, map, last, ...
    assert_eq!(GridPath::new((0, 0), (5, 5)).count(), 11);
    assert_eq!(GridPath::new((0, 0), (5, 5)).last(), Some((5, 5)));
    let distance: i32 = GridPath::new((0, 0), (3, 0)).map(|(x, _)| x).sum();
    assert_eq!(distance, 6);
}

#[test]
fn finished_iterators_stay_finished() {
    let mut path = GridPath::new((0, 0), (0, 1));
    assert_eq!(path.next(), Some((0, 0)));
    assert_eq!(path.next(), Some((0, 1)));
    assert_eq!(path.next(), None);
    assert_eq!(path.next(), None);
}

#[test]
fn fleet_three_ways() {
    let mut fleet = Fleet::default();
    fleet.add("Kestrel");
    fleet.add("Wren");

    let lengths: Vec<usize> = fleet.iter().map(String::len).collect();
    assert_eq!(lengths, [7, 4]);

    let mut seen = Vec::new();
    for name in &fleet {
        seen.push(name.as_str());
    }
    assert_eq!(seen, ["Kestrel", "Wren"]);

    let owned: Vec<String> = fleet.into_iter().collect();
    assert_eq!(owned, ["Kestrel", "Wren"]);
    // `fleet` is gone now: using it here would be E0382.
}

#[test]
fn pairs_adapter() {
    let pairs: Vec<_> = [1, 2, 3, 4].into_iter().pairs().collect();
    assert_eq!(pairs, [(1, 2), (2, 3), (3, 4)]);
    assert_eq!([1].into_iter().pairs().count(), 0);
    assert_eq!(std::iter::empty::<u8>().pairs().count(), 0);

    // It's an adapter like any other: chain it with GridPath and more.
    let steps = GridPath::new((0, 0), (2, 0))
        .pairs()
        .filter(|(a, b)| a.0 < b.0)
        .count();
    assert_eq!(steps, 2);
}
