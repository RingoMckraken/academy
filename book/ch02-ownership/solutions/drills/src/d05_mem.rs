//! # Drill 5: moving values out of borrowed places (reference solution)

use std::mem;

#[derive(Debug, PartialEq, Eq)]
pub enum Leg {
    Docked {
        port: String,
    },
    Travelling {
        destination: String,
        ticks_left: u32,
    },
}

impl Leg {
    // Matching on `self` (a `&mut Leg`) binds `destination: &mut String` and
    // `ticks_left: &mut u32` ("default binding modes" add the `ref mut` for you).
    // `mem::take` swaps an empty String (no allocation) into the old slot and
    // gives us the real one. Then we overwrite `*self` entirely. The borrow
    // through `destination` has ended by the time `*self` is assigned, so
    // the compiler is happy.
    pub fn advance(&mut self) {
        if let Leg::Travelling {
            destination,
            ticks_left,
        } = self
        {
            if *ticks_left <= 1 {
                *self = Leg::Docked {
                    port: mem::take(destination),
                };
            } else {
                *ticks_left -= 1;
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Dock {
    berths: Vec<Option<String>>,
    departed: Vec<String>,
}

impl Dock {
    // vec![x; n] clones `x` n times, so it needs Clone. Option<String> is Clone,
    // and cloning None costs nothing.
    pub fn new(berth_count: usize) -> Dock {
        Dock {
            berths: vec![None; berth_count],
            departed: Vec::new(),
        }
    }

    // get -> Option<&Option<String>>; `?` unwraps the outer layer (range check);
    // as_deref turns &Option<String> into Option<&str>.
    pub fn occupant(&self, berth: usize) -> Option<&str> {
        self.berths.get(berth)?.as_deref()
    }

    pub fn dock(&mut self, berth: usize, ship: &str) -> bool {
        match self.berths.get_mut(berth) {
            Some(slot) if slot.is_none() => {
                *slot = Some(ship.to_string()); // allocating the *new* name is fine
                true
            }
            _ => false,
        }
    }

    // Option::take moves the String out of the berth, leaving None, and
    // push moves it into `departed`. Zero copies of the text.
    // Note the two borrows: `self.berths` (inside the if-let) and
    // `self.departed`. They're different fields, so they don't conflict.
    pub fn undock(&mut self, berth: usize) -> bool {
        if let Some(name) = self.berths.get_mut(berth).and_then(Option::take) {
            self.departed.push(name);
            true
        } else {
            false
        }
    }

    // `slot.as_mut()?` is `&mut String` if occupied. mem::replace puts the
    // new name in and returns the old one.
    pub fn rename(&mut self, berth: usize, new_name: &str) -> Option<String> {
        let current = self.berths.get_mut(berth)?.as_mut()?;
        Some(mem::replace(current, new_name.to_string()))
    }

    pub fn take_departed(&mut self) -> Vec<String> {
        mem::take(&mut self.departed)
    }
}

// let-else: bind on success, otherwise run the else block, which must
// diverge (return, break, panic). It's the Rust shape of Go's
// `if err != nil { return }`.
pub fn transfer_fuel(tanks: &mut [u32], capacity: u32, from: usize, to: usize, amount: u32) -> u32 {
    let Ok([src, dst]) = tanks.get_disjoint_mut([from, to]) else {
        return 0;
    };
    let room = capacity.saturating_sub(*dst);
    let moved = amount.min(*src).min(room);
    *src -= moved;
    *dst += moved;
    moved
}
