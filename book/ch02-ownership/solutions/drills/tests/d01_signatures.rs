// Copy of book/ch02-ownership/drills/tests/d01_signatures.rs, run against the solution crate.
use ch02_drills_solution::d01_signatures::*;

fn sample() -> Vec<Crate> {
    vec![
        Crate::new("MED-1", 10),
        Crate::new("ORE-7", 30),
        Crate::new("MED-2", 20),
    ]
}

#[test]
fn total_mass_borrows() {
    let crates = sample();
    assert_eq!(total_mass(&crates), 60);
    assert_eq!(total_mass(&crates[1..]), 50, "works on any slice");
    assert_eq!(total_mass(&[]), 0);
    assert_eq!(crates.len(), 3, "caller still owns the crates");
}

#[test]
fn count_with_prefix_borrows_both() {
    let crates = sample();
    assert_eq!(count_with_prefix(&crates, "MED"), 2);
    let prefix = String::from("ORE");
    assert_eq!(
        count_with_prefix(&crates, &prefix),
        1,
        "&String coerces to &str"
    );
    assert_eq!(prefix, "ORE", "caller still owns the prefix");
}

#[test]
fn add_packaging_mutates_in_place() {
    let mut crates = sample();
    add_packaging(&mut crates, 2);
    let masses: Vec<u32> = crates.iter().map(|c| c.mass).collect();
    assert_eq!(masses, vec![12, 32, 22]);

    add_packaging(&mut crates[..1], 100); // only the first crate
    assert_eq!(crates[0].mass, 112);
    assert_eq!(crates[1].mass, 32);
}

#[test]
fn heaviest_label_returns_a_borrow() {
    let crates = sample();
    assert_eq!(heaviest_label(&crates), Some("ORE-7"));
    assert_eq!(heaviest_label(&[]), None);

    let tie = vec![Crate::new("A", 5), Crate::new("B", 5)];
    assert_eq!(heaviest_label(&tie), Some("A"), "first wins on ties");
}

#[test]
fn seal_takes_ownership() {
    let crates = sample();
    let m = seal(crates, 9);
    assert_eq!(m.seal_id, 9);
    assert_eq!(m.crates.len(), 3);
    // `crates` has been moved into the manifest. Uncomment to see E0382:
    // assert_eq!(crates.len(), 3);
}

/// Already passes. Read it: this is what the ownership-everywhere API makes
/// its callers write. Every call clones the whole Vec just to keep using it.
#[test]
fn legacy_api_costs() {
    let crates = sample();

    let total = legacy::total_mass(crates.clone()); // full deep copy, every Crate's String included
    let meds = legacy::count_with_prefix(crates.clone(), "MED".to_string()); // two allocations
    let heaviest = legacy::heaviest_label(crates.clone()); // copy, then copy the label again
    let padded = legacy::add_packaging(crates.clone(), 2); // copy, then rebuild a new Vec

    assert_eq!(total, 60);
    assert_eq!(meds, 2);
    assert_eq!(heaviest, "ORE-7");
    assert_eq!(padded[0].mass, 12);
    assert_eq!(
        legacy::heaviest_label(vec![]),
        "",
        "no crates... or an empty label?"
    );
    assert_eq!(crates.len(), 3, "we kept ours, at the price of four clones");
}
