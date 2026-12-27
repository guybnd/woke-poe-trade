//! How the wording tables' patterns match. The tables are in client_strings_gen.rs.

/// A pattern of client_strings.js.
#[derive(Debug, Clone, Copy)]
pub enum Pattern {
    /// `^text(.*)$`
    After(&'static str),
    /// `^text(.+)text$`
    Between(&'static str, &'static str),
    /// `^.*text$`
    EndsWith(&'static str),
    /// Anything else, as its source. `parser::patterns` matches those the reader uses.
    Regex(&'static str),
}

impl Pattern {
    /// The text the pattern captures. Never matches for `Regex`.
    pub fn capture<'a>(&self, text: &'a str) -> Option<&'a str> {
        match *self {
            Pattern::After(prefix) => text.strip_prefix(prefix),
            Pattern::Between(prefix, suffix) => {
                text.strip_prefix(prefix)?.strip_suffix(suffix).filter(|s| !s.is_empty())
            }
            Pattern::EndsWith(suffix) => text.strip_suffix(suffix),
            Pattern::Regex(_) => None,
        }
    }

    pub fn test(&self, text: &str) -> bool {
        self.capture(text).is_some()
    }

    pub fn source(&self) -> Option<&'static str> {
        match *self {
            Pattern::Regex(source) => Some(source),
            _ => None,
        }
    }
}
