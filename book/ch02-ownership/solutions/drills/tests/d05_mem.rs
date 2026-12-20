// Copy of book/ch02-ownership/drills/tests/d05_mem.rs, run against the solution crate.
use ch02_drills_solution::d05_mem::*;

fn travelling(dest: &str, ticks: u32) -> Leg {
    Leg::Travelling {
        destination: dest.to_string(),
        ticks_left: ticks,
    }
}

#[test]
fn leg_counts_down_then_docks() {
    let mut leg = travelling("Vega", 2);
    leg.advance();
    assert_eq!(leg, travelling("Vega", 1));
    leg.advance();
    assert_eq!(
        leg,
        Leg::Docked {
            port: "Vega".to_string()
        }
    );
    leg.advance();
    assert_eq!(
        leg,
        Leg::Docked {
            port: "Vega".to_string()
        }
    );
}

#[test]
fn dock_and_occupants() {
    let mut d = Dock::new(2);
    assert_eq!(d.occupant(0), None);
    assert!(d.dock(0, "Kestrel"));
    assert!(!d.dock(0, "Osprey"), "occupied");
    assert!(!d.dock(5, "Osprey"), "no such berth");
    assert_eq!(d.occupant(0), Some("Kestrel"));
    assert_eq!(d.occupant(1), None);
    assert_eq!(d.occupant(9), None);
}

#[test]
fn undock_logs_departures() {
    let mut d = Dock::new(3);
    d.dock(0, "Kestrel");
    d.dock(2, "Wren");
    assert!(d.undock(2));
    assert!(d.undock(0));
    assert!(!d.undock(0), "already empty");
    assert!(!d.undock(7), "no such berth");
    assert_eq!(d.occupant(0), None);
    assert_eq!(d.take_departed(), vec!["Wren", "Kestrel"]);
    assert!(d.take_departed().is_empty(), "log was handed over");
}

#[test]
fn rename_returns_old_name() {
    let mut d = Dock::new(1);
    assert_eq!(d.rename(0, "Ghost"), None);
    d.dock(0, "Kestrel");
    assert_eq!(d.rename(0, "Kestrel II"), Some("Kestrel".to_string()));
    assert_eq!(d.occupant(0), Some("Kestrel II"));
}

#[test]
fn fuel_transfer_respects_limits() {
    let mut tanks = [50, 10, 95];
    assert_eq!(transfer_fuel(&mut tanks, 100, 0, 1, 20), 20);
    assert_eq!(tanks, [30, 30, 95]);

    assert_eq!(transfer_fuel(&mut tanks, 100, 0, 2, 20), 5, "only 5 fits");
    assert_eq!(tanks, [25, 30, 100]);

    assert_eq!(
        transfer_fuel(&mut tanks, 100, 1, 0, 999),
        30,
        "only 30 available"
    );
    assert_eq!(tanks, [55, 0, 100]);
}

#[test]
fn fuel_transfer_rejects_bad_indices() {
    let mut tanks = [50, 10];
    assert_eq!(transfer_fuel(&mut tanks, 100, 0, 0, 5), 0, "same tank");
    assert_eq!(transfer_fuel(&mut tanks, 100, 0, 9, 5), 0, "out of range");
    assert_eq!(tanks, [50, 10]);
}
