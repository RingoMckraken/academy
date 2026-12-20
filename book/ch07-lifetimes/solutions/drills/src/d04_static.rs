use std::fmt::Debug;
use std::thread::JoinHandle;

// Without `'static` on T this fails: `Box<dyn Debug>` is
// `Box<dyn Debug + 'static>`, and T could be a short-lived borrow.
pub fn boxed<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
    Box::new(value)
}

/// A stored command handler. The alias only shortens the name; `Handler`
/// and `Box<dyn Fn(&str) -> String>` are the same type.
pub type Handler = Box<dyn Fn(&str) -> String>;

#[derive(Default)]
pub struct Registry {
    handlers: Vec<(&'static str, Handler)>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry::default()
    }

    pub fn register(&mut self, name: &'static str, handler: impl Fn(&str) -> String + 'static) {
        self.handlers.push((name, Box::new(handler)));
    }

    // Searching from the back finds the most recent registration.
    pub fn call(&self, name: &str, input: &str) -> Option<String> {
        self.handlers
            .iter()
            .rev()
            .find(|(n, _)| *n == name)
            .map(|(_, handler)| handler(input))
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.handlers.iter().map(|(name, _)| *name).collect()
    }
}

pub fn count_in_background(word: String) -> JoinHandle<usize> {
    std::thread::spawn(move || word.chars().count())
}

// Spawn every thread first, then join them all; joining inside the first
// loop would run them one at a time. `s.spawn` closures may borrow `words`
// because `scope` waits for them before returning.
pub fn parallel_lengths(words: &[String]) -> Vec<usize> {
    std::thread::scope(|s| {
        let handles: Vec<_> = words
            .iter()
            .map(|word| s.spawn(move || word.chars().count()))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("counting can't panic"))
            .collect()
    })
}

pub fn leak_name(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}
