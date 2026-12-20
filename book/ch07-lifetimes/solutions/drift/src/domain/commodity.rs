use std::fmt;
use std::str::FromStr;

use super::Credits;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Commodity {
    Food,
    Water,
    Ore,
    Fuel,
    Machinery,
    Electronics,
    Medicine,
    Luxuries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Essential,
    Raw,
    Manufactured,
    Luxury,
}

impl Commodity {
    pub const ALL: [Commodity; 8] = [
        Commodity::Food,
        Commodity::Water,
        Commodity::Ore,
        Commodity::Fuel,
        Commodity::Machinery,
        Commodity::Electronics,
        Commodity::Medicine,
        Commodity::Luxuries,
    ];

    /// How many commodities exist. Usable as an array length: `[u32; Commodity::COUNT]`.
    pub const COUNT: usize = Self::ALL.len();

    /// Position in `ALL`, for indexing fixed-size arrays.
    ///
    /// `as usize` on a fieldless enum gives its discriminant (0, 1, 2, ...
    /// in declaration order). This is one of the few casts with no data loss.
    /// The milestone test checks it agrees with `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    // Methods on small Copy enums take `self` by value. Passing a one-byte
    // enum is cheaper than passing a pointer to it, and callers never need
    // to write `&`.
    pub fn name(self) -> &'static str {
        match self {
            Commodity::Food => "Food",
            Commodity::Water => "Water",
            Commodity::Ore => "Ore",
            Commodity::Fuel => "Fuel",
            Commodity::Machinery => "Machinery",
            Commodity::Electronics => "Electronics",
            Commodity::Medicine => "Medicine",
            Commodity::Luxuries => "Luxuries",
        }
    }

    /// Case-insensitive lookup by name, ignoring surrounding whitespace:
    /// `" ore "` -> `Some(Ore)`.
    pub fn from_name(name: &str) -> Option<Commodity> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|c| c.name().eq_ignore_ascii_case(name))
    }

    pub fn category(self) -> Category {
        use Commodity::*;
        match self {
            Food | Water | Medicine => Category::Essential,
            Ore | Fuel => Category::Raw,
            Machinery | Electronics => Category::Manufactured,
            Luxuries => Category::Luxury,
        }
    }

    pub fn base_price(self) -> Credits {
        let price = match self {
            Commodity::Food => 20,
            Commodity::Water => 10,
            Commodity::Ore => 35,
            Commodity::Fuel => 40,
            Commodity::Machinery => 120,
            Commodity::Electronics => 180,
            Commodity::Medicine => 90,
            Commodity::Luxuries => 250,
        };
        Credits::new(price)
    }

    /// Tonnes of hold space one unit occupies.
    pub fn mass_per_unit(self) -> u32 {
        match self {
            Commodity::Ore => 2,
            Commodity::Machinery => 3,
            _ => 1, // a catch-all is fine for "most things are 1"
        }
    }
}

impl fmt::Display for Commodity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `f.pad` (rather than `write!`) respects width and alignment, so
        // `format!("{:<12}", commodity)` lines up in tables.
        f.pad(self.name())
    }
}

/// The text didn't name a commodity. Holds the text as given.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown commodity '{0}'")]
pub struct UnknownCommodity(pub String);

/// `"food".parse::<Commodity>()`. `FromStr` is the standard trait behind
/// `str::parse`, and its associated `Err` type says how parsing fails.
impl FromStr for Commodity {
    type Err = UnknownCommodity;

    fn from_str(s: &str) -> Result<Commodity, UnknownCommodity> {
        Commodity::from_name(s).ok_or_else(|| UnknownCommodity(s.to_string()))
    }
}
