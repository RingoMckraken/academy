//! # Drill 4: `thiserror` (reference solution)

use std::collections::HashMap;
use std::num::ParseIntError;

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
    // `{0:?}` would print the line with Debug's quotes and escapes. Writing
    // the quotes into the format string keeps them literal.
    #[error("expected \"<from> <to> <amount>\", got \"{0}\"")]
    Malformed(String),

    #[error("no account named {0}")]
    UnknownAccount(String),

    #[error("insufficient funds: balance {balance}, needed {needed}")]
    Insufficient { balance: u64, needed: u64 },

    // #[from] implies #[source]: source() returns the ParseIntError, and the
    // message doesn't repeat it.
    #[error("invalid amount")]
    BadAmount(#[from] ParseIntError),

    // transparent: this variant is a pure pass-through, so Display and
    // source() both delegate to the AuditError.
    #[error(transparent)]
    Audit(#[from] AuditError),
}

#[derive(Debug, Default)]
pub struct Ledger {
    pub balances: HashMap<String, u64>,
}

pub fn apply(ledger: &mut Ledger, line: &str) -> Result<(), LedgerError> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [from, to, amount] = words.as_slice() else {
        return Err(LedgerError::Malformed(line.to_string()));
    };
    let amount: u64 = amount.parse()?; // ParseIntError -> LedgerError::BadAmount
    audit(amount)?; // AuditError -> LedgerError::Audit

    // Read both balances (copies of u64s) before writing anything.
    let balance = *ledger
        .balances
        .get(*from)
        .ok_or_else(|| LedgerError::UnknownAccount(from.to_string()))?;
    if !ledger.balances.contains_key(*to) {
        return Err(LedgerError::UnknownAccount(to.to_string()));
    }
    if balance < amount {
        return Err(LedgerError::Insufficient {
            balance,
            needed: amount,
        });
    }

    // Everything is validated, so the writes can't fail. Two separate `get_mut`
    // calls: each borrow ends before the next starts. (from == to works too:
    // subtract, then add back.)
    *ledger.balances.get_mut(*from).expect("checked above") -= amount;
    *ledger.balances.get_mut(*to).expect("checked above") += amount;
    Ok(())
}
