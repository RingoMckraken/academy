//! # Drill 2: `Rc`, `Weak` and a tree with parent links
//!
//! `cargo test -p ch09-drills --test d02_rc_weak`
//!
//! A fleet's chain of command: each officer has one superior and any number
//! of reports. In Java, each object would hold a reference to its parent and
//! its children, and the GC would sort it out. In Rust that's a **cycle**:
//! parent → child → parent. With `Rc` both ways, the counts never reach
//! zero and the whole tree leaks.
//!
//! The standard shape: **strong (`Rc`) pointers down, weak (`Weak`)
//! pointers up.** The parent owns its children. A child can *ask* for its
//! parent with `Weak::upgrade`, which returns `None` once the parent is gone.
//!
//! `RefCell` is needed because links are added after the nodes exist, while
//! other `Rc`s already point at them (and `Rc` only gives shared, `&`, access).

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub struct Officer {
    pub name: String,
    superior: RefCell<Weak<Officer>>,
    reports: RefCell<Vec<Rc<Officer>>>,
}

impl Officer {
    /// A new officer with no superior and no reports.
    pub fn new(name: &str) -> Rc<Officer> {
        todo!()
    }

    /// Make `report` answer to `superior`: the superior keeps a strong
    /// pointer to the report, and the report a weak one back.
    pub fn assign(superior: &Rc<Officer>, report: &Rc<Officer>) {
        todo!()
    }

    /// The superior, if there is one and it still exists.
    pub fn superior(&self) -> Option<Rc<Officer>> {
        todo!()
    }

    /// The names of this officer's direct reports, in the order assigned.
    pub fn report_names(&self) -> Vec<String> {
        todo!()
    }

    /// Names from this officer up to the top: `["Ensign", "Lieutenant", "Captain"]`.
    pub fn chain_of_command(&self) -> Vec<String> {
        todo!()
    }

    /// Everyone under this officer, at any depth, not counting themselves.
    pub fn headcount(&self) -> usize {
        todo!()
    }
}
