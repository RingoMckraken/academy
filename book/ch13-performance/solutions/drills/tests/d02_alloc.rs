// Copy of book/ch13-performance/drills/tests/d02_alloc.rs, run against the solution crate.
//! These tests count heap allocations with a counting global allocator:
//! the same one the milestone's `ch13_core.rs` uses. Read it: it's a
//! small, real use of `unsafe` (section 8 of the README).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use ch13_drills_solution::d02_alloc::*;

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

fn count_one() {
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

// SAFETY: every method forwards to `System`, which upholds the
// `GlobalAlloc` contract. Counting doesn't touch the memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_one();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count_one();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_one();
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Run `f`, and return its result with the number of allocations it made
/// on this thread.
fn counted<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = ALLOCATIONS.with(Cell::get);
    let result = f();
    (result, ALLOCATIONS.with(Cell::get) - before)
}

const ENTRIES: [(&str, u64); 4] = [
    ("Water", 0),
    ("Ore", 1_234),
    ("Luxuries", 99),
    ("Fuel", u64::MAX),
];

const EXPECTED: &str = "Water: 0\nOre: 1234\nLuxuries: 99\nFuel: 18446744073709551615\n";

#[test]
fn report_is_right() {
    assert_eq!(report(&ENTRIES), EXPECTED);
    assert_eq!(report(&[]), "");
}

#[test]
fn report_allocates_once() {
    let (text, n) = counted(|| report(&ENTRIES));
    assert_eq!(n, 1, "one allocation, sized exactly");
    assert_eq!(text.capacity(), text.len(), "no wasted capacity either");
}

#[test]
fn report_into_reuses_its_buffer() {
    let mut buffer = String::new();
    report_into(&mut buffer, &ENTRIES);
    assert_eq!(buffer, EXPECTED);
    let ((), n) = counted(|| {
        for _ in 0..100 {
            report_into(&mut buffer, &ENTRIES);
        }
    });
    assert_eq!(n, 0, "a warm buffer never allocates");
    assert_eq!(buffer, EXPECTED, "and holds only the latest report");
}

#[test]
fn capitalized_words_borrow() {
    let text = "the Kestrel docked at Vega with ore from Barnard";
    let (count, n) = counted(|| capitalized_words(text).count());
    assert_eq!(count, 3);
    assert_eq!(n, 0);
    let words: Vec<&str> = capitalized_words(text).collect();
    assert_eq!(words, ["Kestrel", "Vega", "Barnard"]);
    assert_eq!(capitalized_words("").count(), 0);
    assert_eq!(capitalized_words("Élan über").collect::<Vec<_>>(), ["Élan"]);
}

#[test]
fn top_prices_in_place() {
    let mut prices = [30, 250, 10, 120, 90, 250];
    let (top, n) = counted(|| top_prices(&mut prices, 3).to_owned());
    assert_eq!(top, [250, 250, 120]);
    assert_eq!(n, 1, "only the test's own to_owned() allocates");
    let mut few = [5, 1];
    assert_eq!(top_prices(&mut few, 10), [5, 1]);
}

#[test]
fn top_prices_does_not_allocate_even_for_big_inputs() {
    let mut prices: Vec<u32> = (0..10_000).map(|i| (i * 7919) % 10_007).collect();
    let (best, n) = counted(|| top_prices(&mut prices, 5)[0]);
    assert_eq!(best, 10_006);
    assert_eq!(n, 0);
}

#[test]
fn interning_gives_one_symbol_per_name() {
    let mut names = Interner::new();
    let sol = names.intern("Sol");
    let vega = names.intern("Vega");
    assert_ne!(sol, vega);
    assert_eq!(names.intern("Sol"), sol);
    assert_eq!(names.resolve(vega), "Vega");
    assert_eq!(names.len(), 2);
}

#[test]
fn interning_a_known_name_does_not_allocate() {
    let mut names = Interner::new();
    names.intern("Barnard");
    let (_, n) = counted(|| {
        for _ in 0..1_000 {
            names.intern("Barnard");
        }
    });
    assert_eq!(n, 0);
}
