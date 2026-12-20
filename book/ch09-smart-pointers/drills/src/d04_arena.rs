//! # Drill 4: a generational arena
//!
//! `cargo test -p ch09-drills --test d04_arena`
//!
//! The way most Rust games store things that refer to each other: put them
//! all in one `Vec`, and refer to them by **index** instead of by pointer.
//! No `Rc`, no `RefCell`, no lifetimes, and the borrow checker stays out of
//! the way because a handle is just a number.
//!
//! The catch: remove item 3, insert a new item into the free slot 3, and an
//! old handle to "3" now silently points at the wrong thing. That's a
//! use-after-free in disguise. The fix is a **generation** per slot, bumped
//! every time the slot is reused. A handle stores the generation it was
//! issued with, and a stale handle no longer matches.
//!
//! This is the core of every ECS (Bevy, hecs, ...). Chapter 13 builds on it.

/// A reference to a value in an `Arena`. `Copy`: hand it out freely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle {
    index: usize,
    generation: u32,
}

#[derive(Debug)]
enum Slot<T> {
    Occupied {
        generation: u32,
        value: T,
    },
    /// `next_free` chains the free slots together, so `insert` finds one
    /// in O(1). The generation is remembered so the next occupant can
    /// use the one after it.
    Free {
        generation: u32,
        next_free: Option<usize>,
    },
}

#[derive(Debug)]
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    first_free: Option<usize>,
    len: usize,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Arena {
            slots: Vec::new(),
            first_free: None,
            len: 0,
        }
    }
}

impl<T> Arena<T> {
    pub fn new() -> Arena<T> {
        Arena::default()
    }

    /// Store `value` and return its handle. Reuse a free slot if there is
    /// one (with the generation after the slot's last one); otherwise push.
    /// New slots start at generation 0.
    pub fn insert(&mut self, value: T) -> Handle {
        todo!()
    }

    /// The value, if `handle` is still valid.
    pub fn get(&self, handle: Handle) -> Option<&T> {
        todo!()
    }

    pub fn get_mut(&mut self, handle: Handle) -> Option<&mut T> {
        todo!()
    }

    /// Remove and return the value. `None` for a stale or already-removed
    /// handle. The slot goes onto the free list.
    pub fn remove(&mut self, handle: Handle) -> Option<T> {
        todo!()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Every live value with its handle, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Handle, &T)> {
        // Placeholder: `todo!()` can't stand in for `impl Iterator`.
        // Replace this whole body.
        std::iter::empty::<(Handle, &T)>().inspect(|_| todo!())
    }
}
