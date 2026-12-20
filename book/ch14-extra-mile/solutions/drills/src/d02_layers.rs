//! # Drill 2: layered configuration, by hand
//!
//! Every serious program merges settings from several places. Write the
//! merge yourself once, and the `Option`-everywhere shape of a config
//! layer stops looking odd: `None` means "this layer has no opinion".

use std::collections::HashMap;

/// One layer: a file, the environment, or the command line. Every field
/// is optional.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Partial {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub verbose: Option<bool>,
}

/// The merged result: nothing optional left.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub verbose: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    /// No layer set a required setting.
    Missing(&'static str),
    /// A setting's text didn't parse: which setting, and the text.
    Invalid { setting: String, value: String },
    /// A key or argument nobody understands.
    Unknown(String),
}

impl Partial {
    /// `over` wins wherever it has an opinion; `self` fills in the rest.
    pub fn merge(self, over: Partial) -> Partial {
        Partial {
            // `Option::or`: the first `Some`, else the second.
            host: over.host.or(self.host),
            port: over.port.or(self.port),
            verbose: over.verbose.or(self.verbose),
        }
    }

    /// Turn the merged layers into a `Config`. `host` is required; `port`
    /// defaults to 8080 and `verbose` to false.
    pub fn finish(self) -> Result<Config, ConfigError> {
        Ok(Config {
            host: self.host.ok_or(ConfigError::Missing("host"))?,
            port: self.port.unwrap_or(8080),
            verbose: self.verbose.unwrap_or(false),
        })
    }
}

/// Merge any number of layers, lowest priority first.
pub fn resolve(layers: impl IntoIterator<Item = Partial>) -> Result<Config, ConfigError> {
    layers
        .into_iter()
        .fold(Partial::default(), Partial::merge)
        .finish()
}

/// Read `{PREFIX}_HOST`, `{PREFIX}_PORT` and `{PREFIX}_VERBOSE`. An empty
/// value counts as unset. `VERBOSE` accepts `1`/`true` and `0`/`false`.
///
/// `lookup` stands in for `std::env::var`, so tests don't have to change
/// the real (process-wide, shared between test threads) environment.
pub fn from_env(
    prefix: &str,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<Partial, ConfigError> {
    let get = |name: &str| {
        let key = format!("{prefix}_{name}");
        lookup(&key).filter(|v| !v.is_empty()).map(|v| (key, v))
    };
    let mut layer = Partial {
        host: get("HOST").map(|(_, v)| v),
        ..Partial::default()
    };
    if let Some((key, value)) = get("PORT") {
        layer.port = Some(parse(&key, &value)?);
    }
    if let Some((key, value)) = get("VERBOSE") {
        layer.verbose = Some(parse_bool(&key, &value)?);
    }
    Ok(layer)
}

/// Parse `--host NAME`, `--port N` and `--verbose` by hand. (Drill 3 does
/// this with clap, which is the point: compare.)
pub fn from_args(args: &[&str]) -> Result<Partial, ConfigError> {
    let mut layer = Partial::default();
    let mut args = args.iter();
    while let Some(&arg) = args.next() {
        match arg {
            "--host" => layer.host = Some(value_for(arg, args.next())?.to_string()),
            "--port" => layer.port = Some(parse(arg, value_for(arg, args.next())?)?),
            "--verbose" => layer.verbose = Some(true),
            other => return Err(ConfigError::Unknown(other.to_string())),
        }
    }
    Ok(layer)
}

/// The settings a simple `key = value` file sets, one per line. Blank
/// lines and lines starting with `#` are skipped.
pub fn from_file(text: &str) -> Result<Partial, ConfigError> {
    let pairs: HashMap<&str, &str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            line.split_once('=')
                .map(|(k, v)| (k.trim(), v.trim()))
                .ok_or_else(|| ConfigError::Invalid {
                    setting: line.to_string(),
                    value: String::new(),
                })
        })
        .collect::<Result<_, _>>()?;
    let mut layer = Partial::default();
    for (key, value) in pairs {
        match key {
            "host" => layer.host = Some(value.to_string()),
            "port" => layer.port = Some(parse(key, value)?),
            "verbose" => layer.verbose = Some(parse_bool(key, value)?),
            other => return Err(ConfigError::Unknown(other.to_string())),
        }
    }
    Ok(layer)
}

fn value_for<'a>(flag: &str, next: Option<&&'a str>) -> Result<&'a str, ConfigError> {
    next.copied().ok_or_else(|| ConfigError::Invalid {
        setting: flag.to_string(),
        value: String::new(),
    })
}

fn parse<T: std::str::FromStr>(setting: &str, value: &str) -> Result<T, ConfigError> {
    value.parse().map_err(|_| ConfigError::Invalid {
        setting: setting.to_string(),
        value: value.to_string(),
    })
}

fn parse_bool(setting: &str, value: &str) -> Result<bool, ConfigError> {
    match value {
        "1" | "true" => Ok(true),
        "0" | "false" => Ok(false),
        _ => Err(ConfigError::Invalid {
            setting: setting.to_string(),
            value: value.to_string(),
        }),
    }
}
