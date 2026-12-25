//! Short notes, with an Undo where there is one (ui/layer.ts, ui/ToastRow.vue):
//! those of the icons, of the app, and of the page while it is out of sight.
//! As today: each has a place, a newer one takes the older one's there, and
//! elsewhere the older one stays until its own time is up.
use super::row::{self, Undo};
use super::{Core, Id, PlayEvent};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// How long one stays, unless it says otherwise.
pub const STAYS: f64 = 5_000.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    /// At the foot of the screen, over the icon row if that is there.
    Foot,
    /// The same place, but it takes no other's: today's app has no such note.
    Beside,
    /// By this icon, or by the row when it isn't there.
    Icon(Id),
    /// Its middle and its top, as shares of the screen.
    At(f64, f64),
}
impl Place {
    fn same(self, other: Place) -> bool {
        match (self, other) { (Place::At(x, y), Place::At(a, b)) => (x - a).abs() < 0.003 && (y - b).abs() < 0.004, _ => self == other }
    }
}
/// Whose Undo it is, when the app has it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Own { Scan, Strictness, /** A window of ours that was closed: its number in the settings, and its tool. */ Window(i64, &'static str), /** Of what was done in the Ctrl + Space search. */ Search, /** What a tool's window said before it went, by the app's number for it. */ Said(u64) }
pub enum Back { Icons(Undo, Option<Value>), Module(String), /** The page's own, by its number. */ Page(u64), /** A tool's: what it hears of, as of a click. */ Tool(Id, String, String), /** Of what a line of an item's menu did, by its number. */ Menu(u32), App(Own) }

pub struct Note {
    pub n: u64,
    pub text: String,
    pub place: Place,
    pub back: Option<Back>,
    pub until: f64,
    pub since: Instant,
    /// Its Undo can be clicked while you play too: it came from the icons.
    pub clicks: bool,
    /// Too big a step to take back by a stray Ctrl + Z.
    click_only: bool,
    /// The page's number, and whether the page is on screen and shows it itself.
    page: Option<u64>,
    pub there: bool,
}

#[derive(Default)]
pub struct Notes { all: Vec<Note>, last: u64, /** The newest of the page's that was heard of. */ page: u64 }

impl Notes {
    /// Those to draw, the oldest first.
    pub fn shown(&self) -> impl Iterator<Item = &Note> { self.all.iter().filter(|n| !n.there) }
    pub fn next(&self) -> Option<f64> { self.all.iter().map(|n| n.until).min_by(f64::total_cmp) }
    pub fn tick(&mut self, now: f64) { self.all.retain(|n| n.until > now) }
    pub fn clear(&mut self) { self.all.clear() }
    fn put(&mut self, mut note: Note) {
        if !note.there && note.place != Place::Beside { self.all.retain(|o| o.there || !o.place.same(note.place)) }
        self.last += 1;
        note.n = self.last;
        self.all.push(note);
    }
    /// The one Ctrl + Z is for: the newest that has an Undo.
    fn newest(&self) -> Option<&Note> { self.all.iter().filter(|n| n.back.is_some() && !n.click_only).max_by_key(|n| n.since) }
}

impl Core {
    pub(super) fn icon_note(&mut self, id: Id, text: String, back: Back) {
        self.put_note(text, STAYS, Place::Icon(id), Some(back), true);
    }
    pub(super) fn tool_note(&mut self, id: Id, text: String, back: Option<Back>) { self.put_note(text, STAYS, Place::Icon(id), back, true) }
    /// One of the app's own.
    pub fn say_note(&mut self, text: String, ms: f64, place: Place, own: Option<Own>) {
        self.put_note(text, ms, place, own.map(Back::App), matches!(place, Place::Icon(_)));
        self.look_again();
    }
    fn put_note(&mut self, text: String, ms: f64, place: Place, back: Option<Back>, clicks: bool) {
        self.notes.put(Note { n: 0, text, place, clicks: clicks && back.is_some(), back, until: self.world.now + ms, since: Instant::now(), click_only: false, page: None, there: false });
    }
    /// One that a tool's window had up when it went. It keeps its age, so it takes no newer one's place. False: it isn't shown.
    pub fn say_left(&mut self, text: String, ms: f64, since: Instant, own: Option<Own>) -> bool {
        if self.notes.shown().any(|n| n.place == Place::Foot && n.since > since) { return false }
        self.put_note(text, ms, Place::Foot, own.map(Back::App), false);
        if let Some(n) = self.notes.all.last_mut() { n.since = since }
        self.look_again();
        true
    }
    /// A window of a tool has a newer one: ours at the foot of the screen goes, as each takes the last one's place.
    /// Its Undo may be of the same step, of which a tool keeps only the last.
    pub fn end_foot(&mut self) { self.notes.all.retain(|n| n.there || n.place != Place::Foot); self.look_again() }
    /// The one the app put beside the others is over.
    pub fn end_beside(&mut self) { self.notes.all.retain(|n| n.place != Place::Beside); self.look_again() }
    /// All the page's notes that are up (dock/notes-out.ts). `there`: it is on screen and shows them itself.
    pub fn page_notes(&mut self, v: &Value) {
        let there = v["there"] == true;
        let list: Vec<&Value> = v["list"].as_array().into_iter().flatten().collect();
        let is = |n: &Note| list.iter().any(|v| v["n"].as_u64() == n.page);
        self.notes.all.retain(|n| n.page.is_none() || is(n));
        for n in self.notes.all.iter_mut().filter(|n| n.page.is_some()) { n.there = there }
        // A page that started again counts from the start.
        if list.is_empty() { self.notes.page = 0 }
        for v in list {
            let (Some(n), Some(text)) = (v["n"].as_u64(), v["text"].as_str()) else { continue };
            // Heard of before: it is there, or another took its place.
            if n <= self.notes.page { continue }
            self.notes.page = n;
            let icon = v["icon"].as_str().and_then(|i| row::ORDER.iter().copied().find(|o| *o == i));
            let place = match (icon, v["at"][0].as_f64(), v["at"][1].as_f64()) { (Some(id), ..) => Place::Icon(id), (_, Some(x), Some(y)) => Place::At(x, y), _ => Place::Foot };
            let ago = Duration::from_millis(v["age"].as_u64().unwrap_or(0));
            self.notes.put(Note {
                n: 0, text: text.into(), place, back: (v["undo"] == true).then_some(Back::Page(n)), until: self.world.now + v["ms"].as_f64().unwrap_or(STAYS),
                since: Instant::now().checked_sub(ago).unwrap_or_else(Instant::now), clicks: v["clicks"] == true, click_only: v["clickOnly"] == true, page: Some(n), there,
            });
        }
        self.look_again();
    }
    /// When the note came up whose Undo Ctrl + Z presses.
    pub fn undo_since(&self) -> Option<Instant> { self.notes.newest().map(|n| n.since) }
    /// By its button, or the newest. Only that note goes.
    pub fn undo(&mut self, n: Option<u64>) -> bool {
        let Some(n) = n.or_else(|| self.notes.newest().map(|n| n.n)) else { return false };
        let Some(i) = self.notes.all.iter().position(|o| o.n == n && o.back.is_some()) else { return false };
        match self.notes.all.remove(i).back {
            Some(Back::Icons(u, seen)) => {
                self.away.undo(&mut self.world.settings.borrow_mut(), u);
                if let Some(seen) = seen { self.world.settings.borrow_mut().value["woke"]["seenNews"] = seen }
                self.world.say(PlayEvent::Changed);
            }
            Some(Back::Module(m)) => self.world.change(|s| s.set_module(&m, true)),
            Some(Back::Page(n)) => self.world.say(PlayEvent::Page(json!({ "do": "note-undo", "arg": n.to_string() }))),
            Some(Back::Tool(id, act, arg)) => self.act(id, &act, &arg),
            Some(Back::Menu(n)) => self.menu_undone = Some(n),
            Some(Back::App(own)) => self.world.say(PlayEvent::Undo(own)),
            None => return false,
        }
        self.look_again();
        true
    }
}
