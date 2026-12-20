//! Which key does what, in which context: data, not a `match`.
//!
//! Until Chapter 10, `action_for_key` was one big `match`. That's fine
//! for one fixed set of bindings, but a `match` can't be changed by a
//! config file or listed on a help screen. Here the bindings are a
//! `HashMap`, so all three things (lookup, rebinding, help) read the same
//! table.
//!
//! The same key can mean different things in different **contexts**. `j`
//! types a "j" in the command line but moves down a table. Every lookup
//! names its context, and `Global` bindings apply in both.

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{Action, Screen};

/// Where the keyboard focus is, as far as keys are concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyContext {
    /// Everywhere, unless a context binds the same key.
    Global,
    /// A text field has focus: printable keys type.
    Typing,
    /// A table or screen has focus: printable keys are shortcuts.
    Browsing,
}

impl KeyContext {
    pub const ALL: [KeyContext; 3] = [KeyContext::Global, KeyContext::Typing, KeyContext::Browsing];

    pub fn name(self) -> &'static str {
        match self {
            KeyContext::Global => "global",
            KeyContext::Typing => "typing",
            KeyContext::Browsing => "browsing",
        }
    }
}

/// A key plus modifiers, normalized so that the same physical key always
/// produces the same chord.
///
/// Normalizing matters because terminals disagree. Shift+a arrives as
/// `Char('A')` *with* the SHIFT modifier, and Shift+Tab arrives as
/// `BackTab`, also with SHIFT. The shift is already in the key itself, so
/// [`KeyChord::from_event`] drops it. Without that, a binding for `A` would
/// never match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyChord {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyChord {
    pub const fn new(code: KeyCode, modifiers: KeyModifiers) -> KeyChord {
        KeyChord { code, modifiers }
    }

    pub const fn plain(code: KeyCode) -> KeyChord {
        KeyChord::new(code, KeyModifiers::NONE)
    }

    pub fn from_event(key: KeyEvent) -> KeyChord {
        let mut modifiers =
            key.modifiers & (KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
        let mut code = key.code;
        if matches!(code, KeyCode::Char(_) | KeyCode::BackTab) {
            modifiers.remove(KeyModifiers::SHIFT);
        }
        // With Ctrl or Alt, letters have no case: terminals report Ctrl+C
        // as `c`, but some report Ctrl+Shift+C as `C`. Fold them together.
        if let KeyCode::Char(c) = code
            && modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            code = KeyCode::Char(c.to_ascii_lowercase());
        }
        KeyChord::new(code, modifiers)
    }

    /// A printable character with no Ctrl or Alt: something to type.
    fn typed_char(self) -> Option<char> {
        match self.code {
            KeyCode::Char(c)
                if !self
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                Some(c)
            }
            _ => None,
        }
    }
}

/// Named keys, for parsing and display. One table, read both ways, so the
/// two can't disagree.
const KEY_NAMES: [(&str, KeyCode); 15] = [
    ("enter", KeyCode::Enter),
    ("esc", KeyCode::Esc),
    ("tab", KeyCode::Tab),
    ("backtab", KeyCode::BackTab),
    ("backspace", KeyCode::Backspace),
    ("delete", KeyCode::Delete),
    ("up", KeyCode::Up),
    ("down", KeyCode::Down),
    ("left", KeyCode::Left),
    ("right", KeyCode::Right),
    ("home", KeyCode::Home),
    ("end", KeyCode::End),
    ("pageup", KeyCode::PageUp),
    ("pagedown", KeyCode::PageDown),
    ("space", KeyCode::Char(' ')),
];

impl fmt::Display for KeyChord {
    /// `ctrl+c`, `f1`, `shift+up`, `j`: the same syntax the parser reads.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, name) in [
            (KeyModifiers::CONTROL, "ctrl"),
            (KeyModifiers::ALT, "alt"),
            (KeyModifiers::SHIFT, "shift"),
        ] {
            if self.modifiers.contains(flag) {
                write!(f, "{name}+")?;
            }
        }
        if let Some((name, _)) = KEY_NAMES.iter().find(|(_, code)| *code == self.code) {
            return f.write_str(name);
        }
        match self.code {
            KeyCode::F(n) => write!(f, "f{n}"),
            KeyCode::Char(c) => write!(f, "{c}"),
            other => write!(f, "{other:?}"),
        }
    }
}

/// Why a key or action name didn't parse. The message is for a person
/// editing a config file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KeymapError {
    #[error("unknown key '{0}'")]
    UnknownKey(String),
    #[error("unknown action '{0}'")]
    UnknownAction(String),
    #[error("unknown context '{0}' (expected global, typing or browsing)")]
    UnknownContext(String),
    #[error("expected `<context> <key> <action>`")]
    Malformed,
    #[error("line {line}: {source}")]
    AtLine {
        line: usize,
        #[source]
        source: Box<KeymapError>,
    },
}

impl FromStr for KeyChord {
    type Err = KeymapError;

    /// `ctrl+x`, `f5`, `pagedown`, `?`. Case-insensitive, except a single
    /// character on its own, which is taken as written: `G` is not `g`,
    /// but `ctrl+G` is `ctrl+g`.
    fn from_str(text: &str) -> Result<KeyChord, KeymapError> {
        let unknown = || KeymapError::UnknownKey(text.to_string());
        // `rsplit_once` so that `ctrl++` means Ctrl and the `+` key.
        let (mods, key) = match text.rsplit_once('+') {
            Some((mods, "")) => (mods.strip_suffix('+').ok_or_else(unknown)?, "+"),
            Some((mods, key)) => (mods, key),
            None => ("", text),
        };
        let mut modifiers = KeyModifiers::NONE;
        for word in mods.split('+').filter(|w| !w.is_empty()) {
            modifiers |= match word.to_ascii_lowercase().as_str() {
                "ctrl" => KeyModifiers::CONTROL,
                "alt" => KeyModifiers::ALT,
                "shift" => KeyModifiers::SHIFT,
                _ => return Err(unknown()),
            };
        }
        let lower = key.to_ascii_lowercase();
        let code = if let Some((_, code)) = KEY_NAMES.iter().find(|(name, _)| *name == lower) {
            *code
        } else if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
            if !(1..=12).contains(&n) {
                return Err(unknown());
            }
            KeyCode::F(n)
        } else {
            let mut chars = key.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => KeyCode::Char(c),
                _ => return Err(unknown()),
            }
        };
        // Same normalization as for real key events.
        Ok(KeyChord::from_event(KeyEvent::new(code, modifiers)))
    }
}

/// Every action a key can be bound to, by its config-file name. Typed text
/// (`Action::Input`) isn't here: it's whatever key you press.
const ACTION_NAMES: [(&str, Action); 26] = [
    ("quit", Action::Quit),
    ("confirm-quit", Action::RequestQuit),
    ("cancel", Action::Cancel),
    ("submit", Action::Submit),
    ("help", Action::ToggleHelp),
    ("focus-next", Action::FocusNext),
    ("focus-prev", Action::FocusPrev),
    ("screen-bridge", Action::Show(Screen::Bridge)),
    ("screen-map", Action::Show(Screen::Map)),
    ("screen-market", Action::Show(Screen::Market)),
    ("screen-fleet", Action::Show(Screen::Fleet)),
    ("select-prev", Action::SelectPrev),
    ("select-next", Action::SelectNext),
    ("buy", Action::Buy),
    ("sell", Action::Sell),
    ("scroll-up", Action::ScrollUp),
    ("scroll-down", Action::ScrollDown),
    ("cursor-left", Action::CursorLeft),
    ("cursor-right", Action::CursorRight),
    ("home", Action::Home),
    ("end", Action::End),
    ("backspace", Action::Backspace),
    ("delete", Action::Delete),
    ("history-prev", Action::HistoryPrev),
    ("history-next", Action::HistoryNext),
    ("none", Action::Ignore),
];

impl Action {
    /// The config-file name, or `None` for actions that can't be bound.
    pub fn name(self) -> Option<&'static str> {
        ACTION_NAMES
            .iter()
            .find(|(_, action)| *action == self)
            .map(|(name, _)| *name)
    }
}

impl FromStr for Action {
    type Err = KeymapError;

    fn from_str(text: &str) -> Result<Action, KeymapError> {
        let lower = text.to_ascii_lowercase();
        ACTION_NAMES
            .iter()
            .find(|(name, _)| *name == lower)
            .map(|(_, action)| *action)
            .ok_or_else(|| KeymapError::UnknownAction(text.to_string()))
    }
}

impl FromStr for KeyContext {
    type Err = KeymapError;

    fn from_str(text: &str) -> Result<KeyContext, KeymapError> {
        let lower = text.to_ascii_lowercase();
        KeyContext::ALL
            .into_iter()
            .find(|context| context.name() == lower)
            .ok_or_else(|| KeymapError::UnknownContext(text.to_string()))
    }
}

/// The bindings: (context, chord) → action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    bindings: HashMap<(KeyContext, KeyChord), Action>,
}

impl Default for Keymap {
    fn default() -> Keymap {
        use KeyCode::*;
        use KeyContext::*;
        let ctrl = |c| KeyChord::new(Char(c), KeyModifiers::CONTROL);
        let key = KeyChord::plain;
        let mut map = Keymap {
            bindings: HashMap::new(),
        };
        let defaults = [
            (Global, ctrl('c'), Action::Quit),
            (Global, key(Esc), Action::Cancel),
            (Global, key(Enter), Action::Submit),
            (Global, key(Tab), Action::FocusNext),
            (Global, key(BackTab), Action::FocusPrev),
            (Global, key(F(1)), Action::ToggleHelp),
            (Global, key(F(2)), Action::Show(Screen::Bridge)),
            (Global, key(F(3)), Action::Show(Screen::Map)),
            (Global, key(F(4)), Action::Show(Screen::Market)),
            (Global, key(F(5)), Action::Show(Screen::Fleet)),
            (Global, key(PageUp), Action::ScrollUp),
            (Global, key(PageDown), Action::ScrollDown),
            (Typing, key(Left), Action::CursorLeft),
            (Typing, key(Right), Action::CursorRight),
            (Typing, key(Home), Action::Home),
            (Typing, key(End), Action::End),
            (Typing, key(Backspace), Action::Backspace),
            (Typing, key(Delete), Action::Delete),
            (Typing, key(Up), Action::HistoryPrev),
            (Typing, key(Down), Action::HistoryNext),
            (Browsing, key(Up), Action::SelectPrev),
            (Browsing, key(Char('k')), Action::SelectPrev),
            (Browsing, key(Down), Action::SelectNext),
            (Browsing, key(Char('j')), Action::SelectNext),
            (Browsing, key(Home), Action::Home),
            (Browsing, key(End), Action::End),
            (Browsing, key(Char('b')), Action::Buy),
            (Browsing, key(Char('s')), Action::Sell),
            (Browsing, key(Char('q')), Action::RequestQuit),
            (Browsing, key(Char('?')), Action::ToggleHelp),
            (Browsing, key(Char('1')), Action::Show(Screen::Bridge)),
            (Browsing, key(Char('2')), Action::Show(Screen::Map)),
            (Browsing, key(Char('3')), Action::Show(Screen::Market)),
            (Browsing, key(Char('4')), Action::Show(Screen::Fleet)),
        ];
        for (context, chord, action) in defaults {
            map.bind(context, chord, action);
        }
        map
    }
}

impl Keymap {
    /// An empty keymap: only typing works. Mostly for tests.
    pub fn empty() -> Keymap {
        Keymap {
            bindings: HashMap::new(),
        }
    }

    /// Bind (or rebind) a key. Binding to [`Action::Ignore`] unbinds it,
    /// which also stops a `Global` binding from showing through.
    pub fn bind(&mut self, context: KeyContext, chord: KeyChord, action: Action) {
        self.bindings.insert((context, chord), action);
    }

    /// What a key press means in `context`: the context's own binding,
    /// then the global one, then (for a plain character) typing it.
    ///
    /// Releases and repeats-as-releases are ignored: Windows reports both
    /// press and release.
    pub fn lookup(&self, context: KeyContext, key: KeyEvent) -> Option<Action> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let chord = KeyChord::from_event(key);
        let bound = self
            .bindings
            .get(&(context, chord))
            .or_else(|| self.bindings.get(&(KeyContext::Global, chord)));
        match bound {
            Some(Action::Ignore) => None,
            Some(&action) => Some(action),
            None => chord.typed_char().map(Action::Input),
        }
    }

    /// Every binding, sorted by context and then by the action's place in
    /// the name table. That's the order the help screen shows them in.
    pub fn bindings(&self) -> Vec<(KeyContext, KeyChord, Action)> {
        let rank = |action: Action| {
            ACTION_NAMES
                .iter()
                .position(|(_, a)| *a == action)
                .unwrap_or(usize::MAX)
        };
        let mut all: Vec<_> = self
            .bindings
            .iter()
            .filter(|(_, action)| **action != Action::Ignore)
            .map(|(&(context, chord), &action)| (context, chord, action))
            .collect();
        all.sort_by_key(|&(context, chord, action)| (context, rank(action), chord.to_string()));
        all
    }

    /// The keys bound to `action` in `context` (or globally), for hints
    /// like "b: buy". Sorted so the output is stable.
    pub fn keys_for(&self, context: KeyContext, action: Action) -> Vec<KeyChord> {
        let mut keys: Vec<KeyChord> = self
            .bindings
            .iter()
            .filter(|((c, _), a)| (*c == context || *c == KeyContext::Global) && **a == action)
            .map(|((_, chord), _)| *chord)
            .collect();
        keys.sort_by_key(|chord| chord.to_string());
        keys
    }

    /// Apply a config file on top of this keymap. One binding per line:
    ///
    /// ```text
    /// # context  key      action
    /// browsing   ctrl+n   select-next
    /// browsing   b        none          # unbind
    /// ```
    ///
    /// All or nothing: on the first bad line, the keymap is unchanged and
    /// the error names the line.
    pub fn apply_config(&mut self, text: &str) -> Result<(), KeymapError> {
        let mut parsed = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let at_line = |source| KeymapError::AtLine {
                line: index + 1,
                source: Box::new(source),
            };
            let line = line.split_once('#').map_or(line, |(before, _)| before);
            let words: Vec<&str> = line.split_whitespace().collect();
            let [context, key, action] = words[..] else {
                if words.is_empty() {
                    continue;
                }
                return Err(at_line(KeymapError::Malformed));
            };
            let context: KeyContext = context.parse().map_err(at_line)?;
            let chord: KeyChord = key.parse().map_err(at_line)?;
            let action: Action = action.parse().map_err(at_line)?;
            parsed.push((context, chord, action));
        }
        for (context, chord, action) in parsed {
            self.bind(context, chord, action);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn chords_round_trip_through_text() {
        for text in [
            "ctrl+c",
            "f1",
            "j",
            "G",
            "shift+up",
            "alt+enter",
            "pagedown",
            "?",
            "ctrl++",
            "space",
        ] {
            let chord: KeyChord = text.parse().unwrap();
            assert_eq!(chord.to_string(), text, "{text}");
        }
    }

    #[test]
    fn parsing_is_case_insensitive_except_for_single_characters() {
        assert_eq!("CTRL+C".parse::<KeyChord>(), "ctrl+c".parse());
        assert_eq!("PageUp".parse::<KeyChord>(), "pageup".parse());
        assert_ne!("G".parse::<KeyChord>(), "g".parse());
    }

    #[test]
    fn bad_keys_are_errors() {
        for text in ["", "ctrl+", "hyper+x", "f13", "f0", "ab"] {
            assert!(text.parse::<KeyChord>().is_err(), "{text:?}");
        }
    }

    #[test]
    fn shift_is_dropped_from_characters() {
        let event = press(KeyCode::Char('A'), KeyModifiers::SHIFT);
        assert_eq!(
            KeyChord::from_event(event),
            KeyChord::plain(KeyCode::Char('A'))
        );
        let back = press(KeyCode::BackTab, KeyModifiers::SHIFT);
        assert_eq!(
            KeyChord::from_event(back),
            KeyChord::plain(KeyCode::BackTab)
        );
    }

    #[test]
    fn context_bindings_shadow_global_ones() {
        let mut keys = Keymap::empty();
        keys.bind(
            KeyContext::Global,
            KeyChord::plain(KeyCode::Char('x')),
            Action::Quit,
        );
        keys.bind(
            KeyContext::Typing,
            KeyChord::plain(KeyCode::Char('x')),
            Action::Ignore,
        );
        let x = press(KeyCode::Char('x'), KeyModifiers::NONE);
        assert_eq!(keys.lookup(KeyContext::Browsing, x), Some(Action::Quit));
        assert_eq!(keys.lookup(KeyContext::Typing, x), None);
    }

    #[test]
    fn unbound_characters_type_and_control_keys_do_not() {
        let keys = Keymap::empty();
        let z = press(KeyCode::Char('z'), KeyModifiers::NONE);
        assert_eq!(keys.lookup(KeyContext::Typing, z), Some(Action::Input('z')));
        let ctrl_z = press(KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(keys.lookup(KeyContext::Typing, ctrl_z), None);
    }

    #[test]
    fn config_errors_name_the_line_and_change_nothing() {
        let mut keys = Keymap::default();
        let before = keys.clone();
        let err = keys
            .apply_config("browsing ctrl+n select-next\n\nbrowsing x fly\n")
            .unwrap_err();
        assert_eq!(err.to_string(), "line 3: unknown action 'fly'");
        assert_eq!(keys, before);
    }

    #[test]
    fn every_action_name_parses_back() {
        for (name, action) in ACTION_NAMES {
            assert_eq!(name.parse::<Action>(), Ok(action));
            assert_eq!(action.name(), Some(name));
        }
    }
}
