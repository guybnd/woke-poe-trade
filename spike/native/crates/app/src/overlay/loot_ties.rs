//! What the loot filter hears from the rest of the app: its page in Settings,
//! your Path of Building build, and the game starting and ending. And what the
//! app does for it: the reload key, and Undo on a note.
use super::Overlay;
use gpui::{AnyElement, Context, Entity, SharedString, Window, prelude::*};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use woke_core::Game;
use woke_filter_ui::GameRun;
use woke_filter_ui::my_build::{Live, Progress, Using, no_points};
use woke_filter_ui::{Back, Filter};
use woke_loot::build_rules::Switches;
use woke_pob::Pob;

#[derive(Default)]
pub(super) struct Ties {
    run: GameRun,
    /// The build last told: its file, your place in the campaign and the sets you picked.
    build: Option<Value>,
    pob: Option<(bool, Arc<Pob>)>,
    /// PoE 1: the last read of your character, and the tree's nodes that cost no point, with where they were read.
    character: Option<Value>,
    free: Option<(PathBuf, Arc<HashSet<u64>>)>,
}

/// The filter page's own fields of `poe2`'s filter: the other game's lie apart (swap-game-fields.ts).
fn page_of(w: &Value, poe2: bool) -> Value {
    let here = if poe2 { "poe2" } else { "poe1" };
    let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { w } else { &w["byGame"][here] };
    let mut out = json!({ "folder": mine["folder"].as_str().unwrap_or("") });
    if mine["fallbackAreaLevel"].is_number() { out["fallbackAreaLevel"] = mine["fallbackAreaLevel"].clone() }
    if mine["buildRules"].is_object() { out["buildRules"] = mine["buildRules"].clone() }
    for k in woke_filter_ui::HOTKEYS { if w[k].is_string() { out[k] = w[k].clone() } }
    for k in ["reloadViaChat", "reloadWhenSafe"] { if w[k].is_boolean() { out[k] = w[k].clone() } }
    out
}
/// What the pages say of the filter: the switches of the build's rules (PoB builds' Filter tab), the file
/// it saves to (Settings), and that there is one (Ctrl + Space, the hotkey list). False when they have it.
fn tell_page(w: &mut Value, poe2: bool, rules: Switches, file: &str) -> bool {
    let here = if poe2 { "poe2" } else { "poe1" };
    if !w.is_object() { return false }
    let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { &mut *w } else {
        if !w["byGame"].is_object() { w["byGame"] = json!({}) }
        let g = &mut w["byGame"][here];
        // As a game's first start has it (loot-filter/game-fields.ts).
        if !g.is_object() { *g = json!({ "ownBase": true, "lootFresh": true }) }
        g
    };
    let mut new = false;
    if !mine["buildRules"].is_object() || Switches::read(&mine["buildRules"]) != rules { (mine["buildRules"], new) = (json!(rules), true) }
    if mine["ownBase"] != true { (mine["ownBase"], new) = (true.into(), true) }
    if w["native"][here]["file"] != file {
        if !w["native"].is_object() { w["native"] = json!({}) }
        (w["native"][here], new) = (json!({ "file": file }), true);
    }
    new
}
/// The build in use as the settings have it (active.ts): where, and your progress.
fn build_of(pob: &Value, campaign: &Value, poe2: bool) -> Option<(String, String, Progress)> {
    let rel = pob["activeBuild"].as_str().filter(|r| !r.is_empty())?;
    let (state, pick) = (if poe2 { &campaign["poe2"]["state"] } else { &campaign["state"] }, &pob["loadouts"][rel]);
    let text = |v: &Value| v.as_str().map(str::to_owned);
    // PoE 2's interludes come after act 4.
    let act = state["act"].as_i64().map(|a| if poe2 && a > 20 { 4 } else { a });
    let now = Progress { level: state["level"].as_i64(), act, skill_set: text(&pick["skillSet"]), item_set: text(&pick["itemSet"]), quest_points: state["questPoints"].as_i64().filter(|_| poe2) };
    Some((pob["buildsDir"].as_str().unwrap_or("").into(), rel.into(), now))
}

impl Overlay {
    fn two(&self) -> bool { self.game == Game::Poe2 }
    pub(super) fn build_in_use(&mut self) -> Option<Using> {
        let two = self.two();
        let (dir, rel, now) = {
            let s = self.settings.borrow();
            if !s.widget_on("woke-pob-builds") { return None }
            build_of(s.widget("woke-pob-builds"), s.widget("woke-campaign"), two)?
        };
        let pob = match &self.ties.pob {
            Some((of, p)) if *of == two => p.clone(),
            _ => { let p = Arc::new(Pob::new(two, Arc::new(woke_pob::launch::Windows), None)); self.ties.pob = Some((two, p.clone())); p }
        };
        let file = rel.clone();
        let live = self.live_points(two, now.level);
        Some(Using { rel, xml: Arc::new(move || pob.xml(&dir, &file)), now, live })
    }
    /// Your real passive points (PoE 1). None goes by the campaign's own table.
    fn live_points(&self, two: bool, level: Option<i64>) -> Option<Live> {
        let s = self.settings.borrow();
        if two || !s.reader { return None }
        Live::of(self.ties.character.as_ref()?, s.widget("woke-campaign")["state"]["charName"].as_str()?, level, &self.ties.free.as_ref()?.1)
    }
    /// A read of your character landed, or one began: the read before it still counts.
    pub(super) fn loot_character(&mut self, status: &Value, cx: &mut Context<Self>) {
        let of = |v: &Value| (v["readAt"].clone(), v["character"]["name"].clone());
        let new = Some(&status["snapshot"]).filter(|v| v.is_object());
        if new.map(of) != self.ties.character.as_ref().map(of) { self.ties.character = new.cloned() }
        self.know_the_tree(cx);
        self.loot_build(false, cx);
    }
    /// The read kept from before. Nothing is asked of the site.
    pub(super) fn look_for_character(&mut self, cx: &mut Context<Self>) {
        if !self.settings.borrow().reader { self.ties.character = None; return }
        if self.two() || self.filter.is_none() { return }
        let host = self.host.clone();
        let job = cx.background_spawn(async move { host.ask("character-sync", &json!({})).and_then(Result::ok).and_then(|t| serde_json::from_str::<Value>(&t).ok()) });
        cx.spawn(async move |this, cx| {
            let Some(status) = job.await else { return };
            // One that landed meanwhile is newer.
            let _ = this.update(cx, |this, cx| if this.ties.character.is_none() { this.loot_character(&status, cx) });
        }).detach();
    }
    /// Which of the tree's nodes are points, once there is a character to count; again when newer data came.
    fn know_the_tree(&mut self, cx: &mut Context<Self>) {
        let root = self.root();
        if self.two() || self.ties.character.is_none() || self.ties.free.as_ref().is_some_and(|f| f.0 == root) { return }
        let from = root.clone();
        let job = cx.background_spawn(async move { no_points(&serde_json::from_slice(&std::fs::read(from.join("data/tree/passive-tree.json")).ok()?).ok()?) });
        cx.spawn(async move |this, cx| {
            let Some(free) = job.await else { return };
            let _ = this.update(cx, |this, cx| { this.ties.free = Some((root, Arc::new(free))); this.loot_build(false, cx) });
        }).detach();
    }
    /// The folder for this game's filters in Settings; none named is the game's own.
    pub(super) fn loot_folder(&self) -> String { page_of(self.settings.borrow().widget("woke-loot-filter"), self.two())["folder"].as_str().unwrap_or("").into() }
    /// The settings changed: the filter's page, or the build in use.
    pub(super) fn loot_settings(&mut self, cx: &mut Context<Self>) {
        self.offer_build();
        let Some(f) = self.filter.clone() else { return self.first_rules(cx) };
        let page = page_of(self.settings.borrow().widget("woke-loot-filter"), self.two());
        f.update(cx, |f, cx| f.page_settings(&page, cx));
        self.loot_rules(&f, cx);
        self.loot_build(false, cx);
    }
    /// No filter opened yet: PoB builds has the switches of a new one, to set before it is.
    fn first_rules(&mut self, cx: &mut Context<Self>) {
        let two = self.two();
        if !self.settings.borrow_mut().widget_mut("woke-loot-filter").is_some_and(|w| page_of(w, two)["buildRules"].is_null() && tell_page(w, two, Switches::default(), "")) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// Switched in the filter's window, by a profile, or never told: the page shows them as they are.
    pub(super) fn loot_rules(&mut self, f: &Entity<Filter>, cx: &mut Context<Self>) {
        let (rules, file) = { let f = f.read(cx); if !f.ready() { return } (f.cfg.build_rules, f.file()) };
        let two = self.two();
        if !self.settings.borrow_mut().widget_mut("woke-loot-filter").is_some_and(|w| tell_page(w, two, rules, &file)) { return }
        f.update(cx, |f, _| f.page_has(rules));
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// `again`: its file may have changed too.
    pub(super) fn loot_build(&mut self, again: bool, cx: &mut Context<Self>) {
        let Some(f) = self.filter.clone() else { return };
        let b = self.build_in_use();
        let mark = b.as_ref().map_or(Value::Null, |b| json!([b.rel, format!("{:?}", b.now), b.live.as_ref().map(|l| l.have), self.settings.borrow().widget("woke-pob-builds")["buildsDir"]]));
        if !again && self.ties.build.as_ref() == Some(&mark) { return }
        self.ties.build = Some(mark);
        f.update(cx, |f, cx| f.use_build(b, cx));
    }
    /// A filter was just opened.
    pub(super) fn loot_opened(&mut self, f: &Entity<Filter>, cx: &mut Context<Self>) {
        self.ties.build = None;
        let run = self.ties.run;
        f.update(cx, |f, cx| f.game_runs(run, cx));
        self.loot_settings(cx);
        self.look_for_character(cx);
    }
    /// The game's window came or went. When one that ran before the app started isn't known.
    pub(super) fn game_run(&mut self, on: bool, cx: &mut Context<Self>) {
        self.ties.run = match (on, self.ties.run) {
            (false, _) => GameRun::No,
            (true, GameRun::No) => GameRun::Since(woke_filter_ui::store::now()),
            (true, r) => r,
        };
        let run = self.ties.run;
        if let Some(f) = &self.filter { f.update(cx, |f, cx| f.game_runs(run, cx)) }
    }
    /// "Reload it in game", by its key.
    pub(super) fn reload_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let filter = self.filter(cx);
        cx.spawn_in(window, async move |this, cx| {
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.ready()) { break }
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
            }
            let saved = filter.update(cx, |f, cx| { let saved = f.last_save().is_some(); if saved { f.reload_now(cx) } saved });
            if !saved { let _ = this.update_in(cx, |this, w, cx| this.note("No saved loot filter to reload yet. Save it in the editor first.", w, cx)); }
        }).detach();
    }

    /// Ctrl + Space names items (PoE 2): what the filter does with each, once it's read. Never set up, it has no say.
    pub(super) fn filter_takes(&mut self, items: Value, cx: &mut Context<Self>) {
        if self.filter.is_none() && !self.disk().dir.join("settings.json").exists() { return }
        let (filter, host) = (self.filter(cx), self.host.clone());
        cx.spawn(async move |_, cx| {
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.ready()) { break }
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
            }
            let Some((built, area, prices)) = filter.update(cx, |f, _| Some((f.built.clone()?, f.area_level(), f.currency().on))) else { return };
            cx.background_spawn(async move { host.filter_takes(woke_filter_ui::takes::takes(&built, &items, area, prices)) }).await;
        }).detach();
    }

    /// A note about a switch of the strictness. With the overlay open it can be undone there.
    pub(super) fn note_back(&mut self, words: SharedString, back: Option<Back>, window: &mut Window, cx: &mut Context<Self>) {
        self.note(words, window, cx);
        self.undo = back;
    }
    pub(super) fn undo_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // In the game the mouse is the game's.
        self.undo.filter(|_| self.active)?;
        Some(woke_ui::widgets::button("undo-switch").occlude().child("Undo").on_click(cx.listener(|this, _, _, cx| { this.press_undo(cx); })).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_game_has_its_own_folder() {
        let one = json!({ "folder": "C:\\One", "fallbackAreaLevel": 80, "reloadViaChat": false, "byGame": { "poe2": { "folder": "C:\\Two" } } });
        assert_eq!(page_of(&one, false), json!({ "folder": "C:\\One", "fallbackAreaLevel": 80, "reloadViaChat": false }));
        assert_eq!(page_of(&one, true), json!({ "folder": "C:\\Two", "reloadViaChat": false }));
        let two = json!({ "folder": "C:\\Two", "fieldsGame": "poe2", "byGame": { "poe1": { "folder": "C:\\One" } } });
        assert_eq!((page_of(&two, true), page_of(&two, false)), (json!({ "folder": "C:\\Two" }), json!({ "folder": "C:\\One" })));
        // Its keys are both games' alike.
        let three = json!({ "folder": "", "sampleHotkey": "Alt + G", "reloadHotkey": null, "fieldsGame": "poe2" });
        assert_eq!((page_of(&three, false), page_of(&three, true)), (json!({ "folder": "", "sampleHotkey": "Alt + G" }), json!({ "folder": "", "sampleHotkey": "Alt + G" })));
        // The PoB builds page's switches, each game's own.
        let four = json!({ "folder": "", "buildRules": { "bases": true }, "byGame": { "poe2": { "buildRules": { "uniques": false } } } });
        assert_eq!((&page_of(&four, false)["buildRules"], &page_of(&four, true)["buildRules"]), (&json!({ "bases": true }), &json!({ "uniques": false })));
        // Never set, or never read by the page yet.
        assert_eq!(page_of(&Value::Null, true), json!({ "folder": "" }));
    }
    #[test]
    fn the_page_gets_the_switches() {
        let all = Switches { bases: true, ..Switches::default() };
        for two in [false, true] {
            let mut w = json!({ "folder": "" });
            assert!(tell_page(&mut w, two, all, "Mine") && !tell_page(&mut w, two, all, "Mine"));
            assert_eq!(Switches::read(&page_of(&w, two)["buildRules"]), all);
            assert_eq!(if two { &w["byGame"]["poe2"]["ownBase"] } else { &w["ownBase"] }, true);
            // Another profile, so another file.
            assert!(tell_page(&mut w, two, all, "Other") && w["native"][if two { "poe2" } else { "poe1" }]["file"] == "Other");
            assert!(page_of(&w, !two).get("buildRules").is_none());
        }
        assert!(!tell_page(&mut Value::Null, false, all, ""));
    }
    #[test]
    fn the_build_in_use() {
        let pob = json!({ "activeBuild": "a/Mine.xml", "buildsDir": "", "loadouts": { "a/Mine.xml": { "itemSet": "Act 3" } } });
        let campaign = json!({ "state": { "level": 31, "act": 4, "questPoints": 3 }, "poe2": { "state": { "level": 55, "act": 22, "questPoints": 12 } } });
        let of = |two| build_of(&pob, &campaign, two).unwrap();
        assert_eq!(of(false), (String::new(), "a/Mine.xml".into(), Progress { level: Some(31), act: Some(4), skill_set: None, item_set: Some("Act 3".into()), quest_points: None }));
        assert_eq!(of(true).2, Progress { level: Some(55), act: Some(4), skill_set: None, item_set: Some("Act 3".into()), quest_points: Some(12) });
        assert_eq!(build_of(&json!({ "activeBuild": null }), &campaign, false), None);
    }
}
