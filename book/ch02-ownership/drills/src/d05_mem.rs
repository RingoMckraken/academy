//! # Drill 5: moving values out of borrowed places
//!
//! When you only hold `&mut T`, you can't move a field out, because that
//! would leave a hole. You *can* swap something else in and take the old
//! value: `std::mem::take`, `std::mem::replace`, `std::mem::swap`,
//! `Option::take`. And when you need two `&mut` into the same slice, the
//! slice API can prove they don't overlap: `split_at_mut`, `get_disjoint_mut`.
//!
//! Rule for this drill: **no `.clone()` of any `String`**. Every name moves.
//! The tests can't enforce it, so it's on your honor. It's the whole point.
//!
//! Run: `cargo test -p ch02-drills --test d05_mem`

/// A leg of a journey. Note the `String`s. Unlike Chapter 1's probe, this
/// enum isn't `Copy`.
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
    /// Advance one tick. Travelling with `ticks_left <= 1` becomes
    /// `Docked { port: <the destination> }`. Otherwise decrement. Docked: no-op.
    ///
    /// The destination `String` must *move* into the new variant. Match on
    /// `self` (it's `&mut Leg`, so the bindings are `&mut String`/`&mut u32`),
    /// then replace `*self`. What can you put in the old String's place so
    /// you can take it out?
    pub fn advance(&mut self) {
        todo!()
    }
}

/// A docking ring with numbered berths and a log of ships that have left.
#[derive(Debug, Default)]
pub struct Dock {
    berths: Vec<Option<String>>,
    departed: Vec<String>,
}

impl Dock {
    /// `berth_count` empty berths. (Hint: `vec![None; n]`.)
    pub fn new(berth_count: usize) -> Dock {
        todo!()
    }

    /// Who's in a berth: `None` if it's empty *or* out of range.
    /// Return a borrowed `&str`, not a clone. Look at `Option::as_deref`.
    pub fn occupant(&self, berth: usize) -> Option<&str> {
        todo!()
    }

    /// Put a ship in an empty berth. Returns `false` (and does nothing) if the
    /// berth is occupied or doesn't exist.
    pub fn dock(&mut self, berth: usize, ship: &str) -> bool {
        todo!()
    }

    /// Move the ship out of `berth` and onto the end of the departed log.
    /// Returns `false` if the berth was empty or doesn't exist.
    pub fn undock(&mut self, berth: usize) -> bool {
        todo!()
    }

    /// Rename the ship in `berth`, returning its old name. `None` if there's
    /// no ship there.
    pub fn rename(&mut self, berth: usize, new_name: &str) -> Option<String> {
        todo!()
    }

    /// Hand the departed log to the caller, leaving it empty in the dock.
    pub fn take_departed(&mut self) -> Vec<String> {
        todo!()
    }
}

/// Move up to `amount` fuel from `tanks[from]` to `tanks[to]`. You can't move
/// more than the source has, or more than fits under `capacity` in the
/// destination. Returns how much moved.
///
/// Returns 0 (changing nothing) if `from == to` or either index is out of
/// range. You need two `&mut u32` into the same slice at once:
/// `get_disjoint_mut` returns both, or an error for both of those cases.
pub fn transfer_fuel(tanks: &mut [u32], capacity: u32, from: usize, to: usize, amount: u32) -> u32 {
    todo!()
}
