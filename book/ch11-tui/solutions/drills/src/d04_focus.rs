//! Drill 4: a component tree with focus. A form owns several fields, keys
//! go to the focused one, and what a field reports bubbles up to the form.

/// A simplified key, so this drill needs no terminal types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Tab,
    BackTab,
    Enter,
    Backspace,
    Char(char),
}

/// One field of a form. `handle` returns the field's value when the
/// player presses Enter in it, and `None` for every other key.
pub trait Field {
    fn label(&self) -> &str;
    fn value(&self) -> String;
    fn handle(&mut self, key: Key) -> Option<String>;
}

/// Free text. Characters append, Backspace deletes the last one.
#[derive(Debug, Clone, Default)]
pub struct TextField {
    pub label: String,
    pub text: String,
}

impl TextField {
    pub fn new(label: &str) -> TextField {
        TextField {
            label: label.to_string(),
            text: String::new(),
        }
    }
}

impl Field for TextField {
    fn label(&self) -> &str {
        &self.label
    }

    fn value(&self) -> String {
        self.text.clone()
    }

    fn handle(&mut self, key: Key) -> Option<String> {
        match key {
            Key::Char(c) => self.text.push(c),
            Key::Backspace => {
                self.text.pop();
            }
            Key::Enter => return Some(self.value()),
            Key::Tab | Key::BackTab => {}
        }
        None
    }
}

/// A number between `min` and `max`, changed with `+` and `-`.
#[derive(Debug, Clone)]
pub struct Stepper {
    pub label: String,
    pub value: i32,
    pub min: i32,
    pub max: i32,
}

impl Stepper {
    pub fn new(label: &str, min: i32, max: i32) -> Stepper {
        Stepper {
            label: label.to_string(),
            value: min,
            min,
            max,
        }
    }
}

impl Field for Stepper {
    fn label(&self) -> &str {
        &self.label
    }

    fn value(&self) -> String {
        self.value.to_string()
    }

    fn handle(&mut self, key: Key) -> Option<String> {
        match key {
            Key::Char('+') => self.value = (self.value + 1).min(self.max),
            Key::Char('-') => self.value = (self.value - 1).max(self.min),
            Key::Enter => return Some(self.value()),
            _ => {}
        }
        None
    }
}

/// A non-empty list with one focused item. Focus wraps around both ways.
///
/// `new` refuses an empty list, so `focused()` can always return an item
/// without an `Option`: an empty ring can't exist.
#[derive(Debug, Clone)]
pub struct FocusRing<T> {
    items: Vec<T>,
    focused: usize,
}

impl<T> FocusRing<T> {
    pub fn new(items: Vec<T>) -> Option<FocusRing<T>> {
        if items.is_empty() {
            return None;
        }
        Some(FocusRing { items, focused: 0 })
    }

    pub fn next(&mut self) {
        self.focused = (self.focused + 1) % self.items.len();
    }

    pub fn prev(&mut self) {
        self.focused = (self.focused + self.items.len() - 1) % self.items.len();
    }

    pub fn index(&self) -> usize {
        self.focused
    }

    pub fn focused(&self) -> &T {
        &self.items[self.focused]
    }

    pub fn focused_mut(&mut self) -> &mut T {
        &mut self.items[self.focused]
    }

    /// Every item, with `true` for the focused one.
    pub fn iter(&self) -> impl Iterator<Item = (bool, &T)> {
        self.items
            .iter()
            .enumerate()
            .map(move |(i, item)| (i == self.focused, item))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }
}

/// A form: fields in a focus ring.
pub struct Form {
    fields: FocusRing<Box<dyn Field>>,
}

impl Form {
    /// `None` for a form with no fields.
    pub fn new(fields: Vec<Box<dyn Field>>) -> Option<Form> {
        Some(Form {
            fields: FocusRing::new(fields)?,
        })
    }

    /// Tab and BackTab move focus. Every other key goes to the focused
    /// field. When a field reports a value (Enter), focus moves to the
    /// next field, except on the *last* field: that completes the form,
    /// and `handle` returns every field's `(label, value)`, in order.
    pub fn handle(&mut self, key: Key) -> Option<Vec<(String, String)>> {
        match key {
            Key::Tab => self.fields.next(),
            Key::BackTab => self.fields.prev(),
            _ => {
                self.fields.focused_mut().handle(key)?;
                if self.fields.index() + 1 == self.fields.len() {
                    return Some(
                        self.fields
                            .iter()
                            .map(|(_, f)| (f.label().to_string(), f.value()))
                            .collect(),
                    );
                }
                self.fields.next();
            }
        }
        None
    }

    /// One line per field: `"▸ label: value"` for the focused field,
    /// `"  label: value"` for the others.
    pub fn render(&self) -> Vec<String> {
        self.fields
            .iter()
            .map(|(focused, field)| {
                let marker = if focused { "▸" } else { " " };
                format!("{marker} {}: {}", field.label(), field.value())
            })
            .collect()
    }
}
