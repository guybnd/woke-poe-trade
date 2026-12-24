//! The right-click menu of a row: its lines, and what each does.

use super::{Panel, can_exclude};
use crate::filters::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action { SearchOnly, Exclude }

#[derive(Debug, Clone, PartialEq)]
pub enum MenuItem {
    Heading(&'static str),
    Entry(Entry),
    /// "Next price checks, tick this mod": Auto, Always, Never. The player's
    /// choices are the window's to keep.
    TickPref,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub label: &'static str,
    pub action: Action,
    pub keys: &'static str,
    pub checked: bool,
}

impl Panel<'_> {
    pub fn menu(&self, id: RowId) -> Vec<MenuItem> {
        let Some(f) = self.row(id) else { return Vec::new() };
        let line = |label, action, keys, checked| MenuItem::Entry(Entry { label, action, keys, checked });
        let mut out = vec![line("Search only this", Action::SearchOnly, "Ctrl + Click", false)];
        if can_exclude(f) { out.push(line("Leave it out", Action::Exclude, "Alt + Click", f.not)) }
        if !f.not { out.extend([MenuItem::Heading("Next price checks, tick this mod"), MenuItem::TickPref]) }
        out
    }
}
