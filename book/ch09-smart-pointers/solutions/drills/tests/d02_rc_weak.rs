// Copy of book/ch09-smart-pointers/drills/tests/d02_rc_weak.rs, run against the solution crate.
use std::rc::Rc;

use ch09_drills_solution::d02_rc_weak::*;

fn fleet() -> (Rc<Officer>, Rc<Officer>, Rc<Officer>, Rc<Officer>) {
    let captain = Officer::new("Captain");
    let lieutenant = Officer::new("Lieutenant");
    let pilot = Officer::new("Pilot");
    let ensign = Officer::new("Ensign");
    Officer::assign(&captain, &lieutenant);
    Officer::assign(&captain, &pilot);
    Officer::assign(&lieutenant, &ensign);
    (captain, lieutenant, pilot, ensign)
}

#[test]
fn links_go_both_ways() {
    let (captain, lieutenant, _pilot, ensign) = fleet();
    assert_eq!(captain.report_names(), ["Lieutenant", "Pilot"]);
    assert_eq!(ensign.superior().unwrap().name, "Lieutenant");
    assert!(captain.superior().is_none());
    assert_eq!(
        ensign.chain_of_command(),
        ["Ensign", "Lieutenant", "Captain"]
    );
    assert_eq!(lieutenant.report_names(), ["Ensign"]);
}

#[test]
fn headcount_is_recursive() {
    let (captain, lieutenant, pilot, _) = fleet();
    assert_eq!(captain.headcount(), 3);
    assert_eq!(lieutenant.headcount(), 1);
    assert_eq!(pilot.headcount(), 0);
}

#[test]
fn strong_down_weak_up() {
    let (captain, lieutenant, _pilot, ensign) = fleet();
    // `lieutenant` is owned by our variable *and* by the captain's reports.
    assert_eq!(Rc::strong_count(&lieutenant), 2);
    // The ensign points up at the lieutenant weakly: no strong count added.
    assert_eq!(Rc::weak_count(&lieutenant), 1);
    // Nobody holds the captain strongly except us.
    assert_eq!(Rc::strong_count(&captain), 1);
    drop(ensign);
}

#[test]
fn a_weak_link_doesnt_keep_the_superior_alive() {
    let (captain, lieutenant, _pilot, _ensign) = fleet();
    drop(captain); // the only strong pointer to the captain
    assert!(
        lieutenant.superior().is_none(),
        "the captain was freed; upgrade() says so instead of dangling"
    );
    assert_eq!(lieutenant.chain_of_command(), ["Lieutenant"]);
}

#[test]
fn dropping_the_top_frees_the_tree() {
    let (captain, lieutenant, pilot, ensign) = fleet();
    let ensign_weak = Rc::downgrade(&ensign);
    drop(ensign);
    drop(lieutenant);
    assert!(
        ensign_weak.upgrade().is_some(),
        "still owned through the tree"
    );
    drop(captain);
    drop(pilot);
    assert!(
        ensign_weak.upgrade().is_none(),
        "no cycle, so the whole tree was freed"
    );
}
