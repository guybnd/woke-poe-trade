//! What the window needs beside the log: the choices in its settings, stash
//! reads and sales, Farming's old sessions, and the mods of the map whose
//! deaths are unfolded. Read when it opens and let go when it closes; the card
//! over the game only needs what a session earned.
use crate::death_mods::{self, Mods};
use crate::feature::{KIND, Sessions, suffix};
use crate::rates::RateTime;
use crate::sales::Sold;
use crate::saved::rows;
use crate::spend::Gain;
use crate::totals::{Range, Session, csv_rows};
use serde_json::{Value, json};
use std::sync::Arc;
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
            league: String::new(), rules: Arc::new(Rules::poe1()), rates: Rates::default(), time: RateTime::default(), range: Range::League, vaults: false, title: None, hotkey: None, open: false, gains: Arc::default(), sold: None,
            farmed: Arc::default(), farming: None, farming_error: String::new(), exported: String::new(), mods: None, mods_key: None,
        }
    }
}
#[derive(Default)]
pub(crate) struct Desk { pub shown: Shown, /** The map's instance whose mods are wanted. */ of: Option<String>, waystones: Option<Arc<WaystoneMods>>, /** Changes to old sessions that couldn't be saved, for Try again. */ unsaved: Vec<(&'static str, Value)> }

/// What is done to one of Farming's old sessions.
pub type Change = Box<dyn FnOnce(&mut Session) + Send>;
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
        (s.title, s.hotkey) = (word(&tool["wmTitle"]), word(&tool["hotkey"]));
    }
    /// Another game or league: what was read is the other one's.
    pub(crate) fn turned(&mut self, cx: &mut Cx<Self>) {
        let s = &mut self.desk.shown;
        (s.gains, s.sold, s.farmed, s.farming, s.mods) = (Arc::default(), None, Arc::default(), None, None);
        (s.farming_error, s.exported) = (String::new(), String::new());
        self.desk.of = None;
        self.desk.unsaved.clear();
        self.look(cx);
        self.read_farming(cx);
        self.read_sold(cx);
        self.read_gains(cx);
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
                    all.sort_by_key(|s| std::cmp::Reverse(s.ended_at));
                    s.farmed = Arc::new(all.iter().map(|s| (s.started_at, s.totals().profit)).collect());
                    s.farming = s.open.then(|| Arc::new(all));
                    s.farming_error = String::new();
                }
                Err(e) => s.farming_error = e,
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
    pub(crate) fn read_sold(&mut self, cx: &mut Cx<Self>) {
        if !cx.played().poe2() || cx.played().league.is_empty() { return }
        let (here, out, league, book) = (Self::when_here(cx), self.out.clone(), cx.played().league.to_string(), cx.prices().clone());
        cx.later(Lane::Files, move || out.sold(&league, &book), move |got, me, cx| {
            if !here(cx) { return }
            // None: they couldn't be read now, and those there stay.
            if let Some(got) = got { me.desk.shown.sold = Some(Arc::new(got)) }
            me.desk.shown.sold.get_or_insert_default();
            cx.changed();
        });
    }
    /// A file changed, by whoever wrote it.
    pub(crate) fn wrote(&mut self, collection: &str, key: &str, cx: &mut Cx<Self>) {
        if collection == gains_of(self.poe2) && key.strip_suffix("-gains") == Some(&*cx.played().league) { self.read_gains(cx) }
    }

    // ---- Farming's old sessions ----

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
        cx.changed();
        let here = Self::when_here(cx);
        // A later one of the same session has all of an earlier one.
        let id = |a: &Value| a["id"].as_str().or(a["session"]["id"].as_str()).map(String::from);
        self.desk.unsaved.retain(|(_, a)| id(a) != id(&args));
        cx.ask_later(Lane::Files, op, args.clone(), move |said, me, cx| if let Err(e) = said && here(cx) { me.desk.unsaved.push((op, args)); me.desk.shown.farming_error = e; cx.changed() });
    }
    pub(crate) fn farming_again(&mut self, cx: &mut Cx<Self>) {
        self.desk.shown.farming_error = String::new();
        let left = std::mem::take(&mut self.desk.unsaved);
        if left.is_empty() { return self.read_farming(cx) }
        for (op, args) in left { self.told_of(op, args, cx) }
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
fn gains_of(poe2: bool) -> String { format!("net-worth{}", suffix(poe2)) }
