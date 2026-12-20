//! Drill 1: `macro_rules!`.
//!
//! Each macro here is exported (`#[macro_export]`), which puts it at the
//! crate root: the tests call `ch13_drills::hashmap!` and so on.

/// Stands in for an unfinished macro body. It panics like `todo!()`, but
/// its return type is an ordinary `T` rather than `!`, so the code after
/// a stub macro in the tests doesn't get "unreachable" warnings. Delete
/// it once every macro is written.
#[doc(hidden)]
pub fn unfinished<T>(what: &str) -> T {
    todo!("{what}")
}

/// A `HashMap` literal: `hashmap! { "a" => 1, "b" => 2 }`. A trailing
/// comma is allowed, and `hashmap! {}` is an empty map.
///
/// The map is created with exactly the capacity it needs, so building it
/// never reallocates.
#[macro_export]
macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        // TODO: build the map. This line only keeps the arguments used
        // until you do.
        $( let _ = (&$key, &$value); )*
        $crate::d01_macros::unfinished("hashmap!")
    }};
}

/// How many token trees it was given, as a `usize` constant expression:
/// `count!(a b c)` is `3`. Each argument can be any single token tree:
/// an identifier, a literal, or anything in brackets.
///
/// Evaluated at compile time, so it can size an array:
/// `const N: usize = count!(x y z);` (Hint: an array's `.len()` is a
/// constant.)
#[macro_export]
macro_rules! count {
    ($($tree:tt)*) => {{
        // TODO
        $crate::d01_macros::unfinished::<usize>("count!")
    }};
}

/// The largest of one or more values: `max_of!(a, b, c)`. Each argument
/// is evaluated **exactly once**, left to right.
#[macro_export]
macro_rules! max_of {
    // TODO: you'll want more than one rule.
    ($($arg:expr),+ $(,)?) => {{
        $( let _ = &$arg; )+
        $crate::d01_macros::unfinished("max_of!")
    }};
}

/// Panics unless `low <= value <= high`. The message names the
/// expression, not just its value:
///
/// ```text
/// price.amount() = 120, expected between 1 and 100
/// ```
///
/// Like `assert!`, an optional format message can follow.
#[macro_export]
macro_rules! assert_between {
    // TODO: the message is optional, like `assert!`'s.
    ($value:expr, $low:expr, $high:expr $(, $($message:tt)+)?) => {{
        let _ = (&$value, &$low, &$high);
        $( let _ = format!($($message)+); )?
        $crate::d01_macros::unfinished::<()>("assert_between!")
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
            fn fmt(&self, _f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                todo!("Display for {}", stringify!($name))
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = String;

            fn from_str(_text: &str) -> Result<$name, String> {
                todo!("FromStr for {}", stringify!($name))
            }
        }
    };
}
