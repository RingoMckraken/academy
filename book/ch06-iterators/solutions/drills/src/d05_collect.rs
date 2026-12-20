//! # Drill 5: `collect`, `fold`, and `FromIterator` (reference solution)

use std::collections::BTreeMap;
use std::num::ParseIntError;

// An iterator of Result<u32, E> collects into Result<Vec<u32>, E>. The
// target type is fixed by the return type.
pub fn parse_all(tokens: &[&str]) -> Result<Vec<u32>, ParseIntError> {
    tokens.iter().map(|t| t.parse()).collect()
}

pub fn parse_pairs(text: &str) -> Option<BTreeMap<String, u32>> {
    text.split(',')
        .map(|pair| {
            let (name, value) = pair.split_once('=')?;
            Some((name.trim().to_string(), value.trim().parse().ok()?))
        })
        .collect()
}

pub fn split_by_limit(readings: &[u32], limit: u32) -> (Vec<u32>, Vec<u32>) {
    readings.iter().partition(|&&r| r <= limit)
}

pub fn columns<'a>(rows: &[(&'a str, u32)]) -> (Vec<&'a str>, Vec<u32>) {
    rows.iter().copied().unzip()
}

pub fn min_max(values: &[u32]) -> Option<(u32, u32)> {
    values.iter().fold(None, |acc, &v| match acc {
        None => Some((v, v)),
        Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
    })
}

pub fn initials(text: &str) -> String {
    text.split_whitespace()
        .filter_map(|word| word.chars().next())
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub totals: BTreeMap<String, u32>,
}

impl<'a> FromIterator<(&'a str, u32)> for Manifest {
    fn from_iter<I: IntoIterator<Item = (&'a str, u32)>>(iter: I) -> Manifest {
        let mut manifest = Manifest::default();
        for (name, quantity) in iter {
            *manifest.totals.entry(name.to_string()).or_insert(0) += quantity;
        }
        manifest
    }
}
