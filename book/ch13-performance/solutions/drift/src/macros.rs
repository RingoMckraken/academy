//! Chapter 13's macro: one list of variants, and everything that has to
//! agree with it is generated from that list.

/// A fieldless enum plus everything that must stay in step with its list
/// of variants:
///
/// - `ALL`: every variant, in declaration order, as an array;
/// - `COUNT`: how many there are, usable as an array length;
/// - `index()`: the variant's position in `ALL`;
/// - `name()`: a stable name (the variant's own, unless given with `= "..."`);
/// - `from_name()`: the reverse, ignoring case and surrounding spaces;
/// - `Display`, which prints the name and respects width and alignment.
///
/// ```ignore
/// enum_all! {
///     #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
///     pub enum Economy {
///         Agricultural,
///         HighTech = "High-Tech",
///     }
/// }
/// ```
///
/// Before this macro, each enum listed its variants three or four times
/// (the enum, `ALL`, `name`, sometimes `COUNT`), and adding a variant
/// meant finding every list. Now there's one.
macro_rules! enum_all {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident $(= $label:literal)?
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl $name {
            /// How many variants exist. Usable as an array length.
            ///
            /// Counted by building an array of one `()` per variant and
            /// taking its length, all at compile time.
            pub const COUNT: usize = [$( $crate::macros::enum_all!(@unit $variant) ),+].len();

            /// Every variant, in declaration order.
            pub const ALL: [$name; $name::COUNT] = [$( $name::$variant ),+];

            /// Position in `ALL`, for indexing fixed-size arrays. A
            /// fieldless enum's discriminants are 0, 1, 2, ... in
            /// declaration order, so this is a cast, not a search.
            pub fn index(self) -> usize {
                self as usize
            }

            /// A stable name, used in saved games and galaxy files.
            pub fn name(self) -> &'static str {
                match self {
                    $( $name::$variant => $crate::macros::enum_all!(@label $variant $($label)?), )+
                }
            }

            /// The variant called `name`, ignoring case and surrounding
            /// whitespace.
            pub fn from_name(name: &str) -> Option<$name> {
                let name = name.trim();
                $name::ALL
                    .into_iter()
                    .find(|v| v.name().eq_ignore_ascii_case(name))
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                // `pad` respects width and alignment: `{:<12}` lines up.
                f.pad(self.name())
            }
        }
    };

    // Internal rules. The `@` prefix is a convention: no caller would
    // write it, so these can't collide with the public form above.
    (@unit $variant:ident) => { () };
    (@label $variant:ident) => { stringify!($variant) };
    (@label $variant:ident $label:literal) => { $label };
}

// Makes the macro importable by path: `use crate::macros::enum_all;`.
// Without this, a `macro_rules!` macro is only visible textually, below
// its definition.
pub(crate) use enum_all;
