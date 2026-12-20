//! # Drill 4: writing your own iterators (reference solution)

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

    // `?` on the Option: once `next` is None, the iterator stays finished.
    // `signum()` is -1, 0 or 1: one step toward the target on that axis.
    fn next(&mut self) -> Option<(i32, i32)> {
        let current = self.next?;
        let (x, y) = current;
        let (tx, ty) = self.to;
        self.next = if x != tx {
            Some((x + (tx - x).signum(), y))
        } else if y != ty {
            Some((x, y + (ty - y).signum()))
        } else {
            None
        };
        Some(current)
    }
}

#[derive(Debug, Default)]
pub struct Fleet {
    names: Vec<String>,
}

impl Fleet {
    pub fn add(&mut self, name: &str) {
        self.names.push(name.to_string());
    }

    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        self.names.iter()
    }
}

impl<'a> IntoIterator for &'a Fleet {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.names.iter()
    }
}

impl IntoIterator for Fleet {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.names.into_iter()
    }
}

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

    // On the first call, prime `previous`. After that, each new item pairs
    // with the one before it and then becomes the new "previous".
    fn next(&mut self) -> Option<Self::Item> {
        if self.previous.is_none() {
            self.previous = Some(self.inner.next()?);
        }
        let current = self.inner.next()?;
        let previous = self.previous.replace(current.clone())?;
        Some((previous, current))
    }
}

pub trait PairsExt: Iterator + Sized {
    fn pairs(self) -> Pairs<Self> {
        Pairs {
            inner: self,
            previous: None,
        }
    }
}

impl<I: Iterator> PairsExt for I {}
