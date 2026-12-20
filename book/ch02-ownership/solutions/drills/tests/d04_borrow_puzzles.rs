//! # Drill 4: borrow-checker puzzles (reference solution)
//!
//! Each fix comes with the error code you should have seen and the rule
//! behind it. Several puzzles have more than one valid fix. The one here
//! is the most idiomatic, and alternatives are noted.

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

// Puzzle 1: E0596 / E0594, "cannot assign through a `&` reference".
// Mutation needs a mutable binding *and* a mutable borrow. Both are opt-in.
#[test]
fn puzzle_1_refuel_low_ships() {
    let mut fleet = vec![ship("Kestrel", 2), ship("Osprey", 9), ship("Wren", 0)];
    for s in &mut fleet {
        if s.fuel < 5 {
            s.fuel = 10;
        }
    }
    let fuels: Vec<u32> = fleet.iter().map(|s| s.fuel).collect();
    assert_eq!(fuels, vec![10, 9, 10]);
}

// Puzzle 2: E0382, "borrow of moved value".
// `Ship { name, .. }` *moved* the String into the struct, so the local
// binding is dead. Ask the new owner instead.
#[test]
fn puzzle_2_name_after_move() {
    let name = String::from("Vesper");
    let vesper = Ship {
        name,
        fuel: 5,
        cargo: None,
    };
    assert_eq!(vesper.name, "Vesper");
    assert_eq!(vesper.fuel, 5);
}

// Puzzle 3: E0515, "cannot return reference to local variable".
// `line` is dropped when the function returns, so a reference to it would
// dangle. In Java the GC would keep it alive. In Rust you return the owned
// value and the caller becomes its owner.
fn status_line(ship: &Ship) -> String {
    format!("{} [{} fuel]", ship.name, ship.fuel)
}

#[test]
fn puzzle_3_status_line() {
    let s = ship("Kestrel", 4);
    assert_eq!(status_line(&s), "Kestrel [4 fuel]");
}

// Puzzle 4: E0502, "cannot borrow as mutable because it is also borrowed as
// immutable".
// `push` may reallocate the Vec, which would leave `first` pointing at
// freed memory. That's the bug Java reports at runtime as
// ConcurrentModificationException, and that Go silently allows. Fix: copy out
// the small value you need (u32 is Copy), so no borrow outlives the push.
// (Moving the push after the assert also works, but changes the order of events.)
#[test]
fn puzzle_4_first_ship_fuel() {
    let mut fleet = vec![ship("Kestrel", 3)];
    let first_fuel = fleet[0].fuel;
    fleet.push(ship("Osprey", 7));
    assert_eq!(first_fuel, 3);
    assert_eq!(fleet.len(), 2);
}

// Puzzle 5: E0499, "cannot borrow `station` as mutable more than once".
// Each `&mut self` method borrows the *whole* struct, because the compiler
// doesn't look inside the method body to see that it only touches one field.
// Direct field access is checked per field, so two `&mut` to two different
// fields are fine. The accessors were the problem. Inside a module that owns
// the struct, just use the fields.
//
// Alternative (just as good): `let docked = std::mem::take(&mut station.docked);`
// then loop over the owned Vec. Drill 5 covers mem::take.
struct Station {
    docked: Vec<String>,
    log: Vec<String>,
}

#[test]
fn puzzle_5_undock_all() {
    let mut station = Station {
        docked: vec!["Kestrel".to_string(), "Wren".to_string()],
        log: vec![],
    };
    let docked = &mut station.docked;
    let log = &mut station.log;
    for name in docked.drain(..) {
        log.push(format!("{name} undocked"));
    }
    assert!(station.docked.is_empty());
    assert_eq!(station.log, vec!["Kestrel undocked", "Wren undocked"]);
}

// Puzzle 6: E0507, "cannot move out of `ship.cargo` which is behind a
// mutable reference".
// You can't leave a hole in something you've only borrowed: between the
// two lines, `ship.cargo` would be invalid. `Option::take` swaps in `None`
// and hands you the old value in one step. (It's `mem::take` specialized
// for Option.)
fn unload(ship: &mut Ship) -> Option<String> {
    ship.cargo.take()
}

#[test]
fn puzzle_6_unload() {
    let mut s = ship("Kestrel", 1);
    s.cargo = Some("Medicine".to_string());
    assert_eq!(unload(&mut s), Some("Medicine".to_string()));
    assert_eq!(s.cargo, None);
    assert_eq!(unload(&mut s), None);
}

// Puzzle 7: E0499 again, this time on two parts of one Vec.
// The compiler can't prove `fleet[0]` and `fleet[1..]` don't overlap (it
// doesn't reason about index values), so the slice API proves it for you.
// `split_first_mut` returns `(&mut first, &mut rest)`, which are disjoint by
// construction. See also `split_at_mut` and `get_disjoint_mut`.
#[test]
fn puzzle_7_share_fuel() {
    // (Clippy points out an array works here too. Slice methods work on both.)
    let mut fleet = [ship("Kestrel", 9), ship("Osprey", 1), ship("Wren", 2)];
    let (donor, receivers) = fleet.split_first_mut().expect("fleet is not empty");
    for receiver in receivers {
        donor.fuel -= 1;
        receiver.fuel += 1;
    }
    let fuels: Vec<u32> = fleet.iter().map(|s| s.fuel).collect();
    assert_eq!(fuels, vec![7, 2, 3]);
}
