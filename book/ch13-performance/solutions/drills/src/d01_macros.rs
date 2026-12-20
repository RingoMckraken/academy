//! Drill 1: `macro_rules!`.
//!
//! Each macro here is exported (`#[macro_export]`), which puts it at the
//! crate root: the tests call `ch13_drills_solution::hashmap!` and so on.

/// A `HashMap` literal: `hashmap! { "a" => 1, "b" => 2 }`. A trailing
/// comma is allowed, and `hashmap! {}` is an empty map.
///
/// The map is created with exactly the capacity it needs, so building it
/// never reallocates. Counting the entries is the `count!` macro's job.
#[macro_export]
macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = ::std::collections::HashMap::with_capacity($crate::count!($($key)*));
        $( map.insert($key, $value); )*
        map
    }};
}

/// How many token trees it was given, as a `usize` constant expression:
/// `count!(a b c)` is `3`. Each argument can be any single token tree:
/// an identifier, a literal, or anything in brackets.
///
/// Works by replacing each tree with `()` and taking the length of the
/// array. It's evaluated at compile time, so it can size an array:
/// `const N: usize = count!(x y z);`
#[macro_export]
macro_rules! count {
    // Rules are tried top to bottom, and the first match wins. This
    // internal rule must come first: `$($tree:tt)*` below matches
    // *anything*, including `@unit x`, and would recurse forever.
    (@unit $tree:tt) => { () };
    () => { 0usize };
    ($($tree:tt)*) => { [$( $crate::count!(@unit $tree) ),*].len() };
}

/// The largest of one or more values: `max_of!(a, b, c)`. Each argument
/// is evaluated **exactly once**, left to right.
///
/// A recursive macro: one argument is the base case; more peel off the
/// first and recurse on the rest. Binding each argument to a variable
/// before comparing is what makes "exactly once" true. The naive
/// `if $a > $b { $a } else { $b }` evaluates the winner twice, which is
/// wrong for `max_of!(next(), next())`.
#[macro_export]
macro_rules! max_of {
    ($only:expr $(,)?) => { $only };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let first = $first;
        let rest = $crate::max_of!($($rest),+);
        if first >= rest { first } else { rest }
    }};
}

/// Panics unless `low <= value <= high`. The message names the
/// expression, not just its value:
///
/// ```text
/// price.amount() = 120, expected between 1 and 100
/// ```
///
/// `stringify!` turns the expression's tokens into a string at compile
/// time. Like `assert!`, an optional format message can follow.
#[macro_export]
macro_rules! assert_between {
    ($value:expr, $low:expr, $high:expr $(,)?) => {
        $crate::assert_between!($value, $low, $high, "")
    };
    ($value:expr, $low:expr, $high:expr, $($message:tt)+) => {{
        let (value, low, high) = (&$value, &$low, &$high);
        if !(low <= value && value <= high) {
            panic!(
                "{} = {:?}, expected between {:?} and {:?}. {}",
                stringify!($value),
                value,
                low,
                high,
                format_args!($($message)+)
            );
        }
    }};
}

/// An id newtype, like Drift's `ShipId` and `SystemId`:
///
/// ```text
/// id_type!(ProbeId, "PRB");
/// ```
///
/// makes `pub struct ProbeId(pub u32)` with the usual derives, a
/// `Display` that prints `PRB-0007`, and a `FromStr` that parses it back
/// (and nothing else).
#[macro_export]
macro_rules! id_type {
    ($name:ident, $prefix:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                // `concat!` joins literals at compile time: "PRB" "-{:04}".
                write!(f, concat!($prefix, "-{:04}"), self.0)
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = String;

            fn from_str(text: &str) -> Result<$name, String> {
                text.strip_prefix(concat!($prefix, "-"))
                    .and_then(|digits| digits.parse().ok())
                    .map($name)
                    .ok_or_else(|| format!("not a {}: {text:?}", stringify!($name)))
            }
        }
    };
}
