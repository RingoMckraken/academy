use ratatui::{Frame, layout::Rect};

use crate::app::Action;

/// An interactive piece of the screen that owns its own UI state (text and
/// cursor, scroll position) and reacts to actions.
///
/// - `handle` is the component's private `update`: it changes only the
///   component's own state, and reports anything the *owner* must act on
///   through `Output`.
/// - `render` takes `&self`, so drawing can't change state. That's the
///   same rule as `ui::render(&App, ..)`, at component scale.
///
/// `Output` is an **associated type**: each component decides what it hands
/// back. The input line hands back a submitted command (`String`). The log
/// never hands anything back (`Infallible`, a type with no values, so
/// `Option<Infallible>` can only be `None`).
pub trait Component {
    type Output;

    /// React to an action. Actions a component doesn't care about are
    /// ignored and return `None`.
    fn handle(&mut self, action: Action) -> Option<Self::Output>;

    fn render(&self, frame: &mut Frame, area: Rect);
}
