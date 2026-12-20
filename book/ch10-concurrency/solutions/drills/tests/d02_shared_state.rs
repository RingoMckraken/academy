// Copy of book/ch10-concurrency/drills/tests/d02_shared_state.rs, run against the solution crate.
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ch10_drills_solution::d02_shared_state::*;

#[test]
fn counters_dont_lose_increments() {
    assert_eq!(count_with_atomic(8, 10_000), 80_000);
    assert_eq!(count_with_mutex(8, 10_000), 80_000);
    assert_eq!(count_with_atomic(0, 10), 0);
}

#[test]
fn transfers_move_money() {
    let bank = Bank::new(&[100, 50]);
    assert!(bank.transfer(0, 1, 30));
    assert_eq!((bank.balance(0), bank.balance(1)), (70, 80));
    assert!(bank.transfer(1, 0, 80));
    assert_eq!((bank.balance(0), bank.balance(1)), (150, 0));
    assert!(!bank.transfer(1, 0, 1), "can't afford it");
    assert!(!bank.transfer(0, 0, 1), "same account");
    assert_eq!(bank.total(), 150);
}

#[test]
fn opposite_transfers_dont_deadlock() {
    let bank = Arc::new(Bank::new(&[1_000_000, 1_000_000]));
    let (done_tx, done_rx) = mpsc::channel();
    for (from, to) in [(0, 1), (1, 0), (0, 1), (1, 0)] {
        let bank = Arc::clone(&bank);
        let done = done_tx.clone();
        thread::spawn(move || {
            for _ in 0..20_000 {
                bank.transfer(from, to, 1);
            }
            done.send(()).unwrap();
        });
    }
    drop(done_tx); // so a panicked thread shows up as a disconnect, not a wait
    for _ in 0..4 {
        done_rx.recv_timeout(Duration::from_secs(10)).expect(
            "a transfer thread panicked, or deadlocked: transfers in opposite \
             directions waiting on each other's locks",
        );
    }
    assert_eq!(bank.total(), 2_000_000, "no money created or lost");
}

#[test]
fn readers_and_a_writer() {
    let board = Arc::new(PriceBoard::new(vec![40, 25, 60]));
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let board = Arc::clone(&board);
            thread::spawn(move || board.cheapest())
        })
        .collect();
    for r in readers {
        let seen = r.join().unwrap();
        assert!(seen == Some(25) || seen == Some(50), "{seen:?}");
    }
    board.adjust(200);
    assert_eq!(board.cheapest(), Some(50));
    assert_eq!(PriceBoard::default().cheapest(), None);
}

#[test]
fn poisoned_locks_can_be_recovered() {
    let counter = Arc::new(Mutex::new(7u64));
    let c = Arc::clone(&counter);
    let crashed = thread::spawn(move || {
        let _guard = c.lock().unwrap();
        panic!("crashed while holding the lock");
    })
    .join();
    assert!(crashed.is_err());
    assert!(counter.is_poisoned());
    assert_eq!(read_despite_poison(&counter), 7);
}
