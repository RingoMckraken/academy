//! Chapter 14 acceptance tests: the command line.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//! The subcommands, their arguments and flags are fixed (they're what a
//! player types); how you declare them is up to you.

mod adapter {
    use std::path::PathBuf;

    use clap::{CommandFactory, Parser};
    use drift::cli::{Cli, CliCommand};

    /// What the player asked Drift to do.
    #[derive(Debug, Clone, PartialEq)]
    pub enum Invocation {
        Play {
            galaxy: Option<PathBuf>,
        },
        Export {
            out: PathBuf,
        },
        Import {
            file: PathBuf,
            force: bool,
        },
        Replay {
            journal: PathBuf,
            galaxy: Option<PathBuf>,
        },
    }

    /// Parse arguments (without the program name). On a usage error,
    /// return the message the player would see.
    pub fn parse(args: &[&str]) -> Result<Invocation, String> {
        let cli = Cli::try_parse_from(std::iter::once("drift").chain(args.iter().copied()))
            .map_err(|e| e.to_string())?;
        Ok(match cli.command {
            None => Invocation::Play { galaxy: None },
            Some(CliCommand::Play { galaxy }) => Invocation::Play { galaxy },
            Some(CliCommand::Export { out }) => Invocation::Export { out },
            Some(CliCommand::Import { file, force }) => Invocation::Import { file, force },
            Some(CliCommand::Replay { journal, galaxy }) => Invocation::Replay { journal, galaxy },
            #[allow(unreachable_patterns)]
            Some(other) => panic!("not part of this test: {other:?}"),
        })
    }

    /// The full `--help` text.
    pub fn help() -> String {
        Cli::command().render_long_help().to_string()
    }

    /// Panic if the declaration itself is inconsistent. With clap, that's
    /// `Cli::command().debug_assert()`.
    pub fn check_declaration() {
        Cli::command().debug_assert();
    }
}

use std::path::PathBuf;

use adapter::{Invocation, parse};

fn ok(args: &[&str]) -> Invocation {
    parse(args).unwrap_or_else(|e| panic!("{args:?} should parse:\n{e}"))
}

fn err(args: &[&str]) -> String {
    match parse(args) {
        Ok(what) => panic!("{args:?} should be a usage error, got {what:?}"),
        Err(e) => e,
    }
}

#[test]
fn the_declaration_is_consistent() {
    adapter::check_declaration();
}

#[test]
fn no_command_means_play() {
    assert_eq!(ok(&[]), Invocation::Play { galaxy: None });
    assert_eq!(ok(&["play"]), Invocation::Play { galaxy: None });
}

#[test]
fn play_takes_an_optional_galaxy_file() {
    assert_eq!(
        ok(&["play", "maps/big.galaxy"]),
        Invocation::Play {
            galaxy: Some(PathBuf::from("maps/big.galaxy"))
        }
    );
}

#[test]
fn export_writes_to_standard_output_unless_told_otherwise() {
    assert_eq!(
        ok(&["export"]),
        Invocation::Export {
            out: PathBuf::from("-")
        }
    );
    for flag in ["--out", "-o"] {
        assert_eq!(
            ok(&["export", flag, "save.json"]),
            Invocation::Export {
                out: PathBuf::from("save.json")
            },
            "{flag}"
        );
    }
}

#[test]
fn import_needs_a_file_and_takes_force() {
    assert_eq!(
        ok(&["import", "save.json"]),
        Invocation::Import {
            file: PathBuf::from("save.json"),
            force: false
        }
    );
    assert_eq!(
        ok(&["import", "save.json", "--force"]),
        Invocation::Import {
            file: PathBuf::from("save.json"),
            force: true
        }
    );
    let e = err(&["import"]);
    assert!(e.to_lowercase().contains("required"), "{e}");
}

#[test]
fn replay_takes_a_journal_and_an_optional_galaxy() {
    assert_eq!(
        ok(&["replay", "game.journal"]),
        Invocation::Replay {
            journal: PathBuf::from("game.journal"),
            galaxy: None
        }
    );
    assert_eq!(
        ok(&["replay", "game.journal", "--galaxy", "g.galaxy"]),
        Invocation::Replay {
            journal: PathBuf::from("game.journal"),
            galaxy: Some(PathBuf::from("g.galaxy"))
        }
    );
}

#[test]
fn a_misspelled_command_suggests_the_right_one() {
    let e = err(&["exprot"]);
    assert!(e.contains("exprot"), "{e}");
    assert!(e.contains("export"), "should suggest `export`:\n{e}");
}

#[test]
fn an_unknown_flag_is_an_error() {
    let e = err(&["--colour"]);
    assert!(e.contains("--colour"), "{e}");
}

#[test]
fn help_lists_every_command_and_global_flag() {
    let help = adapter::help();
    for word in [
        "play",
        "export",
        "import",
        "replay",
        "--config",
        "--save",
        "--seed",
        "--speed",
        "--no-color",
    ] {
        assert!(help.contains(word), "--help should mention {word}:\n{help}");
    }
}
