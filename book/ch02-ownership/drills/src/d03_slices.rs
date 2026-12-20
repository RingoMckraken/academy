//! # Drill 3: slices
//!
//! A slice (`&[T]` or `&mut [T]`) is a borrowed view of a contiguous run of
//! elements: a pointer and a length. Unlike a Go slice, a Rust slice can
//! never grow, so there's no hidden `append` aliasing. A `&mut [T]` lets you
//! change elements but not the length.
//!
//! These functions work on a market's price history. Several of them have a
//! one-line answer if you know the slice API (`split_at`, `split_first`,
//! `rotate_right`, `iter_mut`, `windows`, ...). Skim the `slice` docs first.
//!
//! Run: `cargo test -p ch02-drills --test d03_slices`

/// The last `n` prices, or all of them if there are fewer than `n`.
/// Must not panic, whatever `n` is.
pub fn recent(prices: &[u32], n: usize) -> &[u32] {
    todo!()
}

/// `(min, max)`, or `None` for an empty history. One pass, no sorting.
pub fn price_range(prices: &[u32]) -> Option<(u32, u32)> {
    todo!()
}

/// Clamp every price into `lo..=hi`, in place.
/// If the caller passes `lo > hi`, treat them as swapped. Don't panic.
/// (`u32::clamp` panics if lo > hi. Read the docs before you use it.)
pub fn clamp_all(prices: &mut [u32], lo: u32, hi: u32) {
    todo!()
}

/// Split into two halves. When the length is odd, the *first* half gets the
/// extra element: `[1,2,3]` -> `([1,2], [3])`.
pub fn halves(prices: &[u32]) -> (&[u32], &[u32]) {
    todo!()
}

/// Move the last `k` elements to the front, in place:
/// `[1,2,3,4,5]` with k=2 -> `[4,5,1,2,3]`.
/// `k` may be larger than the length (wrap around). An empty slice is a no-op.
pub fn rotate_recent_first(prices: &mut [u32], k: usize) {
    todo!()
}

/// The longest run of *strictly increasing* consecutive prices, as a
/// sub-slice of the input. On a tie, return the earliest run.
/// `[5, 1, 2, 3, 1, 2]` -> `[1, 2, 3]`. Empty input -> empty slice.
///
/// This one has no single-method answer. Track where the current run
/// started, and remember the best (start, len) so far.
pub fn longest_rise(prices: &[u32]) -> &[u32] {
    todo!()
}
