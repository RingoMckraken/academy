//! Drill 5: a guided tour of `unsafe`.
//!
//! `unsafe` doesn't turn the borrow checker off. It unlocks five extra
//! operations: dereferencing raw pointers, calling `unsafe` functions,
//! implementing `unsafe` traits, accessing mutable statics, and reading
//! union fields. Each `unsafe` block is a promise from you to the
//! compiler that you've upheld the rules it can't check. The convention
//! is a `// SAFETY:` comment saying *why* the promise holds.
//!
//! The goal of this drill is to read and write small, well-argued unsafe
//! code, and to see that each function here has a safe interface: no
//! caller can cause undefined behavior, whatever they pass.
//!
//! If you install nightly and Miri, it checks these at runtime for
//! undefined behavior:
//!
//! ```sh
//! rustup toolchain install nightly --component miri
//! cargo +nightly miri test -p ch13-drills --test d05_unsafe
//! ```

use std::mem::MaybeUninit;

/// Mutable references to two **different** elements of a slice at once.
///
/// The borrow checker refuses `(&mut v[i], &mut v[j])`: it can't prove
/// `i != j`. We can, at runtime, and then use raw pointers.
///
/// # Panics
/// If `i == j` or either index is out of bounds.
pub fn two_mut<T>(slice: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert!(i != j, "two_mut needs two different indices, got {i} twice");
    assert!(
        i < slice.len() && j < slice.len(),
        "index out of bounds: {i}, {j} for length {}",
        slice.len()
    );
    let base = slice.as_mut_ptr();
    // SAFETY: both indices are in bounds (checked above), so both
    // pointers point at initialized elements of `slice`. They're
    // different (checked above), so the two `&mut` never alias. Both
    // borrow from `slice`, so neither outlives it.
    unsafe { (&mut *base.add(i), &mut *base.add(j)) }
}

/// The same, safely, for comparison. `split_at_mut` is itself
/// implemented with exactly the kind of unsafe code above; using it is
/// almost always the better choice. Write unsafe code only when no safe
/// building block does the job.
pub fn two_mut_safe<T>(slice: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    assert!(i != j, "two_mut needs two different indices, got {i} twice");
    if i < j {
        let (left, right) = slice.split_at_mut(j);
        (&mut left[i], &mut right[0])
    } else {
        let (left, right) = slice.split_at_mut(i);
        (&mut right[0], &mut left[j])
    }
}

/// View a slice of `u32` as its raw bytes, in the machine's native byte
/// order. No copying.
///
/// This direction is sound: every `u32` is 4 initialized bytes, and `u8`
/// has alignment 1, so any address is a valid `u8` address. The reverse,
/// `&[u8]` to `&[u32]`, is *not* sound in general: the bytes might not be
/// 4-aligned. (The `bytemuck` crate does both directions with checks.)
pub fn as_bytes(values: &[u32]) -> &[u8] {
    // SAFETY: the pointer comes from a valid slice, so it's non-null and
    // the `size_of_val` bytes after it are initialized and part of one
    // allocation. `u8` has no alignment requirement. The result borrows
    // `values` (elided lifetimes tie them), so it can't outlive it.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), size_of_val(values)) }
}

/// A vector with a fixed capacity `N`, stored inline: no heap allocation.
/// (The `arrayvec` and `smallvec` crates are production versions.)
///
/// The slots are `MaybeUninit<T>`: memory that may or may not hold a
/// valid `T`. The invariant that makes it all sound is:
///
/// > **slots `0..len` are initialized; slots `len..N` are not.**
///
/// Every method keeps it, and every `unsafe` block relies on it.
pub struct StackVec<T, const N: usize> {
    slots: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> StackVec<T, N> {
    pub fn new() -> StackVec<T, N> {
        StackVec {
            // An array of uninitialized slots needs no unsafe: creating
            // `MaybeUninit::uninit()` is always fine. Reading is the
            // dangerous part.
            slots: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Add `value` at the end, or hand it back if full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.slots[self.len].write(value);
        self.len += 1; // slot len-1 is now initialized: invariant kept
        Ok(())
    }

    /// Remove and return the last value.
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1; // first, so the slot counts as uninitialized again
        // SAFETY: slot `len` was below the old `len`, so it's initialized.
        // We've already shrunk `len`, so nothing will read or drop it
        // again: ownership moves to the caller exactly once.
        Some(unsafe { self.slots[self.len].assume_init_read() })
    }

    /// The initialized part, as an ordinary slice.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: slots `0..len` are initialized (the invariant), and
        // `MaybeUninit<T>` has the same layout as `T`.
        unsafe { std::slice::from_raw_parts(self.slots.as_ptr().cast::<T>(), self.len) }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: as in `as_slice`, and `&mut self` makes it exclusive.
        unsafe { std::slice::from_raw_parts_mut(self.slots.as_mut_ptr().cast::<T>(), self.len) }
    }
}

impl<T, const N: usize> Default for StackVec<T, N> {
    fn default() -> StackVec<T, N> {
        StackVec::new()
    }
}

/// `MaybeUninit` never drops its contents: it doesn't know if there are
/// any. So without this, every value still inside a `StackVec` would
/// leak when it's dropped.
impl<T, const N: usize> Drop for StackVec<T, N> {
    fn drop(&mut self) {
        // `drop_in_place` on the initialized slice runs each element's
        // destructor once.
        // SAFETY: the slice is exactly the initialized slots, and after
        // this nothing reads them: `self` is being destroyed.
        unsafe { std::ptr::drop_in_place(self.as_mut_slice()) }
    }
}
