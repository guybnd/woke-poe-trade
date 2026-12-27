//! What the window needs beside the log: the choices in its settings, stash
//! reads and sales, Farming's old sessions, and the mods of the map whose
//! deaths are unfolded. Read when it opens and let go when it closes; the card
//! over the game only needs what a session earned.
use crate::death_mods::{self, Mods};
use crate::feature::{KIND, Sessions, suffix};
use crate::glance::{self, Glance, RunNow};
use crate::rates::RateTime;
use crate::sales::Sold;
use crate::saved::rows;
use crate::spend::Gain;
use crate::totals::{Range, Session, csv_rows};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_dock::play::PopSize;
use woke_feature::{Cx, Lane};
use woke_net::prices::units::Rates;
use woke_play::areas::Rules;
use woke_price::maps::poe2::WaystoneMods;
use woke_price::maps::settings::Rating;
use woke_price::maps::shared as map_mods;
use woke_settings::{Game, Settings};

#[derive(Clone)]
pub struct Shown {
    pub league: String,
    /// Which areas are maps, and which you skip.
    pub rules: Arc<Rules>,
    pub rates: Rates,
    /// What every per hour counts.
    pub time: RateTime,
    pub range: Range,
    /// Map history lists vaults too.
    pub vaults: bool,
    /// A summary over the game after each map: how long it stays (0: until the next), and where.
    pub after: bool,
    pub after_secs: f64,
    pub after_at: Option<(f32, f32)>,
    pub after_size: Option<PopSize>,
    /// The bar over the game, and the strategy run that goes on.
    pub glance: Glance,
    pub run: Option<Arc<RunNow>>,
    /// Its window's name, if the player gave it one, and its key.
    pub title: Option<String>,
    pub hotkey: Option<String>,
    /// The window said it is open. Made anew after a fault, this doesn't know of it.
    pub open: bool,
    /// While the window is open.
    pub gains: Arc<Vec<Gain>>,
    /// PoE 2: in place of stash reads. None in PoE 1.
    pub sold: Option<Arc<Vec<Sold>>>,
    /// Farming's old sessions: when each began, and its profit in chaos.
    pub farmed: Arc<Vec<(i64, f64)>>,
    /// The same in full, the last first, while the window is open.
    pub farming: Option<Arc<Vec<Session>>>,
    /// Why they can't be read or saved.
    pub farming_error: String,
    /// The file they were written to, or why not.
    pub exported: String,
    /// Of the map that is unfolded.
    pub mods: Option<Arc<Mods>>,
    /// What keeps a map's mods: Map mods' key in PoE 1, the price check's in PoE 2.
    pub mods_key: Option<String>,
}
impl Default for Shown {
    fn default() -> Shown {
        Shown {
            league: String::new(), rules: Arc::new(Rules::poe1()), rates: Rates::default(), time: RateTime::default(), range: Range::League, vaults: false, after: true, after_secs: AFTER_SECS, after_size: None, after_at: None, glance: Glance::default(), run: None, title: None, hotkey: None, open: false, gains: Arc::default(), sold: None,
            farmed: Arc::default(), farming: None, farming_error: String::new(), exported: String::new(), mods: None, mods_key: None,
        }
    }
}
#[derive(Default)]
pub(crate) struct Desk { pub shown: Shown, /** The map's instance whose mods are wanted. */ of: Option<String>, waystones: Option<Arc<WaystoneMods>>, /** Changes to old sessions that aren't in their files yet. */ unsaved: Vec<Unsaved>, /** How many changes there were. */ changes: u64, /** Why they couldn't be read. */ unread: Option<String>, /** Sales are read now; asked for again meanwhile; and a wait before the next look goes on. */ selling: bool, sold_again: bool, sold_waits: bool, sold_wait: Duration }

/// On its way to a game's files, or failed and waiting for Try again.
struct Unsaved { n: u64, poe2: bool, op: &'static str, args: Value, /** Why it couldn't be saved. */ why: Option<String> }

const AFTER_SECS: f64 = 8.;
/// The first wait before sales that couldn't be read are looked for again, and the longest.
const SOLD_WAIT: Duration = Duration::from_secs(3);
const SOLD_WAIT_MOST: Duration = Duration::from_secs(120);

/// What is done to one of Farming's old sessions.
pub type Change = Box<dyn FnOnce(&mut Session) + Send>;
/// Of the session a change is to.
fn id_of(args: &Value) -> Option<&str> { args["id"].as_str().or(args["session"]["id"].as_str()) }
fn word(v: &Value) -> Option<String> { v.as_str().filter(|t| !t.is_empty()).map(Into::into) }

impl Sessions {
    /// The settings, the prices and the league as they are now.
    pub(crate) fn look(&mut self, cx: &Cx<Self>) {
        let (tool, all, poe2) = (cx.tool(KIND), cx.settings(), cx.played().poe2());
        self.poe2 = poe2;
        let rules = self.book().rules.clone();
        let s = &mut self.desk.shown;
        s.rules = rules;
        s.league = cx.played().league.to_string();
        s.rates = cx.prices().rates(woke_choices::unit(&all, poe2));
        s.time = RateTime::of(&all);
        (s.range, s.vaults) = (Range::of(&tool["range"]), tool["historySkipped"] == true);
        s.after = tool["afterMap"] != false;
        s.after_size = tool["chipSize"]["w"].as_f64().map(|w| PopSize::new(w as f32, tool["chipSize"]["h"].as_f64().map(|h| h as f32)));
        (s.after_secs, s.after_at) = (tool["chipSeconds"].as_f64().filter(|n| *n >= 0.).unwrap_or(AFTER_SECS), glance::spot(&tool["chipPos"]));
        s.glance = Glance::of(&tool);
        (s.title, s.hotkey) = (word(&tool["wmTitle"]), word(&tool["hotkey"]));
    }
    /// Another game or league: what was read is the other one's.
    pub(crate) fn turned(&mut self, cx: &mut Cx<Self>) {
        let s = &mut self.desk.shown;
        (s.gains, s.sold, s.farmed, s.farming, s.mods, s.run) = (Arc::default(), None, Arc::default(), None, None, None);
        s.exported = String::new();
        (self.desk.of, self.desk.unread) = (None, None);
        self.look(cx);
        self.say_unsaved();
        self.read_farming(cx);
        self.read_sold(cx);
        self.read_gains(cx);
        self.read_run(cx);
    }
    pub(crate) fn open(&mut self, on: bool, cx: &mut Cx<Self>) {
        self.desk.shown.open = on;
        if on {
            self.read_farming(cx);
            self.read_sold(cx);
            return self.read_gains(cx)
        }
        let s = &mut self.desk.shown;
        (s.gains, s.farming, s.mods, s.exported) = (Arc::default(), None, None, String::new());
        (self.desk.of, self.desk.waystones) = (None, None);
        cx.changed();
    }
    /// Lets an answer in when the same game and league are still played.
    fn when_here(cx: &Cx<Self>) -> impl Fn(&Cx<Self>) -> bool + Send + 'static {
        let was = cx.played().clone();
        move |cx| was.same_place(cx.played())
    }
    pub(crate) fn read_farming(&mut self, cx: &mut Cx<Self>) {
        let here = Self::when_here(cx);
        cx.ask_later(Lane::Files, "sessions-list", json!({}), move |said, me, cx| {
            if !here(cx) { return }
            let s = &mut me.desk.shown;
            match said {
                Ok(t) => {
                    let mut all: Vec<Session> = rows(serde_json::from_str(&t).unwrap_or_default());
                    // The files may be from before a change made meanwhile.
                    for a in me.desk.unsaved.iter().filter(|u| u.poe2 == me.poe2).map(|u| &u.args) {
                        all.retain(|s| Some(&*s.id) != id_of(a));
                        all.extend(Session::deserialize(&a["session"]).ok());
                    }
                    all.sort_by_key(|s| std::cmp::Reverse(s.ended_at));
                    s.farmed = Arc::new(all.iter().map(|s| (s.started_at, s.totals().profit)).collect());
                    s.farming = s.open.then(|| Arc::new(all));
                    me.desk.unread = None;
                    me.say_unsaved();
                }
                Err(e) => { me.desk.unread = Some(e); me.say_unsaved() }
            }
            cx.changed();
        });
    }
    pub(crate) fn read_gains(&mut self, cx: &mut Cx<Self>) {
        let league = cx.played().league.to_string();
        if !self.desk.shown.open || league.is_empty() { return }
        let here = Self::when_here(cx);
        cx.ask_later(Lane::Files, "doc-get", json!({ "collection": gains_of(self.poe2), "key": format!("{league}-gains") }), move |said, me, cx| {
            let Ok(t) = said else { return };
            if !here(cx) || !me.desk.shown.open { return }
            me.desk.shown.gains = Arc::new(rows(serde_json::from_str(&t).unwrap_or_default()));
            cx.changed();
        });
    }
    /// Net worth's strategy run, while one goes.
    fn read_run(&mut self, cx: &mut Cx<Self>) {
        let league = cx.played().league.to_string();
        if league.is_empty() { return }
        let here = Self::when_here(cx);
        cx.ask_later(Lane::Files, "doc-get", json!({ "collection": gains_of(self.poe2), "key": format!("{league}-run-glance") }), move |said, me, cx| {
            let Ok(t) = said else { return };
            if !here(cx) { return }
            me.desk.shown.run = RunNow::of(&serde_json::from_str(&t).unwrap_or_default(), &league).map(Arc::new);
            cx.changed();
        });
    }
    pub(crate) fn read_sold(&mut self, cx: &mut Cx<Self>) {
        if !cx.played().poe2() || cx.played().league.is_empty() { return }
        // One at a time, so an older answer never comes after a newer one.
        if self.desk.selling { self.desk.sold_again = true; return }
        (self.desk.selling, self.desk.sold_again) = (true, false);
        let (here, out, league, book, ask) = (Self::when_here(cx), self.out.clone(), cx.played().league.to_string(), cx.prices().clone(), cx.asker(Game::Poe2));
        // Aside: it can wait for a read of the site that goes on, and saves don't wait for that.
        cx.later(Lane::Aside, move || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| out.sold(&league, &book, &ask))).ok().flatten(), move |got, me, cx| {
            me.desk.selling = false;
            let again = std::mem::take(&mut me.desk.sold_again);
            if !here(cx) { return me.read_sold(cx) }
            me.desk.sold_wait = if got.is_some() { Duration::ZERO } else { (me.desk.sold_wait * 2).clamp(SOLD_WAIT, SOLD_WAIT_MOST) };
            match got {
                Some(got) => me.desk.shown.sold = Some(Arc::new(got)),
                // They couldn't be read now: those there stay, and it looks again by itself.
                None if !again && !me.desk.sold_waits => {
                    me.desk.sold_waits = true;
                    let wait = me.desk.sold_wait;
                    cx.later(Lane::Aside, move || std::thread::sleep(wait), |_, me, cx| { me.desk.sold_waits = false; me.read_sold(cx) });
                }
                None => {}
            }
            me.desk.shown.sold.get_or_insert_default();
            if again { me.read_sold(cx) }
            cx.changed();
        });
    }
    /// A file changed, by whoever wrote it.
    pub(crate) fn wrote(&mut self, collection: &str, key: &str, cx: &mut Cx<Self>) {
        if collection == gains_of(self.poe2) && key.strip_suffix("-gains") == Some(&*cx.played().league) { self.read_gains(cx) }
        if collection == gains_of(self.poe2) && key.strip_suffix("-run-glance") == Some(&*cx.played().league) { self.read_run(cx) }
        // A sale was left out in Net worth, or put back.
        if collection == "net-worth-poe2" && key.strip_prefix("line-out:") == Some(&*cx.played().league) { self.read_sold(cx) }
    }

    // ---- Farming's old sessions ----

    /// What is unfolded follows the deaths.
    pub(crate) fn mods_follow(&mut self, cx: &mut Cx<Self>) { if self.desk.of.is_some() { self.work_mods(cx) } }
    fn put(&mut self, change: impl FnOnce(&mut Vec<Session>)) {
        let s = &mut self.desk.shown;
        let Some(all) = &mut s.farming else { return };
        let all = Arc::make_mut(all);
        change(all);
        all.sort_by_key(|s| std::cmp::Reverse(s.ended_at));
        s.farmed = Arc::new(all.iter().map(|s| (s.started_at, s.totals().profit)).collect());
    }
    /// As it is by now: an earlier change may not have been drawn yet.
    pub(crate) fn change(&mut self, id: &str, how: Change, cx: &mut Cx<Self>) {
        let Some(mut one) = self.desk.shown.farming.as_ref().and_then(|all| all.iter().find(|s| s.id == id)).cloned() else { return };
        how(&mut one);
        self.save(one, cx)
    }
    pub(crate) fn save(&mut self, one: Session, cx: &mut Cx<Self>) {
        let args = json!({ "session": one });
        self.put(|all| { all.retain(|s| s.id != one.id); all.push(one) });
        self.told_of("sessions-save", args, cx);
    }
    pub(crate) fn remove(&mut self, id: &str, cx: &mut Cx<Self>) {
        self.put(|all| all.retain(|s| s.id != id));
        self.told_of("sessions-delete", json!({ "id": id }), cx);
    }
    fn told_of(&mut self, op: &'static str, args: Value, cx: &mut Cx<Self>) {
        let poe2 = self.poe2;
        // A later one of the same session has all of an earlier one.
        self.desk.unsaved.retain(|u| u.poe2 != poe2 || id_of(&u.args) != id_of(&args));
        self.put_away(poe2, op, args, cx);
    }
    /// Into the files of the game it is of, whichever is played when the answer comes.
    fn put_away(&mut self, poe2: bool, op: &'static str, args: Value, cx: &mut Cx<Self>) {
        self.desk.changes += 1;
        let n = self.desk.changes;
        self.desk.unsaved.push(Unsaved { n, poe2, op, args: args.clone(), why: None });
        cx.changed();
        cx.ask_later_in(game(poe2), Lane::Files, op, args, move |said, me, cx| {
            // Not there: a later change of the same session took its place.
            let Some(i) = me.desk.unsaved.iter().position(|u| u.n == n) else { return };
            match said { Ok(_) => { me.desk.unsaved.remove(i); } Err(e) => me.desk.unsaved[i].why = Some(e) }
            if me.poe2 == poe2 { me.say_unsaved() }
            cx.changed();
        });
    }
    /// Why the last change of this game isn't saved, or why they couldn't be read.
    fn say_unsaved(&mut self) {
        let poe2 = self.poe2;
        self.desk.shown.farming_error = self.desk.unsaved.iter().rev().filter(|u| u.poe2 == poe2).find_map(|u| u.why.clone()).or_else(|| self.desk.unread.clone()).unwrap_or_default();
    }
    /// The app ends: what failed is tried once more.
    pub(crate) fn last_try(&mut self, cx: &mut Cx<Self>) {
        for u in std::mem::take(&mut self.desk.unsaved).into_iter().filter(|u| u.why.is_some()) { cx.ask_later_in(game(u.poe2), Lane::Files, u.op, u.args, |_, _, _| {}) }
    }
    pub(crate) fn farming_again(&mut self, cx: &mut Cx<Self>) {
        self.desk.shown.farming_error = String::new();
        let poe2 = self.poe2;
        let (left, others) = std::mem::take(&mut self.desk.unsaved).into_iter().partition(|u| u.poe2 == poe2 && u.why.is_some());
        self.desk.unsaved = others;
        for Unsaved { op, args, .. } in left { self.put_away(poe2, op, args, cx) }
        // They may never have been read either.
        if self.desk.shown.farming.is_none() || !self.desk.unsaved.iter().any(|u| u.poe2 == poe2) { self.read_farming(cx) }
    }
    pub(crate) fn export(&mut self, ids: &[String], cx: &mut Cx<Self>) {
        let Some(all) = &self.desk.shown.farming else { return };
        let rows = csv_rows(all.iter().filter(|s| ids.contains(&s.id)).collect());
        cx.ask_later(Lane::Files, "sessions-export", json!({ "rows": rows }), |said, me, cx| {
            // The answer is the file's path; its name is enough.
            me.desk.shown.exported = match said.map(|t| serde_json::from_str::<String>(&t).unwrap_or(t)) { Ok(path) => format!("Saved {}", path.rsplit(['/', '\\']).next().unwrap_or(&path)), Err(e) => format!("Saving failed: {e}") };
            cx.changed();
        });
    }

    // ---- the unfolded map ----

    pub(crate) fn unfold(&mut self, of: Option<String>, cx: &mut Cx<Self>) {
        self.desk.of = of;
        self.work_mods(cx);
    }
    /// Again when the deaths, the ratings or the keys changed.
    pub(crate) fn work_mods(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let Some(of) = self.desk.of.clone() else { self.desk.shown.mods = None; return };
        let (poe2, out, all) = (self.poe2, self.out.clone(), cx.settings());
        if poe2 && self.desk.waystones.is_none() { self.desk.waystones = out.waystones() }
        let waystones = self.desk.waystones.clone();
        let b = self.book();
        let tool = cx.tool(map_mods::KIND);
        let mods = death_mods::of_run(b.deaths.run(&of), poe2, map_mods::read(&tool).as_ref(), out.data(if poe2 { Game::Poe2 } else { Game::Poe1 }).as_deref(), waystones.as_deref());
        let s = &mut self.desk.shown;
        s.mods = Some(Arc::new(mods));
        s.mods_key = if poe2 { Settings::new(Game::Poe2, (*all).clone()).price_key() } else { word(&tool["hotkey"]).or_else(|| Some("Alt + M".into())) };
    }
    pub(crate) fn rate(&mut self, key: &str, rating: Rating, cx: &mut Cx<Self>) {
        let Some(key) = self.desk.shown.mods.as_ref().and_then(|m| m.rated.iter().find_map(|r| r.key.clone().filter(|k| k.0 == key))) else { return };
        let poe2 = self.poe2;
        // The settings come back changed, and the row with them.
        cx.change_tool(map_mods::KIND, move |w| {
            let Some(was) = map_mods::read(w) else { return };
            let mut now = was.clone();
            death_mods::rate(&mut now, poe2, &key, rating);
            map_mods::lay(&was, &now, w);
        });
    }
}
fn game(poe2: bool) -> Game { if poe2 { Game::Poe2 } else { Game::Poe1 } }
fn gains_of(poe2: bool) -> String { format!("net-worth{}", suffix(poe2)) }
