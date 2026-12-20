//! Chapter 6 acceptance tests: the const-generic ring buffer.

use drift::ring_buffer::RingBuffer;

fn contents<const N: usize>(ring: &RingBuffer<u32, N>) -> Vec<u32> {
    ring.iter().copied().collect()
}

#[test]
fn starts_empty() {
    let ring: RingBuffer<u32, 4> = RingBuffer::new();
    assert!(ring.is_empty());
    assert!(!ring.is_full());
    assert_eq!(ring.len(), 0);
    assert_eq!(ring.capacity(), 4);
    assert_eq!(ring.latest(), None);
    assert_eq!(ring.oldest(), None);
    assert_eq!(ring.iter().next(), None);
}

#[test]
fn fills_then_evicts_the_oldest() {
    let mut ring: RingBuffer<u32, 3> = RingBuffer::new();
    assert_eq!(ring.push(1), None);
    assert_eq!(ring.push(2), None);
    assert_eq!(ring.push(3), None);
    assert!(ring.is_full());
    assert_eq!(contents(&ring), [1, 2, 3]);

    assert_eq!(ring.push(4), Some(1), "evicts and returns the oldest");
    assert_eq!(ring.push(5), Some(2));
    assert_eq!(contents(&ring), [3, 4, 5]);
    assert_eq!(ring.len(), 3);
    assert_eq!(ring.oldest(), Some(&3));
    assert_eq!(ring.latest(), Some(&5));
}

#[test]
fn wraps_around_many_times() {
    let mut ring: RingBuffer<u32, 4> = RingBuffer::new();
    for i in 0..1_000 {
        ring.push(i);
    }
    assert_eq!(contents(&ring), [996, 997, 998, 999]);
}

#[test]
fn iterator_is_double_ended_and_exact() {
    let mut ring: RingBuffer<u32, 4> = RingBuffer::new();
    for i in 1..=6 {
        ring.push(i);
    }
    let backwards: Vec<u32> = ring.iter().rev().copied().collect();
    assert_eq!(backwards, [6, 5, 4, 3]);
    assert_eq!(ring.iter().len(), 4);

    let mut it = ring.iter();
    assert_eq!(it.next(), Some(&3));
    assert_eq!(it.next_back(), Some(&6));
    assert_eq!(it.len(), 2);
    assert_eq!(it.collect::<Vec<_>>(), [&4, &5]);
}

#[test]
fn for_loops_borrow_it() {
    let ring: RingBuffer<u32, 3> = [7, 8, 9].into_iter().collect();
    let mut total = 0;
    for value in &ring {
        total += value;
    }
    assert_eq!(total, 24);
    assert_eq!(ring.len(), 3, "still usable after the loop");
}

#[test]
fn collect_keeps_the_last_n() {
    let ring: RingBuffer<u32, 3> = (1..=10).collect();
    assert_eq!(contents(&ring), [8, 9, 10]);
    let short: RingBuffer<u32, 5> = [1, 2].into_iter().collect();
    assert_eq!(contents(&short), [1, 2]);
}

#[test]
fn works_for_non_copy_types() {
    let mut log: RingBuffer<String, 2> = RingBuffer::new();
    log.push("docked".to_string());
    log.push("bought".to_string());
    let evicted = log.push("sold".to_string());
    assert_eq!(evicted.as_deref(), Some("docked"));
    let lines: Vec<&str> = log.iter().map(String::as_str).collect();
    assert_eq!(lines, ["bought", "sold"]);
}
