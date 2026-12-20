//! # Drill 5: modules, visibility and re-exports (reference solution)
//!
//! ```compile_fail
//! let _ = ch01_drills_solution::d05_modules::naming::generate(1);
//! ```
//!
//! ```compile_fail
//! let r = ch01_drills_solution::d05_modules::Registry::new();
//! let _ = r.names;
//! ```

// The facade: callers see `d05_modules::Registry` and nothing else. We
// could later split `registry` into five files and no caller would notice.
pub use registry::Registry;

mod naming {
    const PREFIXES: [&str; 4] = ["Nova", "Vega", "Orion", "Lyra"];
    const SUFFIXES: [&str; 3] = ["Prime", "Station", "Reach"];

    // pub(super): visible to the parent module (d05_modules) and therefore to
    // its other children, such as `registry`. Nothing outside d05_modules
    // can see it. pub(crate) would also work but is wider than needed.
    pub(super) fn generate(seed: u32) -> String {
        let seed = seed as usize;
        let prefix = PREFIXES[seed % PREFIXES.len()];
        let suffix = SUFFIXES[(seed / PREFIXES.len()) % SUFFIXES.len()];
        format!("{prefix} {suffix}")
    }
}

mod registry {
    // `super::` walks up one module. `crate::d05_modules::naming` also works.
    use super::naming;

    pub struct Registry {
        names: Vec<String>, // private: only code in `registry` can touch it
    }

    impl Registry {
        pub fn new() -> Registry {
            Registry { names: Vec::new() }
        }

        pub fn register(&mut self, seed: u32) -> usize {
            let base = naming::generate(seed);
            let mut candidate = base.clone(); // we need `base` again inside the loop
            let mut n = 2;
            while self.names.contains(&candidate) {
                candidate = format!("{base} #{n}");
                n += 1;
            }
            self.names.push(candidate); // moves the String into the Vec
            self.names.len() - 1
        }

        // `Vec::get` returns Option<&String>, and `.map(String::as_str)` turns
        // that into Option<&str>. A method path can be passed where a
        // closure is expected. `.map(|s| s.as_str())` is equivalent.
        pub fn get(&self, index: usize) -> Option<&str> {
            self.names.get(index).map(String::as_str)
        }

        pub fn len(&self) -> usize {
            self.names.len()
        }

        // Clippy (`len_without_is_empty`) will ask for this once `len` is pub.
        // A good habit for collection-like types.
        pub fn is_empty(&self) -> bool {
            self.names.is_empty()
        }
    }

    // And once `new()` takes no args, clippy suggests implementing Default too.
    impl Default for Registry {
        fn default() -> Self {
            Self::new()
        }
    }
}
