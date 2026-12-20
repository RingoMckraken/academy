//! # Drill 5: a state machine that consumes itself (reference solution)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Docking {
    Approaching { distance: u32 },
    AwaitingClearance,
    Cleared { bay: u32 },
    Docked { bay: u32 },
    Aborted { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Closer(u32),
    RequestClearance,
    Granted { bay: u32 },
    Denied,
    Touchdown,
    Abort(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTransition {
    pub state: Docking,
    pub event: Event,
}

impl Docking {
    // Matching on `(self, event)` *moves* both into the tuple, so the arms
    // own their bindings: `reason` is a String we can move into `Aborted`.
    // The last arm binds both back up and returns them in the error.
    //
    // Abort's "any state except Docked/Aborted" is written as an or-pattern
    // of the states that *can* abort. Listing them, rather than using a guard
    // with `!matches!`, means a new state has to be added here on purpose.
    pub fn next(self, event: Event) -> Result<Docking, InvalidTransition> {
        use Docking::*;
        match (self, event) {
            (Approaching { distance }, Event::Closer(n)) => Ok(Approaching {
                distance: distance.saturating_sub(n),
            }),
            (Approaching { distance: 0 }, Event::RequestClearance) => Ok(AwaitingClearance),
            (AwaitingClearance, Event::Granted { bay }) => Ok(Cleared { bay }),
            (AwaitingClearance, Event::Denied) => Ok(Approaching { distance: 10 }),
            (Cleared { bay }, Event::Touchdown) => Ok(Docked { bay }),
            (Approaching { .. } | AwaitingClearance | Cleared { .. }, Event::Abort(reason)) => {
                Ok(Aborted { reason })
            }
            (state, event) => Err(InvalidTransition { state, event }),
        }
    }
}

pub fn run(start: u32, events: Vec<Event>) -> Result<Docking, InvalidTransition> {
    let mut state = Docking::Approaching { distance: start };
    for event in events {
        state = state.next(event)?;
    }
    Ok(state)
}
