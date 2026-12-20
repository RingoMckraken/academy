//! # Drill 3: slices (reference solution)

// saturating_sub keeps the start index at 0 when n > len.
pub fn recent(prices: &[u32], n: usize) -> &[u32] {
    &prices[prices.len().saturating_sub(n)..]
}

// split_first gives Option<(&T, &[T])>, and `?` returns None early when empty.
// `&first` in the pattern copies the u32 out of the reference.
pub fn price_range(prices: &[u32]) -> Option<(u32, u32)> {
    let (&first, rest) = prices.split_first()?;
    let (mut lo, mut hi) = (first, first);
    for &p in rest {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    Some((lo, hi))
}

pub fn clamp_all(prices: &mut [u32], lo: u32, hi: u32) {
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    for p in prices.iter_mut() {
        // `p` is &mut u32. Read through it with `*p`, write through it with `*p =`.
        *p = (*p).clamp(lo, hi);
    }
}

pub fn halves(prices: &[u32]) -> (&[u32], &[u32]) {
    prices.split_at(prices.len().div_ceil(2))
}

pub fn rotate_recent_first(prices: &mut [u32], k: usize) {
    if prices.is_empty() {
        return; // k % 0 would panic: division by zero
    }
    let k = k % prices.len();
    prices.rotate_right(k);
}

pub fn longest_rise(prices: &[u32]) -> &[u32] {
    if prices.is_empty() {
        return prices;
    }
    let (mut best_start, mut best_len) = (0, 1);
    let mut start = 0;
    for i in 1..prices.len() {
        if prices[i] <= prices[i - 1] {
            start = i; // the run is broken, so a new one starts here
        }
        let len = i - start + 1;
        if len > best_len {
            // strictly greater: ties keep the earlier run
            best_start = start;
            best_len = len;
        }
    }
    &prices[best_start..best_start + best_len]
}
