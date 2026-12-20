//! # Drill 2: walking the `source()` chain
//!
//! An error and its causes form a linked list: `err`, `err.source()`,
//! `err.source().source()`, ... A user-facing report prints the whole chain.
//! (anyhow's `{:#}` does exactly this, and drill 5 uses it.)
//!
//! The test file builds its own three-level chain to test against.
//!
//! About the signatures: `&'a (dyn Error + 'static)` has two lifetimes. `'a`
//! is how long the *borrow* lasts, and `'static` says the error type holds no
//! borrowed data (which `source()` requires). With two lifetimes in play, the
//! compiler won't guess which one the output borrows from, so `'a` is written
//! out. Chapter 7 is all about this. For now, read `'a` as "the output
//! borrows from `err`".
//!
//! Run: `cargo test -p ch04-drills --test d02_report`

use std::error::Error;

/// Every error in the chain, outermost first. `std::iter::successors` was
/// made for this: it takes a first item and a "next" function. A `while let`
/// loop works too. (If the compiler complains about lifetimes inside the
/// `successors` closure, check the exact type of the closure's argument.)
pub fn chain<'a>(err: &'a (dyn Error + 'static)) -> Vec<&'a (dyn Error + 'static)> {
    todo!()
}

/// The messages of the whole chain joined with `": "`:
/// `"could not load save: bad reading on line 2: invalid digit found in string"`.
pub fn report(err: &(dyn Error + 'static)) -> String {
    todo!()
}

/// The innermost error: the one whose `source()` is `None`.
pub fn root_cause<'a>(err: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
    todo!()
}
