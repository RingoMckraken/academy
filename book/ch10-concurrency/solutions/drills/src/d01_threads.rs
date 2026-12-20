use std::thread;

// Each chunk becomes an owned Vec moved into its thread. The JoinHandles
// are collected first, then joined: joining inside the same loop that
// spawns would wait for each thread before starting the next.
pub fn parallel_sum_owned(numbers: Vec<u64>, chunks: usize) -> u64 {
    let size = numbers.len().div_ceil(chunks.max(1)).max(1);
    let handles: Vec<thread::JoinHandle<u64>> = numbers
        .chunks(size)
        .map(|chunk| {
            let chunk = chunk.to_vec(); // owned: the thread may outlive `numbers`
            thread::spawn(move || chunk.iter().sum())
        })
        .collect();
    handles
        .into_iter()
        .map(|h| h.join().expect("summing doesn't panic"))
        .sum()
}

// `scope` joins every thread before it returns, so the closures may
// borrow `numbers`. The handles still need collecting before joining.
pub fn parallel_sum_scoped(numbers: &[u64], chunks: usize) -> u64 {
    let size = numbers.len().div_ceil(chunks.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

pub fn run_isolated<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    thread::spawn(job).join().map_err(|payload| {
        if let Some(text) = payload.downcast_ref::<&str>() {
            text.to_string()
        } else if let Some(text) = payload.downcast_ref::<String>() {
            text.clone()
        } else {
            "unknown panic".to_string()
        }
    })
}

// Joining the handles in spawn order gives results in `i` order, whatever
// order the threads actually finish in.
pub fn labels(name: &str, count: usize) -> Vec<String> {
    let handles: Vec<_> = (0..count)
        .map(|i| {
            let name = name.to_string();
            thread::spawn(move || format!("{name}-{i}"))
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}
