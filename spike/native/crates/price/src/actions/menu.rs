//! The right-click menu of a row: its lines, and what each does. "Price as"
//! (the Harvest swap searches) is added by the window, which knows the swaps.

use super::{Panel, can_exclude, fractured_only_ids, is_fractured_only, sole_mod, tier_bound};
use super::split::{bound_at, is_hybrid, share_scale};
use super::tiers::Ladder;
use crate::filters::types::*;
use crate::look::order::AffixSide;
use woke_core::js;
use woke_core::parser::modifiers::ModifierType;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    SearchOnly,
    FracturedOnly(bool),
    /// The same on a one-mod total: lists the mod and switches that row.
    FracturedBehind,
    ToPseudo,
    BackToFractured,
    Remove,
    Restore,
    Exclude,
    SearchMod,
    /// Splits, or folds back.
    Split,
    /// The min, or the max where lower is better.
    Bound(f64),
    ClearRange,
    /// The window opens [`Panel::tiers_menu`].
    AllTiers,
    /// The window runs this Harvest swap search.
    PriceAs(crate::swap::Mode),
    /// The window copies this.
    Copy(String),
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
    pub label: String,
    pub action: Action,
    pub keys: &'static str,
    /// At the right: the number the line sets.
    pub value: String,
    pub note: String,
    pub checked: bool,
}
impl Entry {
    pub fn new(label: impl Into<String>, action: Action) -> Entry {
        Entry { label: label.into(), action, keys: "", value: String::new(), note: String::new(), checked: false }
    }
    fn bound(label: impl Into<String>, v: f64) -> Entry {
        Entry { value: number(v), ..Entry::new(label, Action::Bound(v)) }
    }
}

/// As JavaScript writes it: no "-0".
pub(super) fn number(v: f64) -> String {
    (v + 0.0).to_string()
}

fn lower_better(f: &StatFilter) -> bool {
    f.roll.as_ref().is_some_and(|r| r.better == Some(-1))
}

pub(super) fn set_bound(f: &mut StatFilter, v: f64) {
    let lower = lower_better(f);
    if let Some(r) = &mut f.roll { (r.min, r.max) = if lower { (None, Some(v)) } else { (Some(v), None) } }
    f.disabled = false;
}

/// A tenth looser than the roll, rounded so the roll itself still matches.
/// `None` when that is the roll itself, or 0 (which would read "any").
pub fn loose_bound(f: &StatFilter) -> Option<f64> {
    let r = f.roll.as_ref()?;
    r.better.filter(|b| *b != 0)?;
    let value = js::truthy(Some(r.value))?;
    // By size, so a negative roll moves away from zero too.
    let delta = value.abs() * 0.1;
    let lower = lower_better(f);
    // 50 * 1.1 is 55.000000000000007, which would round up to 56.
    let v = js::round(if lower { value + delta } else { value - delta } * 1e6) / 1e6;
    let step = if r.dp { 10.0 } else { 1.0 };
    let out = if lower { (v * step).ceil() } else { (v * step).floor() } / step;
    (out != value && out != 0.0).then_some(out)
}

/// Text for the game's stash search box that finds this mod: its longest run of
/// words, quoted, within the box's 250 characters.
pub fn stash_search(text: &str) -> Option<String> {
    let numbers = |c: char| c.is_ascii_digit() || "#.+-%()".contains(c);
    let mut best = String::new();
    for run in text.split(numbers).filter(|r| r.contains(|c: char| c.is_ascii_alphabetic())) {
        let run = run.split_whitespace().collect::<Vec<_>>().join(" ");
        if run.chars().count() > best.chars().count() { best = run }
    }
    if best.is_empty() { return None }
    best = best.to_lowercase();
    if best.chars().count() > 248 {
        best = best.chars().take(248).collect();
        if let Some(at) = best.rfind(' ') { best.truncate(at) }
    }
    Some(format!("\"{best}\""))
}

impl Panel<'_> {
    pub fn menu(&self, id: RowId) -> Vec<MenuItem> {
        let Some(f) = self.row(id) else { return Vec::new() };
        let mut out = vec![MenuItem::Heading("Search")];
        out.extend(self.search_lines(f).into_iter().map(MenuItem::Entry));
        if !f.not && f.roll.is_some() {
            out.push(MenuItem::Heading(if lower_better(f) { "Max" } else { "Min" }));
            out.extend(self.range_lines(f).into_iter().map(MenuItem::Entry));
        }
        if !f.not {
            out.push(MenuItem::Heading("Next price checks, tick this mod"));
            out.push(MenuItem::TickPref);
        }
        out.push(MenuItem::Heading("Copy"));
        let text = f.roll.as_ref().map_or(f.text.clone(), |r| f.text.replacen('#', &number(r.value), 1));
        out.push(MenuItem::Entry(Entry::new("Mod text", Action::Copy(text))));
        // A total's text ("total maximum Life") is on no item.
        if !f.is_kind(ModifierType::Pseudo) && let Some(find) = stash_search(&f.text) {
            out.push(MenuItem::Entry(Entry::new("Stash search", Action::Copy(find))));
        }
        out
    }

    fn search_lines(&self, f: &StatFilter) -> Vec<Entry> {
        let mut out = vec![Entry { keys: "Ctrl + Click", ..Entry::new("Search only this", Action::SearchOnly) }];
        // Not on a Harvest swap pick: its search can't take a fractured-only id.
        if f.swap_pick.is_none() {
            if fractured_only_ids(f, self.item).is_some() {
                let on = is_fractured_only(f, self.item);
                out.push(Entry { checked: on, ..Entry::new("Fractured only", Action::FracturedOnly(!on)) });
            } else if self.has_fractured_behind(f) {
                out.push(Entry::new("Fractured only", Action::FracturedBehind));
            }
        }
        if self.was_fractured(f.id) {
            out.push(Entry::new("Back to the fractured mod", Action::BackToFractured));
        } else if self.can_be_pseudo(f) {
            out.push(Entry::new("Change to pseudo", Action::ToPseudo));
        }
        if f.removed_mod {
            out.push(Entry::new("Put back on the item", Action::Restore));
        } else if let Some(side) = self.removable_side(f) {
            let side = if side == AffixSide::Prefix { "prefix" } else { "suffix" };
            out.push(Entry { note: format!("empty {side}"), ..Entry::new("Remove from item", Action::Remove) });
        }
        if can_exclude(f) {
            out.push(Entry { keys: "Alt + Click", checked: f.not, ..Entry::new("Exclude it", Action::Exclude) });
        }
        if let Some(m) = sole_mod(f).filter(|m| is_hybrid(m)) {
            let tier = m.info.tier.map(|t| format!("T{t}"));
            let name: Vec<&str> = tier.as_deref().into_iter().chain(m.info.name.as_deref()).filter(|s| !s.is_empty()).collect();
            let name = if name.is_empty() { String::new() } else { format!(" ({})", name.join(" ")) };
            out.push(Entry::new(format!("Search this hybrid mod{name}"), Action::SearchMod));
        }
        if self.can_split(f) {
            let label = match f.sources.len() {
                _ if self.is_split(f.id) => "Fold back into the total".into(),
                n if n > 1 => format!("Split into its {n} mods"),
                _ => "Show the mod behind it".into(),
            };
            out.push(Entry::new(label, Action::Split));
        }
        out
    }

    fn range_lines(&self, f: &StatFilter) -> Vec<Entry> {
        let Some(roll) = &f.roll else { return Vec::new() };
        let lower = lower_better(f);
        let mut out = vec![Entry::bound("My roll", roll.value)];
        out.extend(loose_bound(f).map(|v| Entry::bound(if lower { "10% over" } else { "10% under" }, v)));
        let ladder = self.ladder(f);
        if let Some(up) = ladder.as_ref().and_then(Ladder::next_up) {
            let next = Entry::bound("Next tier up", bound_at(f, up.min, up.max));
            out.push(Entry { note: format!("T{}", up.tier), ..next });
        }
        out.extend(tier_bound(f).map(|v| Entry::bound(if lower { "Top of tier" } else { "Bottom of tier" }, v)));
        if ladder.is_some() { out.push(Entry::new("All tiers…", Action::AllTiers)) }
        out.push(Entry::new("Clear min and max", Action::ClearRange));
        out
    }

    /// Every tier of the row's mod, best first, this item's checked: a click
    /// searches that tier's worst roll. Empty when the tiers aren't known.
    pub fn tiers_menu(&self, id: RowId) -> Vec<Entry> {
        let Some(f) = self.row(id) else { return Vec::new() };
        let Some(ladder) = self.ladder(f) else { return Vec::new() };
        let k = share_scale(f);
        let shown = |v: f64| number(js::round(v * k * 100.0) / 100.0);
        ladder.steps.iter().map(|s| {
            // A pair's own ranges, where the row counts it once.
            let range = match &s.text {
                Some(text) if k == 1.0 => text.clone(),
                _ if s.min == s.max => shown(s.min),
                _ => format!("{}–{}", shown(s.min), shown(s.max)),
            };
            let bound = Action::Bound(bound_at(f, s.min, s.max));
            Entry { checked: s.tier == ladder.mine, ..Entry::new(format!("T{}  {range}", s.tier), bound) }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stash_search_takes_the_longest_run() {
        assert_eq!(stash_search("+#% to Fire  Resistance").as_deref(), Some("\"to fire resistance\""));
        assert_eq!(stash_search("#%"), None);
        let long = stash_search(&"word ".repeat(80)).unwrap_or_default();
        assert!(long.len() <= 250 && long.ends_with("word\""));
    }
}
