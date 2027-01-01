//! The Settings window: the pages on the left with their search, the page picked on the
//! right. Every change is made at once, and Undo takes back this visit's, newest first.
mod find;
mod keys_page;
mod report;
mod rows;
pub mod setup;

use crate::data::{Art, Data, PageInfo};
use crate::feature::{Do as Ask, GAMES, KIND, Options};
use crate::{keys, modules, pages};
use find::Hit;
use rows::Piece;
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Stateful, Window, div, point, prelude::*, px};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::Handle;
use woke_settings::merge::merge;
use woke_options::{Around, Do, Doc, Docs, Page, Place, See};
use woke_ui::parts::bits::{Spot, icon_button, info, keys as caps, words};
use woke_ui::parts::carved;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::{ByKey, typing};
use woke_ui::parts::states::{chip_button, empty_with};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, spot, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, picture_or, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

const GROUPS: [(&str, &str); 3] = [("general", "General"), ("modules", "Modules"), ("app", "App")];
/// Steps of a slider, or letters typed, this close to each other are one change.
const ONE_CHANGE: Duration = Duration::from_millis(1500);
const SAVED: Duration = Duration::from_millis(1600);
const FLASH: Duration = Duration::from_millis(1800);

/// One change, to take back.
struct Step { doc: Doc, label: SharedString, /** The row, for what flows. */ key: Option<SharedString>, before: Arc<Value>, after: Arc<Value>, at: Instant }
/// A row, or the heading of a part, to scroll to and light up.
struct Target { label: String, /** A heading, not a row. */ heading: bool, spot: Spot, until: Instant, there: bool, /** Drawn already in this draw: only the first is it. */ met: bool, /** Only a row with these very words. */ exact: bool, /** What a key was just set to, until it's saved. */ key: Option<Option<String>> }
/// What is brought into sight: the row looked for, the page in the list, or the one lit among those found.
#[derive(Clone, Copy, PartialEq)]
enum Of { Row, Page, Hit }
/// Waits for a path from a window of Windows.
struct Picking { number: u32, cell: Cell, at: Place, label: SharedString }

/// Whose rows are drawn.
#[derive(Clone)]
pub(crate) struct Cell { /** No other on the page has it. */ key: SharedString, tool: Option<i64> }
/// What stands on a page, under one heading.
struct Block { cell: Cell, title: SharedString, what: What }
enum What {
    /** The switches of its tools. */ Switches(Rc<Page>, Vec<Use>),
    Rows(Rc<Page>),
    /** A tool with nothing to set. */ Plain,
    /** Never placed: its `wmType`. */ Missing(String),
    /** Hotkeys of the page's tools. */ Keys,
    /** All of them. */ AllKeys,
}
impl What {
    /// What its rows are about, for the "?" by their name: a first part with no name of its own can't show one.
    fn about(&self) -> &SharedString {
        static NONE: SharedString = SharedString::new_static("");
        match self { What::Switches(p, _) | What::Rows(p) => p.parts.first().filter(|f| f.title.is_empty() && f.dress != woke_options::Dress::Close).map_or(&NONE, |f| &f.hint), _ => &NONE }
    }
}
/// A setting of another page that its tools go by.
struct Use { label: &'static str, value: Option<String>, page: &'static str, warn: bool }

pub struct SettingsWindow {
    at: At,
    feature: Handle<Options>,
    focus: FocusHandle,
    page: String,
    typed: Entity<Field>,
    lit: usize,
    /// The one lit among those found may be out of sight.
    lit_seek: Option<Spot>,
    scroll: ScrollHandle,
    list: ScrollHandle,
    /// Its row in the list isn't seen yet.
    seek: Option<Spot>,
    undo: Vec<Step>,
    saved: Option<(SharedString, Instant)>,
    target: Option<Target>,
    /// Pages as they are described: made once.
    made: HashMap<String, Option<Rc<Page>>>,
    /// Headings and entries of lists that were unfolded.
    open: HashSet<SharedString>,
    /// Asked "are you sure" there.
    sure: Option<SharedString>,
    picking: Option<Picking>,
    /// Paths whose place was looked up.
    paths: HashSet<String>,
    /// Of parts in tabs: the one picked, its list, and whether what is looked for is in it.
    tab: Option<SharedString>,
    tab_list: ScrollHandle,
    in_tab: bool,
    /// Number boxes stand in a column, their figures at its end.
    sums: bool,
    key_field: Entity<Field>,
    clashes: bool,
    /// Clicks on the Economy heading: five in a row show the experimental settings.
    knocks: Vec<Instant>,
    shown: bool,
    /// Just opened: the keyboard goes to the search.
    fresh: bool,
    /// A tool was added to the page: it may have things to ask.
    added: bool,
    told: u32,
    poe2: bool,
    /// Its rows stand in the setup window, for the game picked there.
    in_setup: bool,
    /// Rows stand in columns: names as wide as they need, the control at the end.
    slim: bool,
    /// Rows stand in a card that shares the width with another; and some have a sign, so that all names start behind one.
    narrow: bool,
    signs: bool,
    /// Keys by their whole names, in a card with those of many tools.
    whole_names: bool,
    /// "Report an issue", with what was typed in it; and whether its pop-up is up.
    report: Option<report::Report>,
    reporting: bool,
}
impl EventEmitter<Say> for SettingsWindow {}
impl Focusable for SettingsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// The signs of pages without a picture (Font Awesome's names).
fn sign(name: &str) -> char {
    match name.trim_start_matches("fas fa-") {
        "flag" => '\u{f024}', "keyboard" => '\u{f11c}', "search" => '\u{f002}', "paint-brush" => '\u{f1fc}', "eye" => '\u{f06e}', "diagram-project" => '\u{f542}', "th-large" => '\u{f009}',
        "comment-dots" => '\u{f4ad}', "download" => '\u{f019}', "tachometer-alt" => '\u{f3fd}', "bug" => '\u{f188}', "heart" => '\u{f004}', _ => '\u{f05a}',
    }
}
fn art(a: &Art, size: f32, dark: bool) -> AnyElement {
    let c = a.fa.as_deref().map_or('\u{f05a}', sign);
    let plain = move || icon(c, MD.min(px(size * 0.7))).into_any_element();
    let inside = match &a.art { Some(src) => picture_or(src, size, plain), None => plain() };
    div().flex().flex_none().items_center().justify_center().size(px(size)).text_color(DIM).when(dark, |d| d.opacity(0.35)).child(inside).into_any_element()
}
fn small(id: impl Into<gpui::ElementId>, words: impl Into<SharedString>) -> Stateful<Div> {
    let words = words.into();
    button(id).reach().children(word(|| words.clone())).child(words)
}

impl SettingsWindow {
    pub fn new(at: At, feature: Handle<Options>, w: &mut Window, cx: &mut Context<Self>) -> SettingsWindow {
        // What went wrong before it was there is said already.
        let told = feature.state().and_then(|s| s.note.as_ref().map(|n| n.0)).unwrap_or(0);
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        let typed = cx.new(|cx| Field::new("Search settings", w, cx));
        cx.subscribe_in(&typed, w, |this, _, e, w, cx| match e {
            FieldEvent::Changed => { this.lit = 0; this.scroll.set_offset(point(px(0.), px(0.))); cx.notify() }
            FieldEvent::Submit => { let hits = this.hits(cx); if let Some(h) = hits.get(this.lit) { this.go_to(h, w, cx) } }
            _ => {}
        }).detach();
        let key_field = cx.new(|cx| Field::new("Find an action or key", w, cx));
        cx.subscribe(&key_field, |_, _, e, cx| if matches!(e, FieldEvent::Changed) { cx.notify() }).detach();
        let poe2 = at.poe2;
        SettingsWindow {
            at, feature, focus: cx.focus_handle(), page: "game".into(), typed, lit: 0, lit_seek: None, scroll: ScrollHandle::new(), list: ScrollHandle::new(), seek: None, undo: vec![], saved: None, target: None, made: HashMap::new(),
            open: HashSet::new(), sure: None, picking: None, paths: HashSet::new(), tab: None, tab_list: ScrollHandle::new(), in_tab: false, key_field, clashes: false, knocks: vec![], shown: false, fresh: false, added: false, told, poe2, in_setup: false, slim: false, narrow: false, signs: false, whole_names: false, sums: false, report: None, reporting: false,
        }
    }
    /// Everything as it is now. Read on every draw: the window holds no copy.
    fn docs(&self) -> Docs {
        let mut docs = self.feature.state().map(|s| s.docs.clone()).unwrap_or_default();
        if self.in_setup {
            let mut facts = (*docs.facts).clone();
            let of = facts["leaguesOf"][GAMES[usize::from(self.poe2)]].clone();
            (facts["leagues"], facts["leaguesLoading"]) = (of["ids"].clone(), of["loading"].clone());
            docs.facts = Arc::new(facts);
        }
        docs
    }
    fn hear(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.feature.state() else { return };
        if s.poe2 != self.poe2 && !self.in_setup { self.poe2 = s.poe2; self.made.clear(); self.undo.clear(); self.ask_page() }
        if let Some((n, path)) = &s.picked && self.picking.as_ref().is_some_and(|p| p.number == *n) {
            let p = self.picking.take().expect("just seen");
            if let Some(path) = path { self.put(&p.cell, &p.at, path.clone().into(), p.label, false, cx) }
        }
        // A page that went (the stash reader was turned off).
        if !self.pages(&s.docs).any(|p| p.id == self.page) { self.page = "game".into(); self.added = true }
        if std::mem::take(&mut self.added) && (self.shown || self.in_setup) { self.ask_page() }
        self.hear_report(&s.docs.facts, cx);
        if let Some((n, what)) = s.note.clone().filter(|n| n.0 != self.told) { self.told = n; if self.shown || self.in_setup { cx.emit(Say::Note(what.into(), None)) } }
    }

    // ---- changes ----

    /// One edit, with what Undo calls it.
    fn change(&mut self, doc: Doc, tool: Option<i64>, label: SharedString, flows: Option<SharedString>, f: &dyn Fn(&mut Value, &Around), cx: &mut Context<Self>) -> bool {
        let docs = self.docs();
        let around = Around { poe2: self.poe2, facts: &docs.facts };
        let before = match doc { Doc::Tool | Doc::All => &docs.settings, Doc::Looks => &docs.looks, Doc::App => &docs.app, Doc::Facts => return false }.clone();
        let mut after = (*before).clone();
        woke_options::change(doc, tool, &mut after, |v| f(v, &around));
        if after == *before { return false }
        let after = Arc::new(after);
        self.send(doc, before.clone(), after.clone());
        let at = Instant::now();
        match self.undo.last_mut().filter(|s| flows.is_some() && s.key == flows && s.doc == doc && s.label == label && at - s.at < ONE_CHANGE) {
            // What others changed between the two isn't this one's to take back.
            Some(last) => (last.before, last.after, last.at) = (Arc::new(merge(&last.after, &last.before, &before)), after, at),
            None => self.undo.push(Step { doc, label, key: flows, before, after, at }),
        }
        if self.undo.len() > 50 { self.undo.remove(0); }
        cx.notify();
        true
    }
    fn send(&self, doc: Doc, before: Arc<Value>, after: Arc<Value>) {
        self.feature.act(match doc { Doc::Looks => Ask::Looks { before, after }, Doc::App => Ask::App { before, after }, _ => Ask::Settings { before, after } })
    }
    /// Writes one setting.
    fn put(&mut self, cell: &Cell, at: &Place, v: Value, label: SharedString, flows: bool, cx: &mut Context<Self>) {
        if self.change(at.doc, cell.tool, label, flows.then(|| cell.key.clone()), &|root, a| at.write(root, v.clone(), a), cx) { self.ticked(cell.key.clone(), cx) }
    }
    /// The tick of "saved" beside a row, for a moment.
    fn ticked(&mut self, key: SharedString, cx: &mut Context<Self>) {
        self.saved = Some((key, Instant::now()));
        cx.spawn(async move |this, cx| { cx.background_executor().timer(SAVED).await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
    }
    /// Only what that change did goes back: anything changed since stays.
    fn take_back(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(s) = self.undo.pop() else { return false };
        self.send(s.doc, s.after, s.before);
        cx.notify();
        true
    }
    fn act(&mut self, what: &Do, label: SharedString, cell: &Cell, w: &mut Window, cx: &mut Context<Self>) {
        match what {
            Do::Change(doc, f) => { let f = f.clone(); if self.change(*doc, cell.tool, label, None, &move |v, a| f(v, a), cx) { self.ticked(cell.key.clone(), cx) } }
            Do::Page(id) => self.turn_to(id, cx),
            Do::Tool(kind) => self.feature.act(Ask::Open(kind.to_string(), Value::Null)),
            Do::At(kind, tab, spot) => self.feature.act(Ask::Open(kind.to_string(), json!({ "tab": tab, "spot": spot }))),
            Do::Link(url) => self.feature.act(Ask::Link(url.to_string())),
            Do::Ask("report", _) => self.open_report(w, cx),
            Do::Ask(op, args) => self.feature.act(Ask::Ask(op, args.clone())),
            Do::Run(f) => { let f = f.clone(); w.defer(cx, move |w, cx| f(w, cx)) }
        }
    }

    // ---- pages ----

    fn info(&self, id: &str) -> Option<&'static PageInfo> { Data::of(self.poe2).page(id) }
    /// Those there now: one is only for who reads the stash.
    fn pages(&self, docs: &Docs) -> impl Iterator<Item = &'static PageInfo> + use<> {
        let reads = docs.app["stashReader"] == true;
        Data::of(self.poe2).pages.iter().filter(move |p| reads || !p.opt)
    }
    fn page_of(&mut self, id: &str, of_tool: bool) -> Option<Rc<Page>> {
        let poe2 = self.poe2;
        self.made.entry(format!("{id}/{of_tool}")).or_insert_with(|| if of_tool { pages::of_tool(id, poe2) } else { pages::of_page(id, poe2) }.map(Rc::new)).clone()
    }
    /// What the open page asks of the app, for as long as it's open.
    fn ask_page(&mut self) {
        let id = self.page.clone();
        let docs = self.docs();
        let mut asks = vec![];
        for b in self.blocks(&id, &docs) {
            let (What::Switches(p, _) | What::Rows(p)) = &b.what else { continue };
            asks.extend(p.asks.iter().cloned());
            // An old form made new, or this game's own list: no change of the player's.
            let Some(opens) = p.opens.clone().filter(|_| b.cell.tool.is_some()) else { continue };
            let mut after = (*docs.settings).clone();
            opens(&mut after, b.cell.tool.expect("just asked"), self.poe2);
            if after != *docs.settings { self.feature.act(Ask::Settings { before: docs.settings.clone(), after: Arc::new(after) }) }
        }
        if asks.is_empty() { asks.push(("", Value::Null)) }
        self.feature.act(Ask::Page(asks));
    }
    fn turn_to(&mut self, id: &str, cx: &mut Context<Self>) {
        self.typed.update(cx, |f, cx| f.set("", cx));
        self.target = None;
        self.sure = None;
        if let Some(p) = self.info(id) && self.page != p.id { self.page = p.id.clone(); self.paths.clear(); self.tab = None; self.ask_page(); self.seek = Some(Spot::default()) }
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }
    /// The row with these words: its heading unfolded, scrolled to and lit for a moment.
    fn show(&mut self, label: &str, cx: &mut Context<Self>) {
        let (id, needle, docs) = (self.page.clone(), label.to_lowercase(), self.docs());
        let (mut needle, mut heading) = (needle, false);
        // Words that no row has: a row's other words, its explanation, or its heading.
        let has = |t: &str| t.to_lowercase().contains(&needle);
        let (mut best, mut opens) = (None, vec![]);
        let (mut exact, mut met) = (false, false);
        for b in self.blocks(&id, &docs) {
            let (What::Switches(p, _) | What::Rows(p)) = &b.what else { continue };
            let see = See { docs: &docs, tool: b.cell.tool, poe2: self.poe2 };
            for (i, part) in p.parts.iter().enumerate().filter(|(_, p)| p.when.as_ref().is_none_or(|f| f(&see))) {
                let fold = || part.folded.then(|| rows::fold_key(&b.cell, i));
                let tab = part.tab.as_ref().map(|t| t.name.clone());
                // Among tabs that all have the words, the open one stays.
                let kept = tab.is_some() && rows::open_tab(p, &self.tab, &see) == Some(i);
                if has(&part.title) && part.rows.iter().any(|r| r.here(&see)) && best.as_ref().is_none_or(|b: &(u8, _, _, _)| b.0 > 2 || b.0 == 2 && kept) { best = Some((2, part.title.to_lowercase(), fold(), tab.clone())) }
                for r in part.rows.iter().filter(|r| r.here(&see) && (tab.is_none() || !r.label.is_empty())) {
                    let name = if r.label.is_empty() { &r.id } else { &r.label };
                    // Its very name goes before a longer one with it, which can be in another tab.
                    let how = if name.to_lowercase() == needle { exact = true; 0 } else if has(name) { 0 } else if has(r.words) { 1 } else if has(&r.hint) || r.shown.as_ref().or(r.tells.as_ref()).is_some_and(|f| has(&f(&see))) { 3 } else { continue };
                    let exact = std::mem::take(&mut exact) && !std::mem::replace(&mut met, true);
                    if how == 0 && part.folded { opens.push(rows::fold_key(&b.cell, i)) }
                    if best.as_ref().is_none_or(|b: &(u8, _, _, _)| how < b.0) || exact { best = Some((how, name.to_lowercase(), fold(), tab.clone())) }
                }
            }
        }
        self.open.extend(opens);
        if let Some((_, _, _, Some(tab))) = &best { self.tab = Some(tab.clone()) }
        self.in_tab = false;
        if let Some((how @ 1.., name, fold, _)) = best { (needle, heading) = (name, how == 2); self.open.extend(fold) }
        self.target = Some(Target { label: needle, heading, spot: Spot::default(), until: Instant::now() + FLASH, there: false, met: false, exact: false, key: None });
        cx.spawn(async move |this, cx| { cx.background_executor().timer(FLASH).await; let _ = this.update(cx, |this, cx| { if this.target.as_ref().is_some_and(|t| t.until <= Instant::now()) { this.target = None } cx.notify() }); }).detach();
        cx.notify();
    }
    /// Whether these words are the row looked for; its place is taken then.
    fn is_target(&mut self, label: &str) -> Option<Spot> { self.met(label, false) }
    fn met(&mut self, label: &str, heading: bool) -> Option<Spot> {
        let t = self.target.as_mut().filter(|t| !t.met && t.heading == heading && if t.exact { label.to_lowercase() == t.label } else { label.to_lowercase().contains(&t.label) })?;
        t.met = true;
        Some(t.spot.clone())
    }
    /// The modules a page switches from the list: none of the price check's own, and none that asks first.
    fn switched(&self, p: &PageInfo) -> Vec<&'static crate::data::Module> {
        if p.group != "modules" { return vec![] }
        Data::of(self.poe2).modules.iter().filter(|m| p.modules.contains(&m.id) && !m.id.starts_with("apt-") && !m.opt).collect()
    }
    fn is_off(&self, p: &PageInfo, docs: &Docs) -> bool { let of = self.switched(p); !of.is_empty() && of.iter().all(|m| !modules::on(&docs.settings, self.poe2, &m.id)) }

    /// What a page consists of, in order: its tools' switches, each tool's settings, its own rows, and the keys.
    fn blocks(&mut self, id: &str, docs: &Docs) -> Vec<Block> {
        let Some(p) = self.info(id) else { return vec![] };
        let (d, poe2) = (Data::of(self.poe2), self.poe2);
        let mut out = vec![];
        let mine: Vec<_> = d.modules.iter().filter(|m| p.modules.contains(&m.id)).collect();
        if !mine.is_empty() {
            let rows = self.made.entry(format!("{id}/switches")).or_insert_with(|| Some(Rc::new(Page::new("").part("", mine.iter().filter(|m| !m.opt).map(|m| pages::module(m, poe2)).collect())))).clone();
            let needs = |n: &str| mine.iter().any(|m| m.needs.iter().any(|x| x == n));
            let of = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
            let s = &docs.settings;
            let mut uses = vec![];
            if needs("poll") || needs("prices") { uses.push(Use { label: "League", value: of(if poe2 { &s["woke"]["poe2"]["leagueId"] } else { &s["leagueId"] }), page: "game", warn: false }) }
            if needs("account") { let a = of(&s["accountName"]).or_else(|| Some(pages::signed_name(&docs.facts).to_string()).filter(|n| !n.is_empty())); uses.push(Use { label: "Account name", warn: a.is_none(), value: a.or(Some("not set".into())), page: "game" }) }
            if needs("log") { uses.push(Use { label: "Game log", value: Some(if of(if poe2 { &s["woke"]["poe2"]["clientLog"] } else { &s["clientLog"] }).is_some() { "set" } else { "automatic" }.into()), page: "game", warn: false }) }
            if needs("ocr") { uses.push(Use { label: "Screen reading", value: None, page: "screen", warn: false }) }
            if needs("hotkeys") { uses.push(Use { label: "Hotkeys", value: None, page: "hotkeys", warn: false }) }
            out.push(Block { cell: Cell { key: "on".into(), tool: None }, title: "".into(), what: What::Switches(rows.expect("just made"), uses) });
        }
        let kinds: Vec<&String> = p.kinds.iter().filter(|k| !modules::other_games(k, poe2)).collect();
        for kind in &kinds {
            let name = d.modules.iter().find(|m| m.kinds.contains(kind)).map_or("Settings", |m| m.name.as_str());
            let page = self.page_of(kind, true);
            let there: Vec<&Value> = docs.settings["widgets"].as_array().into_iter().flatten().filter(|w| w["wmType"] == **kind).collect();
            if there.is_empty() { out.push(Block { cell: Cell { key: SharedString::from(kind.to_string()), tool: None }, title: name.into(), what: What::Missing(kind.to_string()) }) }
            for w in &there {
                let Some(n) = w["wmId"].as_i64() else { continue };
                let title = match (there.len(), kinds.len()) { (1, 1) => String::new(), (1, _) => name.into(), _ => format!("{name}: {}", w["wmTitle"].as_str().filter(|t| !t.is_empty()).map_or(format!("#{n}"), Into::into)) };
                out.push(Block { cell: Cell { key: format!("t{n}").into(), tool: Some(n) }, title: title.into(), what: page.clone().map_or(What::Plain, What::Rows) });
            }
        }
        if id == "hotkeys" { out.push(Block { cell: Cell { key: "keys".into(), tool: None }, title: "".into(), what: What::AllKeys }) }
        if let Some(own) = self.page_of(id, false) { out.push(Block { cell: Cell { key: "own".into(), tool: None }, title: "".into(), what: What::Rows(own) }) }
        if id == "screen" { out.push(Block { cell: Cell { key: "scan-keys".into(), tool: None }, title: "".into(), what: What::Rows(Rc::new(self.scan_keys(docs))) }) }
        // Those of a list's entries stand in the entry.
        if !["hotkeys", "chat", "regex-library", "trade-searches"].contains(&id) { out.push(Block { cell: Cell { key: "keys".into(), tool: None }, title: "Hotkeys".into(), what: What::Keys }) }
        out
    }
    fn hits(&mut self, cx: &App) -> Vec<Hit> { let typed = self.typed.read(cx).text().trim().to_lowercase(); if typed.is_empty() { vec![] } else { let docs = self.docs(); self.search(&typed, &docs) } }
    fn go_to(&mut self, h: &Hit, _: &mut Window, cx: &mut Context<Self>) {
        self.turn_to(&h.page.id, cx);
        if h.row { if h.key.is_some() || h.page.id == "hotkeys" { self.key_field.update(cx, |f, cx| f.set("", cx)); self.clashes = false } self.show(&h.label, cx) }
    }

    // ---- drawing ----

    fn sidebar(&mut self, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: None, poe2: self.poe2 };
        let all = keys::all_keys(&see, docs.app["stashReader"] == true);
        let problems = keys::Taken::new(&all, &see).count(&all, &see);
        let mut rows: Vec<AnyElement> = vec![];
        let set = woke_ui::look::worn();
        for (group, label) in GROUPS {
            rows.push(carved::group(label, set).min_h(woke_ui::look::tall(30.)).mx(px(8.)).mt(px(12.)).mb(px(4.)).pl(px(34.)).text_size(LG).into_any_element());
            let mut last: Option<&str> = None;
            for p in self.pages(docs).filter(|p| p.group == group) {
                let sub = p.sub.as_deref();
                if sub != last && let Some(s) = sub { rows.push(div().flex_none().pt(px(12.)).pb(px(2.)).px(px(16.)).label(SM).text_color(c(0x6f5a43)).child(s).into_any_element()) }
                last = sub;
                rows.push(self.nav_row(p, docs, problems, cx).into_any_element());
            }
        }
        let quit = self.feature.clone();
        rows.push(div().placed("quit").flex_none().mt(px(16.)).mb(px(12.)).mx(px(16.)).body(SM).text_color(FAINT).cursor_pointer().reach().hover(|s| s.text_color(DOWN)).children(word(|| "Quit the app")).child("Quit the app").on_click(move |_, _, _| quit.act(Ask::Ask("app-quit", Value::Null))).into_any_element());
        let (field, focused) = (self.typed.clone(), self.typed.read(cx).is_focused(w));
        let typed = !self.typed.read(cx).text().is_empty();
        let find = well(focused).flex().flex_none().items_center().gap(px(8.)).m(px(8.)).mb(px(4.)).h(woke_ui::look::tall(32.)).px(px(8.)).when(focused || typed, |d| d.border_color(c(0xa8834c)))
            .child(icon('\u{f002}', MD).text_color(FAINT)).child(div().flex_1().min_w_0().child(self.typed.clone()))
            .map(|d| if typed { d.child(icon_button("clear", '\u{f00d}', "Clear").on_click(move |_, _, cx| field.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }))) } else { d.child(caps("Ctrl + F").opacity(0.75)) });
        div().flex().flex_none().flex_col().w(woke_ui::look::wide(244.)).min_h_0().child(find)
            .child(div().relative().flex().flex_col().flex_1().min_h_0().children(spot(|| "list"))
                .child(div().id("nav").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.list).children(rows)))
    }
    fn nav_row(&self, p: &'static PageInfo, docs: &Docs, problems: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let (lit, off, of) = (self.page == p.id, self.is_off(p, docs), self.switched(p));
        div().placed(SharedString::from(format!("page-{}", p.id))).relative().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::tall(30.)).pl(px(26.)).pr(px(8.)).body(LG).cursor_pointer().reach()
            .text_color(if lit { c(0xfff3d6) } else if off { c(0x5e4c39) } else { rows::NAME }).when(!lit, |d| d.hover(|s| s.text_color(c(0xe7d3a8))))
            .when(lit, |d| d.child(carved::marker(woke_ui::look::worn(), 6.)).children(self.seek.as_ref().map(Spot::mark)))
            .child(art(&p.icon, 22., off)).child(div().relative().flex_1().min_w_0().truncate().children(word(|| p.name.as_str())).child(p.name.as_str()))
            .when(p.id == "hotkeys" && problems > 0, |d| d.child(div().id("problems").flex_none().px(px(6.)).rounded_full().bg(DOWN).num(XS).text_color(c(0xffffff)).child(problems.to_string()).tooltip(tip(format!("{problems} hotkey problem{}", if problems > 1 { "s" } else { "" })))))
            .when(!of.is_empty(), |d| d.child(div().placed(SharedString::from(format!("switch-{}", p.id))).flex_none().w(woke_ui::look::wide(32.)).text_center().label(XS).line_height(woke_ui::look::tall(17.)).border_1().rounded(px(2.)).reach()
                .map(|d| if off { d.bg(CHIP_GROUND).border_color(CHIP_LINE).text_color(c(0x6f5a43)) } else { d.bg(CHIP_ON).border_color(FRAME_HI).text_color(GOLD_HI) }).hover(|s| s.border_color(FRAME_LIT))
                .child(if off { "Off" } else { "On" }).tooltip(tip(format!("{} {}", if off { "Turn on" } else { "Turn off" }, p.name)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    let ids: Vec<&str> = of.iter().map(|m| m.id.as_str()).collect();
                    this.change(Doc::All, None, format!("{} {}", p.name, if off { "on" } else { "off" }).into(), None, &|v, _| for id in &ids { modules::set(v, id, off) }, cx);
                }))))
            .on_click(cx.listener(|this, _, _, cx| this.turn_to(&p.id, cx)))
    }
    fn heading(&self, p: &PageInfo, about: &str) -> Div {
        let set = woke_ui::look::worn();
        div().flex().flex_col().flex_none().gap(px(12.)).child(div().flex().items_center().gap(px(12.))
            .child(div().relative().flex().flex_none().items_center().justify_center().size(px(40.)).child(carved::slot_art(true, set).opacity(1.)).child(div().relative().child(art(&p.icon, 28., false))))
            .child(div().flex_1().min_w_0().child(div().label(px(20.7)).line_height(px(25.)).text_color(rows::TITLE).flex().items_center().gap(px(8.)).children(word(|| format!("page {}", p.name))).child(p.name.clone()).children(hint("page-hint", about))).child(div().body(SM).text_color(DIM).child(words(&p.about)))))
            .child(carved::rule_across(set))
    }
    /// A tool's name over its settings, or nothing.
    fn title(&self, t: &SharedString) -> Option<Div> { (!t.is_empty()).then(|| rows::section_title(self.in_setup, t.clone())) }
    fn draw(&mut self, b: Block, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Vec<Piece> {
        let title = self.title(&b.title).map(|d| d.gap(px(8.)).children(hint(SharedString::from(format!("{}-hint", b.title)), b.what.about())));
        let mut out: Vec<Piece> = vec![];
        let wide = |d: Div| Piece::Wide(d.into_any_element());
        // Hotkeys have theirs on their card.
        if !matches!(b.what, What::Keys) { out.extend(title.map(wide)) }
        match b.what {
            What::Switches(p, uses) => {
                let uses = (!uses.is_empty()).then(|| div().flex().flex_wrap().items_center().gap(px(8.)).py(px(6.)).body(MD).text_color(DIM).child("Uses").children(uses.into_iter().map(|u| {
                    let where_ = self.info(u.page).map_or("", |p| p.name.as_str());
                    let chip = SharedString::from(format!("uses-{}", u.label));
                    if self.in_setup { small(chip, u.label) } else { chip_button(chip, false).relative().text_color(GOLD).children(word(|| u.label)).child(u.label) }.children(u.value.map(|v| div().text_color(if u.warn { WARN } else { DIM }).child(format!("· {v}")))).child(icon('\u{f061}', XS))
                        .tooltip(tip(format!("Set in {where_}"))).on_click(cx.listener(move |this, _, _, cx| { this.turn_to(u.page, cx); if u.page != "hotkeys" && u.page != "screen" { this.show(u.label, cx) } }))
                })));
                // Its tools' switches beside each other: the page is about them.
                let mut switches: Vec<AnyElement> = vec![];
                self.narrow = true;
                for r in p.rows() { switches.push(div().flex_1().min_w(woke_ui::look::wide(260.)).child(self.row(&b.cell, r, docs, w, cx)).into_any_element()) }
                self.narrow = false;
                out.push(wide(rows::card().w_full().when(!switches.is_empty(), |d| d.child(div().flex().flex_wrap().gap_x(px(40.)).children(switches))).children(uses)))
            }
            What::Rows(p) => out.extend(self.pieces(&b.cell, &p, docs, w, cx)),
            What::Plain => out.push(wide(div().py(px(8.)).body(MD).text_color(DIM).child("No settings."))),
            What::Missing(kind) => {
                let add = small(SharedString::from(format!("add-{kind}")), format!("Add {}", b.title)).on_click(cx.listener(move |this, _, _, _| { this.added = true; this.feature.act(Ask::Add(kind.clone())) })).into_any_element();
                out.push(wide(div().child(empty_with(Some(woke_ui::parts::states::sign('\u{f055}')), "Not on your overlay yet. Add it to set it up; it stays hidden until you open it.", vec![add]))))
            }
            What::Keys => { let id = self.page.clone(); out.extend(self.keys_of(&id, docs, w, cx)) }
            What::AllKeys => out.extend(self.all_keys(docs, w, cx)),
        }
        out
    }
    /// After the row looked for was drawn: it's brought to the middle, once. The page's own
    /// row in the list only when it's out of sight.
    fn bring_in(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let row = self.target.as_mut().and_then(|t| { t.met = false; (!t.there).then(|| t.spot.clone()) });
        for (spot, of) in [(row, Of::Row), (self.seek.clone(), Of::Page), (self.lit_seek.clone(), Of::Hit)] {
            let Some(spot) = spot else { continue };
            let scroll = if of == Of::Page { &self.list } else { &self.scroll };
            let (mut row, view) = (spot.get(), scroll.bounds());
            if row.size.height <= px(0.) || view.size.height <= px(0.) {
                // Known once it's drawn.
                let me = cx.weak_entity();
                w.on_next_frame(move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); });
                continue
            }
            // In a list that scrolls by itself: that first, then the list as a whole.
            if of == Of::Row && self.in_tab {
                let list = &self.tab_list;
                let (at, down) = (list.bounds(), row.center().y - list.bounds().center().y);
                list.set_offset(point(px(0.), (list.offset().y - down).max(-list.max_offset().y).min(px(0.))));
                row = at;
            }
            if of == Of::Row || row.top() < view.top() || row.bottom() > view.bottom() {
                let down = row.center().y - view.center().y;
                scroll.set_offset(point(px(0.), (scroll.offset().y - down).max(-scroll.max_offset().y).min(px(0.))));
            }
            match of { Of::Page => self.seek = None, Of::Hit => self.lit_seek = None, Of::Row => if let Some(t) = &mut self.target { t.there = true } }
        }
    }
}

impl Body for SettingsWindow {
    const KIND: &'static str = KIND;
    const SETTINGS: bool = false;
    const ALONE: bool = true;
    const OPTIONS: bool = true;
    fn spec(_: bool) -> Spec { Spec { title: "Settings", picture: None, width: 960., tall: Tall::Px(672.), least: (640., 448.) } }
    /// "Price check window size" sizes it too, as in today's app.
    fn zoom(&self) -> Option<f32> { Some(self.feature.state().and_then(|s| s.docs.settings["fontSize"].as_f64()).filter(|f| (10. ..=32.).contains(f)).unwrap_or(16.) as f32 / 16.) }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Settings", "anchor": { "pos": "cc", "x": 50, "y": 50 } }) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let last = self.undo.last().map(|s| s.label.clone());
        // Engraved in the bar, no plate.
        let undo = div().placed("undo").relative().flex().flex_none().items_center().gap(px(6.)).h(px(22.)).label(MD).spaced(0.04).reach().map(|d| if last.is_none() { d.text_color(c(0x6f5a43)) } else { d.text_color(c(0xb39a73)).cursor_pointer().hover(|s| s.text_color(c(0xf0dcb2))) })
            .child(icon('\u{f0e2}', XS)).children(word(|| String::from("Undo"))).child("Undo").tooltip(tip(last.map_or("Changes save as you go. Nothing to undo yet.".into(), |l| format!("Undo {l}\n[[Ctrl + Z]]"))))
            .on_click(cx.listener(|this, _, _, cx| { this.take_back(cx); }));
        Head { buttons: vec![undo.into_any_element()], ..Head::default() }
    }
    /// `{ "page" }`, `{ "page", "find" }`: a row on it, `{ "widget" }`: the page of that tool's window, or
    /// `{ "report" }`: "Report an issue".
    fn go(&mut self, to: &Value, w: &mut Window, cx: &mut Context<Self>) {
        if to["report"] == true { return self.open_report(w, cx) }
        let docs = self.docs();
        let of = to["widget"].as_i64().and_then(|id| woke_options::entry_of(&docs.settings, id)).and_then(|w| w["wmType"].as_str()).or(to["kind"].as_str()).map(|kind| match kind {
            "price-check" => "price-check",
            "item-check" => "item-info",
            kind => Data::of(self.poe2).pages.iter().find(|p| p.kinds.iter().any(|k| k == kind)).map_or("game", |p| p.id.as_str()),
        });
        if let Some(p) = to["page"].as_str().or(of) { self.turn_to(p, cx) }
        if let Some(l) = to["find"].as_str().filter(|l| !l.is_empty()) { self.show(l, cx) }
    }
    fn shown(&mut self, is: bool, cx: &mut Context<Self>) {
        self.shown = is;
        if is { self.undo.clear(); self.fresh = true; self.ask_page() } else { self.typed.update(cx, |f, cx| f.set("", cx)); self.sure = None; self.feature.act(Ask::Page(vec![])) }
    }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.reporting && self.shut_report(cx) || self.sure.take().is_some() { cx.notify(); return true }
        if self.typed.read(cx).text().is_empty() { return false }
        self.typed.update(cx, |f, cx| f.set("", cx));
        cx.notify();
        true
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let (k, m) = (e.keystroke.key.as_str(), e.keystroke.modifiers);
        let ctrl = m.control && !m.alt && !m.shift;
        if ctrl && k == "f" {
            let f = self.typed.clone();
            w.focus(&f.focus_handle(cx), cx);
            f.update(cx, |f, cx| f.select_all_text(cx));
            return true
        }
        if ctrl && k == "z" && !typing(w) { return self.take_back(cx) }
        // Down leaves the box for the rows found; they hear the keys from then on.
        let plain = !m.control && !m.alt && !m.shift;
        if plain && ["up", "down", "enter"].contains(&k) && (self.typed.read(cx).is_focused(w) || !typing(w)) {
            let hits = self.hits(cx);
            let n = hits.len();
            if n == 0 { return false }
            match k { "down" => self.lit = (self.lit + 1) % n, "up" => self.lit = (self.lit + n - 1) % n, _ => self.go_to(&hits[self.lit.min(n - 1)], w, cx) }
            if k != "enter" { self.lit_seek = Some(Spot::default()) }
            cx.notify();
            return true
        }
        false
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.typed.clone()) }
}

impl Render for SettingsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let docs = self.docs();
        if std::mem::take(&mut self.fresh) && self.focus.is_focused(w) && self.target.is_none() && !self.reporting { w.focus(&self.typed.focus_handle(cx), cx) }
        let typed = self.typed.read(cx).text().trim().to_string();
        self.bring_in(w, cx);
        let side = self.sidebar(&docs, w, cx);
        let mut main: Vec<AnyElement> = vec![];
        if typed.is_empty() {
            let id = self.page.clone();
            let blocks = self.blocks(&id, &docs);
            let about: SharedString = blocks.iter().filter(|b| b.title.is_empty()).map(|b| b.what.about()).find(|t| !t.is_empty()).cloned().unwrap_or_default();
            if let Some(p) = self.info(&id) { main.push(self.heading(p, &about).into_any_element()) }
            let mut all: Vec<Piece> = vec![];
            for b in blocks {
                let keys = matches!(b.what, What::Keys);
                let of = self.draw(b, &docs, w, cx);
                // The hotkeys stand beside the page's last cards, not alone under what is as wide as the page.
                let at = all.iter().rposition(|p| matches!(p, Piece::Card(..))).filter(|_| keys).map_or(all.len(), |i| i + 1);
                all.splice(at..at, of);
            }
            main.push(rows::columns(all).into_any_element())
        } else { main.push(self.results(&typed, &docs, cx).into_any_element()) }
        let report = self.reporting.then(|| self.draw_report(cx));
        div().relative().flex().flex_1().min_h_0().min_w_0().track_focus(&self.focus).child(side).child(carved::rule_down(woke_ui::look::worn())).child(
            div().relative().flex().flex_col().flex_1().min_w_0().min_h_0().children(spot(|| "main"))
                .child(div().id("main").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).gap(px(16.)).pt(px(16.)).pb(px(24.)).px(px(20.)).children(main))).children(report)
    }
}
/// The "?" of a row, with its words.
pub(crate) fn hint(id: impl Into<gpui::ElementId>, text: &str) -> Option<Stateful<Div>> { (!text.is_empty()).then(|| info(id, text)) }
/// From a click in a row to the window.
pub(crate) fn told<T: 'static>(cx: &Context<SettingsWindow>, f: impl Fn(&mut SettingsWindow, T, &mut Window, &mut Context<SettingsWindow>) + 'static) -> On<T> {
    let me = cx.weak_entity();
    on(move |v, w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, v, w, cx)); })
}
