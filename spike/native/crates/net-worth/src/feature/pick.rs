//! Which of your tabs are read, picked from the list the site gives, and how
//! the divine moved against a dozen everyday orbs. Ported from TabPicker.vue
//! and basket-now.ts.
use super::*;
use crate::basket::{BACK, Basket, CATEGORY, LEAST};
use crate::tabs::{Choice, Pick, Set as Named, Tabs, unreadable};

pub(super) const NO_LIST: &str = "Couldn't get your tab list.";
const NAME_MOST: usize = 40;

/// The list, open to pick from.
#[derive(Clone, Debug)]
pub struct Picker {
    pub tabs: Option<Arc<Tabs>>,
    pub picked: Pick,
    pub ticked: Arc<HashSet<String>>,
    pub loading: bool,
    /// Why there is no list.
    pub failed: String,
    pub busy: bool,
    /// What you did last wasn't saved.
    pub error: bool,
}
impl Picker {
    /// How many of the ticked can be read.
    pub fn count(&self) -> usize { self.tabs.as_ref().map_or(0, |t| t.tabs.iter().filter(|t| self.ticked.contains(&t.id) && !unreadable(&t.kind)).count()) }
}
#[derive(Clone, Debug)]
pub enum PickDo {
    Open,
    Shut,
    Pick(Pick),
    Tick(String, bool),
    /// These ticks under a name.
    Save(String),
    Drop(String),
    /// A dropped set comes back where it was.
    Restore(Box<Gone>),
    /// Reads these tabs from now on, and at once.
    Read,
}
#[derive(Clone, Debug)]
pub struct Gone { league: String, set: Named, at: usize, choice: Option<Choice>, after: Option<Choice>, was: Pick, picked_after: Pick }

#[derive(Deserialize)]
struct Reply { #[serde(default)] sets: Vec<Named>, choice: Option<Choice> }
/// None: the league changed meanwhile.
fn reply(said: Result<String, String>) -> Option<Reply> { serde_json::from_str::<Option<Reply>>(&said.ok()?).ok()? }

impl NetWorth {
    /// Nothing says yet which tabs to read: the list opens by itself.
    pub(super) fn needs_pick(&self) -> bool {
        let r = &self.reader;
        if r.account.is_none() || r.running || self.picked { return false }
        match &r.error { Some(e) => e.kind == "pick-tabs", None => r.last_read_at.is_none() && r.chosen.unwrap_or(0) == 0 }
    }
    pub(super) fn pick(&mut self, what: PickDo, cx: &mut Cx<Self>) {
        match what {
            PickDo::Open => return self.ask_tabs(cx),
            PickDo::Shut => self.picker = None,
            PickDo::Pick(p) => if let Some(k) = &mut self.picker && let Some(t) = &k.tabs { k.ticked = Arc::new(t.ticks(&p, &k.ticked)); k.picked = p },
            PickDo::Tick(id, on) => if let Some(k) = &mut self.picker {
                let ticked = Arc::make_mut(&mut k.ticked);
                if on { ticked.insert(id); } else { ticked.remove(&id); }
                // By hand it's your own list: it no longer follows a template.
                k.picked = Pick::Mine;
            },
            PickDo::Save(name) => {
                let name: String = name.trim().chars().take(NAME_MOST).collect();
                let Some((k, t)) = self.list() else { return };
                if name.is_empty() || k.ticked.is_empty() { return }
                // In the list's own order.
                let ids: Vec<&String> = t.tabs.iter().map(|t| &t.id).filter(|i| k.ticked.contains(*i)).collect();
                let args = json!({ "league": t.league, "name": name, "ids": ids });
                self.ask_sets("stash-tab-set-save", args, cx, move |me, _| if let Some(k) = &mut me.picker { k.picked = Pick::Set(name) });
            }
            PickDo::Drop(name) => {
                let Some((k, t)) = self.list() else { return };
                let Some(at) = t.sets.iter().position(|s| s.name == name) else { return };
                let (league, set, choice, was) = (t.league.clone(), t.sets[at].clone(), t.choice.clone(), k.picked.clone());
                self.ask_sets("stash-tab-set-delete", json!({ "league": league, "name": name }), cx, move |me, cx| {
                    let Some(k) = &mut me.picker else { return };
                    if k.picked == Pick::Set(name.clone()) { k.picked = Pick::Mine }
                    let gone = Gone { league, set, at, choice, after: k.tabs.as_ref().and_then(|t| t.choice.clone()), was, picked_after: k.picked.clone() };
                    me.tell(&format!("{name} deleted"), Some(Do::Tabs(PickDo::Restore(Box::new(gone)))), cx);
                });
            }
            PickDo::Restore(g) => {
                let args = json!({ "league": g.league, "name": g.set.name, "ids": g.set.ids, "restoreAt": g.at });
                self.ask_sets("stash-tab-set-save", args, cx, move |me, cx| {
                    let Some(k) = &mut me.picker else { return };
                    // It was the set in use, and nothing else was picked since: it is again.
                    let untouched = k.tabs.as_ref().is_some_and(|t| t.choice == g.after);
                    if k.picked == g.picked_after { k.picked = g.was }
                    let Some(choice) = g.choice.filter(|c| untouched && c.set.as_ref() == Some(&g.set.name)) else { return };
                    let mut args = serde_json::to_value(&choice).unwrap_or_default();
                    args["league"] = g.league.into();
                    cx.ask_later(Lane::Files, "stash-tab-choice", args, move |said, me, _| if said.is_ok_and(|t| yes(&t)) && let Some(t) = me.picker.as_mut().and_then(|k| k.tabs.as_mut()) { Arc::make_mut(t).choice = Some(choice) });
                });
            }
            PickDo::Read => {
                let Some((k, t)) = self.list() else { return };
                if k.busy || k.ticked.is_empty() || self.reader.running { return }
                let mut args = serde_json::to_value(t.choice_of(&k.picked, &k.ticked)).unwrap_or_default();
                args["league"] = t.league.clone().into();
                self.busy(true);
                cx.ask_later(Lane::Files, "stash-tab-choice", args, |said, me, cx| {
                    me.busy(false);
                    if said.is_ok_and(|t| yes(&t)) { (me.picker, me.picked) = (None, true); me.read_stash(cx) } else if let Some(k) = &mut me.picker { k.error = true }
                    me.show(cx);
                });
            }
        }
        self.show(cx);
    }
    fn list(&self) -> Option<(&Picker, &Tabs)> { let k = self.picker.as_ref()?; Some((k, k.tabs.as_deref()?)) }
    fn busy(&mut self, on: bool) { if let Some(k) = &mut self.picker { k.busy = on; if on { k.error = false } } }
    fn ask_tabs(&mut self, cx: &mut Cx<Self>) {
        if self.picker.as_ref().is_some_and(|k| k.loading) || cx.played().poe2() { return }
        self.picker = Some(Picker { tabs: None, picked: Pick::Mine, ticked: Arc::default(), loading: true, failed: String::new(), busy: false, error: false });
        let key = self.whose(cx);
        cx.ask_later(Lane::Aside, "stash-tab-list", Value::Null, move |said, me, cx| {
            if me.whose(cx) != key { return }
            let Some(k) = &mut me.picker else { return };
            k.loading = false;
            let v = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or_default();
            match Tabs::deserialize(&v).ok().filter(|_| v.is_object() && v["error"].is_null()) {
                Some(t) => {
                    let (picked, ticked) = t.start();
                    (k.picked, k.ticked, k.tabs) = (picked, Arc::new(ticked), Some(Arc::new(t)));
                }
                None => k.failed = v["error"].as_str().unwrap_or(NO_LIST).into(),
            }
            me.show(cx);
        });
        self.show(cx);
    }
    /// Changes the saved sets. `then`: once they are.
    fn ask_sets(&mut self, op: &'static str, args: Value, cx: &mut Cx<Self>, then: impl FnOnce(&mut Self, &mut Cx<Self>) + Send + 'static) {
        self.busy(true);
        cx.ask_later(Lane::Files, op, args, move |said, me, cx| {
            me.busy(false);
            let Some(k) = &mut me.picker else { return };
            match (reply(said), &mut k.tabs) {
                (Some(r), Some(t)) => { let t = Arc::make_mut(t); (t.sets, t.choice) = (r.sets, r.choice); then(me, cx) }
                _ => k.error = true,
            }
            me.show(cx);
        });
    }

    // ---- the divine against everyday orbs ----

    /// Once a stash read, with someone looking.
    pub(super) fn ask_basket(&mut self, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if key.0 || !self.looked_at() { return }
        let Some(at) = self.books.first().and_then(|b| b.full.as_ref()).filter(|f| f.ledger.ready()).map(|f| f.ledger.get().points.last().map(|p| p.at)) else { return };
        let of = Some((key.1.clone(), at));
        if self.basket_of == of { return }
        if self.basket_of.as_ref().is_none_or(|b| b.0 != key.1) { self.basket = None }
        self.basket_of = of.clone();
        cx.ask_later(Lane::Aside, "market-latest", json!({ "league": *key.1, "count": 1 }), move |said, me, cx| {
            if me.basket_of != of { return }
            match said.ok().and_then(|t| serde_json::from_str::<Vec<Snap>>(&t).ok()).and_then(|l| l.into_iter().next()) { Some(end) => me.basket_from(of, end, 0, cx), None => me.basket = None }
        });
    }
    /// The other one: the nearest a day before it, or less long ago.
    fn basket_from(&mut self, of: BasketOf, end: Snap, back: usize, cx: &mut Cx<Self>) {
        let (Some((league, _)), Some(wait)) = (&of, BACK.get(back)) else { self.basket = None; return cx.changed() };
        let args = json!({ "league": **league, "ts": end.ts as i64 - wait });
        cx.ask_later(Lane::Aside, "market-at", args, move |said, me, cx| {
            if me.basket_of != of { return }
            // Not read now: what was found last stays.
            let Ok(start) = said else { return };
            let Some(start) = serde_json::from_str::<Option<Snap>>(&start).ok().flatten() else { return me.basket_from(of, end, back + 1, cx) };
            let gap = (end.ts - start.ts) as i64;
            me.basket = if gap < LEAST { None } else { Basket::of(&start.prices(), &end.prices(), gap).map(Arc::new) };
            cx.changed();
        });
    }
}
fn yes(said: &str) -> bool { !matches!(said.trim(), "" | "null" | "false") }
pub(super) type BasketOf = Option<(Arc<str>, Option<i64>)>;
/// A day's saved prices.
#[derive(Deserialize)]
struct Snap { ts: f64, #[serde(default)] items: Vec<Priced> }
#[derive(Deserialize)]
struct Priced { #[serde(default, rename = "type")] kind: String, #[serde(default)] name: String, #[serde(default)] variant: Option<String>, #[serde(default)] chaos: Option<f64> }
impl Snap { fn prices(&self) -> HashMap<String, f64> { self.items.iter().filter(|i| i.kind == CATEGORY && i.variant.as_ref().is_none_or(String::is_empty)).filter_map(|i| Some((i.name.clone(), i.chaos?))).collect() } }
