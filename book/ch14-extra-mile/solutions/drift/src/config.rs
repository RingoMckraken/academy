//! Settings, from four layers. Each layer overrides the one before:
//!
//! ```text
//! built-in defaults  <  drift.toml  <  environment variables  <  command-line flags
//! ```
//!
//! The file is parsed into [`ConfigFile`], where every setting is an
//! `Option`: "not set here" is different from "set to the default".
//! [`Settings::resolve`] then layers everything into one [`Settings`]
//! with no `Option`s left except where "none" is a real value.
//!
//! Nothing here reads the process environment or the real command line.
//! Both are passed in, which is what makes every layer testable.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::cli::{Cli, CliCommand};
use crate::sim::{SimConfig, Speed};

/// The config file Drift looks for when `--config` isn't given.
pub const DEFAULT_CONFIG_FILE: &str = "drift.toml";

/// `drift.toml`, as written. Every field is optional.
///
/// `deny_unknown_fields` turns a typo (`colour = false`) into an error
/// naming the line, instead of a setting that's silently ignored.
/// `default` lets whole sections be left out.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ConfigFile {
    pub game: GameSection,
    pub sim: SimSection,
    pub ui: UiSection,
    pub sync: SyncSection,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct GameSection {
    pub save: Option<PathBuf>,
    pub galaxy: Option<PathBuf>,
    pub seed: Option<u64>,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SimSection {
    pub speed: Option<SpeedSetting>,
    /// Milliseconds of real time per tick at normal speed.
    pub tick_ms: Option<u64>,
    pub autosave_every: Option<u64>,
}

#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct UiSection {
    pub color: Option<bool>,
    pub keys: Option<PathBuf>,
}

/// Where to sync the save file to. There's deliberately no `token` field:
/// a secret in a config file ends up committed, shared or backed up.
/// The token comes only from `DRIFT_SYNC_TOKEN`.
#[derive(Debug, Default, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SyncSection {
    pub url: Option<String>,
}

/// The starting speed, as written in the file or on the command line.
/// Both `serde` and `clap` derive their parsing from the same enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum SpeedSetting {
    Paused,
    Normal,
    Fast,
}

impl From<SpeedSetting> for Speed {
    fn from(setting: SpeedSetting) -> Speed {
        match setting {
            SpeedSetting::Paused => Speed::Paused,
            SpeedSetting::Normal => Speed::Normal,
            SpeedSetting::Fast => Speed::Fast,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The TOML parser's message already names the line and column and
    /// shows the line, so it's passed through whole.
    #[error("{path}: {message}")]
    File { path: String, message: String },
    #[error("could not read {path}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("{name}={value:?}: {problem}")]
    Env {
        name: &'static str,
        value: String,
        problem: &'static str,
    },
    #[error("{0}")]
    Invalid(String),
}

impl ConfigFile {
    /// Parse the text of a config file. `path` is only used in messages.
    pub fn parse(text: &str, path: &str) -> Result<ConfigFile, ConfigError> {
        toml::from_str(text).map_err(|e| ConfigError::File {
            path: path.to_string(),
            message: e.to_string().trim_end().to_string(),
        })
    }

    /// Read and parse a config file. A missing file is an error only if
    /// it was asked for by name (`required`): the default file is
    /// optional.
    pub fn load(path: &Path, required: bool) -> Result<ConfigFile, ConfigError> {
        match std::fs::read_to_string(path) {
            Ok(text) => ConfigFile::parse(&text, &path.display().to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => {
                Ok(ConfigFile::default())
            }
            Err(source) => Err(ConfigError::Read {
                path: path.display().to_string(),
                source,
            }),
        }
    }
}

/// Every setting, resolved. What the game actually uses.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub save: PathBuf,
    /// Start a new game from this galaxy file instead of resuming.
    pub galaxy: Option<PathBuf>,
    /// `None`: pick one from the clock.
    pub seed: Option<u64>,
    pub sim: SimConfig,
    pub color: bool,
    pub keys: PathBuf,
    pub sync_url: Option<String>,
    pub sync_token: Option<String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            save: PathBuf::from("drift.db"),
            galaxy: None,
            seed: None,
            sim: SimConfig::default(),
            color: true,
            keys: PathBuf::from("keys.conf"),
            sync_url: None,
            sync_token: None,
        }
    }
}

impl Settings {
    /// Layer defaults, the file, the environment and the command line.
    ///
    /// `env` looks up an environment variable. In `main` it's
    /// `|name| std::env::var(name).ok()`; in tests, a closure over a list.
    pub fn resolve(
        file: &ConfigFile,
        env: impl Fn(&str) -> Option<String>,
        cli: &Cli,
    ) -> Result<Settings, ConfigError> {
        let mut s = Settings::default();

        // 2. The file.
        if let Some(save) = &file.game.save {
            s.save = save.clone();
        }
        s.galaxy = file.game.galaxy.clone();
        s.seed = file.game.seed;
        if let Some(speed) = file.sim.speed {
            s.sim.speed = speed.into();
        }
        if let Some(ms) = file.sim.tick_ms {
            if ms == 0 {
                return Err(ConfigError::Invalid(
                    "sim.tick_ms must be at least 1".to_string(),
                ));
            }
            s.sim.tick = Duration::from_millis(ms);
        }
        if let Some(every) = file.sim.autosave_every {
            s.sim.autosave_every = every;
        }
        if let Some(color) = file.ui.color {
            s.color = color;
        }
        if let Some(keys) = &file.ui.keys {
            s.keys = keys.clone();
        }
        s.sync_url = file.sync.url.clone();

        // 3. The environment.
        if let Some(save) = env("DRIFT_SAVE").filter(|v| !v.is_empty()) {
            s.save = PathBuf::from(save);
        }
        if let Some(seed) = env("DRIFT_SEED").filter(|v| !v.is_empty()) {
            s.seed = Some(seed.trim().parse().map_err(|_| ConfigError::Env {
                name: "DRIFT_SEED",
                value: seed.clone(),
                problem: "not a whole number",
            })?);
        }
        // https://no-color.org: set to anything but "" means no color.
        if env("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            s.color = false;
        }
        if let Some(url) = env("DRIFT_SYNC_URL").filter(|v| !v.is_empty()) {
            s.sync_url = Some(url);
        }
        s.sync_token = env("DRIFT_SYNC_TOKEN").filter(|v| !v.is_empty());

        // 4. The command line.
        if let Some(save) = &cli.save {
            s.save = save.clone();
        }
        if let Some(seed) = cli.seed {
            s.seed = Some(seed);
        }
        if let Some(speed) = cli.speed {
            s.sim.speed = speed.into();
        }
        if cli.no_color {
            s.color = false;
        }
        match &cli.command {
            Some(CliCommand::Play {
                galaxy: Some(galaxy),
            })
            | Some(CliCommand::Replay {
                galaxy: Some(galaxy),
                ..
            }) => s.galaxy = Some(galaxy.clone()),
            _ => {}
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_is_all_defaults() {
        assert_eq!(ConfigFile::parse("", "x").unwrap(), ConfigFile::default());
    }

    #[test]
    fn a_typo_names_the_line() {
        let err = ConfigFile::parse("[ui]\ncolour = false\n", "drift.toml").unwrap_err();
        let text = err.to_string();
        assert!(text.starts_with("drift.toml: "), "{text}");
        assert!(text.contains("line 2"), "{text}");
        assert!(text.contains("colour"), "{text}");
    }
}
