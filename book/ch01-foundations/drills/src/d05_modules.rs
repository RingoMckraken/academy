//! # Drill 5: modules, visibility and re-exports
//!
//! Read the code before you start. It's laid out like a real library:
//!
//! - `naming` is a private helper module.
//! - `registry` is a private module holding the `Registry` type.
//! - `pub use registry::Registry;` re-exports the type, so callers write
//!   `d05_modules::Registry` and never see the `registry` module. You can
//!   rearrange the files later without breaking anyone.
//!
//! Your tasks:
//! 1. Implement the `Registry` methods. `register` **must** call
//!    `naming::generate`.
//! 2. When you write that call, the compiler rejects it (E0603: private
//!    function). Fix it with the **narrowest** visibility that works. `pub`
//!    is too wide. Look up `pub(super)` and `pub(crate)`, and work out why
//!    `registry` can't see `naming`'s private items when `naming` could see
//!    its parent's.
//! 3. Keep the `naming` module and the `names` field private. The two
//!    `compile_fail` doc tests below check that. They pass when the code
//!    inside them *fails* to compile. Run them with
//!    `cargo test -p ch01-drills --doc`.
//!
//! The lesson: in Rust, privacy is per *module*, not per type. A child
//! module sees its parent's private items, but siblings and the parent
//! don't see a child's private items.
//!
//! ```compile_fail
//! // `naming` is an implementation detail and must not be reachable.
//! let _ = ch01_drills::d05_modules::naming::generate(1);
//! ```
//!
//! ```compile_fail
//! // Registry's storage must stay private: callers go through methods.
//! let r = ch01_drills::d05_modules::Registry::new();
//! let _ = r.names;
//! ```
//!
//! Run: `cargo test -p ch01-drills --test d05_modules`

pub use registry::Registry;

mod naming {
    const PREFIXES: [&str; 4] = ["Nova", "Vega", "Orion", "Lyra"];
    const SUFFIXES: [&str; 3] = ["Prime", "Station", "Reach"];

    /// Deterministic station name from a seed. (Provided. Don't change it.)
    ///
    /// seed 0 -> "Nova Prime", seed 5 -> "Vega Station", seed 12 -> "Nova Prime".
    fn generate(seed: u32) -> String {
        let seed = seed as usize; // u32 -> usize is lossless on 32/64-bit targets
        let prefix = PREFIXES[seed % PREFIXES.len()];
        let suffix = SUFFIXES[(seed / PREFIXES.len()) % SUFFIXES.len()];
        format!("{prefix} {suffix}")
    }
}

mod registry {
    pub struct Registry {
        names: Vec<String>,
    }

    impl Registry {
        pub fn new() -> Registry {
            todo!()
        }

        /// Generate a name for `seed`, store it, and return its index.
        ///
        /// Names must be unique. If the generated name is already taken,
        /// append `" #2"`, then `" #3"`, and so on, until it's free.
        /// e.g. seeds 0, 12, 24 -> "Nova Prime", "Nova Prime #2", "Nova Prime #3".
        ///
        /// `Vec::contains` and a `loop` or `while` are all you need.
        pub fn register(&mut self, seed: u32) -> usize {
            todo!()
        }

        /// The name at `index`, or `None` if out of range.
        ///
        /// Note the return type: we lend out a `&str` view of the name, not
        /// the `String` itself. Look at `Vec::get` and `String::as_str`.
        pub fn get(&self, index: usize) -> Option<&str> {
            todo!()
        }

        pub fn len(&self) -> usize {
            todo!()
        }

        // Clippy expects collection-like types with `len` to have `is_empty`.
        pub fn is_empty(&self) -> bool {
            todo!()
        }
    }

    // Clippy also expects `Default` when there's a no-argument `new`.
    impl Default for Registry {
        fn default() -> Self {
            Self::new()
        }
    }
}
