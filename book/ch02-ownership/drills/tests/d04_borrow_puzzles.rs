//! # Drill 4: borrow-checker puzzles
//!
//! Seven small, realistic mistakes that the borrow checker rejects. Each
//! puzzle's code is **commented out**, so this file compiles as delivered.
//! For each puzzle:
//!
//! 1. Uncomment its code: select the lines and press Cmd+/ in RustRover.
//!    Delete the `todo!()` line too.
//! 2. **Predict** the error code from the table in README section 10.
//!    Then run `cargo test -p ch02-drills --test d04_borrow_puzzles` and
//!    read the *whole* error. `rustc --explain E0499` etc. are worth reading
//!    once each.
//! 3. Fix it.
//!
//! Rules:
//! - The *values* each assert checks must stay the same. You may change how
//!   an assert reaches the value (e.g. `name` -> `ship.name`).
//! - No `.clone()`, `.to_owned()` or `.to_string()` in the fixes. The setup
//!   code already uses them, which is fine. Cloning would make every puzzle
//!   trivial and teach nothing.
//!
//! Until you start, each puzzle fails with its `todo!()` message. That's expected.

#![allow(dead_code)] // `Ship`, `ship()` and the fields are unused until you uncomment

#[derive(Debug)]
struct Ship {
    name: String,
    fuel: u32,
    cargo: Option<String>,
}

fn ship(name: &str, fuel: u32) -> Ship {
    Ship {
        name: name.to_string(),
        fuel,
        cargo: None,
    }
}

// ---------------------------------------------------------------------------
// Puzzle 1: refuel every ship that's running low.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_1_refuel_low_ships() {
    // let fleet = vec![ship("Kestrel", 2), ship("Osprey", 9), ship("Wren", 0)];
    // for s in &fleet {
    //     if s.fuel < 5 {
    //         s.fuel = 10;
    //     }
    // }
    // let fuels: Vec<u32> = fleet.iter().map(|s| s.fuel).collect();
    // assert_eq!(fuels, vec![10, 9, 10]);
    todo!("puzzle 1: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 2: build a ship from a name, then check the name.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_2_name_after_move() {
    // let name = String::from("Vesper");
    // let vesper = Ship {
    //     name,
    //     fuel: 5,
    //     cargo: None,
    // };
    // assert_eq!(name, "Vesper");
    // assert_eq!(vesper.fuel, 5);
    todo!("puzzle 2: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 3: a helper that formats a status line.
// (Uncomment the helper function *and* the test body.)
// ---------------------------------------------------------------------------
// fn status_line(ship: &Ship) -> &str {
//     let line = format!("{} [{} fuel]", ship.name, ship.fuel);
//     &line
// }

#[test]
fn puzzle_3_status_line() {
    // let s = ship("Kestrel", 4);
    // assert_eq!(status_line(&s), "Kestrel [4 fuel]");
    todo!("puzzle 3: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 4: remember the first ship's fuel, then grow the fleet.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_4_first_ship_fuel() {
    // let mut fleet = vec![ship("Kestrel", 3)];
    // let first = &fleet[0];
    // fleet.push(ship("Osprey", 7));
    // assert_eq!(first.fuel, 3);
    // assert_eq!(fleet.len(), 2);
    todo!("puzzle 4: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 5: undock everyone and log it. Two accessor methods, two borrows.
// (Uncomment the struct, the impl *and* the test body. You may change the
// test body, and you may also change or remove the accessor methods.)
// ---------------------------------------------------------------------------
// struct Station {
//     docked: Vec<String>,
//     log: Vec<String>,
// }
//
// impl Station {
//     fn docked_mut(&mut self) -> &mut Vec<String> {
//         &mut self.docked
//     }
//     fn log_mut(&mut self) -> &mut Vec<String> {
//         &mut self.log
//     }
// }

#[test]
fn puzzle_5_undock_all() {
    // let mut station = Station {
    //     docked: vec!["Kestrel".to_string(), "Wren".to_string()],
    //     log: vec![],
    // };
    // let docked = station.docked_mut();
    // let log = station.log_mut();
    // for name in docked.drain(..) {
    //     log.push(format!("{name} undocked"));
    // }
    // assert!(station.docked.is_empty());
    // assert_eq!(station.log, vec!["Kestrel undocked", "Wren undocked"]);
    todo!("puzzle 5: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 6: unload cargo from a ship we only have a `&mut` to.
// (Uncomment the helper function *and* the test body.)
// ---------------------------------------------------------------------------
// fn unload(ship: &mut Ship) -> Option<String> {
//     let cargo = ship.cargo;
//     ship.cargo = None;
//     cargo
// }

#[test]
fn puzzle_6_unload() {
    // let mut s = ship("Kestrel", 1);
    // s.cargo = Some("Medicine".to_string());
    // assert_eq!(unload(&mut s), Some("Medicine".to_string()));
    // assert_eq!(s.cargo, None);
    // assert_eq!(unload(&mut s), None);
    todo!("puzzle 6: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 7: the flagship shares one unit of fuel with every other ship.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_7_share_fuel() {
    // let mut fleet = vec![ship("Kestrel", 9), ship("Osprey", 1), ship("Wren", 2)];
    // let donor = &mut fleet[0];
    // for receiver in &mut fleet[1..] {
    //     donor.fuel -= 1;
    //     receiver.fuel += 1;
    // }
    // let fuels: Vec<u32> = fleet.iter().map(|s| s.fuel).collect();
    // assert_eq!(fuels, vec![7, 2, 3]);
    todo!("puzzle 7: uncomment the code above and make it compile");
}
