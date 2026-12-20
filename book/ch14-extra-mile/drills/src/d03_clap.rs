//! # Drill 3: a command line with clap's derive API
//!
//! `freight`: a small tool for booking cargo. The types below *are* the
//! interface: clap reads their attributes and doc comments and generates
//! the parser, `--help` and the error messages.
//!
//! The types compile, but their attributes are incomplete: the tests
//! say what the command line must accept. Mostly you'll add to the
//! `#[arg(...)]` and `#[command(...)]` attributes and doc comments.
//! Look things up in clap's derive tutorial:
//! <https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html>

use clap::{ArgAction, Parser, Subcommand, ValueEnum};

// TODO: `--help` should start with "Book freight between star systems."
// clap takes it from a doc comment.
#[derive(Debug, Clone, PartialEq, Parser)]
#[command(name = "freight", version)]
pub struct Freight {
    // TODO: `-v` or `--verbose`, repeatable (`-vv` is 2), and allowed
    // after the subcommand too (`freight list -v`). Look at
    // `ArgAction::Count` and `global`.
    #[arg(long)]
    pub verbose: u8,

    #[command(subcommand)]
    pub job: Job,
}

#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum Job {
    /// Book a shipment.
    Book {
        /// What to ship.
        commodity: String,
        // TODO: `-q`/`--qty`, 1 if not given.
        #[arg(long)]
        qty: u32,
        // TODO: `normal` if not given.
        #[arg(long)]
        priority: Priority,
        /// Only between these ticks, written `START..END`.
        #[arg(long, value_parser = parse_window)]
        window: Option<Window>,
    },
    /// List shipments.
    List {
        // TODO: `--mine` and `--all` can't be used together.
        /// Only mine.
        #[arg(long)]
        mine: bool,
        /// Include finished ones.
        #[arg(long)]
        all: bool,
    },
    /// Cancel shipments by id.
    Cancel {
        // TODO: at least one id is required.
        /// One or more shipment ids.
        ids: Vec<u32>,
    },
}

/// `ValueEnum`: clap accepts `low`, `normal` or `urgent`, lists them in
/// `--help`, and suggests the nearest on a typo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Priority {
    Low,
    Normal,
    Urgent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub start: u64,
    pub end: u64,
}

/// Parse `START..END` (spaces around the numbers are fine), where
/// `START < END`. clap shows the `Err` text in its usage error. For an
/// empty window, the message must include the text as given and the
/// phrase "START must be below END".
pub fn parse_window(text: &str) -> Result<Window, String> {
    todo!()
}

/// Parse arguments (without the program name), as `main` would, but
/// returning clap's message instead of printing it and exiting. Look at
/// `Parser::try_parse_from`, and remember that clap expects the program
/// name first.
pub fn parse(args: &[&str]) -> Result<Freight, String> {
    todo!()
}

/// One line saying what the command will do:
///
/// - `book 5 Water (urgent, ticks 3..7)`, or `book 1 Fuel (normal)`
/// - `list mine`, `list all`, or just `list`
/// - `cancel 3 shipments`, or `cancel 1 shipment`
///
/// Then, if `verbose > 0`, ` [verbose 2]` on the end.
pub fn describe(cli: &Freight) -> String {
    todo!()
}
