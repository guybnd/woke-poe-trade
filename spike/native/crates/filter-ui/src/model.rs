//! `Filter`: one game's loot filter, shared by every page. Pages read it with
//! the functions below and change it only through `edit`: the change is in
//! `cfg` at once, `built` follows when a build off the window's thread lands.
use crate::areas::Areas;
use crate::follow::{Back, Follow};
use crate::level;
use crate::before::{self, Before, Waits, Wrote};
use crate::edit::{self, Do, Scope};
use crate::move_log::{self, Logged, Who};
use crate::my_build::{self, Using};
use crate::notes::Notes;
use crate::price::{PriceUnit, Rates};
use crate::sound;
use crate::store::{self, Disk, LastSave, Market, Tables};
use crate::texts::Texts;
use gpui::{App, Context, Entity, EventEmitter, SharedString, prelude::*};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_core::{GameData, Namespace};
use woke_loot::build_rules::Switches;
use woke_loot::compose::{Built, Config, drop_stale};
use woke_loot::currency::{Currency, Eff, shown_level};
use woke_loot::history::{self, Part, Timeline};
use woke_loot::id_mods::{self, Counted};
use woke_loot::matcher::Facts;
use woke_loot::profiles::Profiles;
use woke_loot::step_hold::{self, Answer, StepHold};
use woke_loot::style::Patch;
use woke_loot::tuning::{Game, TuningId};
use woke_loot::doc::{self, Doc};
use woke_loot::{Ctx, LEVEL_NAMES, Str, own_base};

/// A save that reached the file: one you asked for, and whether the file is new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saved { pub asked: bool, pub new: bool }
/// How long a note with steps to do in the game stays.
pub const STEPS_STAY: Duration = Duration::from_secs(15);
pub enum FilterEvent {
    /// A line for the footer, for a few seconds.
    Toast(SharedString),
    /// What a new filter file needs in the game first: it stays up longer (`STEPS_STAY`).
    Steps(SharedString),
    /// The same, with a button that puts these settings and this Strictness back.
    Undoable(SharedString, Arc<Part>, usize),
    /// Another Strictness is saved, with a button that takes it back.
    Switched(SharedString, Back),
    /// The filter file is new or changed: `true` when you asked for it.
    Written(Saved),
    /// The built filter was let go: nothing shows it now.
    Rested,
}
/// The keys of the filter's page in Settings.
pub const HOTKEYS: [&str; 5] = ["sampleHotkey", "editorHotkey", "reloadHotkey", "stricterHotkey", "looserHotkey"];
#[derive(Clone)]
pub struct Job { tables: Arc<Tables>, pub built: Arc<Built>, tuning: TuningId }
impl Job { pub fn ctx(&self) -> Ctx<'_> { self.tables.game.ctx(self.tuning) } }
/// After "Offline copy": what was written, shown for a while.
#[derive(Debug, Clone, PartialEq)]
pub struct Copied { pub name: String, pub level: usize, pub no_start: bool, pub created: bool }

/// Something shows the filter: it stays built until this is dropped.
#[must_use]
pub struct Showing(#[allow(dead_code)] Rc<()>);
/// What the dock says of a build that was let go.
#[derive(Default)]
pub(crate) struct Counts { waiting: usize, homeless: usize, /** In the safety net: single items, and stacks. */ pub net: (usize, usize) }
impl Counts {
    fn of(b: &Built) -> Counts {
        Counts {
            waiting: b.review.iter().filter(|m| !m.kept && m.snoozed.is_none()).count(), homeless: b.statuses.iter().filter(|s| !s.ok).count(),
            net: (b.net.plain.len() + b.net.unique.len(), b.net.stacks.iter().flatten().map(|x| x.1.len()).sum()),
        }
    }
}
/// A build nothing shows is let go after this long: it holds some 10 MB.
const REST: Duration = Duration::from_secs(20);

/// An answer to waiting prices, to take back.
struct Answered { undo: step_hold::Undo, logged: Vec<Logged>, soon: bool }
/// What a save you asked for is for, when that is worth a word.
pub(crate) enum OnceSaved { Switched(String), Rebuilt, /** A switch that something else tells of. */ Quiet }
enum ToLog { Add(String, Vec<Logged>), Drop(String, Vec<Logged>) }

pub struct Filter {
    pub game: Game,
    pub cfg: Config,
    pub profiles: Profiles,
    pub market: Market,
    /// The unit prices read in, picked once for the whole app.
    unit: PriceUnit,
    /// The newest finished build. Older than `cfg` while `building`. None before the first one, and
    /// while nothing shows the filter (`show` builds it again).
    pub built: Option<Arc<Built>>,
    pub building: bool,
    /// "Go to rule" waited for the first prices once and none came.
    pub(crate) no_prices: bool,
    pub(crate) counts: Counts,
    showing: Rc<()>,
    resting: Option<gpui::Task<()>>,
    pub timeline: Timeline,
    /// What your changes to single rules were at each save, newest first.
    pub saves: Vec<Value>,
    pub data: Option<Arc<GameData>>,
    pub hold: Option<StepHold>,
    /// Grows each time the log of price moves changed on disk.
    pub logs: usize,
    answers: Vec<Answered>,
    to_log: Vec<ToLog>,
    logging: bool,
    pub saving: bool,
    /// Another profile is on its way in.
    pub switching: bool,
    pub copied: Option<Copied>,
    /// Why the last save or load failed.
    pub error: Option<SharedString>,
    /// Tooltip words; empty until they're in.
    pub texts: Arc<Texts>,
    /// Cards and panels you folded, by name; all else is open.
    shut: Vec<String>,
    icons: RefCell<HashMap<SharedString, Option<SharedString>>>,
    /// How much is set by hand, at a stamp.
    mine: std::cell::Cell<Option<((u64, usize), (usize, usize))>>,
    said_mine: bool,
    /// The game wouldn't take the filter as it is built now.
    pub rejected: bool,
    public: PathBuf,
    disk: Disk,
    tables: Option<Arc<Tables>>,
    /// The Settings page's, told before the settings were in.
    page: Option<Value>,
    /// The build's switches as the PoB builds page last had them.
    page_rules: Option<Switches>,
    /// The history file is there and can't be read: it stays as it is.
    history_shut: bool,
    /// What the last step came from, while more of the same grows it, and that step's time.
    grown: Option<(String, f64)>,
    /// New prices that weren't written because of changes of yours.
    owed: bool,
    /// Settings and history on their way to the disk.
    keeping: std::cell::Cell<u32>,
    /// Builds finished so far.
    builds: usize,
    /// `cfg`'s undoable part, and what it was when this profile was opened.
    part: Part,
    /// `cfg`'s Loot settings at today's rates.
    today: Currency,
    first: (Part, usize),
    generation: u64,
    /// Grows with each build told: only the newest one read counts.
    asked_build: u64,
    /// Save once the build in hand lands: true when you asked for it.
    save_next: Option<bool>,
    /// The next save is a level you picked: yours, though the game isn't told.
    picked: bool,
    pub(crate) once_saved: Option<OnceSaved>,
    /// The keys of the filter's page in Settings: both games' alike.
    hotkeys: HashMap<&'static str, String>,
    /// Files on their way to the disk, those written by themselves too.
    writes: u32,
    /// What our filters took the place of in the game's folder, newest first.
    pub before: Vec<Before>,
    /// The game's folder has a filter in this one's file that stays until you save, and which look said so.
    leaves: Option<Waits>,
    looks: u64,
    pub(crate) game_side: crate::in_game::InGame,
    pub(crate) follow: Follow,
    pub(crate) notes: Notes,
}
impl EventEmitter<FilterEvent> for Filter {}

impl Filter {
    /// Loads settings and tables off the window's thread; `ready` until then false.
    pub fn open(public: PathBuf, disk: Disk, game: Game, data: Option<Arc<GameData>>, market: Market, cx: &mut App) -> Entity<Filter> {
        cx.new(|cx| {
            let own = public.clone();
            let here = public.clone();
            let words = cx.background_spawn(async move { Texts::load(&here, game == Game::Poe2) });
            cx.spawn(async move |this, cx| {
                let t = words.await;
                let _ = this.update(cx, |f: &mut Filter, _| f.texts = Arc::new(t));
            }).detach();
            Filter::load(public, disk.clone(), game, cx);
            let cfg = Config::fresh(game);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(crate::notes::SETTLED).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            }).detach();
            Filter {
                game, market, unit: PriceUnit::default(), disk, data, public: own, profiles: Profiles::read(cfg.save(), game), today: cfg.presets.currency.clone(), cfg, built: None, building: false, no_prices: false, counts: Counts::default(), showing: Rc::default(), resting: None, timeline: Timeline::default(), saves: vec![], hold: None, logs: 0, answers: vec![], to_log: vec![], logging: false,
                saving: false, switching: false, copied: None, error: None, texts: Arc::default(), shut: vec![], icons: RefCell::default(), mine: Default::default(), said_mine: false, rejected: false, tables: None, page: None, page_rules: None, history_shut: false, grown: None, owed: false, keeping: Default::default(), builds: 0, part: Part::new(), first: Default::default(), generation: 0, asked_build: 0, save_next: None, picked: false, once_saved: None, hotkeys: HashMap::new(), writes: 0, before: vec![], leaves: None, looks: 0, game_side: Default::default(), follow: Follow::default(), notes: Notes::default(),
            }
        })
    }

    fn load(public: PathBuf, disk: Disk, game: Game, cx: &mut Context<Self>) {
        let load = cx.background_spawn(async move { 
            let t = Tables::load(&public, game).map_err(|e| format!("The filter's tables didn't load: {e}"))?;
            let s = store::read(&disk, &t).map_err(|e| format!("Your filter settings can't be read just now: {e}"))?;
            Ok::<_, String>((Arc::new(t), s, serde_json::from_value(disk.read("folds.json")).unwrap_or_default(), disk.read("new-filters.json")))
        });
        cx.spawn(async move |this, cx| {
            let done = load.await;
            let _ = this.update(cx, |f: &mut Filter, cx| {
                match done {
                    Ok((t, s, shut, made)) => {
                        f.shut = shut;
                        f.tables = Some(t);
                        (f.cfg, f.profiles, f.timeline, f.saves, f.hold) = (s.cfg, s.profiles, s.timeline, s.saves, s.hold);
                        // The folder may not have been known when the settings couldn't be read before.
                        f.disk = f.disk.in_folder(f.cfg.rest.get("folder").and_then(Value::as_str));
                        if let Some(said) = s.damaged { cx.emit(FilterEvent::Toast(said.into())) }
                        f.market = f.market.clone().heeding(&f.cfg);
                        f.opened(cx);
                        if let Some(w) = f.page.take() { f.page_settings(&w, cx) }
                        f.start_in_game(made, cx);
                        // Prices that came while the settings were still being read.
                        f.prices_go_in();
                        f.rebuild(cx);
                    }
                    Err(e) => f.error = Some(e.into()),
                }
                cx.notify();
            });
        }).detach();
    }
    /// Loads again after a load that failed.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if self.ready() || self.error.take().is_none() { return }
        Filter::load(self.public.clone(), self.disk.clone(), self.game, cx);
        cx.notify();
    }
    /// What the filter's page in Settings holds, as this game has it: tell it
    /// at the start and on each change there. The build's switches, the folder, the area level when
    /// unknown, how the game reloads, and its keys; all else of `widget` is left alone.
    pub fn page_settings(&mut self, widget: &Value, cx: &mut Context<Self>) {
        if !self.ready() { self.page = Some(widget.clone()); return }
        self.hotkeys = HOTKEYS.iter().filter_map(|k| Some((*k, widget[*k].as_str().filter(|v| !v.is_empty())?.to_string()))).collect();
        // Its Filter tab has the switches too. One that changed there counts; what
        // changes here is written to the page's by who tells us (`build_rules`).
        if let Some(r) = widget.get("buildRules").filter(|v| v.is_object()).map(Switches::read) && self.page_rules.replace(r) != Some(r) && r != self.cfg.build_rules { self.edit(cx, |c| c.build_rules = r) }
        let mut other = false;
        for k in ["folder", "fallbackAreaLevel", "reloadViaChat", "reloadWhenSafe"] {
            let Some(v) = widget.get(k).filter(|v| self.cfg.rest.get(k) != Some(v)) else { continue };
            // No folder named is the game's own, as an empty one is.
            if k == "folder" && self.cfg.rest.get(k).is_none() && v.as_str().is_none_or(str::is_empty) { continue }
            self.cfg.rest.insert(k.into(), v.clone());
            other |= k == "folder";
            self.keep(cx);
        }
        if other {
            self.disk = self.disk.in_folder(self.cfg.rest.get("folder").and_then(Value::as_str));
            self.wait_for_save(cx);
            self.game_reset();
        }
        cx.notify();
    }

    // ---- reading ----

    /// The key you set for it in Settings, like "Alt + F".
    pub fn hotkey(&self, name: &str) -> Option<&str> { self.hotkeys.get(name).map(String::as_str) }

    pub(crate) fn areas(&self) -> Option<&Areas> { Some(&self.tables.as_ref()?.areas) }
    pub fn ready(&self) -> bool { self.tables.is_some() }
    /// Nothing is being built or saved: it can be let go and read again.
    pub fn settled(&self) -> bool { self.error.is_some() || self.ready() && !self.saving && !self.building && self.save_next.is_none() && self.writes == 0 && self.keeping.get() == 0 }
    /// Something of yours is still to be written.
    pub fn owes(&self) -> bool { self.save_next.is_some() || self.saving || self.writes > 0 || self.keeping.get() > 0 }
    /// A card or panel every page shares: open until you fold it, and remembered.
    /// A tip ("hint-" and its name in today's app) is open until it was seen.
    pub fn is_open(&self, key: &str) -> bool { if let Some(tip) = key.strip_prefix("hint-") { return !woke_ui::tips::gone(tip) } !self.shut.iter().any(|k| k == key) }
    pub fn fold(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(tip) = key.strip_prefix("hint-") { woke_ui::tips::retire(tip); return cx.notify() }
        if self.is_open(key) { self.shut.push(key.into()) } else { self.shut.retain(|k| k != key) }
        let shut = serde_json::json!(self.shut);
        self.write_later("folds.json", move || shut.to_string(), cx);
        cx.notify();
    }
    /// Changes with every edit, price and finished build: work a page's facts
    /// out again only when this has.
    pub fn stamp(&self) -> (u64, usize) { (self.generation, self.builds) }
    pub fn poe2(&self) -> bool { self.game == Game::Poe2 }
    /// The Loot settings, what you set in exalts or divines at today's rate.
    pub fn currency(&self) -> &Currency { &self.today }
    /// `cfg` or the prices changed.
    fn work_out(&mut self) {
        let rates = self.market.prices.as_ref().map(|p| p.per_unit(self.poe2())).unwrap_or_default();
        self.today = self.cfg.presets.currency.at_rates(rates);
    }
    pub fn tables(&self) -> Option<&woke_loot::GameTables> { Some(&self.tables.as_ref()?.game) }
    pub fn ctx(&self) -> Option<Ctx<'_>> { Some(self.tables.as_ref()?.game.ctx(self.currency().tuning_id())) }
    /// What a job off the window's thread needs to read the newest build.
    pub fn job(&self) -> Option<Job> { Some(Job { tables: self.tables.clone()?, built: self.built.clone()?, tuning: self.currency().tuning_id() }) }
    /// The Loot settings after Strictness.
    pub fn eff(&self) -> Option<Eff<'_>> {
        let c = self.currency();
        Some(Eff::new(self.ctx()?, c, &c.items, self.cfg.level, self.market.start.map(|s| s.0)))
    }
    pub fn level(&self) -> usize { shown_level(self.currency().mult, self.cfg.level) }
    pub fn rates(&self) -> Rates {
        let p = self.market.prices.as_deref();
        Rates { poe2: self.poe2(), divine: p.and_then(|p| p.divine), exalt: p.filter(|_| self.poe2()).and_then(|p| p.two.item.get("Exalted Orb").copied()), pick: self.unit }
    }
    /// Prices read in another unit from now on.
    pub fn show_in(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        if self.unit != unit { self.unit = unit; self.generation += 1; cx.notify() }
    }
    /// The picture of an item, by its name.
    pub fn icon(&self, name: &str) -> Option<SharedString> {
        if let Some(i) = self.icons.borrow().get(name) { return i.clone() }
        let d = self.data.as_ref()?;
        let found = [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem].into_iter().find_map(|ns| d.items_by_ref(ns, name)?.first().map(|b| SharedString::from(b.icon.to_string()))).filter(|i| i.starts_with('/') || i.starts_with("http"));
        self.icons.borrow_mut().insert(name.to_string().into(), found.clone());
        found
    }
    pub fn file(&self) -> String { self.profiles.file(self.profiles.active()) }
    pub fn folder(&self) -> PathBuf { self.disk.filters() }
    pub fn disk(&self) -> Disk { self.disk.clone() }
    pub(crate) fn disk_in_game(&self) -> bool { self.disk.in_game() }
    /// Prices that wait for your answer (the Price updates tab's count).
    pub fn waiting(&self) -> usize { self.counts.waiting }
    /// Where the filter's sounds are read from.
    pub fn sounds(&self) -> sound::Places { sound::Places { public: self.public.clone(), folder: self.folder(), home: self.disk.home(), poe2: self.poe2() } }
    pub fn last_save(&self) -> Option<LastSave> { store::last_save(&self.cfg.rest) }
    /// Unsaved changes: yours only, never new prices.
    pub fn dirty(&self) -> bool {
        if !self.ready() { return false }
        match self.last_save() {
            Some(s) => s.level != self.cfg.level || self.other_build(&s) || history::changed_since(&s.settings, &self.part, self.game),
            None => self.first.1 != self.cfg.level || history::changed_since(&self.first.0, &self.part, self.game),
        }
    }
    /// Your build isn't the one the file was saved with.
    fn other_build(&self, s: &LastSave) -> bool { self.market.build.is_some() && s.build.as_ref().is_some_and(|b| *b != self.market.build_mark(&self.cfg.build_rules)) }
    /// Whether the file may follow by itself: nothing of yours waits for Save.
    fn follows(&self) -> bool { self.last_save().is_some_and(|s| !self.market.build_waits(&s)) && !self.dirty() }
    pub fn build(&self) -> Option<&woke_loot::build_rules::BuildInput> { self.market.build.as_ref()?.as_deref() }
    /// The saved filter was written with what the app shipped before.
    fn new_defaults(&self) -> bool { self.last_save().zip(self.tables.as_ref()).is_some_and(|(s, t)| s.defaults.as_ref() != Some(&t.stamp)) }
    /// They wait for changes of yours to be saved.
    pub(crate) fn update_waits(&self) -> bool { self.new_defaults() && self.dirty() }
    /// The same, Strictness aside.
    pub(crate) fn edited(&self) -> bool {
        let last = self.last_save();
        self.ready() && (last.as_ref().is_some_and(|s| self.other_build(s)) || history::changed_since(&last.map_or_else(|| self.first.0.clone(), |s| s.settings), &self.part, self.game))
    }
    /// What changed since the last save, newest first.
    pub fn unsaved(&self) -> Vec<String> {
        let last = self.last_save();
        let since = last.as_ref().map_or(0., |s| s.step);
        let level = last.as_ref().map_or(self.first.1, |s| s.level);
        let mut out: Vec<String> = self.timeline.steps[..self.timeline.at].iter().rev().take_while(|s| s.ts > since).filter(|s| !history::only_price_mode(s)).map(|s| s.label.clone()).collect();
        if level != self.cfg.level { out.insert(0, format!("Strictness: {} → {}", LEVEL_NAMES[level], LEVEL_NAMES[self.cfg.level])) }
        out
    }
    /// Changes of yours this version of the filter has no place for.
    pub fn homeless(&self) -> usize { self.counts.homeless }
    pub fn undo_label(&self) -> Option<&str> { Some(&self.timeline.steps.get(self.timeline.at.checked_sub(1)?)?.label) }
    pub fn redo_label(&self) -> Option<&str> { Some(&self.timeline.steps.get(self.timeline.at)?.label) }

    /// An identified item's mods, and which of them count.
    pub fn mods_of(&self, f: &Facts) -> Vec<Counted> {
        let table = self.tables.as_ref().and_then(|t| t.affixes.as_ref());
        table.map_or_else(Vec::new, |t| id_mods::counted(t, f.item_class.as_deref().unwrap_or_default(), &f.explicit_mod_names, woke_loot::tables_gen::DEFAULT_SEED))
    }

    // ---- changing ----

    /// The settings a card's own Undo keeps and puts back.
    pub fn settings_now(&self) -> Part { self.part.clone() }
    pub(crate) fn is_now(&self, part: &Part) -> bool { self.part == *part }
    pub fn describe(&self, before: &Part, after: &Part) -> String { history::describe(before, after, self.game, &|_, _| Patch::default()) }
    pub fn restore(&mut self, to: &Part, cx: &mut Context<Self>) {
        if !self.ready() { return }
        self.put(to);
        self.changed(cx);
    }

    /// The one way a page changes the filter: undo, the settings file and a new
    /// build all follow.
    pub fn edit(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Config)) {
        if !self.ready() { return }
        f(&mut self.cfg);
        self.cfg.presets.currency.drop_old_units();
        self.changed(cx);
    }
    /// `edit` for a box being typed in: more of the same `what` grows the last step.
    pub fn edit_growing(&mut self, what: &str, cx: &mut Context<Self>, f: impl FnOnce(&mut Config)) {
        if !self.ready() { return }
        f(&mut self.cfg);
        self.changed_by(Some(what), cx);
    }
    /// The box was left: what comes next is a step of its own.
    pub fn grown_up(&mut self) { self.grown = None }
    /// `edit` for a change that says what it did, with an Undo of its own.
    pub fn edit_saying(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>, f: impl FnOnce(&mut Config)) {
        if !self.ready() { return }
        let (before, level) = (Arc::new(self.part.clone()), self.cfg.level);
        self.edit(cx, f);
        cx.emit(FilterEvent::Undoable(text.into(), before, level));
    }
    /// These settings again, as a change of its own.
    pub fn put_back(&mut self, part: &Part, level: usize, cx: &mut Context<Self>) {
        if !self.ready() { return }
        self.put(part);
        self.cfg.level = level;
        self.changed(cx);
    }
    /// A setting that isn't part of the filter: no undo, no new build.
    pub fn keep_apart(&mut self, key: &str, v: Value, cx: &mut Context<Self>) {
        if !self.ready() { return }
        self.cfg.rest.insert(key.into(), v);
        self.keep(cx);
        cx.notify();
    }
    /// Your filter as it was at an earlier save. How prices update stays as it is.
    pub fn restore_save(&mut self, ts: f64, cx: &mut Context<Self>) {
        let Some(s) = self.saves.iter().find(|s| s["ts"].as_f64() == Some(ts)).filter(|_| self.ready()) else { return };
        let whole = history::is_whole(s);
        let mut part: Part = history::PARTS.iter().filter(|k| !s[**k].is_null()).map(|k| (k.to_string(), s[*k].clone())).collect();
        if let Some(c) = part.get_mut("presets").and_then(|p| p["currency"].as_object_mut()) {
            match self.part["presets"]["currency"].get("review") { Some(r) => { c.insert("review".into(), r.clone()); } None => { c.shift_remove("review"); } }
        }
        let (before, level) = (Arc::new(self.part.clone()), self.cfg.level);
        self.put_back(&part, level, cx);
        cx.emit(FilterEvent::Undoable((if whole { "Your filter is back the way it was at that save" } else { "Your rule changes are back the way they were. That older save holds nothing else" }).into(), before, level));
    }
    /// Plays a sound of the filter, and says so when it can't.
    pub fn play(&mut self, id: &str, volume: f64, cx: &mut Context<Self>) {
        let (places, id) = (self.sounds(), id.to_string());
        let job = cx.background_spawn(async move { sound::play(&places, &id, volume) });
        cx.spawn(async move |this, cx| if let Err(e) = job.await { let _ = this.update(cx, |_, cx| cx.emit(FilterEvent::Toast(e.into()))); }).detach();
    }
    /// The filter at another strictness with all your changes on it, or (None)
    /// our base with no rules on it. Slow: run it on another thread.
    pub fn other(&self, level: Option<usize>) -> Option<impl FnOnce() -> Doc + Send + 'static> {
        let (t, mut cfg, market, hold) = (self.tables.clone()?, self.cfg.clone(), self.market.clone(), self.hold.clone());
        Some(move || match level {
            Some(l) => { cfg.level = l; store::make(&t, &cfg, &market, hold.as_ref(), false, store::now()).doc }
            None => {
                let from = if cfg.presets.currency.on { cfg.presets.currency.map_from as f64 } else { 1. };
                doc::parse(&own_base::text(&t.game.ctx(cfg.presets.currency.tuning_id()), Some(woke_loot::compose::LEVEL_IDS[cfg.level.min(6)]), None, from))
            }
        })
    }
    /// Puts a sound of the pack where the game plays it from.
    pub fn install_sound(&mut self, id: &str, cx: &mut Context<Self>) {
        if !sound::is_pack(id) { return }
        let (places, id) = (self.sounds(), id.to_string());
        let job = cx.background_spawn(async move { sound::install(&places, &id) });
        cx.spawn(async move |this, cx| if job.await.is_err() { let _ = this.update(cx, |_, cx| cx.emit(FilterEvent::Toast("Couldn't copy the sound into your filter folder".into()))); }).detach();
    }
    /// `edit` for the Loot pages' settings.
    pub fn edit_currency(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Currency)) { self.edit(cx, |c| f(&mut c.presets.currency)) }
    /// What a ruler or its popover asks for.
    pub fn ruler_do(&mut self, scope: Scope, what: Do, cx: &mut Context<Self>) {
        let Some(e) = self.eff() else { return };
        let (level, gold) = (e.level, if self.currency().gold[4] > 0. { e.gold[4] / self.currency().gold[4] } else { 1. });
        let mut c = self.cfg.presets.currency.clone();
        // Back to the price without your change: in its own unit, so chaos unless you set that one too.
        let unit = match what {
            Do::Start(i, v) if scope != Scope::Gold => {
                let above = edit::above_unit(&self.today, scope, i);
                if (edit::Ruler::new(&e, scope).built_in[i] - v).abs() > v * 1e-9 { self.rates().unit(v, None) } else { above.and_then(|u| self.rates().of(u)) }
            }
            _ => None,
        };
        if let Some(cx) = self.ctx() { edit::ruler_do(&mut c, &self.today, &cx, level, gold, scope, what, unit) }
        self.edit_currency(cx, |now| *now = c);
    }
    pub fn set_level(&mut self, level: usize, cx: &mut Context<Self>) {
        // A change by hand holds the Maps ladder.
        self.follow_reset();
        let mut auto = self.auto();
        if auto.on && !auto.paused { auto.paused = true; self.cfg.rest.insert(crate::ladder::KEY.into(), auto.save()); }
        self.edit(cx, |c| { c.level = level.min(6); c.presets.currency.mult = None });
        // Said once a run: what you set by hand stays where it is.
        let mine = self.by_hand();
        if mine > 0 && !std::mem::replace(&mut self.said_mine, true) {
            cx.emit(FilterEvent::Toast(format!("Loot Filter: {}. What you set by hand ({mine}) stays as it is.", LEVEL_NAMES[level.min(6)]).into()));
        }
    }
    /// The stricter and looser keys: one step, saved at once. What to say, and
    /// how to take it back should the save fail; none for a step there isn't.
    pub fn step(&mut self, by: i64, cx: &mut Context<Self>) -> (String, Option<(usize, bool)>) {
        let (level, paused) = (self.cfg.level, self.auto().paused);
        let next = (level as i64 + by).clamp(0, 6) as usize;
        if next == level { return (format!("Loot Filter is already {}", LEVEL_NAMES[level]), None) }
        let (edits, auto) = (self.dirty(), self.auto());
        // It says its own words, so the one about what you set by hand can wait.
        let said = std::mem::replace(&mut self.said_mine, true);
        self.set_level(next, cx);
        self.said_mine = said;
        self.game_side.by_key = true;
        self.save(cx);
        (format!("Loot Filter: {}{}{}", LEVEL_NAMES[next], if auto.on && !paused { " · auto strictness paused" } else { "" }, if edits { ". Your unsaved edits were saved with it." } else { "" }), Some((level, paused)))
    }
    /// The step didn't save: back to the level the file still has, so the next press steps again.
    pub fn step_back(&mut self, (level, paused): (usize, bool), cx: &mut Context<Self>) -> String {
        let tried = LEVEL_NAMES[self.cfg.level];
        let mut auto = self.auto();
        auto.paused = paused;
        self.cfg.rest.insert(crate::ladder::KEY.into(), auto.save());
        self.edit(cx, |c| c.level = level);
        format!("Couldn't switch to {tried}.{}", self.error.as_ref().map(|e| format!(" {e}")).unwrap_or_default())
    }
    /// What you set by hand and Strictness doesn't move, custom steps left out.
    pub fn by_hand(&self) -> usize {
        let key = self.stamp();
        if let Some((k, n)) = self.mine.get() && k == key { return n.0 }
        let l = self.lists();
        let n = (l.shown.iter().chain(&l.hidden).filter(|r| r.mine()).count(), l.mine(false) + l.mine(true));
        self.mine.set(Some((key, n)));
        n.0
    }
    /// All of them, custom steps too (the Always on page's count).
    pub fn all_mine(&self) -> usize { self.by_hand(); self.mine.get().map_or(0, |m| m.1.1) }
    fn lists(&self) -> crate::always::Lists {
        if !self.currency().on { return Default::default() }
        crate::always::lists(self.currency(), self.built.as_ref().map_or(&[][..], |b| &b.rows[..]), self.poe2())
    }
    /// League start mode off for this league.
    pub fn start_off(&mut self, cx: &mut Context<Self>) {
        let league = self.market.league.clone();
        self.market.start = None;
        self.edit(cx, |c| c.presets.currency.start_off = Some(league.as_str().into()));
        cx.emit(FilterEvent::Toast("League start mode off for this league: Strictness and the Currency page are back to your settings.".into()));
    }
    pub fn undo(&mut self, cx: &mut Context<Self>) { if self.timeline.can_undo() { self.go_to_step(self.timeline.at - 1, cx) } }
    pub fn redo(&mut self, cx: &mut Context<Self>) { if self.timeline.can_redo() { self.go_to_step(self.timeline.at + 1, cx) } }
    /// Stands after the first `at` steps (the History tab).
    pub fn go_to_step(&mut self, at: usize, cx: &mut Context<Self>) {
        if !self.ready() || at > self.timeline.steps.len() { return }
        let part = self.timeline.settings_at(at);
        self.put(&part);
        self.timeline.at = at;
        self.part = history::settings(&self.profiles.config);
        self.after(cx);
    }
    /// Back to what the last save wrote, as a step of its own.
    pub fn discard(&mut self, cx: &mut Context<Self>) {
        let Some(s) = self.last_save() else { return };
        let (review, before, level, n) = (self.cfg.presets.currency.review.clone(), Arc::new(self.part.clone()), self.cfg.level, self.unsaved().len());
        self.put(&s.settings);
        self.cfg.presets.currency.review = review;
        self.cfg.level = s.level;
        self.changed(cx);
        let what = match n { 0 => "your changes".to_string(), 1 => "1 change".into(), n => format!("{n} changes") };
        cx.emit(FilterEvent::Undoable(format!("Discarded {what}, back to your last save").into(), before, level));
    }
    pub fn set_market(&mut self, market: Market, cx: &mut Context<Self>) {
        let build = market.build.clone().or(self.market.build.take());
        self.market = Market { build, ..market }.heeding(&self.cfg);
        self.prices_go_in();
        self.rebuild(cx);
        cx.notify();
    }
    /// The file keeps up with prices, unless changes of yours wait for Save.
    /// Before the first ones are loaded it stays as it is.
    fn prices_go_in(&mut self) {
        if self.market.prices.is_some() && self.follows() && !Filter::too_old(self.market.at) { self.save_next.get_or_insert(false); }
    }

    /// The PoB builds page was given these switches.
    pub fn page_has(&mut self, rules: Switches) { self.page_rules = Some(rules) }
    /// The Path of Building build in use, or none. Tell it again when another
    /// one is, its file changed, or you got further: its rules go by your level
    /// and act. The file waits for Save, as with any change of yours.
    pub fn use_build(&mut self, build: Option<Using>, cx: &mut Context<Self>) {
        self.asked_build += 1;
        // Without the item data nothing can be read of it: still unknown.
        if build.is_some() && self.data.is_none() { return }
        let (n, data, two) = (self.asked_build, self.data.clone(), self.poe2());
        let job = cx.background_spawn(async move { build.and_then(|b| my_build::read(&b, data.as_deref()?, two)).map(Arc::new) });
        cx.spawn(async move |this, cx| {
            let b = job.await;
            let _ = this.update(cx, |f, cx| {
                if f.asked_build != n || f.market.build.as_ref() == Some(&b) { return }
                f.market.build = Some(b);
                f.rebuild(cx);
                cx.notify();
            });
        }).detach();
    }

    // ---- waiting prices ----

    /// Apply, Keep, Let it move or Ask me later, by item and price. `soon`:
    /// from Moving soon, for that list's own Undo.
    pub fn answer(&mut self, moves: &[(Str, f64)], how: Answer, soon: bool, cx: &mut Context<Self>) {
        let Some(hold) = self.hold.clone().filter(|_| !moves.is_empty()) else { return };
        let now = store::now();
        let who = match how { Answer::Apply => Some(Who::You), Answer::Keep => Some(Who::Kept), _ => None };
        let logged: Vec<Logged> = who.zip(self.built.as_ref()).map_or(vec![], |(who, b)| moves.iter().filter_map(|(k, live)| {
            let m = b.review.iter().find(|m| m.key == *k).map(|m| Logged::answered(m, who, now)).or_else(|| b.soon.iter().find(|m| m.key == *k).map(|m| Logged::moved(m, who, now)))?;
            Some(Logged { b: *live, ..m })
        }).collect());
        self.answers.retain(|a| a.undo.league == hold.league);
        if self.answers.len() > 19 { self.answers.remove(0); }
        self.answers.push(Answered { undo: step_hold::undo_point(&hold, moves.iter().map(|m| m.0.clone()).collect()), logged: logged.clone(), soon });
        self.log(ToLog::Add(hold.league.to_string(), logged), cx);
        self.put_hold(step_hold::answer(&hold, moves, how, now), cx);
    }
    fn last_answer(&self) -> Option<usize> { let league = &self.hold.as_ref()?.league; self.answers.iter().rposition(|a| a.undo.league == *league) }
    /// Whether an answer can be taken back, and whether it came from Moving soon.
    pub fn can_undo_answer(&self) -> Option<bool> { Some(self.answers[self.last_answer()?].soon) }
    pub fn undo_answer(&mut self, cx: &mut Context<Self>) {
        let Some(at) = self.last_answer() else { return };
        let a = self.answers.remove(at);
        let Some(next) = self.hold.as_ref().and_then(|h| step_hold::undo(h, &a.undo)) else { return };
        self.log(ToLog::Drop(a.undo.league.to_string(), a.logged), cx);
        self.put_hold(next, cx);
    }
    /// The filter then follows as with new prices.
    fn put_hold(&mut self, hold: StepHold, cx: &mut Context<Self>) {
        self.hold = Some(hold);
        self.keep_hold(cx);
        if self.follows() { self.save_next.get_or_insert(false); }
        self.rebuild(cx);
        cx.notify();
    }
    fn keep_hold(&self, cx: &mut Context<Self>) {
        let (Some(h), two) = (self.hold.clone(), self.poe2()) else { return };
        self.write_later("hold.json", move || step_hold::save(&h, two).to_string(), cx);
    }
    /// In the order asked, one at a time.
    fn log(&mut self, what: ToLog, cx: &mut Context<Self>) {
        self.to_log.push(what);
        if std::mem::replace(&mut self.logging, true) { return }
        let disk = self.disk.clone();
        cx.spawn(async move |this, cx| loop {
            let Ok(list) = this.update(cx, |f, _| { let l = std::mem::take(&mut f.to_log); f.logging = !l.is_empty(); l }) else { return };
            if list.is_empty() { return }
            let disk = disk.clone();
            // A log that can't be read or written is left as it is.
            cx.background_spawn(async move {
                for x in list { let _ = match x { ToLog::Add(l, m) => move_log::append(&disk, &l, &m), ToLog::Drop(l, m) => move_log::remove(&disk, &l, &m) }; }
            }).await;
            let _ = this.update(cx, |f, cx| { f.logs += 1; cx.notify() });
        }).detach();
    }

    // ---- files ----
    pub fn save(&mut self, cx: &mut Context<Self>) {
        if !self.ready() || self.saving { return }
        self.saving = true;
        self.error = None;
        self.save_next = Some(true);
        if self.built.is_none() { self.rebuild(cx) } else if !self.building { self.write(cx) }
        cx.notify();
    }
    /// The next build goes into the file; the game is told nothing.
    pub(crate) fn save_quietly(&mut self, yours: bool, cx: &mut Context<Self>) {
        self.picked |= yours;
        self.error = None;
        self.save_next.get_or_insert(false);
        self.rebuild(cx);
    }
    /// Why the file in the game's folder isn't touched before you save.
    pub fn leaves_yours(&self) -> Option<Waits> { self.leaves }
    /// The same in words, for the window: why updates wait, and what to press.
    pub(crate) fn says_it_waits(&self) -> Option<String> {
        let save = self.save_name();
        Some(match self.leaves? {
            Waits::Never => format!("The filter in your game stays as it is until you press {save}. A copy is kept."),
            Waits::PutBack => format!("You put your old filter back, so new prices wait. Press {save} to replace it; a copy is kept."),
            Waits::Changed => format!("Your filter file was changed outside this app, so new prices wait. Press {save} to replace it; a copy is kept."),
        })
    }
    /// What Save is called now: it tells the game too where it can.
    pub(crate) fn save_name(&self) -> &'static str { if self.reload().is_some() { "Save + Reload" } else { "Save" } }
    /// Nothing goes into such a file before you save.
    fn wait_for_save(&mut self, cx: &mut Context<Self>) {
        self.look_before(cx);
        if before::waits_for_save(&self.disk, &self.file()).is_none() { return }
        if self.save_next == Some(false) && !self.picked { self.save_next = None }
        if self.last_save().is_none() { return }
        store::put_last_save(&mut self.cfg.rest, None);
        self.keep(cx);
    }
    fn kept_one(&mut self, cx: &mut Context<Self>) {
        self.look_before(cx);
        cx.emit(FilterEvent::Toast("Kept a copy of the filter that was in the file before. The clock at the bottom of the filter window puts it back.".into()));
    }
    fn look_before(&mut self, cx: &mut Context<Self>) {
        self.looks += 1;
        let (disk, name, n) = (self.disk.clone(), self.file(), self.looks);
        let job = cx.background_spawn(async move { (before::list(&disk), before::waits_for_save(&disk, &name).filter(|_| disk.filters().join(&name).exists())) });
        cx.spawn(async move |this, cx| {
            let (list, leaves) = job.await;
            let _ = this.update(cx, |f, cx| if f.looks == n { (f.before, f.leaves) = (list, leaves); cx.notify() });
        }).detach();
    }
    /// A filter of before ours goes back into the game's folder, and into the game when it's this
    /// one's file. It stays there, as nothing of ours goes over it by itself, until you save.
    pub fn put_file_back(&mut self, b: &Before, cx: &mut Context<Self>) {
        if !self.ready() || self.saving || self.writes > 0 || self.save_next.is_some() { return cx.emit(FilterEvent::Toast("Your filter is still being saved. Try again in a moment.".into())) }
        let (here, was) = (before::key(&self.folder().join(self.file())) == before::key(&b.path), self.last_save());
        if here { store::put_last_save(&mut self.cfg.rest, None); self.keep(cx) }
        self.saving = true;
        self.error = None;
        let (disk, b, place) = (self.disk.clone(), b.clone(), before::place(true));
        let name = b.name();
        let job = cx.background_spawn(async move { before::put_back(&disk, &b, place) });
        let profile = self.profiles.active();
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |f, cx| {
                // Another profile's own save says when that is done.
                f.saving = f.switching;
                match done {
                    Ok(()) => {
                        let how = if !here || f.reload().is_some() { "" } else { " Reload it in the game's options to use it." };
                        cx.emit(FilterEvent::Toast(format!("{name} is as it was before.{how}{}", if here { " Save puts your woke filter there again." } else { "" }).into()));
                        if here && f.profiles.active() == profile { f.reload_now(cx) }
                    }
                    Err(e) => {
                        // Nothing changed in the file, so what was known of it still holds: for the profile
                        // it was, in use or not. One it saved since says more.
                        let again = |rest: &mut serde_json::Map<String, Value>| if store::last_save(rest).is_none() { store::put_last_save(rest, was) };
                        if here {
                            if f.profiles.active() == profile { again(&mut f.cfg.rest) } else { f.profiles.change(profile, |c| again(&mut c.rest)); }
                            f.keep(cx);
                        }
                        f.error = Some(format!("Not put back: {}", in_words(e, "Try again in a moment.")).into());
                    }
                }
                f.look_before(cx);
                cx.notify();
            });
        }).detach();
        cx.notify();
    }
    /// A frozen copy at `level`, your filter as it is otherwise.
    pub fn offline_copy(&mut self, level: usize, cx: &mut Context<Self>) {
        let Some(t) = self.tables.clone().filter(|_| !self.saving) else { return };
        self.saving = true;
        let (mut cfg, market, hold, disk) = (self.cfg.clone(), self.market.clone(), self.hold.clone(), self.disk.clone());
        let (from, name, public) = (cfg.level, level::copy_name(&self.file()), self.public.clone());
        cfg.level = level.min(from);
        let (place, profile) = (before::place(true), self.profiles.active());
        let mut copied = Copied { name: name.clone(), level: cfg.level, no_start: market.start.is_some(), created: false };
        let job = cx.background_spawn(async move {
            let at = store::now();
            let mut b = store::make(&t, &cfg, &market, hold.as_ref(), false, at);
            b.header = level::copy_header(&level::Copy {
                at, league: Some(market.league.as_str()).filter(|l| !l.is_empty()), level: cfg.level, from,
                prices_at: market.at.filter(|_| market.prices.is_some()), league_start: market.start.is_some(),
            });
            let text = store::checked(&b).map_err(|e| format!("the game would reject it: {e}"))?;
            store::write_with(&disk, &name, &text, None, place, || { let _ = sound::install_all(&public, &disk.filters(), &b.doc); }).map_err(|e| in_words(e, "Try again in a moment."))
        });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            copied.created = matches!(done, Ok(w) if w.new);
            let _ = this.update(cx, |f, cx| {
                f.saving = f.switching;
                match done {
                    Ok(Wrote { new: created, kept, .. }) => {
                        if kept { f.kept_one(cx) }
                        if f.profiles.active() == profile {
                            f.copied = Some(copied.clone());
                            f.remember_copy(&copied.name, copied.level, cx);
                        }
                        // The game lists a new file only once its list is refreshed.
                        if created { cx.emit(FilterEvent::Toast("New filter saved. To see it in game, press Reload next to Item Filter in Options › Game, then pick it in that list.".into())) }
                    }
                    Err(e) => f.error = Some(format!("Not saved, {e}").into()),
                }
                cx.notify();
            });
            cx.background_executor().timer(Duration::from_secs(20)).await;
            let _ = this.update(cx, |f, cx| if f.copied.as_ref() == Some(&copied) { f.copied = None; cx.notify() });
        }).detach();
        cx.notify();
    }

    // ---- profiles ----

    /// Puts another profile in use, and saves it as Save does: the game loads it too.
    pub fn switch_profile(&mut self, id: u64, cx: &mut Context<Self>) -> bool {
        let said = format!("Switched to {}.", self.profile_name(id));
        self.switch_saying(id, Some(said), cx)
    }
    pub(crate) fn switch_saying(&mut self, id: u64, said: Option<String>, cx: &mut Context<Self>) -> bool {
        if !self.ready() || !self.profiles.switch(id) { return false }
        (self.saving, self.switching) = (true, true);
        self.save_next = Some(true);
        self.once_saved = Some(said.map_or(OnceSaved::Quiet, OnceSaved::Switched));
        self.read_profile(cx);
        true
    }
    /// Save itself was pressed, not a key's step, a rebuild or a switch.
    pub(crate) fn save_pressed(&self) -> bool { self.once_saved.is_none() && !self.game_side.by_key }
    /// What there is to say once a save you asked for is done.
    fn say_saved(&mut self, saved: bool, cx: &mut Context<Self>) {
        let (said, then) = match self.once_saved.take() {
            Some(OnceSaved::Switched(said)) => (said, if !saved { None } else if self.is_new_in_game() { self.new_file_hint() } else if self.waits_for_reload() { Some("It loads in game once you're in town or your hideout.".into()) } else { self.reload().map(|_| "The game is on it now.".into()) }),
            Some(OnceSaved::Rebuilt) if saved => ((if self.market.prices.is_some() { "Loot Filter rebuilt with today's prices." } else { "Loot Filter saved for this league. poe.ninja has no prices for it yet, so the safety net keeps its last list." }).to_string(), self.new_file_hint()),
            _ => return,
        };
        cx.emit(FilterEvent::Toast(match then { Some(t) => format!("{said} {t}"), None => said }.into()));
    }
    /// A new one, a copy of this one or a new player's, and switches to it.
    pub fn add_profile(&mut self, name: &str, copy: bool, cx: &mut Context<Self>) {
        if !self.ready() || self.profiles.name_problem(name, None).is_some() { return }
        let id = self.profiles.add(name, copy);
        self.switch_profile(id, cx);
    }
    pub fn rename_profile(&mut self, id: u64, name: &str, cx: &mut Context<Self>) {
        let before = self.profiles.file(id);
        if !self.ready() || !self.profiles.rename(id, name) { return }
        self.keep(cx);
        let after = self.profiles.file(id);
        if after != before {
            if id == self.profiles.active() { self.save(cx) }
            cx.emit(FilterEvent::Toast(format!("Renamed. It saves to {after} from now on; the old file stays in your folder.").into()));
        }
        cx.notify();
    }
    pub fn delete_profile(&mut self, id: u64, cx: &mut Context<Self>) {
        if !self.ready() { return }
        let name = self.profile_name(id);
        if id == self.profiles.active() {
            let Some(other) = self.profiles.list().iter().filter_map(|p| p["id"].as_u64()).find(|p| *p != id) else { return };
            self.switch_saying(other, None, cx);
        }
        if !self.profiles.delete(id) { return }
        self.keep(cx);
        cx.emit(FilterEvent::Toast(format!("Removed {name}. Its file is still in your filter folder.").into()));
        cx.notify();
    }
    pub fn profile_name(&self, id: u64) -> String {
        self.profiles.list().iter().find(|p| p["id"].as_u64() == Some(id)).and_then(|p| p["name"].as_str()).unwrap_or_default().to_string()
    }

    // ---- inside ----

    fn opened(&mut self, cx: &mut Context<Self>) {
        self.work_out();
        self.wait_for_save(cx);
        self.part = history::settings(&self.profiles.config);
        self.first = (self.part.clone(), self.cfg.level);
    }
    fn read_profile(&mut self, cx: &mut Context<Self>) {
        self.cfg = self.profiles.settings().own(self.game);
        if let Some(t) = &self.tables { self.cfg.settle(&t.game) }
        self.profiles.keep(&self.cfg);
        let kept = self.disk.mended(&store::history_file(self.profiles.active()));
        self.history_shut = kept.is_err();
        if let Err(e) = &kept { cx.emit(FilterEvent::Toast(format!("This profile's history can't be read just now, so it stays as it is: {e}").into())) }
        let kept = kept.map_or(Value::Null, |k| k.0);
        (self.timeline, self.saves) = (Timeline::read(&kept), history::read_saves(&kept["saves"]));
        (self.grown, self.owed) = (None, false);
        self.opened(cx);
        self.game_reset();
        self.follow_reset();
        (self.copied, self.error) = (None, None);
        self.keep(cx);
        self.rebuild(cx);
        cx.notify();
    }
    /// These parts of the settings in place of the ones in use.
    fn put(&mut self, part: &Part) {
        let level = self.cfg.level;
        self.profiles.keep(&self.cfg);
        history::put(&mut self.profiles.config, part);
        // As they were then: what an update changes once in old settings isn't done to them again.
        self.cfg = Config::read_as(&self.profiles.config, self.game, true).own(self.game);
        self.cfg.level = level;
    }
    fn changed(&mut self, cx: &mut Context<Self>) { self.changed_by(None, cx) }
    fn changed_by(&mut self, what: Option<&str>, cx: &mut Context<Self>) {
        self.work_out();
        self.profiles.keep(&self.cfg);
        let after = history::settings(&self.profiles.config);
        let label = history::describe(&self.part, &after, self.game, &|_, _| Patch::default());
        let of = self.grown.take().filter(|(w, _)| Some(w.as_str()) == what).map(|g| g.1);
        if !of.is_some_and(|ts| self.timeline.grow(ts, &self.part, &after, &label)) { self.timeline.observe(&self.part, &after, &label, store::now()) }
        self.grown = what.zip(self.timeline.at.checked_sub(1)).map(|(w, i)| (w.into(), self.timeline.steps[i].ts));
        self.part = after;
        self.after(cx);
    }
    fn after(&mut self, cx: &mut Context<Self>) {
        // New prices were about to be written: not with changes in them that wait for Save.
        if self.save_next == Some(false) && !self.picked && !self.switches() && !self.follows() { (self.save_next, self.owed) = (None, true) }
        // Taken back: they can go in after all.
        else if self.owed && self.save_next.is_none() && self.follows() { self.save_next = Some(false) }
        self.keep(cx);
        self.keep_history(cx);
        self.rebuild(cx);
        cx.notify();
    }
    fn keep_history(&mut self, cx: &mut Context<Self>) {
        if self.history_shut { return }
        let (timeline, saves) = (self.timeline.clone(), self.saves.clone());
        self.write_later(&store::history_file(self.profiles.active()), move || {
            let mut v = woke_loot::json::of(&timeline);
            v["saves"] = Value::Array(saves);
            v.to_string()
        }, cx);
    }
    fn keep(&mut self, cx: &mut Context<Self>) {
        // Before yours are read these are a new player's.
        if !self.ready() { return }
        self.profiles.keep(&self.cfg);
        let v = self.profiles.config.clone();
        self.write_later("settings.json", move || v.to_string(), cx);
    }
    pub(crate) fn write_later(&self, name: &str, text: impl FnOnce() -> String + Send + 'static, cx: &mut Context<Self>) {
        let turn = self.disk.sure_turn(name);
        self.keeping.update(|n| n + 1);
        let job = cx.background_spawn(async move { turn.write(&text()) });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |f, cx| {
                f.keeping.update(|n| n - 1);
                if let Err(e) = done { f.error = Some(format!("Your changes aren't kept: {e}").into()); cx.notify() }
            });
        }).detach();
    }

    /// One build at a time; a change during it makes another right after, and
    /// only a build of the newest settings is shown.
    fn rebuild(&mut self, cx: &mut Context<Self>) {
        self.work_out();
        self.generation += 1;
        if self.building || self.tables.is_none() { return }
        self.building = true;
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some((n, job))) = this.update(cx, |f, cx| {
                    let (t, cfg, market, hold) = (f.tables.clone()?, f.cfg.clone(), f.market.clone(), f.hold.clone());
                    Some((f.generation, cx.background_spawn(async move {
                        let b = store::make(&t, &cfg, &market, hold.as_ref(), true, store::now());
                        let bad = store::checked(&b).is_err();
                        (b, bad)
                    })))
                }) else { return };
                let (built, bad) = job.await;
                let done = this.update(cx, |f, cx| {
                    if f.generation != n { return false }
                    f.rejected = bad;
                    f.landed(built, cx);
                    true
                });
                if done.unwrap_or(true) { return }
            }
        }).detach();
    }
    fn landed(&mut self, built: Built, cx: &mut Context<Self>) {
        self.building = false;
        drop_stale(&mut self.cfg, &built);
        // What the safety net goes by when prices are missing. No step to undo.
        if built.net_fresh.is_some() && built.net_fresh != self.cfg.safety_net.last {
            self.cfg.safety_net.last = built.net_fresh.clone();
            self.keep(cx);
        }
        if let Some(h) = built.hold.as_ref().filter(|_| !built.moved.is_empty()) {
            let moved = built.moved.iter().map(|m| Logged::moved(m, Who::Auto, m.at)).collect();
            self.log(ToLog::Add(h.league.to_string(), moved), cx);
        }
        if built.hold.is_some() && built.hold != self.hold {
            self.hold = built.hold.clone();
            self.keep_hold(cx);
        }
        self.counts = Counts::of(&built);
        self.built = Some(Arc::new(built));
        self.builds += 1;
        self.rest_later(cx);
        // An update's new defaults reach a saved filter by themselves, as prices do, with those in.
        let priced = !self.currency().on || self.market.prices.is_some() && !Filter::too_old(self.market.at);
        if self.save_next.is_none() && priced && !self.rejected && self.new_defaults() && self.follows() { self.save_next = Some(false) }
        if self.save_next.is_some() { self.write(cx) }
        cx.notify();
    }
    /// A build has landed since the start, though it may have been let go.
    pub fn was_built(&self) -> bool { self.builds > 0 }
    /// Something shows the filter from now on: one that was let go is built again.
    pub fn show(&mut self, cx: &mut Context<Self>) -> Showing {
        if self.built.is_none() && self.was_built() { self.rebuild(cx) }
        Showing(self.showing.clone())
    }
    /// Lets the build go once nothing has shown it for a while.
    fn rest_later(&mut self, cx: &mut Context<Self>) {
        self.resting = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(REST).await;
            let done = this.update(cx, |f, cx| {
                if Rc::strong_count(&f.showing) > 1 || !f.settled() { return false }
                // Counted with its rows, for as long as nothing changes.
                f.by_hand();
                f.let_go();
                f.icons.take();
                f.built = None;
                cx.emit(FilterEvent::Rested);
                true
            });
            if done.unwrap_or(true) { return }
        }));
    }
    /// Writes the filter as it is built now.
    fn write(&mut self, cx: &mut Context<Self>) {
        let (Some(asked), Some(b)) = (self.save_next.take(), self.built.clone()) else { return };
        self.owed = false;
        let (disk, name) = (self.disk.clone(), self.file());
        let save = LastSave {
            settings: self.part.clone(), level: self.cfg.level,
            step: self.timeline.at.checked_sub(1).map_or(0., |i| self.timeline.steps[i].ts),
            prices_at: self.market.at.filter(|_| self.market.prices.is_some()), league: Some(self.market.league.clone()).filter(|l| !l.is_empty()),
            defaults: self.tables.as_ref().map(|t| t.stamp.clone()),
            build: Some(self.market.build_mark(&self.cfg.build_rules)),
        };
        let why = self.last_save().zip(save.defaults.as_deref()).map(|(s, stamp)| store::Why::since(&s, stamp, save.prices_at)).unwrap_or_default();
        let level = save.level;
        let (profile, keep) = (self.profiles.active(), self.runs_on(asked).then_some(why));
        self.writes += 1;
        let yours = asked || std::mem::take(&mut self.picked);
        self.picked = false;
        let (public, place, folder, press) = (self.public.clone(), before::place(yours), self.folder(), format!("Press {}{} in a moment.", self.save_name(), if asked { " again" } else { "" }));
        let job = cx.background_spawn(async move {
            let text = store::checked(&b).map_err(|e| format!("the game would reject it: {e}"))?;
            let mut silent = false;
            store::write_with(&disk, &name, &text, keep, place, || silent = sound::install_all(&public, &disk.filters(), &b.doc).is_err()).map(|w| (w, silent)).map_err(|e| in_words(e, &press))
        });
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |f, cx| {
                f.writes -= 1;
                if asked { (f.saving, f.switching) = (false, false) }
                if matches!(done, Ok((_, true))) { cx.emit(FilterEvent::Toast("Couldn't copy the sound files into your filter folder, so those rules will be silent.".into())) }
                let done = done.map(|d| d.0);
                match &done { Ok(w) if w.kept => f.kept_one(cx), Ok(_) if f.leaves.is_some() => f.look_before(cx), _ => {} }
                // Another file may be this one's by now: the folder changed.
                let here = f.profiles.active() == profile && f.folder() == folder;
                match done {
                    // The newer one, with your changes in it, told what it holds.
                    Ok(w) if w.late => if here {
                        if asked { f.landed_in_game(Saved { asked, new: false }, cx) }
                        if level == f.cfg.level { f.switched(true, asked, cx) }
                        if asked { f.say_saved(true, cx) }
                    }
                    Ok(w) if w.waits => if here { f.wait_for_save(cx); if level == f.cfg.level { f.switched(false, asked, cx) } }
                    Ok(Wrote { new, .. }) if here => {
                        if history::put_save(&mut f.saves, &save.settings, f.game, store::now()) { f.keep_history(cx) }
                        store::put_last_save(&mut f.cfg.rest, Some(save));
                        f.keep(cx);
                        f.landed_in_game(Saved { asked, new }, cx);
                        cx.emit(FilterEvent::Written(Saved { asked, new }));
                        if level == f.cfg.level { f.switched(true, asked, cx) }
                        if asked { f.say_saved(true, cx) }
                    }
                    Ok(_) => {}
                    Err(e) => { f.error = Some(format!("Not saved, {e}").into()); if level == f.cfg.level { f.switched(false, asked, cx) } if asked { f.say_saved(false, cx) } }
                }
                if asked { f.game_side.by_key = false }
                cx.notify();
            });
        }).detach();
    }
}

/// Why a file wasn't written, for the player. `next`: what to do when it was only held for a while.
fn in_words(e: std::io::Error, next: &str) -> String {
    if e.kind() == std::io::ErrorKind::ResourceBusy { format!("another program is using the filter file. {next}") } else { e.to_string() }
}

/// What a profile is made with: its Strictness level.
pub fn source_of(p: &Value, active: bool, level: usize) -> String {
    let l = if active { level } else { p["data"]["neversink"]["level"].as_u64().unwrap_or(1).min(6) as usize };
    LEVEL_NAMES[l].into()
}
