//! A fixed-capacity ring buffer: the last `N` values pushed, oldest first.
//!
//! `N` is a **const generic**: the capacity is part of the type, like an
//! array's length. `RingBuffer<Credits, 32>` and `RingBuffer<Credits, 64>` are
//! different types, and the storage is an inline array with no heap
//! allocation.

/// The last `N` values pushed. When full, a push evicts the oldest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingBuffer<T, const N: usize> {
    /// `None` marks an empty slot. An `[Option<T>; N]` works for any `T`.
    /// `[T; N]` would need a placeholder value for empty slots.
    slots: [Option<T>; N],
    /// Index of the oldest element.
    start: usize,
    len: usize,
}

impl<T, const N: usize> RingBuffer<T, N> {
    pub fn new() -> RingBuffer<T, N> {
        // `[None; N]` would need `T: Copy`. `from_fn` builds each slot
        // separately, so any `T` works.
        RingBuffer {
            slots: std::array::from_fn(|_| None),
            start: 0,
            len: 0,
        }
    }

    pub const fn capacity(&self) -> usize {
        N
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == N
    }

    /// Add a value. When full, the oldest is evicted and returned.
    pub fn push(&mut self, value: T) -> Option<T> {
        if N == 0 {
            return Some(value); // nowhere to put it
        }
        if self.len < N {
            let end = (self.start + self.len) % N;
            self.slots[end] = Some(value);
            self.len += 1;
            None
        } else {
            // Full: the oldest slot becomes the newest. `replace` puts the
            // new value in and hands back the old one in a single step.
            let evicted = self.slots[self.start].replace(value);
            self.start = (self.start + 1) % N;
            evicted
        }
    }

    /// The `i`-th element, oldest first.
    pub fn get(&self, i: usize) -> Option<&T> {
        if i >= self.len {
            return None;
        }
        self.slots[(self.start + i) % N].as_ref()
    }

    pub fn oldest(&self) -> Option<&T> {
        self.get(0)
    }

    pub fn latest(&self) -> Option<&T> {
        self.get(self.len.checked_sub(1)?)
    }

    /// Oldest to newest. `Iter` is a hand-written iterator (below), and it
    /// supports `.rev()` and `.len()` too.
    pub fn iter(&self) -> Iter<'_, T, N> {
        Iter {
            ring: self,
            front: 0,
            back: self.len,
        }
    }
}

impl<T, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        RingBuffer::new()
    }
}

/// Borrowing iterator over a `RingBuffer`. `front..back` are the logical
/// indices (0 = oldest) not yet yielded.
#[derive(Debug, Clone)]
pub struct Iter<'a, T, const N: usize> {
    ring: &'a RingBuffer<T, N>,
    front: usize,
    back: usize,
}

impl<'a, T, const N: usize> Iterator for Iter<'a, T, N> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.front == self.back {
            return None;
        }
        let item = self.ring.get(self.front);
        self.front += 1;
        item
    }

    // An exact size_hint lets `collect` allocate once, and is required for
    // ExactSizeIterator below.
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.back - self.front;
        (remaining, Some(remaining))
    }
}

/// `.rev()` needs this: take from the back end.
impl<T, const N: usize> DoubleEndedIterator for Iter<'_, T, N> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        self.ring.get(self.back)
    }
}

/// `.len()` on the iterator. A marker trait: `size_hint` does the work.
impl<T, const N: usize> ExactSizeIterator for Iter<'_, T, N> {}

/// `for price in &history { .. }`
impl<'a, T, const N: usize> IntoIterator for &'a RingBuffer<T, N> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T, N>;

    fn into_iter(self) -> Iter<'a, T, N> {
        self.iter()
    }
}

/// `values.into_iter().collect::<RingBuffer<_, 8>>()` keeps the last 8.
impl<T, const N: usize> FromIterator<T> for RingBuffer<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut ring = RingBuffer::new();
        for value in iter {
            ring.push(value);
        }
        ring
    }
}

/// `ring.extend(values)`, like Vec.
impl<T, const N: usize> Extend<T> for RingBuffer<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.push(value);
        }
    }
}
