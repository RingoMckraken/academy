//! A record of every order that changed the world, and a way to play it
//! back.
//!
//! The simulation is deterministic: given the same starting world and the
//! same orders at the same ticks, `World::advance` and `orders::apply`
//! always produce the same result. So a game is fully described by its
//! starting world plus a short list of orders. Replaying that list
//! reproduces the game exactly. That's how you turn "it broke after an
//! hour of play" into a test that fails in a millisecond.
//!
//! The text format is meant to be read, diffed and edited by hand:
//!
//! ```text
//! drift-journal 1
//! at 0 ship 1: buy 5 water
//! at 0 ship 1: go vega
//! at 5 ship 1: sell all water
//! end 9
//! ```

use std::fmt::Write;

use crate::command::{Command, parse_command};
use crate::domain::{ShipId, World};
use crate::error::report;
use crate::orders;

const HEADER: &str = "drift-journal 1";

/// One order: which ship, what command, and the tick it was given at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub tick: u64,
    pub ship: ShipId,
    pub command: Command,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Journal {
    entries: Vec<Entry>,
    /// The tick the game had reached when the journal was taken. Replay
    /// runs on to here after the last order, so ticks that passed with no
    /// orders (the live simulation's clock) are part of the record too.
    end: u64,
}

/// A journal that couldn't be read. Line numbers are 1-based.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("line {line}: {message}")]
pub struct JournalError {
    pub line: usize,
    pub message: String,
}

/// A journal that doesn't fit the world it was replayed on.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReplayError {
    /// An order that succeeded when it was recorded failed on replay: the
    /// starting world was different, or the rules changed.
    #[error("line {line}: `{command}` diverged: {error}")]
    Diverged {
        line: usize,
        command: String,
        error: String,
    },
    #[error("line {line}: tick {tick} is before tick {now}")]
    OutOfOrder { line: usize, tick: u64, now: u64 },
}

impl Journal {
    pub fn new() -> Journal {
        Journal::default()
    }

    /// Record an order that has just *succeeded* at `tick`. Failed orders
    /// change nothing, so they aren't worth recording, and leaving them out
    /// means a replayed failure is a sign that something diverged.
    pub fn record(&mut self, tick: u64, ship: ShipId, command: Command) {
        self.entries.push(Entry {
            tick,
            ship,
            command,
        });
        self.end = self.end.max(tick);
    }

    /// Mark how far the game got.
    pub fn set_end(&mut self, tick: u64) {
        self.end = tick;
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn end(&self) -> u64 {
        self.end
    }

    /// The line an entry is on in `to_text`: after the header, 1-based.
    fn line_of(index: usize) -> usize {
        index + 2
    }

    pub fn to_text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        for e in &self.entries {
            // `Command`'s Display is the canonical text `parse_command`
            // reads back (a property Chapter 12's tests check).
            let _ = writeln!(out, "at {} ship {}: {}", e.tick, e.ship.0, e.command);
        }
        let _ = writeln!(out, "end {}", self.end);
        out
    }

    /// Read `to_text`'s format back. Blank lines and `#` comments are
    /// allowed, so a journal can be annotated when it's attached to a bug.
    pub fn parse(text: &str) -> Result<Journal, JournalError> {
        let mut journal = Journal::new();
        let mut seen_header = false;
        let mut seen_end = false;
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let err = |message: String| JournalError { line, message };
            let content = raw.split_once('#').map_or(raw, |(before, _)| before).trim();
            if content.is_empty() {
                continue;
            }
            if !seen_header {
                if content != HEADER {
                    return Err(err(format!("expected `{HEADER}`")));
                }
                seen_header = true;
                continue;
            }
            if seen_end {
                return Err(err("nothing may follow `end`".to_string()));
            }
            if let Some(tick) = content.strip_prefix("end ") {
                journal.end = tick
                    .trim()
                    .parse()
                    .map_err(|_| err(format!("bad tick '{}'", tick.trim())))?;
                seen_end = true;
                continue;
            }
            // at <tick> ship <id>: <command>
            let (head, command) = content
                .split_once(':')
                .ok_or_else(|| err("expected `at <tick> ship <id>: <command>`".to_string()))?;
            let [at, tick, ship, id] = head.split_whitespace().collect::<Vec<_>>()[..] else {
                return Err(err("expected `at <tick> ship <id>: <command>`".to_string()));
            };
            if at != "at" || ship != "ship" {
                return Err(err("expected `at <tick> ship <id>: <command>`".to_string()));
            }
            let tick: u64 = tick
                .parse()
                .map_err(|_| err(format!("bad tick '{tick}'")))?;
            let id: u32 = id.parse().map_err(|_| err(format!("bad ship id '{id}'")))?;
            let command = parse_command(command).map_err(|e| err(report(&e)))?;
            journal.entries.push(Entry {
                tick,
                ship: ShipId(id),
                command,
            });
        }
        if !seen_header {
            return Err(JournalError {
                line: 1,
                message: format!("expected `{HEADER}`"),
            });
        }
        if !seen_end {
            return Err(JournalError {
                line: text.lines().count().max(1),
                message: "missing `end <tick>`".to_string(),
            });
        }
        Ok(journal)
    }
}

/// Play `journal` on `world`: advance to each entry's tick, apply its
/// order, then advance to the journal's end.
///
/// Every recorded order succeeded when it was recorded, so a failure here
/// means the replay has *diverged*, and that's an error, not something
/// to skip.
pub fn replay(mut world: World, journal: &Journal) -> Result<World, ReplayError> {
    for (index, entry) in journal.entries().iter().enumerate() {
        let line = Journal::line_of(index);
        if entry.tick < world.current_tick() {
            return Err(ReplayError::OutOfOrder {
                line,
                tick: entry.tick,
                now: world.current_tick(),
            });
        }
        while world.current_tick() < entry.tick {
            world.advance();
        }
        orders::apply(&mut world, entry.ship, &entry.command).map_err(|e| {
            ReplayError::Diverged {
                line,
                command: entry.command.to_string(),
                error: report(&e),
            }
        })?;
    }
    while world.current_tick() < journal.end() {
        world.advance();
    }
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Quantity;
    use crate::domain::Commodity;

    fn sample() -> Journal {
        let mut journal = Journal::new();
        journal.record(
            0,
            ShipId(1),
            Command::Buy {
                quantity: Quantity::Exactly(5),
                commodity: Commodity::Water,
            },
        );
        journal.record(
            3,
            ShipId(2),
            Command::Go {
                destination: "Vega".to_string(),
            },
        );
        journal.set_end(9);
        journal
    }

    #[test]
    fn text_round_trips() {
        let journal = sample();
        let text = journal.to_text();
        assert_eq!(
            text,
            "drift-journal 1\nat 0 ship 1: buy 5 water\nat 3 ship 2: go Vega\nend 9\n"
        );
        assert_eq!(Journal::parse(&text), Ok(journal));
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let text = "# from bug #12\ndrift-journal 1\n\nat 0 ship 1: wait 2  # here\nend 4\n";
        let journal = Journal::parse(text).unwrap();
        assert_eq!(journal.entries().len(), 1);
        assert_eq!(journal.end(), 4);
    }

    #[test]
    fn errors_name_the_line() {
        let cases = [
            ("", 1),
            ("journal\n", 1),
            ("drift-journal 1\nat x ship 1: wait\nend 1\n", 2),
            ("drift-journal 1\nat 0 ship 1: fly\nend 1\n", 2),
            ("drift-journal 1\nat 0 ship 1: wait\n", 2),
            ("drift-journal 1\nend 1\nat 0 ship 1: wait\n", 3),
        ];
        for (text, line) in cases {
            let err = Journal::parse(text).unwrap_err();
            assert_eq!(err.line, line, "{text:?}: {err}");
        }
    }
}
