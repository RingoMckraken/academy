// Copy of book/ch01-foundations/drills/tests/d03_probe.rs, run against the solution crate.
use ch01_drills_solution::d03_probe::{Probe, Status};

#[test]
fn new_probe_is_docked_at_full_hull() {
    let p = Probe::new("Kepler", 3);
    assert_eq!(p.name, "Kepler");
    assert_eq!(p.status, Status::Docked { port: 3 });
    assert_eq!(p.hull, Probe::MAX_HULL);
}

#[test]
fn launch_from_dock() {
    let mut p = Probe::new("Kepler", 3);
    assert!(p.launch(7, 2));
    assert_eq!(
        p.status,
        Status::Travelling {
            destination: 7,
            ticks_left: 2
        }
    );
}

#[test]
fn launch_rejections_change_nothing() {
    let mut p = Probe::new("Kepler", 3);
    assert!(!p.launch(3, 5), "can't launch to the port you're at");
    assert!(!p.launch(7, 0), "a zero-tick trip is not a trip");
    assert_eq!(p.status, Status::Docked { port: 3 });

    assert!(p.launch(7, 2));
    assert!(!p.launch(9, 2), "already travelling");
    assert_eq!(
        p.status,
        Status::Travelling {
            destination: 7,
            ticks_left: 2
        }
    );
}

#[test]
fn ticking_arrives() {
    let mut p = Probe::new("Kepler", 3);
    p.launch(7, 2);
    p.tick();
    assert_eq!(
        p.status,
        Status::Travelling {
            destination: 7,
            ticks_left: 1
        }
    );
    p.tick();
    assert_eq!(p.status, Status::Docked { port: 7 });
    p.tick();
    assert_eq!(
        p.status,
        Status::Docked { port: 7 },
        "docked probes stay put"
    );
}

#[test]
fn damage_saturates_and_destroys() {
    let mut p = Probe::new("Kepler", 3);
    p.take_damage(30);
    assert_eq!(p.hull, 70);
    assert_eq!(p.status, Status::Docked { port: 3 });
    p.take_damage(200);
    assert_eq!(p.hull, 0);
    assert_eq!(p.status, Status::Derelict);
    p.tick();
    assert_eq!(p.status, Status::Derelict);
    assert!(!p.launch(1, 1));
}

#[test]
fn repair_only_when_docked_and_capped() {
    let mut p = Probe::new("Kepler", 3);
    p.take_damage(50);
    p.repair(20);
    assert_eq!(p.hull, 70);
    p.repair(250);
    assert_eq!(p.hull, Probe::MAX_HULL);

    p.take_damage(50);
    p.launch(7, 3);
    p.repair(10);
    assert_eq!(p.hull, 50, "no repairs in transit");
}

#[test]
fn describe_every_state() {
    let mut p = Probe::new("Kepler", 3);
    assert_eq!(p.describe(), "Kepler is docked at port 3");
    p.launch(7, 2);
    assert_eq!(p.describe(), "Kepler is en route to port 7 (2 ticks left)");
    p.tick();
    assert_eq!(p.describe(), "Kepler is en route to port 7 (1 tick left)");
    p.take_damage(Probe::MAX_HULL);
    assert_eq!(p.describe(), "Kepler is derelict");
}
