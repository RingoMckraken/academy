//! # Drill 2: layered configuration, by hand
//!
//! Every serious program merges settings from several places: defaults,
//! a file, the environment, the command line. Write the merge yourself
//! once, and the `Option`-everywhere shape of a config layer stops
//! looking odd: `None` means "this layer has no opinion".
//!
//! No crates in this drill. Drift's milestone does the same job with
//! serde and clap; compare how much of this they write for you.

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
    /// A setting's text didn't parse: which setting (as the player wrote
    /// it: `APP_PORT`, `--port`, `port`), and the text.
    Invalid { setting: String, value: String },
    /// A key or argument nobody understands.
    Unknown(String),
}

impl Partial {
    /// `over` wins wherever it has an opinion; `self` fills in the rest.
    /// (Look at `Option::or`.)
    pub fn merge(self, over: Partial) -> Partial {
        todo!()
    }

    /// Turn the merged layers into a `Config`. `host` is required; `port`
    /// defaults to 8080 and `verbose` to false.
    pub fn finish(self) -> Result<Config, ConfigError> {
        todo!()
    }
}

/// Merge any number of layers, lowest priority first, then `finish`.
pub fn resolve(layers: impl IntoIterator<Item = Partial>) -> Result<Config, ConfigError> {
    todo!()
}

/// Read `{PREFIX}_HOST`, `{PREFIX}_PORT` and `{PREFIX}_VERBOSE`. An empty
/// value counts as unset. `VERBOSE` accepts `1`/`true` and `0`/`false`.
/// A value that doesn't parse is `Invalid`, naming the variable.
///
/// `lookup` stands in for `std::env::var`, so tests don't have to change
/// the real environment, which is shared by every test thread at once.
pub fn from_env(
    prefix: &str,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<Partial, ConfigError> {
    todo!()
}

/// Parse `--host NAME`, `--port N` and `--verbose` (a flag: no value).
/// A flag missing its value, or a value that doesn't parse, is
/// `Invalid`, naming the flag. Anything else is `Unknown`.
pub fn from_args(args: &[&str]) -> Result<Partial, ConfigError> {
    todo!()
}

/// A simple `key = value` file, one setting per line, keys `host`, `port`
/// and `verbose`. Spaces around `=` are fine. Blank lines and lines
/// starting with `#` are skipped. A line without `=` is `Invalid`; an
/// unknown key is `Unknown`.
pub fn from_file(text: &str) -> Result<Partial, ConfigError> {
    todo!()
}
