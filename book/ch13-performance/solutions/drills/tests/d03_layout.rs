// Copy of book/ch13-performance/drills/tests/d03_layout.rs, run against the solution crate.
use ch13_drills_solution::d03_layout::*;

#[test]
fn one_aos_step() {
    let mut ships = vec![ShipRecord {
        id: 1,
        name: "Wren".into(),
        x: 0.0,
        y: 0.0,
        vx: 2.0,
        vy: -1.0,
        fuel: 10.0,
        cargo: [0; 8],
        log: vec![],
    }];
    step_aos(&mut ships, 0.5);
    assert_eq!((ships[0].x, ships[0].y), (1.0, -0.5));
    // speed 3, burn 0.5 * 3 * 0.5 = 0.75
    assert_eq!(ships[0].fuel, 9.25);
}

#[test]
fn empty_ships_stay_put_and_fuel_never_goes_negative() {
    let mut ships = sample_fleet(1); // ship 0 has no fuel
    let before = ships.clone();
    step_aos(&mut ships, 1.0);
    assert_eq!(ships, before);

    let mut ships = vec![ShipRecord {
        fuel: 0.1,
        vx: 10.0,
        ..sample_fleet(2).remove(1)
    }];
    let x = ships[0].x;
    step_aos(&mut ships, 1.0);
    assert_eq!(ships[0].x, x + 10.0, "the last step still completes");
    assert_eq!(ships[0].fuel, 0.0);
}

#[test]
fn columns_hold_the_same_fleet() {
    let records = sample_fleet(100);
    let fleet = Fleet::from_records(&records);
    assert_eq!(fleet.len(), 100);
    assert!(!fleet.is_empty());
    for (i, record) in records.iter().enumerate() {
        assert_eq!(fleet.record(i).as_ref(), Some(record), "ship {i}");
    }
    assert_eq!(fleet.record(100), None);
    assert!(Fleet::from_records(&[]).is_empty());
}

#[test]
fn both_layouts_agree_step_for_step() {
    let mut records = sample_fleet(1_000);
    let mut fleet = Fleet::from_records(&records);
    for step in 0..50 {
        step_aos(&mut records, 0.25);
        fleet.step(0.25);
        assert_eq!(
            total_fuel_aos(&records).to_bits(),
            fleet.total_fuel().to_bits(),
            "total fuel after step {step}"
        );
    }
    for (i, record) in records.iter().enumerate() {
        assert_eq!(fleet.record(i).as_ref(), Some(record), "ship {i}");
    }
}

#[test]
fn the_records_are_much_bigger_than_the_hot_data() {
    // What the step needs per ship: x, y, vx, vy, fuel.
    let hot = 5 * size_of::<f32>();
    assert_eq!(hot, 20);
    assert!(
        size_of::<ShipRecord>() >= 5 * hot,
        "a ShipRecord is {} bytes",
        size_of::<ShipRecord>()
    );
}
