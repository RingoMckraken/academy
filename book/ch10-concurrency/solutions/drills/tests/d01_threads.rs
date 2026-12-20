// Copy of book/ch10-concurrency/drills/tests/d01_threads.rs, run against the solution crate.
use ch10_drills_solution::d01_threads::*;

#[test]
fn owned_sum() {
    let numbers: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum_owned(numbers.clone(), 4), 500_500);
    assert_eq!(parallel_sum_owned(numbers, 7), 500_500, "uneven chunks");
    assert_eq!(
        parallel_sum_owned(vec![5], 8),
        5,
        "more threads than numbers"
    );
    assert_eq!(parallel_sum_owned(Vec::new(), 3), 0);
}

#[test]
fn scoped_sum_borrows() {
    let numbers: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum_scoped(&numbers, 4), 500_500);
    assert_eq!(parallel_sum_scoped(&numbers[..10], 3), 55);
    assert_eq!(parallel_sum_scoped(&[], 3), 0);
    // `numbers` is still ours: nothing was moved or copied out.
    assert_eq!(numbers.len(), 1000);
}

#[test]
fn panics_stay_in_their_thread() {
    assert_eq!(run_isolated(|| 6 * 7), Ok(42));
    assert_eq!(
        run_isolated(|| -> u32 { panic!("reactor breach") }),
        Err("reactor breach".to_string())
    );
    let deck = 3;
    assert_eq!(
        run_isolated(move || -> u32 { panic!("fire on deck {deck}") }),
        Err("fire on deck 3".to_string())
    );
    assert_eq!(
        run_isolated(|| -> u32 { std::panic::panic_any(17u8) }),
        Err("unknown panic".to_string())
    );
}

#[test]
fn results_come_back_in_order() {
    assert_eq!(
        labels("probe", 4),
        ["probe-0", "probe-1", "probe-2", "probe-3"]
    );
    assert!(labels("none", 0).is_empty());
}
