//! What the filter has to tell on the dock's icon, and which of it you said you
//! don't need to hear (notices.ts). "Got it" holds until a note's value changes;
//! on a warning only until the app restarts. Two of them can be turned off.
use crate::level;
use crate::model::{Filter, FilterEvent};
use crate::nav::Tab;
use crate::store;
use gpui::Context;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use woke_loot::LEVEL_NAMES;

/// Prices come in a moment after the start: no word about none until then.
pub(crate) const SETTLED: Duration = Duration::from_secs(30);
const HOUR: f64 = 3_600_000.;
const DAY: f64 = 24. * HOUR;
const CAN_TURN_OFF: [&str; 2] = ["safety", "prices"];

/// A line on the dock's card.
#[derive(Debug, Clone, PartialEq)]
pub struct DockNote {
    pub id: &'static str,
    pub text: String,
    /// The number or name it says: another one is news again.
    pub value: Value,
    pub warn: bool,
    /// The editor's tab that deals with it.
    pub tab: Option<Tab>,
    /// Goes away by itself: nothing to dismiss.
    pub passing: bool,
    pub can_turn_off: bool,
}
/// A saved filter the game hasn't read. `new_file`: it can't yet, before its
/// own list of filters is reloaded.
#[derive(Debug, Clone, PartialEq)]
pub struct DockReload { pub text: String, pub new_file: bool }

pub(crate) struct Notes { since: Instant, seen: Vec<(&'static str, Value)> }
impl Default for Notes { fn default() -> Notes { Notes { since: Instant::now(), seen: vec![] } } }

fn note(id: &'static str, value: impl Into<Value>, warn: bool, tab: Option<Tab>, text: impl Into<String>) -> DockNote {
    DockNote { id, text: text.into(), value: value.into(), warn, tab, passing: false, can_turn_off: CAN_TURN_OFF.contains(&id) }
}
/// Whole days a saved filter's prices are old, once a rebuild is worth it: over
/// three, with newer prices to rebuild from.
fn old_days(saved: f64, prices: Option<f64>, now: f64) -> Option<u32> {
    let days = (now - saved) / DAY;
    (days >= 3. && prices? - saved >= 12. * HOUR).then_some(days as u32)
}
/// Copies made to play without the app.
fn is_offline(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    ["(offline)", "(no app)", "(export)"].iter().any(|e| n.strip_suffix(".filter").unwrap_or(&n).ends_with(e))
}

impl Filter {
    /// The notes to show now, without those you've seen or turned off. Some hang
    /// on the time: ask again as the card opens.
    pub fn dock_notes(&self) -> Vec<DockNote> {
        let off = self.cfg.rest.get("noticesOff").and_then(Value::as_array);
        let seen = self.cfg.rest.get("noticesSeen");
        let mut all = self.all_notes(store::now());
        all.retain(|n| n.passing || {
            let off = n.can_turn_off && off.is_some_and(|l| l.iter().any(|x| x == n.id));
            let seen = self.notes.seen.iter().any(|(id, v)| *id == n.id && *v == n.value) || seen.is_some_and(|s| s.get(n.id) == Some(&n.value));
            !off && !seen
        });
        all
    }
    fn all_notes(&self, now: f64) -> Vec<DockNote> {
        let mut out = vec![];
        let Some(b) = &self.built else { return out };
        let settled = self.notes.since.elapsed() >= SETTLED;
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let moves = self.waiting();
        if moves > 0 { out.push(note("prices", moves, false, Some(Tab::Prices), format!("{moves} item{} would move to match today's prices.", s(moves)))) }
        let caught = b.net.plain.len() + b.net.unique.len();
        if caught > 0 { out.push(note("safety", caught, false, None, format!("Safety net shows {caught} valuable item{} the filter hides.", s(caught)))) }
        let age = self.market.at.map(|at| (now - at) / HOUR);
        if self.cfg.safety_net.on && self.market.prices.is_none() {
            let all = caught + b.net.stacks.iter().flatten().map(|x| x.1.len()).sum::<usize>();
            let words = if all > 0 { format!("The safety net is using its last list of {all}.") } else { String::new() };
            let text = if words.is_empty() { "No poe.ninja prices for this league yet, so the safety net is empty.".into() } else { format!("No poe.ninja prices for this league yet. {words}") };
            if settled { out.push(note("net-prices", all, false, None, text)) }
        } else if let Some(h) = age.filter(|h| *h >= 24.).map(f64::round) {
            let old = if h >= 48. { format!("{} days", (h / 24.).round()) } else { format!("{h} hours") };
            out.push(note("prices-old", (h / 24.) as u64, true, Some(Tab::Loot), format!("Prices are {old} old, so the safety net and price moves may be off.")));
        }
        if settled && let Some(n) = self.file_note(now) { out.push(n) }
        if self.game_failed() {
            out.push(note("load", 1, true, Some(Tab::History), "The game couldn't load your filter. In Options › Game, press Reload next to Item Filter, then reload it here. Still failing? Open the editor and save again."));
        } else if let Some(name) = self.wrong_in_game() {
            if is_offline(name) {
                let at = self.cfg.rest.get("noApp").and_then(|n| n["at"].as_f64());
                out.push(note("noapp", at.unwrap_or(1.), true, None, format!("The game uses your offline copy{}.", at.map(|t| format!(" from {}", level::day(t))).unwrap_or_default())));
            } else { out.push(note("wrong", name, true, None, format!("The game is using \"{name}\", not your saved copy."))) }
        }
        let lost = self.homeless();
        if lost > 0 { out.push(note("failed", lost, true, Some(Tab::History), if lost == 1 { "1 of your changes does nothing in this filter.".into() } else { format!("{lost} of your changes do nothing in this filter.") })) }
        if self.update_waits() { out.push(DockNote { passing: true, ..note("update-waits", 1, false, Some(Tab::History), "An update changed your filter. Save your changes to put it in game.") }) }
        out
    }
    /// The league the saved filter's prices should be for, when they're another's.
    pub fn rebuild_league(&self) -> Option<&str> {
        let was = self.cfg.rest.get("savedPricesLeague").and_then(Value::as_str).filter(|l| !l.is_empty())?;
        Some(self.market.league.as_str()).filter(|now| !now.is_empty() && *now != was && self.last_save().is_some_and(|s| s.prices_at.is_some()))
    }
    fn file_note(&self, now: f64) -> Option<DockNote> {
        let saved = self.last_save()?.prices_at?;
        if let Some(league) = self.rebuild_league() {
            let was = self.cfg.rest["savedPricesLeague"].as_str().unwrap_or_default();
            return Some(note("prices-file", format!("league:{league}"), true, None, format!("Your filter's prices are for {was}, and the app is on {league} now.")));
        }
        let days = old_days(saved, self.market.at, now)?;
        let league = if self.market.league.is_empty() { String::new() } else { format!(" for {}", self.market.league) };
        Some(note("prices-file", days, true, None, format!("Your filter's prices are {days} days old. Rebuild it with today's prices{league}?")))
    }
    /// "Got it", on all that's shown.
    pub fn got_it(&mut self, cx: &mut Context<Self>) {
        let mut kept = self.cfg.rest.get("noticesSeen").and_then(Value::as_object).cloned().unwrap_or_default();
        for n in self.dock_notes().into_iter().filter(|n| !n.passing) {
            if n.warn { self.notes.seen.retain(|s| s.0 != n.id); self.notes.seen.push((n.id, n.value)) } else { kept.insert(n.id.into(), n.value); }
        }
        self.keep_apart("noticesSeen", Value::Object(kept), cx);
    }
    /// "Don't tell me about this". The History tab turns them on again.
    pub fn turn_off_notes(&mut self, cx: &mut Context<Self>) {
        let mut off = self.cfg.rest.get("noticesOff").and_then(Value::as_array).cloned().unwrap_or_default();
        for n in self.dock_notes() { if n.can_turn_off && !off.iter().any(|x| x == n.id) { off.push(json!(n.id)) } }
        self.keep_apart("noticesOff", Value::Array(off), cx);
    }

    /// The line over "Reload now", while the game runs an older version.
    pub fn dock_reload(&self) -> Option<DockReload> {
        self.reload()?;
        if !self.waits_for_reload() && !self.prices_wait() { return None }
        let new_file = self.is_new_in_game();
        let text = if new_file { "Loot filter saved as a new file, which the game can't see yet. In Options › Game, press Reload next to Item Filter, then reload here.".into() }
            else { format!("{} The game still uses your old filter.", if self.waits_for_reload() { "Loot filter saved." } else { self.why_waiting().note() }) };
        Some(DockReload { text, new_file })
    }
    /// "Rebuild": today's prices, in the file and in the game. False: changes of
    /// yours aren't saved, so that is for the editor.
    pub fn rebuild_saved(&mut self, cx: &mut Context<Self>) -> bool {
        if self.dirty() {
            cx.emit(FilterEvent::Toast("Your filter has unsaved changes: save them in the editor, and today's prices go with them.".into()));
            return false;
        }
        if self.ready() && !self.saving { self.once_saved = Some(crate::model::OnceSaved::Rebuilt) }
        self.save(cx);
        true
    }
    /// "Offline copy: One looser (Semi-strict)", and the level it's made at.
    pub fn offline_copies(&self) -> Vec<(usize, String)> {
        level::copy_choices(self.cfg.level).into_iter().map(|c| (c.0, format!("Offline copy: {}", level::choice_label(c)))).collect()
    }
    /// Too old to write a filter from: three days.
    pub(crate) fn too_old(at: Option<f64>) -> bool { at.is_some_and(|at| store::now() - at >= 3. * DAY) }
    /// What an offline copy was made with, for the note while the game uses it.
    pub(crate) fn remember_copy(&mut self, name: &str, level: usize, cx: &mut Context<Self>) {
        let league = self.market.league.clone();
        self.keep_apart("noApp", json!({ "name": name, "at": store::now(), "level": LEVEL_NAMES[level.min(6)], "league": league }), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn when_a_rebuild_is_worth_it() {
        let now = 100. * DAY;
        assert_eq!(old_days(now - 2.9 * DAY, Some(now), now), None);
        assert_eq!(old_days(now - 4.5 * DAY, Some(now), now), Some(4));
        // Nothing newer to rebuild from.
        assert_eq!(old_days(now - 4.5 * DAY, Some(now - 4.2 * DAY), now), None);
        assert_eq!(old_days(now - 4.5 * DAY, None, now), None);
    }
    #[test]
    fn copies_for_play_without_the_app() {
        assert!(is_offline("Loot filter (offline).filter") && is_offline("X (No App)") && !is_offline("Loot filter (woke).filter"));
    }
}
