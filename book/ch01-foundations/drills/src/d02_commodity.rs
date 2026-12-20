//! # Drill 2: enums with behavior
//!
//! A Rust enum with no data looks like a Java enum, but it can't hold fields
//! per constant. Behavior lives in `impl` blocks, usually as a `match` on
//! `self`. Because `match` must be exhaustive, adding a variant later turns
//! every forgotten match into a compile error. That's the point.
//!
//! Run: `cargo test -p ch01-drills --test d02_commodity`

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Commodity {
    Food,
    Water,
    Ore,
    Machinery,
    Electronics,
    Luxuries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Essential,
    Industrial,
    Luxury,
}

impl Commodity {
    /// Every commodity, in declaration order.
    ///
    /// TODO: Rust has no built-in `values()` like Java. Fill this in by
    /// hand (and fix the array length). Then think about what makes sure it
    /// stays in sync when someone adds a variant. (Answer: nothing does yet.
    /// A test can help, and Chapter 13 shows a macro that can.)
    pub const ALL: [Commodity; 0] = [];

    /// - `Food`, `Water` -> `Essential`
    /// - `Ore`, `Machinery`, `Electronics` -> `Industrial`
    /// - `Luxuries` -> `Luxury`
    ///
    /// Use or-patterns (`A | B =>`). Avoid a `_ =>` catch-all: you want the
    /// compiler to complain when a variant is added.
    pub fn category(self) -> Category {
        todo!()
    }

    /// Base price in credits:
    /// Food 20, Water 10, Ore 35, Machinery 120, Electronics 180, Luxuries 250.
    pub fn base_price(self) -> u32 {
        todo!()
    }

    /// Three-letter ticker code:
    /// FOD, WTR, ORE, MCH, ELC, LUX.
    ///
    /// Note the return type: `&'static str` means a borrowed string that
    /// lives for the whole program. String literals are exactly that.
    pub fn code(self) -> &'static str {
        todo!()
    }

    /// Parse a ticker code. Matching is case-insensitive and ignores
    /// surrounding whitespace, so `" ore "` -> `Some(Ore)`. Unknown -> `None`.
    ///
    /// Don't write the table twice. Reuse `ALL` and `code()`.
    /// Methods to look up: `str::trim`, `str::eq_ignore_ascii_case`.
    pub fn from_code(code: &str) -> Option<Commodity> {
        todo!()
    }
}
