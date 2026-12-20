//! # Drill 3: a command line with clap's derive API
//!
//! `freight`: a small tool for booking cargo. The types below *are* the
//! interface: clap reads the attributes and doc comments and generates
//! the parser, `--help`, and the error messages.

use clap::{ArgAction, Parser, Subcommand, ValueEnum};

/// Book freight between star systems.
#[derive(Debug, Clone, PartialEq, Parser)]
#[command(name = "freight", version)]
pub struct Freight {
    /// More detail. Repeat for even more: -vv.
    // `Count`: `-v -v` or `-vv` gives 2. `global`: allowed after the
    // subcommand too (`freight list -v`).
    #[arg(short, long, global = true, action = ArgAction::Count)]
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
        /// How many units.
        #[arg(short, long, default_value_t = 1)]
        qty: u32,
        #[arg(long, value_enum, default_value_t = Priority::Normal)]
        priority: Priority,
        /// Only between these ticks, written `START..END`.
        #[arg(long, value_parser = parse_window)]
        window: Option<Window>,
    },
    /// List shipments.
    List {
        /// Only mine.
        #[arg(long, conflicts_with = "all")]
        mine: bool,
        /// Include finished ones.
        #[arg(long)]
        all: bool,
    },
    /// Cancel shipments by id.
    Cancel {
        /// One or more shipment ids.
        #[arg(required = true)]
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

/// Parse `START..END`, where `START < END`. clap shows the `Err` text in
/// its usage error, after "invalid value 'x' for '--window <WINDOW>':".
pub fn parse_window(text: &str) -> Result<Window, String> {
    let (start, end) = text
        .split_once("..")
        .ok_or_else(|| format!("expected START..END, like 3..7, not {text:?}"))?;
    let number = |part: &str| {
        part.trim()
            .parse::<u64>()
            .map_err(|_| format!("{part:?} is not a tick number"))
    };
    let window = Window {
        start: number(start)?,
        end: number(end)?,
    };
    if window.start >= window.end {
        return Err(format!(
            "the window {text} is empty: START must be below END"
        ));
    }
    Ok(window)
}

/// Parse arguments (without the program name), as `main` would, but
/// returning clap's message instead of printing it and exiting.
pub fn parse(args: &[&str]) -> Result<Freight, String> {
    Freight::try_parse_from(std::iter::once("freight").chain(args.iter().copied()))
        .map_err(|e| e.to_string())
}

/// One line saying what the command will do:
///
/// - `book 5 Water (urgent, ticks 3..7)`, or `book 1 Fuel (normal)`
/// - `list mine`, `list all`, or just `list` (`--mine` and `--all`
///   conflict, so never both)
/// - `cancel 3 shipments` / `cancel 1 shipment`
///
/// Then, if `verbose > 0`, ` [verbose 2]` on the end.
pub fn describe(cli: &Freight) -> String {
    let mut line = match &cli.job {
        Job::Book {
            commodity,
            qty,
            priority,
            window,
        } => {
            let priority = format!("{priority:?}").to_lowercase();
            match window {
                Some(w) => format!(
                    "book {qty} {commodity} ({priority}, ticks {}..{})",
                    w.start, w.end
                ),
                None => format!("book {qty} {commodity} ({priority})"),
            }
        }
        Job::List { mine: true, .. } => "list mine".to_string(),
        Job::List { all: true, .. } => "list all".to_string(),
        Job::List { .. } => "list".to_string(),
        Job::Cancel { ids } => match ids.len() {
            1 => "cancel 1 shipment".to_string(),
            n => format!("cancel {n} shipments"),
        },
    };
    if cli.verbose > 0 {
        line.push_str(&format!(" [verbose {}]", cli.verbose));
    }
    line
}
