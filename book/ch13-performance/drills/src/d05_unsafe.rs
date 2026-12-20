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
    todo!()
}

/// The same, safely, for comparison: use `slice::split_at_mut`.
pub fn two_mut_safe<T>(slice: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    todo!()
}

/// View a slice of `u32` as its raw bytes, in the machine's native byte
/// order. No copying.
///
/// This direction is sound: every `u32` is 4 initialized bytes, and `u8`
/// has alignment 1, so any address is a valid `u8` address. The reverse,
/// `&[u8]` to `&[u32]`, is *not* sound in general: the bytes might not be
/// 4-aligned. (The `bytemuck` crate does both directions with checks.)
pub fn as_bytes(values: &[u32]) -> &[u8] {
    todo!()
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
        todo!()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Add `value` at the end, or hand it back if full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        todo!()
    }

    /// Remove and return the last value.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// The initialized part, as an ordinary slice.
    pub fn as_slice(&self) -> &[T] {
        todo!()
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        todo!()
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
        // TODO: drop the values still inside. (Not `todo!()`: a panic
        // inside `drop` while a test is already panicking aborts the
        // whole test run.)
    }
}
