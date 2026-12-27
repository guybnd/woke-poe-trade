//! The dock: the tools on it, what All tools lists, and what moving things
//! about does to the settings. Ported from tab-bar/tools.ts and TabBar.vue.
use crate::{NET_WORTH, Settings, opens::CAMPAIGN, text, truthy};
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge { Top, Bottom, Left, Right }

pub const SIZES: [&str; 5] = ["s", "m", "l", "xl", "xxl"];
const ZOOM: [f32; 5] = [0.82, 1., 1.25, 1.55, 1.9];
const DEFAULT_SIZE: usize = 3;
/// How near an edge counts as on it.
const EDGE: f64 = 48.;
/// Below the game's buffs, in percent of the screen's height.
pub const BELOW_BUFFS: f64 = 10.5;

fn size_index(size: Option<&str>) -> usize { size.and_then(|s| SIZES.iter().position(|x| *x == s)).unwrap_or(DEFAULT_SIZE) }
pub fn step_size(size: Option<&str>, bigger: bool) -> &'static str {
    let i = size_index(size);
    SIZES[if bigger { (i + 1).min(SIZES.len() - 1) } else { i.saturating_sub(1) }]
}

/// Which way the dock should lie when dropped here. None near a corner, or
/// away from the edges: it stays as it is.
pub fn drop_edge(x: f64, y: f64, w: f64, h: f64) -> Option<Edge> {
    let near = |v: f64, size: f64| if v <= EDGE { -1 } else if v >= size - EDGE { 1 } else { 0 };
    match (near(x, w), near(y, h)) {
        (0, -1) => Some(Edge::Top), (0, 1) => Some(Edge::Bottom),
        (-1, 0) => Some(Edge::Left), (1, 0) => Some(Edge::Right),
        _ => None,
    }
}

/// A dragged pin dropped before the one at `at` among those on show. Pins not
/// on show, of tools switched off, keep their places.
pub fn move_pin(pinned: &[i64], shown: &[i64], id: i64, at: usize) -> Vec<i64> {
    let Some(from) = shown.iter().position(|x| *x == id) else { return pinned.to_vec() };
    // The place counts the dragged one, still in the row.
    let at = if at > from { at - 1 } else { at };
    if at == from { return pinned.to_vec() }
    let rest: Vec<i64> = shown.iter().copied().filter(|x| *x != id).collect();
    let mut out: Vec<i64> = pinned.iter().copied().filter(|x| *x != id).collect();
    let place = |out: &[i64], id: i64| out.iter().position(|x| *x == id);
    let pos = match rest.get(at) {
        Some(before) => place(&out, *before).unwrap_or(out.len()),
        None => rest.last().and_then(|l| place(&out, *l)).map_or(0, |i| i + 1),
    };
    out.insert(pos, id);
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub icon: String,
    pub art: Option<String>,
    pub open: bool,
    pub pinned: bool,
    pub copies: usize,
    pub anchored: bool,
    /// Settings and search: an icon with no name of its own.
    pub icon_only: bool,
    /// The key that opens it.
    pub hotkey: Option<String>,
}
impl Tab { pub fn removable(&self) -> bool { self.kind != "settings" } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Placed, Available, Off, /** Lives on the icon row. */ Dock }

#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub kind: String, pub name: String, pub icon: String, pub art: Option<String>, pub state: State, pub tab: Option<Tab> }

/// Tools by group.
pub type Groups = Vec<(String, Vec<Entry>)>;
#[derive(Clone, Debug)]
pub struct Found { pub shown: Groups, pub other: Groups, /** Something has it in the name shown. */ by_name: bool }
impl Found {
    /// As All tools lists them: in each group, those found by the name shown come first.
    pub fn listed(self) -> Groups { self.shown.into_iter().zip(self.other).map(|((g, mut items), (_, more))| { items.extend(more); (g, items) }).collect() }
    /// What Enter goes by: another name only counts when nothing has it in the name shown, a price included.
    pub fn first(self, priced: bool) -> Option<Entry> {
        let from = if self.by_name || priced { self.shown } else { self.other };
        from.into_iter().flat_map(|g| g.1).find(|e| !priced || e.tab.is_some())
    }
}

/// A window taken off the overlay, with its place on the dock and its name, for Undo.
#[derive(Clone, Debug, PartialEq)]
pub struct Gone { window: Value, pin: Option<usize>, label: String }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rail { pub fixed: Vec<Tab>, pub pins: Vec<Tab>, /** Open, but not pinned. */ pub open: Vec<Tab>, /** A new player's first tools, by kind. */ pub starters: Vec<String> }

/// "{icon=fa-cog} Title" in two.
fn parse_title(t: &str) -> (Option<&str>, &str) {
    match t.strip_prefix("{icon=").and_then(|r| r.split_once('}')) {
        Some((icon, rest)) if !icon.is_empty() => (Some(icon), rest.trim_start()),
        _ => (None, t),
    }
}
/// Not one of the toolbar's tools: its page in Settings is what opens. Campaign
/// marks itself so on first sight, and counts from before that.
fn off_bar(w: &Value) -> bool { w["wmType"] == CAMPAIGN || w["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "menu::skip")) }

impl Settings {
    pub fn menu(&self) -> &Value { self.widget("menu") }
    fn menu_mut(&mut self) -> Option<&mut Value> { self.widget_mut("menu") }
    pub fn pinned(&self) -> Vec<i64> { self.menu()["pinned"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect() }
    pub fn dock_flat(&self) -> bool { self.menu()["railFlat"] == true }
    pub fn dock_size(&self) -> &'static str { SIZES[size_index(self.menu()["railSize"].as_str())] }
    pub fn dock_zoom(&self) -> f32 { ZOOM[size_index(self.menu()["railSize"].as_str())] }

    /// Once per settings file: the old bar becomes a short dock on the left edge.
    pub fn migrate_dock(&mut self) {
        if self.menu().is_null() || truthy(&self.menu()["rail"]) { return }
        let on_it: Vec<&Value> = self.widgets().iter().filter(|w| !off_bar(w)).collect();
        let icon_only = on_it.iter().filter(|w| matches!(parse_title(text(&w["wmTitle"])), (Some(_), "")));
        let first = ["woke-market-tracker", "woke-boss-runs", "woke-map-mods", "woke-loot-filter"].iter().filter_map(|t| on_it.iter().find(|w| w["wmType"] == *t));
        let pinned: Vec<Value> = icon_only.chain(first).map(|w| w["wmId"].clone()).collect();
        let Some(menu) = self.menu_mut() else { return };
        menu["pinned"] = pinned.into();
        menu["anchor"] = json!({ "pos": "tl", "x": 0, "y": BELOW_BUFFS });
        menu["rail"] = true.into();
        if let Some(m) = menu.as_object_mut() { m.remove("dismissed"); }
    }

    /// Every tool that is placed and switched on.
    pub fn tabs(&self) -> Vec<Tab> {
        let listed: Vec<&Value> = self.widgets().iter().filter(|w| !off_bar(w) && self.widget_on(text(&w["wmType"]))).collect();
        let (pinned, labels) = (self.pinned(), &self.menu()["labels"]);
        listed.iter().map(|w| {
            let kind = text(&w["wmType"]);
            let id = w["wmId"].as_i64().unwrap_or(0);
            let (icon, title) = parse_title(text(&w["wmTitle"]));
            let title = Some(text(&labels[id.to_string()])).filter(|l| !l.is_empty()).unwrap_or(title);
            let tool = self.book().tool(kind);
            Tab {
                id, kind: kind.into(),
                name: if title.is_empty() { tool.map_or(kind, |t| &t.name).into() } else { title.into() },
                icon: icon.or(tool.map(|t| t.icon.as_str())).unwrap_or("fa-window-maximize").into(),
                art: tool.and_then(|t| t.art.clone()),
                open: w["wmWants"] == "show",
                pinned: pinned.contains(&id),
                copies: listed.iter().filter(|o| o["wmType"] == kind).count(),
                anchored: w.get("anchor").is_some(),
                icon_only: title.is_empty() && icon.is_some(),
                hotkey: tool.and_then(|t| t.keys.iter().find(|k| k.opens)).map(|k| text(&w[&k.prop])).filter(|k| !k.is_empty()).map(Into::into),
            }
        }).collect()
    }

    pub fn rail(&self) -> Rail {
        let tabs = self.tabs();
        let mut out = Rail::default();
        for t in self.pinned().iter().filter_map(|id| tabs.iter().find(|t| t.id == *id)) {
            if t.icon_only { out.fixed.push(t.clone()) } else { out.pins.push(t.clone()) }
        }
        out.open = tabs.into_iter().filter(|t| !t.pinned && t.open).collect();
        out.starters = self.menu()["starterPins"].as_array().into_iter().flatten().map(text)
            .filter(|k| self.widget_on(k) && self.widget(k).is_null()).map(Into::into).collect();
        out
    }

    /// All tools, a group a column: what's placed, what isn't yet, and what's off.
    pub fn launcher(&self) -> Groups {
        let (book, tabs) = (self.book(), self.tabs());
        let placed = |t: &Tab| Entry { kind: t.kind.clone(), name: t.name.clone(), icon: t.icon.clone(), art: t.art.clone(), state: State::Placed, tab: Some(t.clone()) };
        let mut all: Vec<Entry> = vec![];
        for tool in book.tools.iter().filter(|t| t.offered) {
            let mine = tabs.iter().filter(|t| t.kind == tool.kind);
            if mine.clone().next().is_some() { all.extend(mine.map(placed)); continue }
            let state = if !self.widget_on(&tool.kind) { State::Off }
                else if self.widgets().iter().any(|w| w["wmType"] == *tool.kind && off_bar(w)) { State::Dock }
                else { State::Available };
            all.push(Entry { kind: tool.kind.clone(), name: tool.name.clone(), icon: tool.icon.clone(), art: tool.art.clone(), state, tab: None });
        }
        all.extend(tabs.iter().filter(|t| t.kind != NET_WORTH && !book.tool(&t.kind).is_some_and(|b| b.offered)).map(placed));
        // Its code loads only with its reader on, so it's listed by hand: last while off, else in its place.
        let state = if self.reader { State::Available } else { State::Off };
        let art = book.tool(NET_WORTH).filter(|_| self.reader).and_then(|t| t.art.clone());
        let mut mine: Vec<Entry> = tabs.iter().filter(|t| t.kind == NET_WORTH).map(placed).collect();
        if mine.is_empty() { mine.push(Entry { kind: NET_WORTH.into(), name: "Net worth".into(), icon: "fa-scale-balanced".into(), art, state, tab: None }) }
        let at = all.iter().rposition(|e| self.reader && e.kind == "woke-disenchant").map_or(all.len(), |i| i + 1);
        all.splice(at..at, mine);
        // Settings and search are on the dock; here only once taken off it.
        all.retain(|e| !e.tab.as_ref().is_some_and(|t| t.icon_only && t.pinned));
        let group_of = |k: &str| book.tool(k).map_or("Overlay", |t| &t.group);
        book.groups.iter().map(|g| (g.clone(), all.iter().filter(|e| group_of(&e.kind) == g).cloned().collect())).collect()
    }

    /// What `q`, in lower case, finds in All tools: by the name shown, and by another name the app or the player
    /// gives it. A shared Settings page's name only counts when nothing else does, so "market" doesn't list Soul cores.
    pub fn find_tools(&self, q: &str) -> Found {
        let has = |name: &str| name.to_lowercase().contains(q);
        let keep = |all: &Groups, f: &dyn Fn(&Entry) -> bool| -> Groups { all.iter().map(|(g, items)| (g.clone(), items.iter().filter(|e| f(e)).cloned().collect())).collect() };
        let none = |g: &Groups| g.iter().all(|g| g.1.is_empty());
        let all = self.launcher();
        let shown = keep(&all, &|e| has(&e.name));
        let title = |e: &Entry| e.tab.as_ref().and_then(|t| self.widgets().iter().find(|w| w["wmId"] == t.id)).map_or("", |w| parse_title(text(&w["wmTitle"])).1);
        let book = self.book();
        let mut other = keep(&all, &|e| !has(&e.name) && (has(title(e)) || book.tool(&e.kind).is_some_and(|t| has(&t.name) || t.names.iter().any(|n| has(n)))));
        if none(&shown) && none(&other) { other = keep(&all, &|e| book.tool(&e.kind).and_then(|t| t.page.as_deref()).is_some_and(has)) }
        Found { by_name: !none(&shown), shown, other }
    }

    pub fn set_pinned(&mut self, ids: Vec<i64>) { if let Some(m) = self.menu_mut() { m["pinned"] = ids.into() } }
    pub fn toggle_pin(&mut self, id: i64) {
        let mut ids = self.pinned();
        if ids.contains(&id) { ids.retain(|x| *x != id) } else { ids.push(id) }
        self.set_pinned(ids);
    }
    /// One place up or down among the pins on show.
    pub fn shift_pin(&mut self, id: i64, down: bool) {
        let shown: Vec<i64> = self.rail().pins.iter().map(|t| t.id).collect();
        let Some(i) = shown.iter().position(|x| *x == id) else { return };
        let Some(other) = (if down { shown.get(i + 1) } else { i.checked_sub(1).and_then(|i| shown.get(i)) }) else { return };
        let mut ids = self.pinned();
        let (Some(a), Some(b)) = (ids.iter().position(|x| *x == id), ids.iter().position(|x| x == other)) else { return };
        ids.swap(a, b);
        self.set_pinned(ids);
    }
    pub fn set_label(&mut self, id: i64, label: &str) {
        let Some(m) = self.menu_mut() else { return };
        if !m["labels"].is_object() { m["labels"] = json!({}) }
        let labels = m["labels"].as_object_mut().unwrap();
        labels.remove(&id.to_string());
        if !label.is_empty() { labels.insert(id.to_string(), label.into()); }
    }
    pub fn set_dock_size(&mut self, size: &str) { if let Some(m) = self.menu_mut() { m["railSize"] = size.into() } }
    pub fn set_dock_flat(&mut self, flat: bool) { if let Some(m) = self.menu_mut() { m["railFlat"] = flat.into() } }
    /// Its top left corner, in percent of the screen.
    pub fn set_dock_place(&mut self, x: f64, y: f64) { if let Some(m) = self.menu_mut() { m["anchor"] = json!({ "pos": "tl", "x": x, "y": y }) } }
    pub fn reset_dock(&mut self) {
        let Some(m) = self.menu_mut().and_then(Value::as_object_mut) else { return };
        m.remove("railFlat");
        m.remove("railSize");
        m.insert("anchor".into(), json!({ "pos": "tl", "x": 0, "y": BELOW_BUFFS }));
    }

    /// Puts a tool on the overlay, and on the dock where it was a new player's first icon.
    pub fn place(&mut self, kind: &str) -> i64 {
        if let Some(id) = self.widget(kind)["wmId"].as_i64() { return id }
        let id = self.widgets().iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
        if let Some(list) = self.value["widgets"].as_array_mut() {
            // Its own window fills in the rest on first sight.
            list.push(json!({ "wmId": id, "wmType": kind, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] }));
        }
        // Numbers get reused: nothing of an old window's stays.
        let mut pins = self.pinned();
        pins.retain(|x| *x != id);
        self.set_label(id, "");
        if let Some(m) = self.menu_mut() && let Some(s) = m["starterPins"].as_array_mut() && s.iter().any(|x| x == kind) {
            s.retain(|x| x != kind);
            pins.push(id);
        }
        self.set_pinned(pins);
        id
    }
    pub fn set_open(&mut self, id: i64, open: bool) { if let Some(w) = self.widget_by_id(id) { w["wmWants"] = if open { "show" } else { "hide" }.into() } }
    /// As the app starts: which windows are open outlives a restart, as in today's app (`window-manager.ts`).
    /// `comes`: that one can come back by itself. What has the overlay to itself never does, and the bar is always there.
    pub fn start_open(&mut self, comes: impl Fn(&Value) -> bool) {
        let bar = self.menu()["wmId"].clone();
        for w in self.value["widgets"].as_array_mut().into_iter().flatten() {
            if w["wmId"] == bar { w["wmWants"] = "show".into() }
            // The bar counts as a window in there. Saved as shut, today's app would show none.
            else if w["wmWants"] == "show" && (w["wmZorder"] == "exclusive" || !comes(w)) { w["wmWants"] = "hide".into() }
        }
    }
    /// The windows of `ids`, the lowest first, lie so again after a restart. They share out the numbers they have, so
    /// none grows past what today's app allows (`zorder.ts`).
    pub fn lie_so(&mut self, ids: &[i64]) {
        let of = |s: &mut Settings, id: &i64| s.widget_by_id(*id).filter(|w| !w["wmZorder"].is_string()).map(|w| w["wmZorder"].as_i64().unwrap_or(0));
        let mut all: Vec<(i64, i64)> = ids.iter().filter_map(|id| Some((*id, of(self, id)?))).collect();
        if all.is_sorted_by(|a, b| a.1 < b.1) { return }
        let mut free: Vec<i64> = all.iter().map(|a| a.1).collect();
        free.sort_unstable();
        for n in 1..free.len() { free[n] = free[n].max(free[n - 1] + 1) }
        for (a, z) in all.iter_mut().zip(free) { a.1 = z }
        for (id, z) in all { if let Some(w) = self.widget_by_id(id) { w["wmZorder"] = z.into() } }
    }
    pub fn remove(&mut self, ids: &[i64]) -> Vec<Gone> {
        let pins = self.pinned();
        let gone = self.widgets().iter().filter_map(|w| {
            let id = w["wmId"].as_i64().filter(|id| ids.contains(id))?;
            Some(Gone { window: w.clone(), pin: pins.iter().position(|x| *x == id), label: text(&self.menu()["labels"][id.to_string()]).into() })
        }).collect();
        if let Some(l) = self.value["widgets"].as_array_mut() { l.retain(|w| !w["wmId"].as_i64().is_some_and(|id| ids.contains(&id))) }
        self.set_pinned(pins.into_iter().filter(|x| !ids.contains(x)).collect());
        for id in ids { self.set_label(*id, "") }
        gone
    }
    /// Undo: puts back only these, and keeps whatever changed on the dock since.
    pub fn put_back(&mut self, mut gone: Vec<Gone>) {
        gone.sort_by_key(|g| g.pin);
        for mut g in gone {
            let taken = |id: i64, s: &Settings| s.widgets().iter().any(|w| w["wmId"] == id);
            let mut id = g.window["wmId"].as_i64().unwrap_or(0);
            // Its number went to a new window meanwhile.
            if taken(id, self) { id = self.widgets().iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1; g.window["wmId"] = id.into() }
            if let Some(l) = self.value["widgets"].as_array_mut() { l.push(g.window) }
            if let Some(at) = g.pin { let mut pins = self.pinned(); pins.insert(at.min(pins.len()), id); self.set_pinned(pins) }
            if !g.label.is_empty() { self.set_label(id, &g.label) }
        }
    }
    /// Back to where a window first opens.
    pub fn reset_window(&mut self, id: i64) { if let Some(w) = self.widget_by_id(id) && w.get("anchor").is_some() { w["anchor"] = json!({ "pos": "tl", "x": 10, "y": 12 }) } }
}

#[cfg(test)]
mod tests {
    use crate::{Game, Settings};
    use serde_json::{Value, json};

    fn wants(s: &Settings) -> Vec<&str> { s.widgets().iter().map(|w| w["wmWants"].as_str().unwrap()).collect() }

    #[test]
    fn what_was_left_open_is_open_again_but_not_what_was_alone() {
        let w = |id: i64, kind: &str, wants: &str, z: Value| json!({ "wmId": id, "wmType": kind, "wmWants": wants, "wmZorder": z });
        let mut s = Settings::new(Game::Poe1, json!({ "widgets": [
            w(1, "menu", "hide", json!(1)), w(2, "woke-regex-library", "show", json!(5)), w(3, "woke-market-tracker", "hide", json!(6)),
            w(4, "settings", "show", json!("exclusive")), w(5, "price-check", "show", json!(9)), w(6, "woke-craft", "show", Value::Null)
        ] }));
        s.start_open(|w| w["wmType"] != "price-check");
        assert_eq!(wants(&s), ["show", "show", "hide", "hide", "hide", "show"]);
    }
    #[test]
    fn they_lie_as_they_were_and_the_numbers_dont_grow() {
        let w = |id: i64, z: Value| json!({ "wmId": id, "wmZorder": z });
        let z = |s: &Settings| s.widgets().iter().map(|w| w["wmZorder"].clone()).collect::<Vec<_>>();
        let mut s = Settings::new(Game::Poe2, json!({ "widgets": [w(1, json!(799)), w(2, json!(4)), w(3, Value::Null), w(4, json!("exclusive")), w(5, json!(7))] }));
        s.lie_so(&[1, 4, 3, 2]);
        assert_eq!(z(&s), [json!(0), json!(799), json!(4), json!("exclusive"), json!(7)]);
        s.lie_so(&[1, 3, 2]);
        assert_eq!(z(&s), [json!(0), json!(799), json!(4), json!("exclusive"), json!(7)]);
    }
}
