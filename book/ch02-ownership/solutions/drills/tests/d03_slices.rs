// Copy of book/ch02-ownership/drills/tests/d03_slices.rs, run against the solution crate.
use ch02_drills_solution::d03_slices::*;

#[test]
fn recent_prices() {
    let p = [10, 20, 30, 40];
    assert_eq!(recent(&p, 2), &[30, 40]);
    assert_eq!(recent(&p, 0), &[] as &[u32]);
    assert_eq!(recent(&p, 99), &p);
    assert_eq!(recent(&[], 3), &[] as &[u32]);
}

#[test]
fn ranges() {
    assert_eq!(price_range(&[5, 1, 9, 3]), Some((1, 9)));
    assert_eq!(price_range(&[7]), Some((7, 7)));
    assert_eq!(price_range(&[]), None);
}

#[test]
fn clamping_in_place() {
    let mut p = vec![1, 50, 100, 150];
    clamp_all(&mut p, 20, 120);
    assert_eq!(p, vec![20, 50, 100, 120]);

    let mut q = [1, 50, 200];
    clamp_all(&mut q, 120, 20); // swapped bounds: no panic
    assert_eq!(q, [20, 50, 120]);

    clamp_all(&mut p[..2], 0, 30); // works on part of a Vec, too
    assert_eq!(p, vec![20, 30, 100, 120]);
}

#[test]
fn halving() {
    assert_eq!(halves(&[1, 2, 3, 4]), (&[1, 2][..], &[3, 4][..]));
    assert_eq!(halves(&[1, 2, 3]), (&[1, 2][..], &[3][..]));
    assert_eq!(halves(&[1]), (&[1][..], &[][..]));
    assert_eq!(halves(&[]), (&[][..], &[][..]));
}

#[test]
fn rotation() {
    let mut p = [1, 2, 3, 4, 5];
    rotate_recent_first(&mut p, 2);
    assert_eq!(p, [4, 5, 1, 2, 3]);

    let mut q = [1, 2, 3];
    rotate_recent_first(&mut q, 7); // 7 % 3 == 1
    assert_eq!(q, [3, 1, 2]);

    let mut empty: [u32; 0] = [];
    rotate_recent_first(&mut empty, 3);
}

#[test]
fn longest_rising_run() {
    assert_eq!(longest_rise(&[5, 1, 2, 3, 1, 2]), &[1, 2, 3]);
    assert_eq!(longest_rise(&[3, 2, 1]), &[3]);
    assert_eq!(longest_rise(&[1, 2, 1, 2]), &[1, 2], "earliest wins ties");
    assert_eq!(longest_rise(&[1, 1, 1]), &[1], "equal is not rising");
    assert_eq!(longest_rise(&[1, 2, 3, 4]), &[1, 2, 3, 4]);
    assert_eq!(longest_rise(&[]), &[] as &[u32]);
}

#[test]
fn longest_rise_borrows_from_input() {
    let history = vec![9, 1, 2, 3];
    let run = longest_rise(&history);
    assert!(std::ptr::eq(run.as_ptr(), history[1..].as_ptr()));
}
