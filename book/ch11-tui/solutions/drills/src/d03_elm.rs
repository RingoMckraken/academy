//! Drill 3: the Elm architecture, with side effects as data.
//!
//! A docking queue: ships arrive and wait, and the controller docks them
//! one at a time. `update` is pure: it changes the model and *returns* the
//! side effects it wants (save the queue, notify a ship) instead of doing
//! them. A separate runtime performs the effects and feeds their results
//! back in as messages. Drift's `App` does the same with its outbox of
//! `Request`s.

/// The whole state of the program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Model {
    pub queue: Vec<String>,
    /// The highlighted ship. Always a valid index while `queue` isn't empty.
    pub selected: usize,
    /// The last thing that happened, for the status line.
    pub status: String,
}

/// Everything that can happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    Arrive(String),
    Up,
    Down,
    /// Dock the highlighted ship.
    Dock,
    /// The result of a `Save` effect, fed back in by the runtime.
    Saved(Result<(), String>),
}

/// Something `update` wants done in the outside world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Write the queue to storage.
    Save(Vec<String>),
    /// Send a message to a ship.
    Notify { ship: String, text: String },
}

/// Apply one message.
///
/// - `Arrive(name)`: add to the end of the queue. Status `"{name} joined
///   the queue"`, and a `Save`. If the name is already queued: status
///   `"{name} is already waiting"`, no effects.
/// - `Up`/`Down`: move the highlight, stopping at the ends. No effects.
/// - `Dock`: remove the highlighted ship. Status `"Docking {name}"`;
///   effects `Notify { ship: name, text: "cleared to dock" }` then `Save`.
///   The highlight stays at the same index, or moves up if that was the
///   last ship. An empty queue: status `"Nobody is waiting"`, no effects.
/// - `Saved(Ok)`: status `"Saved"`. `Saved(Err(e))`: `"Save failed: {e}"`.
pub fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Arrive(name) => {
            if model.queue.contains(&name) {
                model.status = format!("{name} is already waiting");
                return Vec::new();
            }
            model.status = format!("{name} joined the queue");
            model.queue.push(name);
            vec![Effect::Save(model.queue.clone())]
        }
        Msg::Up => {
            model.selected = model.selected.saturating_sub(1);
            Vec::new()
        }
        Msg::Down => {
            model.selected = (model.selected + 1).min(model.queue.len().saturating_sub(1));
            Vec::new()
        }
        Msg::Dock => {
            if model.queue.is_empty() {
                model.status = "Nobody is waiting".to_string();
                return Vec::new();
            }
            let ship = model.queue.remove(model.selected);
            model.selected = model.selected.min(model.queue.len().saturating_sub(1));
            model.status = format!("Docking {ship}");
            vec![
                Effect::Notify {
                    ship,
                    text: "cleared to dock".to_string(),
                },
                Effect::Save(model.queue.clone()),
            ]
        }
        Msg::Saved(Ok(())) => {
            model.status = "Saved".to_string();
            Vec::new()
        }
        Msg::Saved(Err(e)) => {
            model.status = format!("Save failed: {e}");
            Vec::new()
        }
    }
}

/// The model as lines of text: a heading `"Waiting: {n}"`, one line per
/// ship (`"> name"` for the highlighted one, `"  name"` otherwise), then
/// the status if there is one.
pub fn view(model: &Model) -> Vec<String> {
    let mut lines = vec![format!("Waiting: {}", model.queue.len())];
    lines.extend(model.queue.iter().enumerate().map(|(i, ship)| {
        let marker = if i == model.selected { ">" } else { " " };
        format!("{marker} {ship}")
    }));
    if !model.status.is_empty() {
        lines.push(model.status.clone());
    }
    lines
}

/// Where the queue is saved. A trait, so tests can use a fake.
pub trait Storage {
    fn save(&mut self, queue: &[String]) -> Result<(), String>;
}

/// The runtime: feed each message to `update`, perform the effects it
/// returns, and feed any result (`Saved`) back in *before* the next
/// message. Notifications are appended to `outbox` as `"{ship}: {text}"`.
pub fn run(
    model: &mut Model,
    messages: Vec<Msg>,
    storage: &mut impl Storage,
    outbox: &mut Vec<String>,
) {
    // A queue of pending messages: the inputs, plus whatever effects
    // produce. `VecDeque` so results can jump to the front.
    let mut pending: std::collections::VecDeque<Msg> = messages.into();
    while let Some(msg) = pending.pop_front() {
        for effect in update(model, msg) {
            match effect {
                Effect::Save(queue) => pending.push_front(Msg::Saved(storage.save(&queue))),
                Effect::Notify { ship, text } => outbox.push(format!("{ship}: {text}")),
            }
        }
    }
}
