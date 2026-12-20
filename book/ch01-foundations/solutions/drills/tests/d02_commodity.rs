// Copy of book/ch01-foundations/drills/tests/d02_commodity.rs, run against the solution crate.
use ch01_drills_solution::d02_commodity::{Category, Commodity};
use std::collections::HashSet;

#[test]
fn all_lists_every_commodity_once() {
    assert_eq!(
        Commodity::ALL.len(),
        6,
        "ALL should contain six commodities"
    );
    let unique: HashSet<Commodity> = Commodity::ALL.iter().copied().collect();
    assert_eq!(unique.len(), 6, "ALL contains duplicates");
    assert_eq!(
        Commodity::ALL.first(),
        Some(&Commodity::Food),
        "keep declaration order"
    );
    assert_eq!(
        Commodity::ALL.last(),
        Some(&Commodity::Luxuries),
        "keep declaration order"
    );
}

#[test]
fn categories() {
    assert_eq!(Commodity::Food.category(), Category::Essential);
    assert_eq!(Commodity::Water.category(), Category::Essential);
    assert_eq!(Commodity::Ore.category(), Category::Industrial);
    assert_eq!(Commodity::Machinery.category(), Category::Industrial);
    assert_eq!(Commodity::Electronics.category(), Category::Industrial);
    assert_eq!(Commodity::Luxuries.category(), Category::Luxury);
}

#[test]
fn base_prices() {
    let prices: Vec<u32> = Commodity::ALL.iter().map(|c| c.base_price()).collect();
    assert_eq!(prices, vec![20, 10, 35, 120, 180, 250]);
}

#[test]
fn codes_round_trip() {
    for c in Commodity::ALL {
        assert_eq!(c.code().len(), 3, "{c:?} code should be 3 letters");
        assert_eq!(Commodity::from_code(c.code()), Some(c));
    }
}

#[test]
fn from_code_is_forgiving() {
    assert_eq!(Commodity::from_code("ore"), Some(Commodity::Ore));
    assert_eq!(Commodity::from_code("  LuX \n"), Some(Commodity::Luxuries));
}

#[test]
fn from_code_rejects_unknown() {
    assert_eq!(Commodity::from_code(""), None);
    assert_eq!(Commodity::from_code("GOLD"), None);
    assert_eq!(Commodity::from_code("FO"), None);
}
