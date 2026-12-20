//! # Drill 5: `anyhow` at the application boundary (reference solution)

use std::collections::HashMap;

use anyhow::{Context, Result, bail, ensure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub credits: u64,
    pub ship: String,
}

pub fn parse_profile(text: &str) -> Result<Profile> {
    let mut fields = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            bail!("line {} has no ':'", index + 1);
        };
        fields.insert(key.trim(), value.trim());
    }

    // `Context` on an Option turns None into an error with that message.
    let name = fields.get("name").context("missing 'name'")?;
    ensure!(!name.is_empty(), "name must not be empty");

    let credits_text = fields.get("credits").context("missing 'credits'")?;
    // with_context takes a closure, so the format! only runs on the error path.
    let credits = credits_text
        .parse()
        .with_context(|| format!("credits must be a whole number, got '{credits_text}'"))?;

    let ship = fields.get("ship").context("missing 'ship'")?;

    Ok(Profile {
        name: name.to_string(),
        credits,
        ship: ship.to_string(),
    })
}

pub fn load_profile(files: &HashMap<&str, &str>, path: &str) -> Result<Profile> {
    let text = files
        .get(path)
        .with_context(|| format!("no such file: {path}"))?;
    parse_profile(text).with_context(|| format!("could not load profile from {path}"))
}
