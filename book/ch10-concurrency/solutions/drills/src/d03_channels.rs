use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    pub label: String,
    pub mass: u32,
}

pub fn total_mass(manifests: Vec<Vec<Crate>>) -> u32 {
    let (tx, rx) = mpsc::channel();
    for manifest in manifests {
        let tx = tx.clone();
        thread::spawn(move || {
            for item in manifest {
                tx.send(item).unwrap();
            }
        });
    }
    drop(tx); // only the threads' clones remain; when they finish, `rx` ends
    rx.iter().map(|item| item.mass).sum()
}

// Each stage owns its receiver and its sender. `for x in rx` ends when
// the previous stage's sender is dropped (its thread returned), and then
// this stage returns and drops *its* sender. Closing ripples downstream.
pub fn pipeline(labels: Vec<String>, min: u32) -> Vec<Crate> {
    let (label_tx, label_rx) = mpsc::channel::<String>();
    let (crate_tx, crate_rx) = mpsc::channel::<Crate>();
    let (kept_tx, kept_rx) = mpsc::channel::<Crate>();

    thread::spawn(move || {
        for label in label_rx {
            let mass = label.len() as u32;
            crate_tx.send(Crate { label, mass }).unwrap();
        }
    });
    thread::spawn(move || {
        for item in crate_rx.iter().filter(|c| c.mass > min) {
            kept_tx.send(item).unwrap();
        }
    });
    for label in labels {
        label_tx.send(label).unwrap();
    }
    drop(label_tx);
    kept_rx.iter().collect()
}

pub fn max_backlog(items: usize, capacity: usize) -> usize {
    let (tx, rx) = mpsc::sync_channel::<usize>(capacity);
    let waiting = Arc::new(AtomicUsize::new(0));
    let max = Arc::new(AtomicUsize::new(0));

    let consumer = {
        let waiting = Arc::clone(&waiting);
        thread::spawn(move || {
            for _ in rx {
                waiting.fetch_sub(1, Ordering::SeqCst);
                thread::yield_now(); // a slow consumer
            }
        })
    };
    for i in 0..items {
        let now = waiting.fetch_add(1, Ordering::SeqCst) + 1;
        max.fetch_max(now, Ordering::SeqCst);
        tx.send(i).unwrap(); // blocks while the channel is full
    }
    drop(tx);
    consumer.join().unwrap();
    max.load(Ordering::SeqCst)
}

pub enum Request {
    Square(u64, mpsc::Sender<u64>),
    Stop,
}

pub fn start_worker() -> (mpsc::Sender<Request>, thread::JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        for request in rx {
            match request {
                // The asker may have given up and dropped its receiver;
                // that's its business, so ignore the send error.
                Request::Square(n, reply) => {
                    let _ = reply.send(n * n);
                }
                Request::Stop => break,
            }
        }
    });
    (tx, handle)
}
