//! # Drill 2: closures and the `Fn` traits
//!
//! A closure is an anonymous struct holding whatever it *captures*, plus a
//! call method. Which of three traits it implements depends on what the
//! body does with its captures:
//!
//! | Trait | Body may... | Callable | Java / Go |
//! |-------|-------------|----------|-----------|
//! | `Fn` | only read captures | many times, even concurrently | a lambda over effectively-final vars / a Go func |
//! | `FnMut` | mutate captures | many times, one at a time | (Java forbids this, Go allows it freely) |
//! | `FnOnce` | move captures out (consume them) | once | none |
//!
//! Every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`. So
//! **accept the most permissive trait you can** (`FnOnce` > `FnMut` > `Fn`
//! for parameters), and callers can pass more kinds of closure.
//!
//! `move |..| ..` makes a closure take *ownership* of its captures instead
//! of borrowing them. You need it when the closure outlives the current
//! function: when you return it, store it, or send it to a thread.
//!
//! Run: `cargo test -p ch06-drills --test d02_closures`

/// Call `f` `n` times. `FnMut`, because the caller's closure may update
/// something it captured (a counter, a Vec).
pub fn repeat<F: FnMut()>(n: u32, mut f: F) {
    todo!()
}

/// Call `f` once and return its result. `FnOnce` is the most permissive
/// bound, so any closure fits, including one that moves a captured String out.
pub fn run_once<F: FnOnce() -> String>(f: F) -> String {
    todo!()
}

/// Return a closure that adds `amount`. `impl Fn(u32) -> u32` is a single,
/// unnamed closure type. It needs `move`: `amount` is a local, and the
/// closure outlives this function.
pub fn adder(amount: u32) -> impl Fn(u32) -> u32 {
    // Placeholder: a bare `todo!()` can't stand in for `impl Fn` (its type
    // `!` isn't a closure), so the stubs return closures that panic.
    // Replace the whole closure.
    |_| todo!()
}

/// Return a closure that yields 1, 2, 3, ... on successive calls. It owns
/// and mutates its counter, so it's `FnMut`.
pub fn counter() -> impl FnMut() -> u32 {
    || todo!() // placeholder: replace the whole closure
}

/// `f` then `g`: `compose(f, g)(x) == g(f(x))`.
pub fn compose<F, G>(f: F, g: G) -> impl Fn(u32) -> u32
where
    F: Fn(u32) -> u32,
    G: Fn(u32) -> u32,
{
    |_| todo!() // placeholder: replace the whole closure
}

/// A **type alias**: a shorter name for a long type. It's not a new type
/// (unlike a newtype), just a nickname, so `Stage` and
/// `Box<dyn Fn(u32) -> u32>` are interchangeable.
pub type Stage = Box<dyn Fn(u32) -> u32>;

/// A pipeline of *different* closures needs trait objects: each closure is
/// its own type, so they can only share a Vec as `Box<dyn Fn>`.
/// Apply every stage in order.
pub fn run_pipeline(stages: &[Stage], input: u32) -> u32 {
    todo!()
}

/// Build the pipeline: `"add N"`, `"mul N"` or `"cap N"` (min with N), one
/// per entry. Unknown words or bad numbers -> `None`.
/// e.g. `["add 3", "mul 2", "cap 10"]` applied to 4 -> ((4+3)*2).min(10) = 10.
pub fn parse_pipeline(spec: &[&str]) -> Option<Vec<Stage>> {
    todo!()
}

/// Sort ship names by length, then alphabetically. Use `sort_by_key` with a
/// closure returning a tuple: tuples compare element by element.
pub fn sort_names(names: &mut [&str]) {
    todo!()
}

/// Count how many readings pass `test`, using a closure that *borrows*
/// `threshold` from this function's arguments. Write the closure inline:
/// `count_where(readings, |r| r > threshold)`, with `count_where` below.
pub fn count_above(readings: &[i32], threshold: i32) -> usize {
    todo!()
}

/// Generic over any predicate. `impl Fn(i32) -> bool` in argument position
/// means the same as a named generic `P: Fn(i32) -> bool`.
pub fn count_where(readings: &[i32], test: impl Fn(i32) -> bool) -> usize {
    todo!()
}
