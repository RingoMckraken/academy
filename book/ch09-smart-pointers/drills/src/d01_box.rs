//! # Drill 1: `Box` and recursive types
//!
//! `cargo test -p ch09-drills --test d01_box`
//!
//! A price formula as a tree: `base * 2 + stock`. An enum that contains
//! itself has no fixed size (how big is a tree?), so the recursive parts
//! are boxed: a `Box<Formula>` is one pointer, whatever it points to.
//!
//! Try deleting a `Box` below and read the error (E0072, "recursive type
//! has infinite size"). Then put it back.

/// What a formula can refer to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub base: f64,
    pub stock: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Formula {
    Const(f64),
    Base,
    Stock,
    Add(Box<Formula>, Box<Formula>),
    Mul(Box<Formula>, Box<Formula>),
    /// The smaller of the two.
    Min(Box<Formula>, Box<Formula>),
}

impl Formula {
    /// Helpers so tests can write `Formula::plus(a, b)` instead of
    /// `Formula::Add(Box::new(a), Box::new(b))`. Given.
    pub fn plus(a: Formula, b: Formula) -> Formula {
        Formula::Add(Box::new(a), Box::new(b))
    }

    pub fn times(a: Formula, b: Formula) -> Formula {
        Formula::Mul(Box::new(a), Box::new(b))
    }

    pub fn min(a: Formula, b: Formula) -> Formula {
        Formula::Min(Box::new(a), Box::new(b))
    }

    /// Evaluate the formula. Recursion follows the tree's shape.
    pub fn eval(&self, inputs: Inputs) -> f64 {
        todo!()
    }

    /// The number of nodes in the tree.
    pub fn size(&self) -> usize {
        todo!()
    }

    /// Fold constants: any `Add`, `Mul` or `Min` whose two sides simplify
    /// to `Const` becomes a single `Const`. Also `x * 1` and `1 * x` become
    /// `x`, and `x + 0` and `0 + x` become `x`. Consumes `self`: the boxes
    /// you don't need are freed, and the ones you keep are moved, not copied.
    ///
    /// Moving out of a box is just `*boxed`, for example
    /// `Formula::Add(a, b) => { let a = a.simplify(); .. }`, where `a` is
    /// already a `Box<Formula>`, so `(*a).simplify()` or `a.simplify()`.
    pub fn simplify(self) -> Formula {
        todo!()
    }
}

/// Render as text, fully parenthesised: `((base * 2) + stock)`.
/// Constants print with `{}`, so `2.0` prints as `2` and `0.5` as `0.5`.
impl std::fmt::Display for Formula {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
