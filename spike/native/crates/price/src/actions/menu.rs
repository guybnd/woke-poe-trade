//! The right-click menu of a row or of an added mod: its lines, and what each does.

use super::{Panel, can_exclude, lookups};
use crate::add;
use crate::filters::types::*;
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    SearchOnly,
    Exclude,
    /// Of an added mod: into this group, into a new one, and off the list.
    MoveTo(u32),
    NewGroup,
    Remove,
}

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
    pub label: Cow<'static, str>,
    pub action: Action,
    pub keys: &'static str,
    pub checked: bool,
}

impl Panel<'_> {
    pub fn menu(&self, id: RowId) -> Vec<MenuItem> {
        let Some(f) = self.row(id) else { return Vec::new() };
        let line = |label, action, keys, checked| MenuItem::Entry(Entry { label: Cow::Borrowed(label), action, keys, checked });
        let mut out = vec![line("Search only this", Action::SearchOnly, "Ctrl + Click", false)];
        if can_exclude(f) { out.push(line("Leave it out", Action::Exclude, "Alt + Click", f.not)) }
        if !f.not { out.extend([MenuItem::Heading("Next price checks, tick this mod"), MenuItem::TickPref]) }
        out
    }

    /// The added mod at this place has no "next price checks": those know an item's own mods.
    pub fn added_menu(&self, at: usize) -> Vec<MenuItem> {
        let Some(m) = self.filters.added_mods.get(at) else { return Vec::new() };
        let groups = add::groups_of(self.filters);
        let home = add::home(m, &groups);
        let not = |g: &AddedGroup| g.kind == AddedGroupType::Not;
        let line = |label, action, keys, checked| MenuItem::Entry(Entry { label, action, keys, checked });
        let mut out = vec![
            line("Search only this".into(), Action::SearchOnly, "Ctrl + Click", false),
            line("Leave it out".into(), Action::Exclude, "Alt + Click", groups.iter().any(|g| g.id == home && not(g))),
            line("Remove".into(), Action::Remove, "", false),
            MenuItem::Heading("Move to a group"),
        ];
        // The first Not is where "Leave it out" puts it.
        let left_out = groups.iter().find(|g| not(g)).map(|g| g.id);
        for g in groups.iter().filter(|g| g.id != home && Some(g.id) != left_out) {
            let first = self.filters.added_mods.iter().find(|m| add::home(m, &groups) == g.id);
            let name = add::GROUP_TYPES[g.kind as usize].1;
            out.push(line(first.map_or(format!("{name}, empty"), |m| format!("{name}: {}", m.stat_ref)).into(), Action::MoveTo(g.id), "", false));
        }
        out.push(line("New group".into(), Action::NewGroup, "", false));
        out
    }

    /// Does a line of an added mod's menu.
    pub fn run_added(&mut self, at: usize, action: Action) {
        if at >= self.filters.added_mods.len() { return }
        match action {
            Action::SearchOnly => {
                self.stats.iter_mut().for_each(|s| s.head_mut().disabled = true);
                lookups(self.filters).for_each(|off| *off = true);
                for (i, m) in self.filters.added_mods.iter_mut().enumerate() { m.disabled = i != at }
            }
            Action::Exclude => add::toggle_not(self.filters, at),
            Action::MoveTo(group) => add::move_to(self.filters, at, group),
            Action::NewGroup => { let group = add::add_group(self.filters); add::move_to(self.filters, at, group) }
            Action::Remove => { self.filters.added_mods.remove(at); }
        }
    }
}
