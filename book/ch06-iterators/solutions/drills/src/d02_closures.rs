//! # Drill 2: closures and the `Fn` traits (reference solution)

pub fn repeat<F: FnMut()>(n: u32, mut f: F) {
    for _ in 0..n {
        f();
    }
}

pub fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

// Without `move`, the closure would borrow `amount`, a local that dies when
// adder returns: E0373 "closure may outlive the current function".
pub fn adder(amount: u32) -> impl Fn(u32) -> u32 {
    move |x| x + amount
}

// The closure owns `count`. Each call mutates it, hence FnMut.
pub fn counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

pub fn compose<F, G>(f: F, g: G) -> impl Fn(u32) -> u32
where
    F: Fn(u32) -> u32,
    G: Fn(u32) -> u32,
{
    move |x| g(f(x))
}

/// A **type alias**: a shorter name for a long type. It's not a new type
/// (unlike a newtype), just a nickname, so `Stage` and
/// `Box<dyn Fn(u32) -> u32>` are interchangeable.
pub type Stage = Box<dyn Fn(u32) -> u32>;

pub fn run_pipeline(stages: &[Stage], input: u32) -> u32 {
    stages.iter().fold(input, |value, stage| stage(value))
}

// Each arm makes a different closure type. Boxing erases the difference so
// they can share one Vec. `collect` into `Option<Vec<_>>` stops at the
// first `None`.
pub fn parse_pipeline(spec: &[&str]) -> Option<Vec<Stage>> {
    spec.iter()
        .map(|entry| {
            let (word, number) = entry.split_once(' ')?;
            let n: u32 = number.trim().parse().ok()?;
            let stage: Stage = match word {
                "add" => Box::new(move |x| x + n),
                "mul" => Box::new(move |x| x * n),
                "cap" => Box::new(move |x| x.min(n)),
                _ => return None,
            };
            Some(stage)
        })
        .collect()
}

pub fn sort_names(names: &mut [&str]) {
    names.sort_by_key(|name| (name.len(), *name));
}

// The closure borrows `threshold` (a Copy value, so it could copy it, but
// closures capture by reference unless `move` is used or a move is needed).
pub fn count_above(readings: &[i32], threshold: i32) -> usize {
    count_where(readings, |r| r > threshold)
}

pub fn count_where(readings: &[i32], test: impl Fn(i32) -> bool) -> usize {
    readings.iter().filter(|&&r| test(r)).count()
}
