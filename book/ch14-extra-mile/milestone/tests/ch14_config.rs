//! Chapter 14 acceptance tests: settings from four layers.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//! What's fixed is what a *player* sees: the `drift.toml` keys, the
//! environment variable names, the command-line flags, and which layer
//! wins. How you represent and merge them is up to you.
//!
//! ```text
//! built-in defaults  <  drift.toml  <  environment variables  <  command-line flags
//! ```

mod adapter {
    use std::path::PathBuf;
    use std::time::Duration;

    use clap::Parser;
    use drift::cli::Cli;
    use drift::config::{ConfigFile, Settings};
    use drift::sim::Speed;

    /// Every setting, after layering. Fill it from whatever your resolved
    /// settings type looks like.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Resolved {
        pub save: PathBuf,
        pub galaxy: Option<PathBuf>,
        pub seed: Option<u64>,
        pub speed: Speed,
        pub tick: Duration,
        pub autosave_every: u64,
        pub color: bool,
        pub keys: PathBuf,
        pub sync_url: Option<String>,
        pub sync_token: Option<String>,
    }

    /// Resolve settings from the text of `drift.toml`, a set of
    /// environment variables, and command-line arguments (without the
    /// program name). Any layer can fail; the error text is checked only
    /// for the details a player needs to fix it.
    pub fn resolve(toml: &str, env: &[(&str, &str)], args: &[&str]) -> Result<Resolved, String> {
        let file = ConfigFile::parse(toml, "drift.toml").map_err(|e| e.to_string())?;
        let cli = Cli::try_parse_from(std::iter::once("drift").chain(args.iter().copied()))
            .map_err(|e| e.to_string())?;
        let lookup = |name: &str| {
            env.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        };
        let s = Settings::resolve(&file, lookup, &cli).map_err(|e| e.to_string())?;
        Ok(Resolved {
            save: s.save,
            galaxy: s.galaxy,
            seed: s.seed,
            speed: s.sim.speed,
            tick: s.sim.tick,
            autosave_every: s.sim.autosave_every,
            color: s.color,
            keys: s.keys,
            sync_url: s.sync_url,
            sync_token: s.sync_token,
        })
    }
}

use std::path::PathBuf;
use std::time::Duration;

use adapter::{Resolved, resolve};
use drift::sim::Speed;

fn ok(toml: &str, env: &[(&str, &str)], args: &[&str]) -> Resolved {
    resolve(toml, env, args).unwrap_or_else(|e| panic!("expected settings, got error:\n{e}"))
}

fn err(toml: &str, env: &[(&str, &str)], args: &[&str]) -> String {
    match resolve(toml, env, args) {
        Ok(settings) => panic!("expected an error, got {settings:#?}"),
        Err(e) => e,
    }
}

/// A file that sets everything.
const FULL: &str = r#"
[game]
save = "games/one.db"
galaxy = "maps/big.galaxy"
seed = 7

[sim]
speed = "fast"
tick_ms = 250
autosave_every = 30

[ui]
color = false
keys = "my-keys.conf"

[sync]
url = "libsql://example.invalid"
"#;

// ---------------------------------------------------------------------
// Layer 1: defaults

#[test]
fn with_nothing_set_the_defaults_are_the_game_as_it_was() {
    let s = ok("", &[], &[]);
    assert_eq!(s.save, PathBuf::from("drift.db"));
    assert_eq!(s.keys, PathBuf::from("keys.conf"));
    assert_eq!(s.galaxy, None);
    assert_eq!(s.seed, None, "no seed: pick one from the clock");
    assert_eq!(s.speed, Speed::Normal);
    assert_eq!(s.tick, Duration::from_secs(1));
    assert_eq!(s.autosave_every, 10);
    assert!(s.color);
    assert_eq!(s.sync_url, None);
    assert_eq!(s.sync_token, None);
}

// ---------------------------------------------------------------------
// Layer 2: drift.toml

#[test]
fn the_file_can_set_every_setting() {
    let s = ok(FULL, &[], &[]);
    assert_eq!(s.save, PathBuf::from("games/one.db"));
    assert_eq!(s.galaxy, Some(PathBuf::from("maps/big.galaxy")));
    assert_eq!(s.seed, Some(7));
    assert_eq!(s.speed, Speed::Fast);
    assert_eq!(s.tick, Duration::from_millis(250));
    assert_eq!(s.autosave_every, 30);
    assert!(!s.color);
    assert_eq!(s.keys, PathBuf::from("my-keys.conf"));
    assert_eq!(s.sync_url.as_deref(), Some("libsql://example.invalid"));
}

#[test]
fn any_section_or_key_can_be_left_out() {
    let s = ok("[sim]\nspeed = \"paused\"\n", &[], &[]);
    assert_eq!(s.speed, Speed::Paused);
    assert_eq!(
        s.tick,
        Duration::from_secs(1),
        "untouched keys keep their defaults"
    );
    assert_eq!(s.save, PathBuf::from("drift.db"));
}

#[test]
fn every_speed_name_is_accepted() {
    for (name, speed) in [
        ("paused", Speed::Paused),
        ("normal", Speed::Normal),
        ("fast", Speed::Fast),
    ] {
        let s = ok(&format!("[sim]\nspeed = \"{name}\"\n"), &[], &[]);
        assert_eq!(s.speed, speed, "{name}");
    }
}

#[test]
fn a_misspelled_key_is_an_error_naming_it_and_its_line() {
    // Silently ignoring `colour` would leave the player wondering why
    // the setting does nothing.
    let e = err("[ui]\n\ncolour = false\n", &[], &[]);
    assert!(e.contains("colour"), "{e}");
    assert!(e.contains("line 3"), "{e}");
}

#[test]
fn an_unknown_section_is_an_error() {
    let e = err("[graphics]\nfps = 60\n", &[], &[]);
    assert!(e.contains("graphics"), "{e}");
}

#[test]
fn a_value_of_the_wrong_type_is_an_error_naming_its_line() {
    let e = err("[game]\nseed = \"lucky\"\n", &[], &[]);
    assert!(e.contains("line 2"), "{e}");
}

#[test]
fn an_unknown_speed_is_an_error() {
    let e = err("[sim]\nspeed = \"ludicrous\"\n", &[], &[]);
    assert!(e.contains("ludicrous"), "{e}");
}

#[test]
fn a_zero_tick_is_refused() {
    // A tick of zero would make the simulation spin as fast as it can.
    let e = err("[sim]\ntick_ms = 0\n", &[], &[]);
    assert!(e.contains("tick_ms"), "{e}");
}

#[test]
fn a_sync_token_in_the_file_is_refused() {
    // Secrets don't go in files that get committed and shared. The token
    // comes from the environment only.
    let e = err(
        "[sync]\nurl = \"libsql://x.invalid\"\ntoken = \"secret\"\n",
        &[],
        &[],
    );
    assert!(e.contains("token"), "{e}");
}

// ---------------------------------------------------------------------
// Layer 3: the environment

#[test]
fn environment_variables_override_the_file() {
    let env = [
        ("DRIFT_SAVE", "env.db"),
        ("DRIFT_SEED", "99"),
        ("DRIFT_SYNC_URL", "libsql://env.invalid"),
    ];
    let s = ok(FULL, &env, &[]);
    assert_eq!(s.save, PathBuf::from("env.db"));
    assert_eq!(s.seed, Some(99));
    assert_eq!(s.sync_url.as_deref(), Some("libsql://env.invalid"));
    assert_eq!(
        s.speed,
        Speed::Fast,
        "what the environment doesn't set, the file still does"
    );
}

#[test]
fn the_sync_token_comes_from_the_environment() {
    let s = ok("", &[("DRIFT_SYNC_TOKEN", "abc123")], &[]);
    assert_eq!(s.sync_token.as_deref(), Some("abc123"));
}

#[test]
fn no_color_turns_color_off_unless_it_is_empty() {
    // https://no-color.org
    assert!(!ok("", &[("NO_COLOR", "1")], &[]).color);
    assert!(ok("", &[("NO_COLOR", "")], &[]).color);
}

#[test]
fn empty_environment_variables_count_as_unset() {
    let s = ok(FULL, &[("DRIFT_SAVE", ""), ("DRIFT_SEED", "")], &[]);
    assert_eq!(s.save, PathBuf::from("games/one.db"));
    assert_eq!(s.seed, Some(7));
}

#[test]
fn a_bad_seed_in_the_environment_is_an_error_naming_the_variable() {
    let e = err("", &[("DRIFT_SEED", "abc")], &[]);
    assert!(e.contains("DRIFT_SEED"), "{e}");
    assert!(e.contains("abc"), "{e}");
}

// ---------------------------------------------------------------------
// Layer 4: the command line

#[test]
fn flags_override_the_environment_and_the_file() {
    let env = [("DRIFT_SAVE", "env.db"), ("DRIFT_SEED", "99")];
    let args = [
        "--save",
        "flag.db",
        "--seed",
        "3",
        "--speed",
        "paused",
        "--no-color",
    ];
    let s = ok("[ui]\ncolor = true\n", &env, &args);
    assert_eq!(s.save, PathBuf::from("flag.db"));
    assert_eq!(s.seed, Some(3));
    assert_eq!(s.speed, Speed::Paused);
    assert!(!s.color);
}

#[test]
fn flags_work_after_a_subcommand_too() {
    let s = ok("", &[], &["export", "--save", "other.db"]);
    assert_eq!(s.save, PathBuf::from("other.db"));
}

#[test]
fn a_galaxy_named_on_the_command_line_beats_the_file() {
    let s = ok(FULL, &[], &["play", "cli.galaxy"]);
    assert_eq!(s.galaxy, Some(PathBuf::from("cli.galaxy")));
}

#[test]
fn leaving_a_flag_out_leaves_the_lower_layers_alone() {
    let s = ok(FULL, &[("DRIFT_SEED", "99")], &["play"]);
    assert_eq!(s.seed, Some(99));
    assert_eq!(s.galaxy, Some(PathBuf::from("maps/big.galaxy")));
    assert!(!s.color, "no --no-color flag doesn't mean color = true");
}

#[test]
fn a_bad_flag_value_is_an_error() {
    let e = err("", &[], &["--seed", "many"]);
    assert!(e.contains("many"), "{e}");
}
