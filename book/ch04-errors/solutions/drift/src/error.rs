//! Error reporting helpers.

use std::error::Error;

/// An error and all of its causes on one line, joined with `": "`:
/// `could not buy 500 Food: not enough in stock: asked for 500, 100 available`.
///
/// This is the user-facing form, and the UI log uses it. Errors' `Display`
/// impls show only their own layer, and `report` shows them all.
pub fn report(err: &(dyn Error + 'static)) -> String {
    let mut message = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}
