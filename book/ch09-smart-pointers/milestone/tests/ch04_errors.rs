//! Chapter 4 acceptance tests: error types.
//!
//! These pin *what* your errors can do (convert, chain, describe
//! themselves), not their exact wording. Messages are yours to write. The
//! tests only check that they carry the important numbers and don't leak
//! `Debug` output.

use std::error::Error;

use drift::command::{ParseError, parse_command};
use drift::domain::{
    CargoError, Credits, DepartError, StockError, TradeError, TransferError, TravelError,
    WalletError,
};
use drift::error::report;

/// Compiles only if `E` is a well-behaved error type: one that can go in a
/// `Box<dyn Error + Send + Sync>` or an `anyhow::Error`.
fn assert_error<E: Error + Send + Sync + 'static>() {}

#[test]
fn every_domain_error_is_a_real_error() {
    assert_error::<CargoError>();
    assert_error::<StockError>();
    assert_error::<DepartError>();
    assert_error::<TransferError>();
    assert_error::<TravelError>();
    assert_error::<WalletError>();
    assert_error::<TradeError>();
    assert_error::<ParseError>();
}

#[test]
fn conversions_exist_for_question_mark() {
    let cargo = CargoError::NotEnoughSpace {
        required: 5,
        available: 1,
    };
    let stock = StockError {
        requested: 5,
        available: 1,
    };
    assert_eq!(TransferError::from(cargo), TransferError::Cargo(cargo));
    assert_eq!(TransferError::from(stock), TransferError::Stock(stock));
    assert_eq!(
        TravelError::from(DepartError::NotDocked),
        TravelError::Depart(DepartError::NotDocked)
    );
    let transfer = TransferError::Cargo(cargo);
    assert_eq!(TradeError::from(transfer), TradeError::Transfer(transfer));
    assert_eq!(
        TradeError::from(WalletError::Overflow),
        TradeError::Wallet(WalletError::Overflow)
    );
}

/// No `Debug` leaking into user-facing text: no braces, no variant names.
fn assert_user_facing(message: &str, variant_name: &str) {
    assert!(!message.is_empty());
    assert!(
        !message.contains('{') && !message.contains(variant_name),
        "{message:?} looks like Debug output. Write a message for humans."
    );
}

#[test]
fn messages_carry_the_numbers() {
    let msg = CargoError::NotEnoughSpace {
        required: 48,
        available: 7,
    }
    .to_string();
    assert_user_facing(&msg, "NotEnoughSpace");
    assert!(msg.contains("48") && msg.contains('7'), "{msg}");

    let msg = CargoError::NotEnoughCargo {
        requested: 31,
        available: 4,
    }
    .to_string();
    assert_user_facing(&msg, "NotEnoughCargo");
    assert!(msg.contains("31") && msg.contains('4'), "{msg}");

    let msg = StockError {
        requested: 500,
        available: 120,
    }
    .to_string();
    assert_user_facing(&msg, "StockError");
    assert!(msg.contains("500") && msg.contains("120"), "{msg}");

    let msg = WalletError::InsufficientFunds {
        needed: Credits::new(1_500),
        available: Credits::new(200),
    }
    .to_string();
    assert_user_facing(&msg, "InsufficientFunds");
    assert!(
        msg.contains("1,500 cr") && msg.contains("200 cr"),
        "amounts should use Credits' Display: {msg}"
    );
}

#[test]
fn every_variant_has_a_message() {
    for (msg, name) in [
        (DepartError::NotDocked.to_string(), "NotDocked"),
        (DepartError::AlreadyThere.to_string(), "AlreadyThere"),
        (DepartError::ZeroTicks.to_string(), "ZeroTicks"),
        (WalletError::Overflow.to_string(), "Overflow"),
        (TradeError::PriceOverflow.to_string(), "PriceOverflow"),
    ] {
        assert_user_facing(&msg, name);
    }
}

#[test]
fn parse_errors_have_messages() {
    for input in ["", "fly", "buy", "buy 5 gold", "wait x", "quit now"] {
        let err = parse_command(input).unwrap_err();
        assert_user_facing(&err.to_string(), "ParseError");
    }
    let msg = parse_command("fly away").unwrap_err().to_string();
    assert!(msg.contains("fly"), "mention the word typed: {msg}");
}

#[test]
fn wrapped_errors_report_their_cause() {
    // Whether you use #[error(transparent)] or a context message with
    // #[source], the full report must include the inner error's message.
    let inner = CargoError::NotEnoughSpace {
        required: 48,
        available: 7,
    };
    let trade = TradeError::Transfer(TransferError::Cargo(inner));
    assert!(
        report(&trade).contains(&inner.to_string()),
        "report: {}",
        report(&trade)
    );
}

#[test]
fn report_joins_the_source_chain() {
    // A hand-made two-level chain, to pin the format.
    #[derive(Debug)]
    struct Outer(std::num::ParseIntError);
    impl std::fmt::Display for Outer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "could not read count")
        }
    }
    impl Error for Outer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            Some(&self.0)
        }
    }

    let err = Outer("x".parse::<u32>().unwrap_err());
    assert_eq!(
        report(&err),
        "could not read count: invalid digit found in string"
    );
    let single = "x".parse::<u32>().unwrap_err();
    assert_eq!(report(&single), "invalid digit found in string");
}
