//! The short notes over everything: ours, the page's while it is out of sight, and
//! which Undo Ctrl + Z presses. The icon row draws them, by where each belongs.
use super::*;
use woke_dock::play::notes::{Own, Place, STAYS};

const NOTE: Duration = Duration::from_millis(STAYS as u64);
/// As long as the page's own (runeshape/WidgetRuneshapeScan.vue: by its icon).
const SCAN: &str = "runeshape-scan";

impl Overlay {
    pub(super) fn note(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) { self.note_at(text, NOTE, Place::Foot, None, cx) }
    pub(super) fn note_at(&mut self, text: impl Into<SharedString>, stays: Duration, place: Place, own: Option<Own>, cx: &mut Context<Self>) {
        let text: SharedString = text.into();
        self.play.icons.update(cx, |p, cx| p.say_note(text.to_string(), stays, place, own, cx));
        self.playing(cx);
    }
    /// About the login: it waits for a check that is up, and isn't said once it's no longer so.
    pub(super) fn note_when_free(&mut self, text: &'static str, cx: &mut Context<Self>) {
        if !self.open.as_ref().is_some_and(|o| !matches!(o.shown, Shown::Ready)) { return self.note(text, cx) }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let _ = this.update(cx, |this, cx| if crate::web::still_so(text) { this.note_when_free(text, cx) });
        }).detach();
    }
    /// A note of the scan on a Remnant.
    pub(super) fn scan_note(&mut self, text: String, undo: bool, cx: &mut Context<Self>) { self.note_at(text, NOTE, Place::Icon(SCAN), undo.then_some(Own::Scan), cx) }
    /// A note about a switch of the strictness.
    pub(super) fn note_back(&mut self, words: SharedString, back: Option<Back>, cx: &mut Context<Self>) {
        if back.is_some() { self.undo = back }
        self.note_at(words, NOTE, Place::Foot, back.map(|_| Own::Strictness), cx);
    }
    /// A tool's window went while its note was up: over the game, or over what else is open, it goes on till its time is up.
    pub(super) fn note_left(&mut self, n: woke_window::NoteLeft, cx: &mut Context<Self>) {
        let own = n.undo.is_some().then_some(Own::Said(self.left.0 + 1));
        if !self.play.icons.update(cx, |p, cx| p.say_left(n.text.to_string(), n.stays, n.since, own, cx)) { return }
        if n.undo.is_some() { self.left = (self.left.0 + 1, n.undo) }
        self.playing(cx);
    }
    /// A window that takes its time. Today's are there at once, so it takes no other note's place.
    pub(super) fn opening(&mut self, name: Option<&str>, cx: &mut Context<Self>) {
        self.play.icons.update(cx, |p, cx| p.end_beside(cx));
        if let Some(name) = name { self.note_at(format!("Opening {name}…"), NOTE, Place::Beside, None, cx) }
        self.playing(cx);
    }
    /// The notes of the page that are up: `Core::page_notes`.
    pub(super) fn page_notes(&mut self, notes: &serde_json::Value, cx: &mut Context<Self>) {
        for n in notes["list"].as_array().into_iter().flatten().filter(|_| notes["there"] != true) { self.say_note(n["text"].as_str().unwrap_or_default()) }
        self.play.icons.update(cx, |p, cx| p.page_notes(notes, cx));
        self.playing(cx);
    }
    /// The Undo of a note of ours was pressed.
    pub(super) fn undone(&mut self, own: Own, cx: &mut Context<Self>) {
        match own {
            Own::Scan => self.marks.over.update(cx, |o, cx| o.undo(cx)),
            Own::Strictness => if let (Some(back), Some(f)) = (self.undo.take(), &self.filter) { f.update(cx, |f, cx| f.undo_switch(back, cx)) },
            Own::Window(id, kind) => self.show_again(id, kind, cx),
            Own::Said(n) => if let (true, Some(undo), Some(win)) = (self.left.0 == n, self.left.1.take(), self.win) { cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| undo((), w, cx)); }) },
            Own::Search => self.undo_search(cx),
        }
    }
    /// Ctrl + Z: the newest note with an Undo, in whichever window it stands. False: there is none.
    pub(super) fn press_undo(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        enum In { Notes, Dock, Filter(Entity<Editor>), Window(Entity<woke_window::Frame>), Check(Entity<Panel>), Side(Entity<Side>) }
        let side = |s: &Entity<Side>, cx: &App| (s.read(cx).undo_since(), In::Side(s.clone()));
        let mut all = vec![(self.play.icons.read(cx).undo_since(), In::Notes)];
        if self.dock_up() { all.push((self.dock.read(cx).undo_since(), In::Dock)) }
        if let Some(up) = self.loot_up.as_ref().filter(|_| self.active && self.loot_seen(cx)) { all.push((up.editor.read(cx).undo_since(), In::Filter(up.editor.clone()))) }
        if self.windows_seen() { all.extend(self.windows.read(cx).undo_since(cx).map(|(at, f)| (Some(at), In::Window(f)))) }
        match self.open.as_ref().filter(|_| self.by_itself(cx).is_none()).map(|o| &o.shown) {
            Some(Shown::Window(c)) => {
                if let View::Check(p) = &c.view { all.push((p.read(cx).undo_since(), In::Check(p.clone()))) }
                all.extend(c.side.as_ref().map(|s| side(s, cx)));
            }
            Some(Shown::Card { side: s, .. }) => all.push(side(s, cx)),
            _ => {}
        }
        let Some((_, newest)) = all.into_iter().filter_map(|(at, of)| Some((at?, of))).max_by_key(|a| a.0) else { return false };
        match newest {
            In::Notes => { self.play.icons.update(cx, |p, cx| p.undo_note(cx)); }
            In::Dock => { self.dock.update(cx, |d, cx| d.undo_note(cx)); }
            In::Filter(e) => { e.update(cx, |e, cx| e.undo_note(cx)); }
            In::Window(f) => { f.update(cx, |f, cx| f.undo_note(w, cx)); }
            In::Check(p) => p.update(cx, |p, cx| p.undo_note(cx)),
            In::Side(s) => s.update(cx, |s, cx| s.undo_said(cx)),
        }
        true
    }
}
