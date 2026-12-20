//! # Drill 1: signatures decide ownership
//!
//! The `legacy` module below is a working API written by someone who took
//! ownership everywhere: `Vec<Crate>` in, `String` out. It works, but look at
//! the `legacy_api_costs` test in `tests/d01_signatures.rs` to see what it
//! costs its callers: clones everywhere, and Vecs rebuilt just to bump a number.
//!
//! Your job is to write the same four operations *properly*, at the top of
//! this module. **Before you read each signature, cover it and decide what
//! you'd have chosen**, using the rules of thumb (README section 4):
//! - Accept `&[T]`, not `&Vec<T>` or `Vec<T>`, when you only read a sequence.
//! - Accept `&str`, not `String` or `&String`, when you only read text.
//! - Take `&mut [T]` to modify in place, rather than consuming and rebuilding.
//! - Return a borrowed `&str` when the answer already exists inside the input.
//!
//! Then compare with what's written. `seal` is the odd one out: it *should*
//! take ownership. Make sure you can say why.
//!
//! Run: `cargo test -p ch02-drills --test d01_signatures`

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
pub fn total_mass(crates: &[Crate]) -> u32 {
    todo!()
}

/// How many labels start with `prefix`.
pub fn count_with_prefix(crates: &[Crate], prefix: &str) -> usize {
    todo!()
}

/// Add `extra` tonnes of packaging to every crate, in place.
pub fn add_packaging(crates: &mut [Crate], extra: u32) {
    todo!()
}

/// Label of the heaviest crate (the first one if there's a tie), or `None`
/// if there are no crates. A view into the input, not a copy.
pub fn heaviest_label(crates: &[Crate]) -> Option<&str> {
    todo!()
}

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
