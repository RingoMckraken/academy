use std::fmt;

/// An amount of money in whole credits.
///
/// The field is private on purpose. The only way to build `Credits` is
/// through `new`, and the only arithmetic is the checked kind, so nothing
/// outside this module can make an overflowed balance. That's encapsulation
/// at the *module* boundary, which is how Rust does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Credits(u64);

impl Credits {
    pub const ZERO: Credits = Credits(0);

    pub fn new(amount: u64) -> Credits {
        Credits(amount)
    }

    pub fn amount(self) -> u64 {
        self.0
    }

    pub fn checked_add(self, other: Credits) -> Option<Credits> {
        self.0.checked_add(other.0).map(Credits)
    }

    pub fn checked_sub(self, other: Credits) -> Option<Credits> {
        self.0.checked_sub(other.0).map(Credits)
    }

    /// Price times quantity: the operation every trade needs.
    pub fn checked_mul(self, quantity: u32) -> Option<Credits> {
        self.0.checked_mul(u64::from(quantity)).map(Credits)
    }
}

/// `1234567` -> `"1,234,567 cr"`.
impl fmt::Display for Credits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = self.0.to_string();
        let len = digits.len();
        let mut grouped = String::with_capacity(len + len / 3);
        // Digits are ASCII, so byte offsets equal char offsets here.
        // (`is_multiple_of` is newer than `% 3 == 0`, and clippy nudges you to it.)
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (len - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(ch);
        }
        write!(f, "{grouped} cr")
    }
}

// Unit tests live next to the code and can see private items, such as the
// `.0` field. `cargo test` compiles this module only in test builds.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_is_reachable_from_inside_the_module() {
        assert_eq!(Credits::new(5).0, 5);
    }

    #[test]
    fn grouping_boundaries() {
        assert_eq!(Credits::new(100).to_string(), "100 cr");
        assert_eq!(Credits::new(100_000).to_string(), "100,000 cr");
        assert_eq!(Credits::new(1_000_000).to_string(), "1,000,000 cr");
    }
}
