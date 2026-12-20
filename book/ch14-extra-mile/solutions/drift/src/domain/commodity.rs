use std::str::FromStr;

use super::Credits;
use crate::macros::enum_all;

enum_all! {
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Essential,
    Raw,
    Manufactured,
    Luxury,
}

impl Commodity {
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
