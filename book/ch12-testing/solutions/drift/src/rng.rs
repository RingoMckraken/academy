//! Deterministic random numbers.
//!
//! Games need randomness, and tests need reproducibility. A *seeded*
//! generator gives both: the same seed always produces the same sequence,
//! so a bug report can include "seed 42" and you can replay it exactly.
//!
//! Drift defines its own small trait rather than depending on the `rand`
//! crate. It's a good trait-design exercise, and it keeps the simulation
//! free of any global or OS randomness. (`rand` is excellent, and
//! Chapter 14 discusses switching to it.)

/// A source of random numbers. Implementors provide `next_u64`, and the
/// default methods build everything else on top of it. A test can implement
/// `Rng` with a scripted sequence and get all the helpers for free.
pub trait Rng {
    /// The next 64 random bits.
    fn next_u64(&mut self) -> u64;

    /// A float uniformly distributed in `[0, 1)`. The top 53 bits of
    /// `next_u64` fill an f64's mantissa exactly.
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number in `0..n`.
    ///
    /// # Panics
    /// If `n == 0`: there's no number in an empty range, and asking for one is a bug.
    fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "Rng::below(0): empty range");
        // Modulo has a tiny bias for n that don't divide 2^64, around
        // 2^-32 at most for a u32 n. That's irrelevant for a game.
        (self.next_u64() % u64::from(n)) as u32
    }

    /// A number in `low..=high`.
    ///
    /// # Panics
    /// If `low > high`.
    fn between(&mut self, low: u32, high: u32) -> u32 {
        assert!(low <= high, "Rng::between({low}, {high}): low > high");
        // Widen to u64 so `high - low + 1` can't overflow at u32::MAX.
        let span = u64::from(high - low) + 1;
        low + (self.next_u64() % span) as u32
    }

    /// `true` with probability `p` (clamped to `[0, 1]`).
    fn chance(&mut self, p: f64) -> bool {
        self.next_f64() < p
    }

    /// Shuffle a slice in place (Fisher–Yates).
    ///
    /// `where Self: Sized` keeps the trait **dyn-compatible**: a generic
    /// method can't go in a vtable (there'd be one entry per `T`, and
    /// infinitely many `T`s). This bound excludes `shuffle` from
    /// `dyn Rng`, so `&mut dyn Rng` still works for everything else.
    fn shuffle<T>(&mut self, items: &mut [T])
    where
        Self: Sized,
    {
        for i in (1..items.len()).rev() {
            let j = self.below(u32::try_from(i + 1).unwrap_or(u32::MAX)) as usize;
            items.swap(i, j);
        }
    }
}

/// SplitMix64: tiny, fast, and statistically solid for games. (Not
/// cryptographic: never use it for anything secret.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }
}

impl Rng for SplitMix64 {
    // The published algorithm. Every step wraps on overflow, deliberately:
    // `wrapping_*` says so explicitly, where plain `+` would panic in
    // debug builds.
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
