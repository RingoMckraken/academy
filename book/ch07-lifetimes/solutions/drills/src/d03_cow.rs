use std::borrow::Cow;

// The fast path decides the variant: if nothing would change, return a
// slice. Only the slow path allocates.
pub fn normalize(name: &str) -> Cow<'_, str> {
    let trimmed = name.trim();
    // "Normal" means: no whitespace other than single spaces between words.
    let mut previous_space = false;
    let already_normal = trimmed.chars().all(|c| {
        let ok = !(c.is_whitespace() && (c != ' ' || previous_space));
        previous_space = c == ' ';
        ok
    });
    if already_normal {
        Cow::Borrowed(trimmed)
    } else {
        // `split_whitespace` + `join` collapses every run to one space.
        Cow::Owned(trimmed.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnescapeError {
    TrailingBackslash,
    UnknownEscape(char),
}

pub fn unescape(body: &str) -> Result<Cow<'_, str>, UnescapeError> {
    if !body.contains('\\') {
        return Ok(Cow::Borrowed(body));
    }
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('n') => out.push('\n'),
            Some(other) => return Err(UnescapeError::UnknownEscape(other)),
            None => return Err(UnescapeError::TrailingBackslash),
        }
    }
    Ok(Cow::Owned(out))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label<'a> {
    pub text: Cow<'a, str>,
}

impl<'a> Label<'a> {
    pub fn borrowed(text: &'a str) -> Label<'a> {
        Label {
            text: Cow::Borrowed(text),
        }
    }

    pub fn push_suffix(&mut self, suffix: &str) {
        self.text.to_mut().push_str(suffix);
    }

    // `Cow::into_owned` returns a `String`; wrapping it in `Cow::Owned`
    // gives a Cow that borrows nothing, so any lifetime fits, `'static`
    // included.
    pub fn into_owned(self) -> Label<'static> {
        Label {
            text: Cow::Owned(self.text.into_owned()),
        }
    }
}
