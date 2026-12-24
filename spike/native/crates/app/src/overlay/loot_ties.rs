//! What the loot filter hears from the rest of the app: its page in Settings,
//! your Path of Building build, and the game starting and ending. And what the
//! app does for it: the reload key.
use super::Overlay;
use gpui::{Context, Entity, Window, prelude::*};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use woke_core::Game;
use woke_filter_ui::GameRun;
use woke_filter_ui::my_build::{Live, Using, no_points};
pub(crate) use woke_filter_ui::ties::page_of;
use woke_filter_ui::ties::{build_of, tell_page};
use woke_filter_ui::Filter;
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
    /// The tool was switched off, as last heard.
    off: bool,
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
    /// Switched off, it has no say anywhere and its file isn't touched.
    pub(crate) fn loot_off(&self) -> bool { !self.settings.borrow().widget_on("woke-loot-filter") }
    fn loot_switched(&mut self, cx: &mut Context<Self>) {
        let off = self.loot_off();
        let was = std::mem::replace(&mut self.ties.off, off);
        if off { self.pricing = None }
        if off && self.filter.is_some() {
            // On again it still knows where you've been.
            let areas = std::mem::take(&mut self.areas);
            self.forget_filter(cx);
            self.areas = areas;
        } else if was && !off && self.books.is_some() { self.saved_filter(cx) }
    }
    /// The settings changed: the filter's page, or the build in use.
    pub(super) fn loot_settings(&mut self, cx: &mut Context<Self>) {
        self.loot_switched(cx);
        self.offer_build();
        // Before anything is saved there: a test ends if that's no folder of its own.
        woke_ui::places::say(|| format!("filters where {}", self.disk().filters().display()));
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
            if !saved { let _ = this.update(cx, |this, cx| this.note("No saved loot filter to reload yet. Save it in the editor first.", cx)); }
        }).detach();
    }

    /// Ctrl + Space names items (PoE 2): what the filter does with each, once it's read. Never set up, it has no say.
    pub(super) fn filter_takes(&mut self, items: Value, cx: &mut Context<Self>) {
        // Nothing is an answer too: the page may still have the one from before.
        if self.loot_off() { return self.host.filter_takes(json!({})) }
        if self.filter.is_none() && !self.disk().dir.join("settings.json").exists() { return }
        let (filter, host) = (self.filter(cx), self.host.clone());
        cx.spawn(async move |_, cx| {
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.ready()) { break }
                cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
            }
            // One that was let go is built again first.
            let _showing = filter.update(cx, |f, cx| f.show(cx));
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.built.is_some() || !f.was_built()) { break }
                cx.background_executor().timer(std::time::Duration::from_millis(5)).await;
            }
            let Some((built, area, prices)) = filter.update(cx, |f, _| Some((f.built.clone()?, f.area_level(), f.currency().on))) else { return };
            cx.background_spawn(async move { host.filter_takes(woke_filter_ui::takes::takes(&built, &items, area, prices)) }).await;
        }).detach();
    }
}
