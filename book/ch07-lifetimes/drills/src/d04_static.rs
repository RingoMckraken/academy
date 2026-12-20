//! # Drill 4: `'static`, bounds, and scoped threads
//!
//! `cargo test -p ch07-drills --test d04_static`
//!
//! Two different things are spelled `'static`:
//!
//! - `&'static T`: a reference valid for the whole program (string
//!   literals, `static` items, leaked boxes).
//! - `T: 'static`: a *bound*. `T` contains no references shorter than
//!   `'static`. Every owned type (`String`, `Vec<u32>`, `Ship`) meets it,
//!   even though those values are dropped like any other.
//!
//! Threads and trait objects in structs ask for the bound. This drill
//! shows what it rules out, and how scoped threads avoid it.

use std::fmt::Debug;
use std::thread::JoinHandle;

/// Box any `'static` value as a trait object. Passing a `String` works;
/// passing a `&str` borrowed from a local doesn't (try it in a test).
pub fn boxed<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    todo!()
}

/// A stored command handler. The alias only shortens the name; `Handler`
/// and `Box<dyn Fn(&str) -> String>` are the same type.
pub type Handler = Box<dyn Fn(&str) -> String>;

/// Named command handlers. `Box<dyn Fn(&str) -> String>` in a struct means
/// `Box<dyn Fn(&str) -> String + 'static>`: the stored closures can't
/// borrow locals, because the registry might outlive them.
#[derive(Default)]
pub struct Registry {
    handlers: Vec<(&'static str, Handler)>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    /// `name: &'static str` means names must be literals (or leaked).
    /// That's a real trade-off: what would `String` cost, and what would
    /// it allow?
    pub fn register(&mut self, name: &'static str, handler: impl Fn(&str) -> String + 'static) {
        todo!()
    }

    /// Run the handler called `name` (the most recently registered one,
    /// if there are several). `None` if there's no handler with that name.
    pub fn call(&self, name: &str, input: &str) -> Option<String> {
        todo!()
    }

    pub fn names(&self) -> Vec<&'static str> {
        todo!()
    }
}

/// Count `word`'s characters on a new thread. `spawn` needs the closure to
/// be `'static`, so the thread must own `word`.
pub fn count_in_background(word: String) -> JoinHandle<usize> {
    todo!()
}

/// The length of each word, each counted on its own thread. The words are
/// *borrowed*, so `thread::spawn` can't be used. Use `std::thread::scope`:
/// scoped threads are guaranteed to finish before `scope` returns, so they
/// may borrow anything that outlives the scope.
pub fn parallel_lengths(words: &[String]) -> Vec<usize> {
    todo!()
}

/// Turn a runtime string into a `&'static str` by leaking it: the memory is
/// never freed. Legitimate for things that live until the program exits
/// (configuration, interned names). A leak in a loop is a memory leak.
pub fn leak_name(name: String) -> &'static str {
    todo!()
}
