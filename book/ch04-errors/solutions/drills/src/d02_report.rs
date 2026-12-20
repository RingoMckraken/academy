//! # Drill 2: walking the `source()` chain (reference solution)

use std::error::Error;

// `successors(first, next)` yields first, next(first), next(next(first)), ...
// and stops at the first `None`. `Error::source` is exactly that "next".
//
// The closure receives a *reference to* the item: `&&'a dyn Error`. Calling
// `e.source()` on that borrows through the outer, short-lived `&`, so the
// result can't outlive the closure call ("lifetime may not live long
// enough"). The pattern `|&e|` copies out the inner `&'a dyn Error` (shared
// references are Copy), and its `source()` lives for `'a`.
pub fn chain<'a>(err: &'a (dyn Error + 'static)) -> Vec<&'a (dyn Error + 'static)> {
    std::iter::successors(Some(err), |&e| e.source()).collect()
}

pub fn report(err: &(dyn Error + 'static)) -> String {
    chain(err)
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join(": ")
}

// The loop version. `while let` keeps going while there's a deeper cause.
pub fn root_cause<'a>(err: &'a (dyn Error + 'static)) -> &'a (dyn Error + 'static) {
    let mut current = err;
    while let Some(next) = current.source() {
        current = next;
    }
    current
}
