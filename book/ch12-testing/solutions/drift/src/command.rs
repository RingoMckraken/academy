//! Player commands: the text typed at Drift's prompt, parsed into a `Command`.
//!
//! Grammar (keywords are case-insensitive, words are whitespace-separated):
//!
//! ```text
//! buy <qty> <commodity>      qty = a number or `all`
//! sell <qty> <commodity>
//! go <system name...>         the name may contain spaces
//! wait [ticks]                default 1; must be >= 1
//! ship <id>                   select a ship by number
//! routes                      the best trades from here
//! help
//! quit | exit
//! ```

use std::fmt;

use crate::domain::{Commodity, ShipId, UnknownCommodity};
use crate::sim::Speed;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantity {
    Exactly(u32),
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Buy {
        quantity: Quantity,
        commodity: Commodity,
    },
    Sell {
        quantity: Quantity,
        commodity: Commodity,
    },
    Go {
        destination: String,
    },
    Wait {
        ticks: u32,
    },
    SelectShip(ShipId),
    /// Show the best trades from where the selected ship is docked.
    Routes,
    /// `pause`, `resume`, or `speed 0|1|4`: how fast the simulation runs.
    Speed(Speed),
    Help,
    Quit,
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Quantity::Exactly(n) => write!(f, "{n}"),
            Quantity::All => f.write_str("all"),
        }
    }
}

/// The command as the player would type it, in a canonical form: the
/// parser reads this text back to the same command.
///
/// ```text
/// parse_command(&command.to_string()) == Ok(command)
/// ```
///
/// That sentence is a *property*: it should hold for every command, not
/// just the ones in a unit test. Chapter 12's tests check it with
/// generated commands. The journal (`crate::journal`) relies on it.
impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Command::Buy {
                quantity,
                commodity,
            } => write!(f, "buy {quantity} {}", commodity.name().to_lowercase()),
            Command::Sell {
                quantity,
                commodity,
            } => write!(f, "sell {quantity} {}", commodity.name().to_lowercase()),
            Command::Go { destination } => write!(f, "go {destination}"),
            Command::Wait { ticks } => write!(f, "wait {ticks}"),
            Command::SelectShip(id) => write!(f, "ship {}", id.0),
            Command::Routes => f.write_str("routes"),
            Command::Speed(Speed::Paused) => f.write_str("pause"),
            Command::Speed(Speed::Normal) => f.write_str("resume"),
            Command::Speed(Speed::Fast) => f.write_str("speed 4"),
            Command::Help => f.write_str("help"),
            Command::Quit => f.write_str("quit"),
        }
    }
}

// The messages moved here from Chapter 3's `describe_parse_error`. An
// error's Display lives with the error, so every caller gets the same text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    /// Nothing but whitespace.
    #[error("nothing to do")]
    Empty,
    /// The first word isn't a command. Holds that word as typed.
    #[error("unknown command '{0}' (try `help`)")]
    UnknownCommand(String),
    /// e.g. `buy 5` -> `{ command: "buy", expected: "commodity" }`
    #[error("`{command}` needs a {expected}")]
    MissingArgument {
        command: &'static str,
        expected: &'static str,
    },
    /// Extra words after a complete command. Holds the first extra word.
    #[error("`{command}` doesn't take '{found}'")]
    UnexpectedArgument {
        command: &'static str,
        found: String,
    },
    /// Holds the text that should have been a (positive) number.
    #[error("'{0}' is not a positive number")]
    InvalidNumber(String),
    /// Holds the text that should have been a commodity name.
    #[error("unknown commodity '{0}'")]
    UnknownCommodity(String),
}

pub fn parse_command(input: &str) -> Result<Command, ParseError> {
    let words: Vec<&str> = input.split_whitespace().collect();

    // Slice patterns split off the keyword; `rest` is the argument slice.
    let [keyword, rest @ ..] = words.as_slice() else {
        return Err(ParseError::Empty);
    };
    let keyword = keyword.to_ascii_lowercase();

    // One arm per command. Matching on `(&str, &[&str])` lets each arm say
    // which argument shapes it accepts.
    match (keyword.as_str(), rest) {
        ("buy", args) => {
            let (quantity, commodity) = parse_cargo_args("buy", args)?;
            Ok(Command::Buy {
                quantity,
                commodity,
            })
        }
        ("sell", args) => {
            let (quantity, commodity) = parse_cargo_args("sell", args)?;
            Ok(Command::Sell {
                quantity,
                commodity,
            })
        }
        ("go", []) => Err(ParseError::MissingArgument {
            command: "go",
            expected: "system name",
        }),
        // `join` allocates a String, which Command::Go owns.
        ("go", name) => Ok(Command::Go {
            destination: name.join(" "),
        }),
        ("wait", []) => Ok(Command::Wait { ticks: 1 }),
        ("wait", [n]) => Ok(Command::Wait {
            ticks: parse_positive(n)?,
        }),
        ("wait", [_, extra, ..]) => Err(unexpected("wait", extra)),
        ("ship", []) => Err(ParseError::MissingArgument {
            command: "ship",
            expected: "ship id",
        }),
        ("ship", [id]) => Ok(Command::SelectShip(ShipId(parse_number(id)?))),
        ("ship", [_, extra, ..]) => Err(unexpected("ship", extra)),
        ("routes", []) => Ok(Command::Routes),
        ("routes", [extra, ..]) => Err(unexpected("routes", extra)),
        ("pause", []) => Ok(Command::Speed(Speed::Paused)),
        ("pause", [extra, ..]) => Err(unexpected("pause", extra)),
        ("resume", []) => Ok(Command::Speed(Speed::Normal)),
        ("resume", [extra, ..]) => Err(unexpected("resume", extra)),
        ("speed", []) => Err(ParseError::MissingArgument {
            command: "speed",
            expected: "speed (0, 1 or 4)",
        }),
        ("speed", [n]) => match *n {
            "0" => Ok(Command::Speed(Speed::Paused)),
            "1" => Ok(Command::Speed(Speed::Normal)),
            "4" => Ok(Command::Speed(Speed::Fast)),
            _ => Err(ParseError::InvalidNumber(n.to_string())),
        },
        ("speed", [_, extra, ..]) => Err(unexpected("speed", extra)),
        ("help", []) => Ok(Command::Help),
        ("help", [extra, ..]) => Err(unexpected("help", extra)),
        ("quit" | "exit", []) => Ok(Command::Quit),
        ("quit" | "exit", [extra, ..]) => Err(unexpected("quit", extra)),
        _ => Err(ParseError::UnknownCommand(words[0].to_string())),
    }
}

/// `<qty> <commodity>` for buy/sell.
fn parse_cargo_args(
    command: &'static str,
    args: &[&str],
) -> Result<(Quantity, Commodity), ParseError> {
    match args {
        [] => Err(ParseError::MissingArgument {
            command,
            expected: "quantity",
        }),
        [_] => Err(ParseError::MissingArgument {
            command,
            expected: "commodity",
        }),
        [qty, commodity] => {
            let quantity = if qty.eq_ignore_ascii_case("all") {
                Quantity::All
            } else {
                Quantity::Exactly(parse_positive(qty)?)
            };
            // `parse` goes through Commodity's FromStr impl.
            let commodity: Commodity = commodity
                .parse()
                .map_err(|e: UnknownCommodity| ParseError::UnknownCommodity(e.0))?;
            Ok((quantity, commodity))
        }
        [_, _, extra, ..] => Err(unexpected(command, extra)),
    }
}

fn parse_number(text: &str) -> Result<u32, ParseError> {
    text.parse()
        .map_err(|_| ParseError::InvalidNumber(text.to_string()))
}

fn parse_positive(text: &str) -> Result<u32, ParseError> {
    match parse_number(text)? {
        0 => Err(ParseError::InvalidNumber(text.to_string())),
        n => Ok(n),
    }
}

fn unexpected(command: &'static str, found: &str) -> ParseError {
    ParseError::UnexpectedArgument {
        command,
        found: found.to_string(),
    }
}
