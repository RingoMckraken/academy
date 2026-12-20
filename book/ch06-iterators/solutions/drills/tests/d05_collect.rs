// Copy of book/ch06-iterators/drills/tests/d05_collect.rs, run against the solution crate.
use std::collections::BTreeMap;

use ch06_drills_solution::d05_collect::*;

#[test]
fn collect_into_result() {
    assert_eq!(parse_all(&["1", "22", "333"]), Ok(vec![1, 22, 333]));
    assert!(parse_all(&["1", "x", "3"]).is_err());
    assert_eq!(parse_all(&[]), Ok(vec![]));
}

#[test]
fn collect_into_option_map() {
    let map = parse_pairs("Sol=3, Vega = 7").unwrap();
    assert_eq!(
        map,
        BTreeMap::from([("Sol".to_string(), 3), ("Vega".to_string(), 7)])
    );
    assert_eq!(parse_pairs("Sol=3,Vega"), None);
    assert_eq!(parse_pairs("Sol=x"), None);
}

#[test]
fn partition_and_unzip() {
    assert_eq!(
        split_by_limit(&[5, 50, 10, 99], 10),
        (vec![5, 10], vec![50, 99])
    );
    assert_eq!(
        columns(&[("Food", 3), ("Ore", 9)]),
        (vec!["Food", "Ore"], vec![3, 9])
    );
}

#[test]
fn folding() {
    assert_eq!(min_max(&[4, 9, 1, 7]), Some((1, 9)));
    assert_eq!(min_max(&[5]), Some((5, 5)));
    assert_eq!(min_max(&[]), None);
}

#[test]
fn collect_into_string() {
    assert_eq!(initials("Drift Space Trading"), "DST");
    assert_eq!(initials("  lone  "), "l");
    assert_eq!(initials(""), "");
}

#[test]
fn your_own_from_iterator() {
    let manifest: Manifest = [("Ore", 10), ("Food", 5), ("Ore", 2)].into_iter().collect();
    assert_eq!(
        manifest.totals,
        BTreeMap::from([("Food".to_string(), 5), ("Ore".to_string(), 12)])
    );
    let empty: Manifest = std::iter::empty().collect();
    assert_eq!(empty, Manifest::default());
}
