//! The command line, declared with `clap`'s derive API.
//!
//! The struct *is* the specification: clap generates the parser, `--help`
//! (from the doc comments), `--version`, and error messages with
//! suggestions ("did you mean 'export'?") from it.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::config::SpeedSetting;

/// A terminal space-trading game.
///
/// With no command, plays: resumes the saved game, or starts a new one.
#[derive(Debug, Clone, PartialEq, Parser)]
#[command(name = "drift", version)]
pub struct Cli {
    /// Read settings from this file (default: drift.toml, if it exists).
    // `global = true`: accepted before or after the subcommand.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// The save file.
    #[arg(long, global = true, value_name = "PATH")]
    pub save: Option<PathBuf>,

    /// Seed for a new game (and for `replay`).
    #[arg(long, global = true)]
    pub seed: Option<u64>,

    /// How fast time runs at the start.
    #[arg(long, global = true, value_enum)]
    pub speed: Option<SpeedSetting>,

    /// No colors, whatever the config says.
    #[arg(long, global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Option<CliCommand>,
}

#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum CliCommand {
    /// Play: resume the saved game, or start a new one from GALAXY.
    Play {
        /// A galaxy file to start a new game from.
        galaxy: Option<PathBuf>,
    },
    /// Write the saved game as JSON.
    Export {
        /// Where to write it. `-` means standard output.
        #[arg(long, short, default_value = "-")]
        out: PathBuf,
    },
    /// Replace the saved game with one exported earlier.
    Import {
        /// The JSON file to read.
        file: PathBuf,
        /// Replace an existing saved game.
        #[arg(long)]
        force: bool,
    },
    /// Replay a journal on a new game and print the final world.
    Replay {
        /// The journal to replay.
        journal: PathBuf,
        /// Start from this galaxy file instead of the built-in one.
        #[arg(long)]
        galaxy: Option<PathBuf>,
    },
    /// Sync the save file with the remote database now.
    // Only exists in builds with the `sync` feature: without it, `drift
    // sync` is an unknown command, and `--help` doesn't list it.
    #[cfg(feature = "sync")]
    Sync,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// clap checks the declaration itself (conflicting names, a required
    /// argument after an optional one...) and panics on mistakes. Do it in
    /// a test, so a mistake fails here rather than when a player runs it.
    #[test]
    fn the_declaration_is_valid() {
        Cli::command().debug_assert();
    }
}
