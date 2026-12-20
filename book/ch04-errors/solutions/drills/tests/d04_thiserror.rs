// Copy of book/ch04-errors/drills/tests/d04_thiserror.rs, run against the solution crate.
use std::error::Error;

use ch04_drills_solution::d04_thiserror::*;

fn ledger() -> Ledger {
    let mut ledger = Ledger::default();
    ledger.balances.insert("ada".into(), 500);
    ledger.balances.insert("bo".into(), 50);
    ledger
}

#[test]
fn messages() {
    assert_eq!(
        LedgerError::Malformed("pay bo".into()).to_string(),
        r#"expected "<from> <to> <amount>", got "pay bo""#
    );
    assert_eq!(
        LedgerError::UnknownAccount("cy".into()).to_string(),
        "no account named cy"
    );
    assert_eq!(
        LedgerError::Insufficient {
            balance: 5,
            needed: 9
        }
        .to_string(),
        "insufficient funds: balance 5, needed 9"
    );
    let parse = "x".parse::<u64>().unwrap_err();
    assert_eq!(LedgerError::BadAmount(parse).to_string(), "invalid amount");
}

#[test]
fn sources() {
    let parse = "x".parse::<u64>().unwrap_err();
    let err = LedgerError::BadAmount(parse);
    assert_eq!(
        err.source().map(|s| s.to_string()),
        Some("invalid digit found in string".to_string())
    );
    assert!(LedgerError::UnknownAccount("x".into()).source().is_none());
}

#[test]
fn transparent_forwards_display_and_source() {
    let inner = AuditError {
        amount: 20_000,
        limit: 10_000,
    };
    let err = LedgerError::Audit(inner.clone());
    assert_eq!(err.to_string(), inner.to_string());
    assert!(
        err.source().is_none(),
        "transparent: source() is the inner error's source (none)"
    );
}

#[test]
fn transfers_move_money() {
    let mut l = ledger();
    apply(&mut l, "ada bo 200").unwrap();
    assert_eq!(l.balances["ada"], 300);
    assert_eq!(l.balances["bo"], 250);
    apply(&mut l, "  bo   ada  250 ").unwrap();
    assert_eq!(l.balances["bo"], 0);
}

#[test]
fn errors_in_order_and_nothing_changes() {
    let mut l = ledger();
    assert_eq!(
        apply(&mut l, "ada bo"),
        Err(LedgerError::Malformed("ada bo".into()))
    );
    assert!(matches!(
        apply(&mut l, "ada bo lots"),
        Err(LedgerError::BadAmount(_))
    ));
    assert_eq!(
        apply(&mut l, "nobody bo 99999"),
        Err(LedgerError::Audit(AuditError {
            amount: 99_999,
            limit: AUDIT_LIMIT
        })),
        "the audit runs before account lookup"
    );
    assert_eq!(
        apply(&mut l, "cy dee 1"),
        Err(LedgerError::UnknownAccount("cy".into()))
    );
    assert_eq!(
        apply(&mut l, "ada dee 1"),
        Err(LedgerError::UnknownAccount("dee".into()))
    );
    assert_eq!(
        apply(&mut l, "bo ada 51"),
        Err(LedgerError::Insufficient {
            balance: 50,
            needed: 51
        })
    );
    assert_eq!(l.balances["ada"], 500);
    assert_eq!(l.balances["bo"], 50);
}
