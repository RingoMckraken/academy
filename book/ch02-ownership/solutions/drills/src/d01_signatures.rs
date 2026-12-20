//! # Drill 1: signatures decide ownership (reference solution)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub label: String,
    pub mass: u32,
}

impl Crate {
    pub fn new(label: &str, mass: u32) -> Crate {
        Crate {
            label: label.to_string(),
            mass,
        }
    }
}

#[derive(Debug)]
pub struct Manifest {
    pub seal_id: u32,
    pub crates: Vec<Crate>,
}

/// Sum of all masses.
// `&[Crate]` accepts `&Vec<Crate>`, `&[Crate; N]`, and sub-slices such as
// `&crates[1..]`. `&Vec<Crate>` would accept only the first. The loop body
// didn't change: iterating a `&[Crate]` yields `&Crate`, and `c.mass` reads
// through the reference automatically.
pub fn total_mass(crates: &[Crate]) -> u32 {
    let mut total = 0;
    for c in crates {
        total += c.mass;
    }
    total
}

/// How many labels start with `prefix`.
// `&str` accepts a literal ("MED") and also `&String` (deref coercion).
pub fn count_with_prefix(crates: &[Crate], prefix: &str) -> usize {
    let mut n = 0;
    for c in crates {
        if c.label.starts_with(prefix) {
            n += 1;
        }
    }
    n
}

/// Add `extra` tonnes of packaging to every crate, in place.
// In place: no new Vec, no moves, no reallocation.
// `iter_mut()` (or `for c in crates` on a `&mut [Crate]`) yields `&mut Crate`.
pub fn add_packaging(crates: &mut [Crate], extra: u32) {
    for c in crates {
        c.mass += extra;
    }
}

/// Label of the heaviest crate (the first one if there's a tie), or `None`
/// if there are no crates. A view into the input, not a copy.
// The answer is a view into a String the caller already owns, so we lend it
// out rather than cloning. The signature `(&[Crate]) -> Option<&str>` uses
// lifetime elision: the compiler reads it as "the returned &str borrows from
// `crates`" (Chapter 7 makes that explicit). The caller can't drop or change
// `crates` while it holds the result.
pub fn heaviest_label(crates: &[Crate]) -> Option<&str> {
    let mut best: Option<&Crate> = None;
    for c in crates {
        if best.is_none_or(|b| c.mass > b.mass) {
            best = Some(c);
        }
    }
    best.map(|c| c.label.as_str())
}

// Iterator version (Chapter 6): `max_by_key` returns the *last* max on ties,
// so it needs care. Getting the tie rule right is why the loop is here.

/// Seal the crates into a manifest. The manifest *keeps* the crates, so
/// taking ownership is correct. Don't change this one, but make sure you
/// can explain why it's different from the others.
pub fn seal(crates: Vec<Crate>, seal_id: u32) -> Manifest {
    Manifest { seal_id, crates }
}

/// The ownership-everywhere version. Working, provided, and not to be copied.
pub mod legacy {
    use super::Crate;

    /// Sum of all masses.
    pub fn total_mass(crates: Vec<Crate>) -> u32 {
        let mut total = 0;
        for c in crates {
            total += c.mass;
        }
        total
    }

    /// How many labels start with `prefix`.
    pub fn count_with_prefix(crates: Vec<Crate>, prefix: String) -> usize {
        let mut n = 0;
        for c in crates {
            if c.label.starts_with(&prefix) {
                n += 1;
            }
        }
        n
    }

    /// Add `extra` tonnes of packaging to every crate.
    pub fn add_packaging(crates: Vec<Crate>, extra: u32) -> Vec<Crate> {
        let mut out = Vec::new();
        for mut c in crates {
            c.mass += extra;
            out.push(c);
        }
        out
    }

    /// Label of the heaviest crate (the first one if there's a tie).
    ///
    /// Clones the label into a new `String`, and uses `""` for "none", so
    /// callers can't tell an empty label from no crates at all.
    pub fn heaviest_label(crates: Vec<Crate>) -> String {
        let mut best: Option<Crate> = None;
        for c in crates {
            let replace = match &best {
                None => true,
                Some(b) => c.mass > b.mass,
            };
            if replace {
                best = Some(c);
            }
        }
        match best {
            Some(c) => c.label.clone(),
            None => String::new(),
        }
    }
}
