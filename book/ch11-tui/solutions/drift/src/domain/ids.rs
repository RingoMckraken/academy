use std::fmt;

// Two newtypes over u32. `ShipId(3) == SystemId(3)` doesn't compile, and
// that's the whole point: you can't pass a ship id where a system id is
// expected. Go's `type ShipId uint32` gets you most of the way, but Go will
// still convert an untyped constant silently. Rust never will.
//
// The fields are `pub` because there's no invariant to protect: any u32 is a
// valid id. Compare with `Credits`, whose field is private.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShipId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemId(pub u32);

// `{:04}` pads with zeros to width 4. Wider numbers are never truncated.
impl fmt::Display for ShipId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SHIP-{:04}", self.0)
    }
}

impl fmt::Display for SystemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SYS-{:04}", self.0)
    }
}
