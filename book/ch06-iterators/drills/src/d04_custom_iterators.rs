//! # Drill 4: writing your own iterators
//!
//! `Iterator` has one required method:
//!
//! ```text
//! fn next(&mut self) -> Option<Self::Item>;
//! ```
//!
//! Implement that, and every adapter (`map`, `filter`, `zip`, `sum`, ...)
//! works on your type for free, because they're all default methods. That's
//! Chapter 5's default methods, used at full scale.
//!
//! Run: `cargo test -p ch06-drills --test d04_custom_iterators`

/// Every grid cell on a path from `from` to `to`, *inclusive* of both ends,
/// moving along x first and then along y, one cell per step.
///
/// `(0,0) -> (2,1)` yields `(0,0) (1,0) (2,0) (2,1)`.
/// `(1,1) -> (1,1)` yields just `(1,1)`.
#[derive(Debug, Clone)]
pub struct GridPath {
    next: Option<(i32, i32)>,
    to: (i32, i32),
}

impl GridPath {
    pub fn new(from: (i32, i32), to: (i32, i32)) -> GridPath {
        GridPath {
            next: Some(from),
            to,
        }
    }
}

impl Iterator for GridPath {
    type Item = (i32, i32);

    /// Return the current cell, and work out the one after it. When the
    /// current cell *is* `to`, there's no next one: store `None`.
    fn next(&mut self) -> Option<(i32, i32)> {
        todo!()
    }
}

/// A fleet that can be iterated three ways, like `Vec` itself:
///
/// | Expression | Yields | Fleet afterwards |
/// |------------|--------|------------------|
/// | `fleet.iter()` / `for s in &fleet` | `&String` | still usable |
/// | `for s in fleet` | `String` | consumed (moved) |
#[derive(Debug, Default)]
pub struct Fleet {
    names: Vec<String>,
}

impl Fleet {
    pub fn add(&mut self, name: &str) {
        self.names.push(name.to_string());
    }

    /// Delegate to the Vec's own iterator. (In real code you'd often write
    /// `-> impl Iterator<Item = &String>` to hide the concrete type. Here it's
    /// spelled out, so the `todo!()` stub has a type to compile against.)
    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        todo!()
    }
}

/// `for name in &fleet`. The `'a` ties each yielded `&String` to the borrow
/// of the fleet.
impl<'a> IntoIterator for &'a Fleet {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

/// `for name in fleet`, which consumes the fleet.
impl IntoIterator for Fleet {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

/// An iterator **adapter**: wraps any iterator and yields consecutive pairs.
/// `[a, b, c, d]` -> `(a, b) (b, c) (c, d)`. Fewer than two items -> nothing.
///
/// It holds the inner iterator and the previous item. `I::Item: Clone`,
/// because each item appears in two pairs.
pub struct Pairs<I: Iterator> {
    inner: I,
    previous: Option<I::Item>,
}

impl<I> Iterator for Pairs<I>
where
    I: Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

/// An **extension trait**: adds `.pairs()` to every iterator, the way
/// `itertools` adds its methods. The blanket impl below is the trick.
pub trait PairsExt: Iterator + Sized {
    fn pairs(self) -> Pairs<Self> {
        Pairs {
            inner: self,
            previous: None,
        }
    }
}

impl<I: Iterator> PairsExt for I {}
