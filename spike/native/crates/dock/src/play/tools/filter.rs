//! The loot filter's strictness, and what in it needs you. The filter itself
//! is the app's: it tells how it stands ("state") and does what's asked
//! (`PlayEvent::Filter`). After loot-filter/WidgetLootFilter.vue.
use super::super::look::{Choice, Look, Readout, Tone};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, Div, Stateful, div, prelude::*, px, relative};
use serde::Deserialize;
use serde_json::Value;
use woke_ui::look::tall;
use woke_ui::places::Placed as _;
use woke_ui::theme::*;
use crate::{DIM, FAINT};
use woke_ui::widgets::tip;

/// Words on the accent colour.
const ACCENT_FG: gpui::Rgba = c(0x17130c);
const KIND: &str = "woke-loot-filter";
pub const NAMES: [&str; 7] = ["Soft", "Regular", "Semi-strict", "Strict", "Very strict", "Uber strict", "Uber plus"];
const SHORT: [&str; 7] = ["So", "R", "SS", "S", "VS", "U", "U+"];
/// Scrolling shows each step at once and saves once it stops, so five notches write one file.
const SETTLE: f64 = 350.;

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Note { pub id: String, pub text: String, pub value: Value, pub warn: bool, /** Tells of something passing: no Got it. */ pub passing: bool, /** The editor's tab about it. */ pub tab: Option<String>, pub can_turn_off: bool }
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Reload { pub text: String, /** The game doesn't know the file yet. */ pub new_file: bool }
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct State {
    /// A filter is read.
    pub ready: bool,
    /// It has strictness levels.
    pub levels: bool,
    pub level: usize,
    pub auto: bool,
    pub paused: bool,
    /// What auto would pick, while you paused it.
    pub wanted: Option<usize>,
    /// Auto's map bands under each level, "" where it picks none.
    pub ladder: Vec<String>,
    pub reload: Option<Reload>,
    pub notes: Vec<Note>,
    /// The saved file's prices are for another league than this one.
    pub league: Option<String>,
    /// A save can load it in the game too.
    pub via_chat: bool,
    pub saving: bool,
    /// Level and words of each offline copy to make.
    pub copies: Vec<(usize, String)>,
}
#[derive(Default)]
pub struct LootFilter { s: State, told: bool, /** Scrolled to, and when it's taken. */ scrolled: Option<(usize, f64)> }

/// Notices with buttons of their own, and the safety net's, which has no page to open.
const OWN: [&str; 4] = ["prices-file", "noapp", "safety", "net-prices"];
fn answer(n: &Note) -> String {
    let one = n.value == 1;
    match n.id.as_str() {
        "prices" => format!("Review {} move{}", n.value, if one { "" } else { "s" }),
        "prices-old" => "See prices".into(), "load" => "See changes".into(),
        "failed" => if one { "Fix it" } else { "Fix them" }.into(),
        _ => "Open editor".into(),
    }
}
impl LootFilter {
    fn level(&self) -> usize { self.scrolled.map_or(self.s.level, |s| s.0).min(6) }
    /// The one the card's button is for.
    fn seeable(&self) -> Option<&Note> { self.s.notes.iter().find(|n| !n.passing && !OWN.contains(&n.id.as_str())) }
    fn dismissable(&self) -> bool { self.s.notes.iter().any(|n| !n.passing) }
    fn can_turn_off(&self) -> bool { self.s.notes.iter().any(|n| !n.passing && n.can_turn_off) }
    fn has(&self, id: &str) -> bool { self.s.notes.iter().any(|n| n.id == id) }
    fn wanted(&self) -> Option<usize> { self.s.wanted.filter(|w| self.s.auto && self.s.paused && *w != self.level()) }
}
fn ask(w: &mut World, what: &str, arg: impl Into<String>) { w.say(PlayEvent::Filter(what.into(), arg.into())) }

impl Tool for LootFilter {
    fn id(&self) -> Id { "loot-filter" }
    fn look(&self, w: &World) -> Look {
        let s = &self.s;
        // While you play, only when there's something to apply: a reload waiting or a note that
        // needs you. With the overlay open it stays, for the strictness; so does a card you kept.
        let show = w.settings.borrow().widget_on(KIND) && (s.reload.is_some() || (s.ready && (!s.notes.is_empty() || (s.levels && (w.active || w.kept.contains(&"loot-filter"))))));
        let mut menu = vec![];
        if s.levels { menu.extend([Choice::new("Stricter", "fas fa-filter", "step").arg("1"), Choice::new("Looser", "fas fa-border-none", "step").arg("-1")]) }
        if s.ready { menu.extend(s.copies.iter().map(|(l, t)| Choice::new(t.clone(), "fas fa-file-export", "copy").arg(l.to_string()))) }
        if self.dismissable() {
            if self.seeable().is_some() { menu.push(Choice::new("See the notice", "fas fa-eye", "see")) }
            menu.push(Choice::new("Got it", "fas fa-check", "got-it"));
            if self.can_turn_off() { menu.push(Choice::new("Don't tell me about this", "fas fa-bell-slash", "off")) }
        }
        Look {
            badge: Some(s.notes.len()).filter(|n| *n > 0).map(|n| n.to_string()), tone: if s.notes.iter().any(|n| n.warn) { Tone::Warn } else { Tone::Accent },
            readouts: s.reload.iter().map(|_| Readout { text: "Reload".into(), tone: Some(Tone::Up), min_ch: 0. }).collect(),
            wm_id: Some(super::window(w, KIND)), card_width: 384., menu, ..Look::of(w.facts, "loot-filter", "Loot filter", show)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let (s, set) = (&self.s, w.settings.borrow());
        let key = |k: &str| set.widget(KIND)[k].as_str().filter(|k| !k.is_empty()).map(str::to_owned);
        let small = || div().text_size(ink.px(11.5));
        let faint = || ink.row(4.).text_size(ink.px(11.5)).text_color(FAINT);
        let ghost = |id: &'static str, act: &str, arg: &str| ink.does(ink.row(6.).flex_none().h(tall(22. * ink.z)).px(ink.px(7.)).rounded(px(2.)).label(ink.px(13.)).text_color(DIM), id, act, arg).hover(|s| s.text_color(FG));
        let main = |id: &'static str, act: &str, arg: &str, off: bool| {
            let d = ink.row(6.).flex_none().h(tall(24. * ink.z)).px(ink.px(7.)).label(ink.px(13.)).text_color(GOLD_HI).bg(BEVEL_PRIMARY).border_1().border_color(FRAME_LIT).rounded(px(2.)).shadow(bevel_shadow());
            if off { d.placed(id).opacity(0.5) } else { ink.does(d, id, act, arg) }
        };
        let row = || ink.row(8.).whitespace_nowrap();
        let mut d = ink.col(5.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.));
        if s.levels {
            let now = self.level();
            let keys: Vec<String> = [("sampleHotkey", "On an item: the rule that shows or hides it"), ("looserHotkey", "Looser"), ("stricterHotkey", "Stricter"), ("", "Over the levels: step through them"), ("reloadHotkey", "Reload it in game"), ("editorHotkey", "Editor")]
                .into_iter().filter_map(|(k, words)| Some(format!("{}: {words}", if k.is_empty() { "Wheel".into() } else { key(k)? }))).collect();
            d = d.child(row().min_h(ink.px(26.)).child(div().text_size(ink.px(15.)).child(NAMES[now]).children(woke_ui::places::word(|| NAMES[now])))
                .child(small().text_color(FAINT).child(if !s.auto { "manual" } else if s.paused { "auto paused" } else { "auto" })).child(div().flex_1())
                .children((s.auto && s.paused).then(|| ghost("auto", "auto", "").child("Back to auto").tooltip(tip("Let your map tier pick the strictness again"))))
                .child(ink.help("filter-keys", &keys.join("\n"))));
            let wanted = self.wanted();
            let levels = ink.row(2.).children(SHORT.iter().enumerate().map(|(i, short)| {
                let on = i == now;
                let b: Stateful<Div> = ink.does(div().relative().flex_1().min_w_0().flex().justify_center().py(ink.px(5.)).text_size(ink.px(11.)).semibold().rounded(px(2.)), ("level", i), "level", &i.to_string());
                let b = if on { b.bg(ACCENT).text_color(ACCENT_FG) } else { b.bg(LINE_SOFT).text_color(DIM).hover(|s| s.bg(ACCENT_SOFT).text_color(FG)) };
                b.child(*short).tooltip(tip(if wanted == Some(i) { format!("{}: what auto would pick", NAMES[i]) } else { NAMES[i].into() }))
                    .children((wanted == Some(i)).then(|| div().absolute().left_0().right_0().bottom(ink.px(-1.)).flex().justify_center().child(ink.point(6.))))
            }));
            d = d.child(ink.wheel(levels, "levels", "scroll"));
            if s.auto {
                d = d.child(div().flex().gap(ink.px(2.)).mt(ink.px(-2.)).text_size(ink.px(11.)).line_height(relative(1.25)).text_color(DIM).children((0..7).map(|i| {
                    let t = s.ladder.get(i).filter(|t| !t.is_empty());
                    let on = t.is_some() && i == s.level;
                    div().flex_1().min_w_0().text_center().when(t.is_some(), |d| d.border_t(ink.px(3.)).pt(ink.px(2.)).border_color(if on { ACCENT } else { LINE })).when(on, |d| d.text_color(FG).semibold()).children(t.cloned())
                })));
            }
        }
        if let Some(r) = &s.reload {
            let words = if r.new_file { "Loot filter saved as a new file, which the game can't see yet. In Options › Game, press Reload next to Item Filter, then reload here.".into() } else { format!("{} The game still uses your old filter.", r.text) };
            d = d.child(ink.col(6.).p(ink.px(8.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(ACCENT_SOFT).child(small().child(words))
                .child(row().child(main("reload", "reload", "", false).child("Reload now")).children(key("reloadHotkey").map(|k| ink.row(4.).text_size(ink.px(11.5)).text_color(DIM).child("or press").child(ink.keys(&k))))));
        }
        d = d.children(s.notes.iter().map(|n| small().when(n.warn, |d| d.text_color(WARN)).child(n.text.clone()).children(woke_ui::places::word(|| n.text.clone()))));
        if self.has("prices-file") { d = d.child(row().child(main("rebuild", "rebuild", "", s.saving).child(s.league.as_ref().map_or("Rebuild".into(), |l| format!("Rebuild for {l}")))).child(ghost("league", "league", "").child("Other league"))) }
        if self.has("noapp") { d = d.child(row().child(main("back", "reload", "", false).child("Switch back"))) }
        if self.has("update-waits") { d = d.child(row().child(main("save", "save", "", s.saving).child(if s.via_chat { "Save + reload" } else { "Save" })).child(ghost("unsaved", "open", "changes").child("Open editor"))) }
        if self.dismissable() {
            d = d.child(row().children(self.seeable().map(|n| main("see", "see", "", false).child(answer(n)))).child(ghost("got-it", "got-it", "").child("Got it")).child(div().flex_1())
                .children(self.can_turn_off().then(|| ghost("off", "off", "").child(ink.sign("fa-bell-slash", 13.)).tooltip(tip("Don't tell me about this again. You can turn it back on in the editor's History tab")))));
        }
        if let Some(k) = key("editorHotkey").filter(|_| !s.levels) { d = d.child(faint().child("Open the editor with").child(ink.keys(&k))) }
        if let Some(k) = key("sampleHotkey") { d = d.child(faint().child(ink.keys(&k)).child("on an item: the rule that shows or hides it")) }
        d.into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        match act {
            "level" => { self.scrolled = None; ask(w, "level", arg) }
            // One level per event: how far a notch reports depends on your Windows setting.
            "scroll" => self.scrolled = Some(((self.level() as i32 + if arg == "1" { 1 } else { -1 }).clamp(0, 6) as usize, w.now + SETTLE)),
            "auto" => { self.scrolled = None; ask(w, "auto", "") }
            "see" => if let Some(n) = self.seeable() { let tab = n.tab.clone().unwrap_or_default(); ask(w, "open", tab) },
            "league" => w.say(PlayEvent::Settings("Game & league".into())),
            // The icon, or the card's Open row: straight to what the card is telling you.
            "activate" => if let Some(tab) = self.seeable().and_then(|n| n.tab.clone()) { ask(w, "tab", tab) },
            "step" | "copy" | "reload" | "rebuild" | "save" | "open" | "got-it" | "off" => ask(w, act, arg),
            _ => {}
        }
    }
    /// "state": how the filter stands, whole every time.
    fn told(&mut self, what: &str, v: &Value, w: &mut World) {
        let Some(s) = (what == "state").then(|| serde_json::from_value::<State>(v.clone()).ok()).flatten() else { return };
        // Said briefly when the strictness changes, not when it's first read.
        if std::mem::replace(&mut self.told, s.ready) && s.ready && s.level != self.s.level && let Some(n) = NAMES.get(s.level) { w.peek("loot-filter", n) }
        self.s = s;
    }
    fn next(&self) -> Option<f64> { self.scrolled.map(|s| s.1) }
    fn tick(&mut self, w: &mut World) {
        if let Some((l, _)) = self.scrolled.filter(|s| s.1 <= w.now) { self.scrolled = None; ask(w, "level", l.to_string()) }
    }
}
