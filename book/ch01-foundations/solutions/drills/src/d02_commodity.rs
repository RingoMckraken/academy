//! # Drill 2: enums with behavior (reference solution)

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
    pub const ALL: [Commodity; 6] = [
        Commodity::Food,
        Commodity::Water,
        Commodity::Ore,
        Commodity::Machinery,
        Commodity::Electronics,
        Commodity::Luxuries,
    ];

    // `Self::` / `Commodity::` prefixes get noisy. Inside a function you can
    // `use Commodity::*;` to bring the variants into scope, as shown here.
    pub fn category(self) -> Category {
        use Commodity::*;
        match self {
            Food | Water => Category::Essential,
            Ore | Machinery | Electronics => Category::Industrial,
            Luxuries => Category::Luxury,
        }
    }

    pub fn base_price(self) -> u32 {
        match self {
            Commodity::Food => 20,
            Commodity::Water => 10,
            Commodity::Ore => 35,
            Commodity::Machinery => 120,
            Commodity::Electronics => 180,
            Commodity::Luxuries => 250,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Commodity::Food => "FOD",
            Commodity::Water => "WTR",
            Commodity::Ore => "ORE",
            Commodity::Machinery => "MCH",
            Commodity::Electronics => "ELC",
            Commodity::Luxuries => "LUX",
        }
    }

    // A first taste of iterators and closures (Chapter 6 goes deep).
    // `into_iter()` on an array yields values (Commodity is Copy). `find`
    // returns the first item for which the closure is true, as an Option.
    //
    // The loop version is just as good at this stage:
    //     for c in Self::ALL { if c.code().eq_ignore_ascii_case(code) { return Some(c); } }
    //     None
    pub fn from_code(code: &str) -> Option<Commodity> {
        let code = code.trim(); // shadowing: same name, new binding
        Self::ALL
            .into_iter()
            .find(|c| c.code().eq_ignore_ascii_case(code))
    }
}
