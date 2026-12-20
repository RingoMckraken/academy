//! # Drill 3: data-carrying enums and state machines (reference solution)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Docked { port: u32 },
    Travelling { destination: u32, ticks_left: u32 },
    Derelict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub name: String,
    pub status: Status,
    pub hull: u8,
}

impl Probe {
    pub const MAX_HULL: u8 = 100;

    pub fn new(name: &str, port: u32) -> Probe {
        Probe {
            name: name.to_string(),
            status: Status::Docked { port },
            hull: Self::MAX_HULL,
        }
    }

    // `match self.status` works on a *copy* here because Status is Copy.
    // If Status held a String we'd have to match on `&self.status` or
    // `&mut self.status`. Chapter 2 (drill 5) does exactly that.
    pub fn launch(&mut self, destination: u32, ticks: u32) -> bool {
        match self.status {
            Status::Docked { port } if port != destination && ticks > 0 => {
                self.status = Status::Travelling {
                    destination,
                    ticks_left: ticks,
                };
                true
            }
            _ => false,
        }
    }

    // `if let` is a one-armed match: use it when you only care about one variant.
    // The `if` is an *expression*: both branches produce a Status.
    pub fn tick(&mut self) {
        if let Status::Travelling {
            destination,
            ticks_left,
        } = self.status
        {
            self.status = if ticks_left <= 1 {
                Status::Docked { port: destination }
            } else {
                Status::Travelling {
                    destination,
                    ticks_left: ticks_left - 1,
                }
            };
        }
    }

    pub fn take_damage(&mut self, amount: u8) {
        self.hull = self.hull.saturating_sub(amount);
        if self.hull == 0 {
            self.status = Status::Derelict;
        }
    }

    // `matches!` turns a pattern into a bool, which suits guard clauses.
    pub fn repair(&mut self, amount: u8) {
        if matches!(self.status, Status::Docked { .. }) {
            self.hull = self.hull.saturating_add(amount).min(Self::MAX_HULL);
        }
    }

    // `match` is an expression, so the whole function body is one match.
    // Format-string captures (`{port}`) only work with plain identifiers,
    // not with `self.name`, hence the local `name`.
    pub fn describe(&self) -> String {
        let name = &self.name;
        match self.status {
            Status::Docked { port } => format!("{name} is docked at port {port}"),
            Status::Travelling {
                destination,
                ticks_left,
            } => {
                let unit = if ticks_left == 1 { "tick" } else { "ticks" };
                format!("{name} is en route to port {destination} ({ticks_left} {unit} left)")
            }
            Status::Derelict => format!("{name} is derelict"),
        }
    }
}
