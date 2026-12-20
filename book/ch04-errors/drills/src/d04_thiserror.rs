//! # Drill 4: `thiserror`
//!
//! Drill 1 by hand took ~40 lines per error type. `#[derive(thiserror::Error)]`
//! generates the same `Display` and `Error` impls from attributes:
//!
//! | Attribute | Generates |
//! |-----------|-----------|
//! | `#[error("no account {0}")]` on a variant | `Display`. `{0}` / `{field}` refer to the variant's data. |
//! | `#[source]` on a field | `source()` returns that field |
//! | `#[from]` on a field | `#[source]` **plus** `impl From<ThatType> for YourError`, so `?` converts |
//! | `#[error(transparent)]` on a one-field variant | `Display` *and* `source()` forwarded to the inner error |
//!
//! Your job:
//! 1. Replace each `"TODO"` with the message given in its doc comment.
//! 2. Write `apply` using `?` on `.parse()` and on `audit()`. It won't
//!    compile until you add `#[from]` in the right two places. Let the
//!    compiler tell you where.
//!
//! Run: `cargo test -p ch04-drills --test d04_thiserror`

use std::collections::HashMap;
use std::num::ParseIntError;

/// Given, and finished. The auditor rejects suspiciously large transfers.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("audit flagged a transfer of {amount} (limit {limit})")]
pub struct AuditError {
    pub amount: u64,
    pub limit: u64,
}

pub const AUDIT_LIMIT: u64 = 10_000;

pub fn audit(amount: u64) -> Result<(), AuditError> {
    if amount > AUDIT_LIMIT {
        return Err(AuditError {
            amount,
            limit: AUDIT_LIMIT,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LedgerError {
    /// Message: `expected "<from> <to> <amount>", got "<line>"`
    /// (with the actual line in place of `<line>`, and the rest literal).
    #[error("TODO")]
    Malformed(String),

    /// Message: `no account named <name>`
    #[error("TODO")]
    UnknownAccount(String),

    /// Message: `insufficient funds: balance <balance>, needed <needed>`
    #[error("TODO")]
    Insufficient { balance: u64, needed: u64 },

    /// Message: `invalid amount`. The ParseIntError is the *source*, not part
    /// of the message.
    #[error("TODO")]
    BadAmount(ParseIntError),

    /// No message of its own: transparent. Shows the AuditError's message.
    #[error("TODO")]
    Audit(AuditError),
}

#[derive(Debug, Default)]
pub struct Ledger {
    pub balances: HashMap<String, u64>,
}

/// Apply one transfer line: `"<from> <to> <amount>"`, separated by whitespace.
///
/// Check in this order:
/// 1. exactly three words, or `Malformed(line)` with the line as given
/// 2. amount parses as `u64` (`?`, via `#[from]`)
/// 3. `audit(amount)?` (via `#[from]`)
/// 4. both accounts exist (`from` first), or `UnknownAccount(name)`
/// 5. `from` has enough, or `Insufficient`
///
/// Then move the money. On any error, no balance changes.
pub fn apply(ledger: &mut Ledger, line: &str) -> Result<(), LedgerError> {
    todo!()
}
