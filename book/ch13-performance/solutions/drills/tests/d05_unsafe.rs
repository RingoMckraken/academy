// Copy of book/ch13-performance/drills/tests/d05_unsafe.rs, run against the solution crate.
use std::rc::Rc;

use ch13_drills_solution::d05_unsafe::*;

// --- two_mut ----------------------------------------------------------------

#[test]
fn two_mut_swaps_through_both_references() {
    let mut cargo = [10, 20, 30, 40];
    let (a, b) = two_mut(&mut cargo, 3, 0);
    std::mem::swap(a, b);
    assert_eq!(cargo, [40, 20, 30, 10]);
}

#[test]
fn two_mut_works_on_non_copy_values() {
    let mut names = vec!["Sol".to_string(), "Vega".to_string()];
    let (a, b) = two_mut(&mut names, 0, 1);
    a.push_str(" Prime");
    b.push_str(" II");
    assert_eq!(names, ["Sol Prime", "Vega II"]);
}

#[test]
#[should_panic(expected = "two different indices")]
fn two_mut_refuses_the_same_index() {
    let mut v = [1, 2, 3];
    two_mut(&mut v, 1, 1);
}

#[test]
#[should_panic(expected = "out of bounds")]
fn two_mut_refuses_out_of_bounds() {
    let mut v = [1, 2, 3];
    two_mut(&mut v, 0, 3);
}

#[test]
fn two_mut_agrees_with_the_safe_version() {
    for (i, j) in [(0, 1), (1, 0), (0, 4), (4, 2)] {
        let mut a = [0, 1, 2, 3, 4];
        let mut b = a;
        let (x, y) = two_mut(&mut a, i, j);
        *x += 10;
        *y += 100;
        let (x, y) = two_mut_safe(&mut b, i, j);
        *x += 10;
        *y += 100;
        assert_eq!(a, b, "({i}, {j})");
    }
}

// --- as_bytes ------------------------------------------------------------------

#[test]
fn as_bytes_is_the_native_byte_order() {
    let values = [1u32, 0x0102_0304, u32::MAX];
    let expected: Vec<u8> = values.iter().flat_map(|v| v.to_ne_bytes()).collect();
    assert_eq!(as_bytes(&values), expected);
    assert_eq!(as_bytes(&[]), &[] as &[u8]);
}

#[test]
fn as_bytes_does_not_copy() {
    let values = [7u32; 3];
    let bytes = as_bytes(&values);
    assert_eq!(bytes.len(), 12);
    assert_eq!(bytes.as_ptr(), values.as_ptr().cast::<u8>(), "same memory");
}

// --- StackVec --------------------------------------------------------------------

#[test]
fn push_pop_and_slices() {
    let mut v: StackVec<u32, 3> = StackVec::new();
    assert!(v.is_empty());
    assert_eq!(v.push(1), Ok(()));
    assert_eq!(v.push(2), Ok(()));
    assert_eq!(v.push(3), Ok(()));
    assert_eq!(v.push(4), Err(4), "full: the value comes back");
    assert_eq!(v.as_slice(), [1, 2, 3]);
    v.as_mut_slice()[0] = 10;
    assert_eq!(v.pop(), Some(3));
    assert_eq!(v.as_slice(), [10, 2]);
    assert_eq!(v.len(), 2);
}

#[test]
fn a_zero_capacity_vec_is_always_full() {
    let mut v: StackVec<String, 0> = StackVec::new();
    assert_eq!(v.push("x".into()), Err("x".to_string()));
    assert_eq!(v.pop(), None);
    assert_eq!(v.as_slice(), [] as [String; 0]);
}

#[test]
fn values_are_moved_out_exactly_once() {
    let mut v: StackVec<String, 2> = StackVec::new();
    v.push("Kestrel".to_string()).unwrap();
    v.push("Wren".to_string()).unwrap();
    assert_eq!(v.pop().as_deref(), Some("Wren"));
    assert_eq!(v.pop().as_deref(), Some("Kestrel"));
    assert_eq!(v.pop(), None);
}

/// `Rc::strong_count` tells us how many clones are alive, so it detects
/// both leaks (a count that stays high) and double drops (which would
/// usually crash, and which Miri reports).
#[test]
fn dropping_the_vec_drops_what_is_left() {
    let token = Rc::new(());
    {
        let mut v: StackVec<Rc<()>, 4> = StackVec::new();
        v.push(Rc::clone(&token)).unwrap();
        v.push(Rc::clone(&token)).unwrap();
        v.push(Rc::clone(&token)).unwrap();
        assert_eq!(Rc::strong_count(&token), 4);
        drop(v.pop());
        assert_eq!(Rc::strong_count(&token), 3, "pop hands over ownership");
    }
    assert_eq!(Rc::strong_count(&token), 1, "the rest dropped with the vec");
}

#[test]
fn a_rejected_push_does_not_leak() {
    let token = Rc::new(());
    let mut v: StackVec<Rc<()>, 1> = StackVec::new();
    v.push(Rc::clone(&token)).unwrap();
    let rejected = v.push(Rc::clone(&token)).unwrap_err();
    drop(rejected);
    drop(v);
    assert_eq!(Rc::strong_count(&token), 1);
}
