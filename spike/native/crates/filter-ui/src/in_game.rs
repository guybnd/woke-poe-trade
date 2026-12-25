//! What the game itself uses, when our filters lie in its folder: the filter it
//! has selected, whether it still runs an older version of ours, and the reload
//! that brings it up to date (store.ts's gameFilter, gameDoc and reloadInGame).
//! It all stays quiet while the filters are in the app's own folder.
use crate::footer::woke_reload::Reload;
use crate::model::{Filter, FilterEvent, Saved};
use crate::{sound, store};
use gpui::{Context, prelude::*};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_loot::doc::{self, Doc};
use woke_loot::files;

/// The filter picked in the game's options, and whether the game could load it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameFilter { pub name: Option<String>, pub loaded: Option<bool> }
/// Reads the text of the game's production_Config.ini.
pub fn game_filter(config: &str) -> GameFilter {
    let (mut ui, mut name, mut raw) = (false, None, None);
    for l in config.lines().map(|l| l.trim_start_matches('\u{feff}').trim()) {
        if l.starts_with('[') { ui = l == "[UI]"; continue }
        let Some((k, v)) = l.split_once('=').filter(|_| ui) else { continue };
        let v = v.trim();
        let v = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(v);
        match k.trim() {
            "item_filter" => name = Some(v.to_string()).filter(|v| !v.is_empty()),
            "item_filter_loaded_successfully" => raw = Some(v.to_string()),
            _ => {}
        }
    }
    // It holds the name of the filter that loaded; older games wrote true or false.
    let loaded = raw.map(|r| r == "true" || !r.is_empty() && name.as_ref().is_some_and(|n| same_file(&r, n)));
    GameFilter { name, loaded }
}
/// A filter's name as the game lists it: with or without ".filter", in any case.
fn stem(s: &str) -> String { let s = s.to_lowercase(); s.strip_suffix(".filter").unwrap_or(&s).to_string() }
fn same_file(a: &str, b: &str) -> bool { stem(a) == stem(b) }

/// The game program, as whoever watches it knows it. `Since`: when it started, in ms since 1970.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum GameRun { #[default] Unknown, No, Since(f64) }
/// A file made while the game ran, which it can't load before its list is
/// refreshed; `told`: you've seen the steps for that. `shown`: they're up now,
/// or as the overlay opens again.
/// `at`: when it was made. Kept on disk: the app may start again meanwhile.
struct NewFile { file: String, at: f64, told: bool, shown: bool, /** From before this run of the app. */ recalled: bool }
const NEW_FILES: &str = "new-filters.json";
const RELOAD_STEPS: &str = "in Options › Game, press Reload next to Item Filter";
#[derive(Default)]
pub(crate) struct InGame {
    uses: GameFilter,
    /// The game's config is written now and then: what it named as we sent the
    /// reload may still stand there after.
    sent_over: Option<String>,
    /// Saved by you, not in the game yet.
    pending: bool,
    new: Vec<NewFile>,
    /// The version the game runs. Read when first asked for, let go when it's ours.
    copy: Option<Arc<Doc>>,
    reading: bool,
    failed: Option<Instant>,
    /// Grows as `copy` is let go: a read from before then doesn't land.
    seq: u64,
    reload: Option<Reload>,
    run: GameRun,
    /// The save under way is a key's: it reloads at once in town only.
    pub(crate) by_key: bool,
    /// Nothing over the game can be clicked: the steps for a new file are a note.
    shut: bool,
}

impl Filter {
    /// How to have the game read a filter; the editor and the item card share it.
    pub fn reloads_with(&mut self, r: Option<Reload>) { if r.is_some() { self.game_side.reload = r } }
    pub(crate) fn no_reload(&mut self) { self.game_side.reload = None }
    pub fn reload(&self) -> Option<Reload> { self.game_side.reload.clone().filter(|_| self.setting("reloadViaChat")) }
    /// On unless you turned it off.
    fn setting(&self, key: &str) -> bool { self.cfg.rest.get(key).and_then(|v| v.as_bool()).unwrap_or(true) }
    /// Reads the game's settings, after a while: what it says stands until it's read again.
    pub fn look_at_game(&self, after: Duration, cx: &mut Context<Self>) {
        let (Some(home), two) = (self.disk().home(), self.poe2()) else { return };
        cx.spawn(async move |this, cx| {
            if !after.is_zero() { cx.background_executor().timer(after).await }
            let Some(text) = cx.background_spawn(async move { sound::game_config(&home, two) }).await else { return };
            let _ = this.update(cx, |f, cx| f.game_uses(game_filter(&text), cx));
        }).detach();
    }
    /// The game started or ended: one that starts finds every file there is.
    pub fn game_runs(&mut self, run: GameRun, cx: &mut Context<Self>) {
        if self.game_side.run == run { return }
        self.game_side.run = run;
        self.forget_listed(|n| run == GameRun::No || matches!(run, GameRun::Since(t) if t > n.at), cx);
        cx.notify();
    }
    fn forget_listed(&mut self, known: impl Fn(&NewFile) -> bool, cx: &mut Context<Self>) {
        let (n, file) = (self.game_side.new.len(), self.file());
        // Only its steps kept a file from before this start waiting.
        if self.game_side.new.iter().any(|n| known(n) && n.recalled && same_file(&n.file, &file)) { self.game_side.pending = false }
        self.game_side.new.retain(|n| !known(n));
        if self.game_side.new.len() != n { self.keep_new(cx) }
    }
    fn keep_new(&self, cx: &mut Context<Self>) {
        let v: serde_json::Map<String, serde_json::Value> = self.game_side.new.iter().map(|n| (n.file.clone(), n.at.into())).collect();
        self.write_later(NEW_FILES, move || serde_json::Value::Object(v).to_string(), cx);
    }
    /// As the settings are in: files the game may not know since before, and what it uses.
    pub(crate) fn start_in_game(&mut self, made: serde_json::Value, cx: &mut Context<Self>) {
        if !self.disk_in_game() { return }
        let run = self.game_side.run;
        for (file, at) in made.as_object().into_iter().flatten().filter_map(|(f, t)| Some((f.clone(), t.as_f64()?))) {
            if run == GameRun::No || matches!(run, GameRun::Since(t) if t > at) { continue }
            self.game_side.new.push(NewFile { file, at, told: false, shown: false, recalled: true });
        }
        self.recall();
        self.look_at_game(Duration::ZERO, cx);
    }
    /// The file in use is one the game may not know: its steps wait on the dock.
    fn recall(&mut self) { if self.new_file().is_some_and(|n| n.recalled) && self.reload().is_some() { self.game_side.pending = true } }
    /// What the game's config says now (`look_at_game`): on start, in town, and 8
    /// and 60 seconds after a save.
    pub fn game_uses(&mut self, uses: GameFilter, cx: &mut Context<Self>) {
        // The game loaded it, so it's in its list.
        if let Some(n) = uses.name.as_ref().filter(|_| uses.loaded == Some(true)) { self.forget_listed(|x| same_file(&x.file, n), cx) }
        if uses == self.game_side.uses { return }
        self.game_side.uses = uses;
        cx.notify();
    }
    /// The game couldn't load its filter the last time it tried.
    pub fn game_failed(&self) -> bool { self.in_game() && self.game_side.uses.loaded == Some(false) }
    fn in_game(&self) -> bool { self.disk_in_game() && self.was_built() }
    /// The filter the game uses in place of the one we save.
    pub fn wrong_in_game(&self) -> Option<&str> {
        let name = self.game_side.uses.name.as_deref()?;
        let ours = !self.in_game() || self.last_save().is_none() || self.game_side.sent_over.as_deref() == Some(name) || same_file(&self.file(), name);
        (!ours).then_some(name)
    }
    /// Saved by you, and the game waits for a reload.
    pub fn waits_for_reload(&self) -> bool { self.game_side.pending }
    /// Written without your asking for a reload: the game runs on with the old one.
    pub(crate) fn wait_for_reload(&mut self) { self.game_side.pending = self.reload().is_some(); self.remind_again() }
    /// New prices went into the file, and the game runs on with the version before.
    pub(crate) fn prices_wait(&self) -> bool { self.disk_in_game() && !self.game_side.pending && store::held(&self.disk(), &self.file()).is_some() }
    pub(crate) fn why_waiting(&self) -> store::Why { store::held_why(&self.disk(), &self.file()).unwrap_or_default() }
    pub(crate) fn is_new_in_game(&self) -> bool { self.new_file().is_some() }
    fn stale(&self) -> bool {
        self.in_game() && self.last_save().is_some() && (self.dirty() || self.game_side.pending || store::held(&self.disk(), &self.file()).is_some())
    }
    /// The version of this filter the game runs, while it isn't the one shown.
    /// Read off the window's thread the first time, and told of when it's in.
    pub fn older(&mut self, cx: &mut Context<Self>) -> Option<Arc<Doc>> {
        if !self.stale() { self.let_go(); return None }
        let g = &mut self.game_side;
        if g.copy.is_some() { return g.copy.clone() }
        if g.reading || g.failed.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) { return None }
        g.reading = true;
        let (seq, disk, name) = (g.seq, self.disk(), self.file());
        let job = cx.background_spawn(async move {
            let text = match store::held(&disk, &name) { Some(t) => t, None => files::read(&disk.filters(), &name, false).ok()?.into() };
            Some(Arc::new(doc::parse(&text)))
        });
        cx.spawn(async move |this, cx| {
            let copy = job.await;
            let _ = this.update(cx, |f, cx| {
                let g = &mut f.game_side;
                if g.seq != seq { return }
                (g.reading, g.failed) = (false, copy.is_none().then(Instant::now));
                g.copy = copy;
                cx.notify();
            });
        }).detach();
        None
    }
    pub(crate) fn let_go(&mut self) {
        let g = &mut self.game_side;
        g.seq += 1;
        (g.copy, g.reading, g.failed) = (None, false, None);
    }
    /// The game's version is the file as it is now.
    fn forget(&mut self) { self.let_go(); self.remind_afresh(); store::unhold(&self.disk(), &self.file()) }
    /// Another profile's file.
    pub(crate) fn game_reset(&mut self) {
        self.forget();
        (self.game_side.pending, self.game_side.sent_over) = (false, None);
        for n in &mut self.game_side.new { n.shown = false }
        self.recall();
    }
    /// Whether a save has to keep the version it writes over: the game runs on with it.
    pub(crate) fn runs_on(&self, asked: bool) -> bool { self.disk_in_game() && (!asked || self.new_file().is_some() || self.holds_reload()) }
    /// A key's save, out in a map: the reload waits for your press.
    fn holds_reload(&self) -> bool { self.game_side.by_key && self.reload().is_some() && self.setting("reloadWhenSafe") && self.in_town() != Some(true) }

    fn new_file(&self) -> Option<&NewFile> { let f = self.file(); self.game_side.new.iter().find(|n| same_file(&n.file, &f)) }
    fn new_file_mut(&mut self) -> Option<&mut NewFile> { let f = self.file(); self.game_side.new.iter_mut().find(|n| same_file(&n.file, &f)) }
    /// The steps for a file the game hasn't listed, over all else: the file's
    /// name. A switch to another profile shuts them, as today.
    pub fn new_file_steps(&self) -> Option<&str> { self.game_side.new.iter().find(|n| n.shown).map(|n| n.file.as_str()) }
    /// Whether the overlay has the mouse and keyboard. One that never says is always open.
    pub fn overlay_open(&mut self, open: bool) { self.game_side.shut = !open }
    /// The steps the game needs first: over all else, or a note where nothing can be clicked.
    fn tell_new_file(&mut self, cx: &mut Context<Self>) {
        if self.game_side.shut { return self.note_new_file(cx) }
        let file = self.file();
        for n in &mut self.game_side.new { n.shown = same_file(&n.file, &file); n.told |= n.shown }
        cx.notify();
    }
    pub(crate) fn note_new_file(&mut self, cx: &mut Context<Self>) {
        // A key's step says it at the end of its own note.
        let (last, quiet) = (if self.reload().is_some() { "press Reload now" } else { "pick it in that list" }, self.game_side.by_key);
        let Some(n) = self.new_file_mut() else { return };
        n.told = true;
        if n.shown || quiet { return }
        cx.emit(FilterEvent::Steps(format!("Saved as a new filter file, which the game can't see yet: {RELOAD_STEPS}, then {last}.").into()));
    }
    /// The steps on the end of a note that takes the place of theirs.
    pub fn new_file_hint(&self) -> Option<String> { (self.is_new_in_game() && self.new_file_steps().is_none()).then(|| format!("To use it, {RELOAD_STEPS}.")) }
    pub fn show_new_file(&mut self, cx: &mut Context<Self>) {
        let file = self.file();
        self.game_side.new.retain(|n| !same_file(&n.file, &file));
        self.game_side.new.push(NewFile { file, at: store::now(), told: true, shown: true, recalled: false });
        cx.notify();
    }
    /// "Later", and "I've done it".
    pub fn close_new_file(&mut self, done: bool, cx: &mut Context<Self>) {
        let own = self.file();
        let file = self.new_file_steps().map_or_else(|| own.clone(), String::from);
        for n in &mut self.game_side.new { n.shown = false }
        if done {
            // Another profile since: only this file is known to the game now.
            if self.reload().is_some() && same_file(&file, &own) { return self.reload_now(cx) }
            self.forget_listed(|n| same_file(&n.file, &file), cx);
        }
        cx.notify();
    }
    /// A save reached the file: one you asked for goes straight into the game.
    pub(crate) fn landed_in_game(&mut self, s: Saved, cx: &mut Context<Self>) {
        let (can, waits) = (self.reload().is_some(), self.holds_reload());
        if !self.disk_in_game() && !can { return }
        for s in [8, 60] { self.look_at_game(Duration::from_secs(s), cx) }
        // A game that starts later finds it by itself.
        if s.new && self.game_side.run != GameRun::No {
            let file = self.file();
            self.game_side.new.retain(|n| !same_file(&n.file, &file));
            self.game_side.new.push(NewFile { file, at: store::now(), told: false, shown: false, recalled: false });
            self.keep_new(cx);
        }
        // It wrote over the version kept here, or read here from the file.
        self.let_go();
        if !s.asked {
            // A level you picked made the file.
            if s.new && self.switch_is_yours() { self.tell_new_file(cx) }
            return
        }
        match self.new_file() {
            // Saved again by a key, a rebuild or a switch: you know them, and the dock keeps them.
            Some(_) => { if s.new || self.save_pressed() { self.tell_new_file(cx) } self.game_side.pending = can; self.remind_again() }
            None if waits => { self.game_side.pending = true; self.remind_again() }
            None if can => self.reload_now(cx),
            None => self.forget(),
        }
    }
    /// Has the game read the saved file. One it can't know yet shows its steps first.
    pub fn reload_now(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.reload() else { return };
        if self.new_file().is_some_and(|n| !n.told) {
            self.game_side.pending = true;
            self.tell_new_file(cx);
            return cx.notify();
        }
        let file = self.file();
        self.forget();
        self.forget_listed(|n| same_file(&n.file, &file), cx);
        let g = &mut self.game_side;
        (g.pending, g.sent_over) = (false, g.uses.name.clone());
        r(&self.folder().join(&file), cx);
        cx.notify();
    }
    /// The game wasn't in front, so the reload never went out: it still waits.
    pub fn reload_dropped(&mut self, cx: &mut Context<Self>) {
        (self.game_side.pending, self.game_side.sent_over) = (true, None);
        self.remind_again();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_games_config() {
        let read = |s: &str| { let f = game_filter(s); (f.name, f.loaded) };
        let mine = Some("Woke #1.filter".to_string());
        assert_eq!(read("\u{feff}[DISPLAY]\nitem_filter=no\n[UI]\r\nitem_filter=Woke #1.filter\r\nitem_filter_loaded_successfully=woke #1\r\n[NOTIFY]\nitem_filter=x"), (mine.clone(), Some(true)));
        assert_eq!(read("[UI]\nitem_filter = Woke #1.filter\nitem_filter_loaded_successfully = other"), (mine.clone(), Some(false)));
        assert_eq!(read("[UI]\nitem_filter=Woke #1.filter\nitem_filter_loaded_successfully="), (mine.clone(), Some(false)));
        assert_eq!(read("[UI]\nitem_filter=\nitem_filter_loaded_successfully=true"), (None, Some(true)));
        assert_eq!(read("[UI]\nitem_filter=Woke #1.filter"), (mine, None));
        assert_eq!(read(""), (None, None));
    }
}
