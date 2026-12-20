//! Drill 1: doc tests. The examples in these doc comments *are* the
//! tests: `cargo test --doc` compiles and runs every ```` ``` ```` block.
//! Documentation that's checked like this can't drift from the code.
//!
//! Three kinds of block appear below:
//!
//! - a plain block: must compile and run without panicking;
//! - `should_panic`: must panic;
//! - `compile_fail`: must **not** compile. That's how you test that the
//!   type system forbids something.
//!
//! ```
//! use ch12_drills::d01_doc_tests::Percent;
//!
//! let tax = Percent::new(15).unwrap();
//! assert_eq!(tax.of(200), 30);
//! assert_eq!(tax.to_string(), "15%");
//! ```

use std::fmt;
use std::str::FromStr;

/// A whole percentage, 0 to 100. The field is private, so the only way to
/// make one is through a constructor that checks the range:
///
/// ```compile_fail
/// use ch12_drills::d01_doc_tests::Percent;
/// let too_much = Percent(150); // error: the field is private
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Percent(u8);

impl Percent {
    /// `None` above 100.
    ///
    /// ```
    /// use ch12_drills::d01_doc_tests::Percent;
    /// assert!(Percent::new(100).is_some());
    /// assert!(Percent::new(101).is_none());
    /// ```
    pub fn new(value: u8) -> Option<Percent> {
        todo!()
    }

    pub fn value(self) -> u8 {
        todo!()
    }

    /// `part` out of `whole`, rounded down and capped at 100%.
    ///
    /// ```
    /// use ch12_drills::d01_doc_tests::Percent;
    /// assert_eq!(Percent::from_ratio(1, 3).value(), 33);
    /// assert_eq!(Percent::from_ratio(5, 4).value(), 100);
    /// ```
    ///
    /// # Panics
    /// If `whole` is 0: there's no percentage of nothing.
    ///
    /// TODO (drill): a `should_panic` doc example showing that panic.
    pub fn from_ratio(part: u64, whole: u64) -> Percent {
        todo!()
    }

    /// This percentage of `amount`, rounded down. Never overflows.
    ///
    /// ```
    /// use ch12_drills::d01_doc_tests::Percent;
    /// let half = Percent::new(50).unwrap();
    /// assert_eq!(half.of(7), 3);
    /// assert_eq!(half.of(u64::MAX), u64::MAX / 2);
    /// ```
    pub fn of(self, amount: u64) -> u64 {
        todo!()
    }

    /// What's left: 100% minus this.
    ///
    /// TODO (drill): write a doc example here, like the ones above.
    pub fn complement(self) -> Percent {
        todo!()
    }
}

impl fmt::Display for Percent {
    /// `45%`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Why a percentage didn't parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadPercent(pub String);

impl FromStr for Percent {
    type Err = BadPercent;

    /// `"45%"` or `"45"`, with surrounding spaces allowed.
    ///
    /// TODO (drill): a doc example with at least one text that parses and
    /// one that doesn't.
    fn from_str(text: &str) -> Result<Percent, BadPercent> {
        todo!()
    }
}
