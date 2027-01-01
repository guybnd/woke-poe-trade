//! What clicks do to the open check, by the price crate's rules, and what each
//! row can do.
use super::Panel;
use super::chips::Folds;
use super::menu::{Menu, Of};
use gpui::{Context, InteractiveElement as _, Pixels, Point, SharedString};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use woke_choices::{Choices, Ticks};
use woke_core::{GameData, ParsedItem};
use woke_net::prices::units::PriceUnit;
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::actions::runes::Pools;
use woke_price::add::{Blood, Gear, Index};
use woke_price::unid::RuledOut;
use woke_price::suggest::{self, Known};
use woke_price::actions::{self, Action, Entry, MenuItem, AllState, Keys, Tiers, number, scope, worth};
use woke_price::maps::layout_without;
use woke_price::look::slider::End;
use woke_price::tables::Tables;
use woke_price::*;

/// Each rare and magic piece the PoB build in use wears: its slot and its text. Reads the build's file.
pub type BuildGear = Arc<dyn Fn() -> Vec<(String, String)> + Send + Sync>;

/// What every check of a game shares.
pub struct Kit {
    pub data: Arc<GameData>,
    pub tables: Tables,
    /// Read after the first check can open: the menu does without until then.
    pub tiers: OnceLock<Tiers>,
    pub choices: TickChoices,
    /// The app's `data` folder.
    files: PathBuf,
    /// "Add a mod": every stat, and those a map can roll. Made on the first letter typed.
    add: [OnceLock<Index>; 2],
    pools: OnceLock<Pools>,
    blood: OnceLock<Blood>,
    /// PoE 2's uniques that can't drop.
    pub(crate) ruled_out: OnceLock<RuledOut>,
    /// The gear of the PoB build in use.
    build: Mutex<Option<BuildGear>>,
    /// The unit prices show in.
    unit: Mutex<PriceUnit>,
    /// What the player chose in Settings for every check.
    player: Mutex<Choices>,
    pub(crate) folds: Folds,
    /// Map mods' settings and files.
    pub maps: super::maps::Store,
}
impl Kit {
    pub fn new(data: Arc<GameData>, tables: Tables, files: &Path, kept: &Path) -> Kit {
        Kit { data, tables, tiers: OnceLock::new(), choices: TickChoices::default(), files: files.into(), add: Default::default(), pools: OnceLock::new(), blood: OnceLock::new(), ruled_out: OnceLock::new(), build: Mutex::default(), maps: super::maps::Store::open(kept, &files.to_path_buf()),
            // The classic look until the settings are read: tests and pictures ask for the other one.
            player: Mutex::new(Choices { tooltip_look: false, ..Choices::read(&serde_json::Value::Null, false) }),
            folds: Folds::open(kept),
            unit: Mutex::default() }
    }
    /// The app's `data` folder.
    pub(crate) fn files(&self) -> &Path { &self.files }
    pub fn unit(&self) -> PriceUnit { *self.unit.lock().unwrap_or_else(|e| e.into_inner()) }
    /// "Prices in", as the settings have it. The overlay keeps a new pick there (`PanelEvent::Unit`).
    pub fn set_unit(&self, unit: PriceUnit) { *self.unit.lock().unwrap_or_else(|e| e.into_inner()) = unit }
    pub fn player(&self) -> Choices { self.player.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    pub fn set_player(&self, c: Choices) { *self.player.lock().unwrap_or_else(|e| e.into_inner()) = c }
    pub(crate) fn add_index(&self, map: bool) -> &Index { self.add[map as usize].get_or_init(|| Index::new(&self.data, map)) }
    pub fn set_build(&self, gear: Option<BuildGear>) { *self.build.lock().unwrap_or_else(|e| e.into_inner()) = gear }
    /// What "Add a mod" offers before anything is typed. Reads files.
    pub(crate) fn offers(&self, item: &ParsedItem) -> Known {
        let Some(rolls) = self.tiers.get().and_then(|t| suggest::rolls(&self.files, self.data.game, t, item)) else { return Known::default() };
        self.add_index(false);
        let gear = self.build.lock().unwrap_or_else(|e| e.into_inner()).clone().map_or(vec![], |g| g());
        Known { rolls, build: suggest::build_stats(&self.data, &gear, item), popular: suggest::popular(&self.tables, item, self.data.is_poe2()) }
    }
    /// Everything "Add a mod" of the tooltip look has for this item. Reads files.
    pub(crate) fn mod_list(&self, item: &ParsedItem, map: bool) -> woke_price::add_list::List {
        self.mod_list_of(item, map, if map { Known::default() } else { self.offers(item) })
    }
    pub(crate) fn mod_list_of(&self, item: &ParsedItem, map: bool, known: Known) -> woke_price::add_list::List {
        let gear = if map { Default::default() } else { self.gear(item) };
        woke_price::add_list::List::new(&self.files, &self.data, item, self.tiers.get(), self.add_index(map), gear, known, map)
    }
    /// PoE 2's lists for "Add a mod". One that didn't read is tried again.
    fn read_again<'a, T>(&self, kept: &'a OnceLock<T>, load: fn(&Path) -> Option<T>) -> Option<&'a T> {
        if kept.get().is_none() && self.data.is_poe2() { let _ = kept.set(load(&self.files)?); }
        kept.get()
    }
    fn pools(&self) -> Option<&Pools> { self.read_again(&self.pools, Pools::load) }
    /// What the item changes about "Add a mod". Reads files, once.
    pub(crate) fn gear(&self, item: &ParsedItem) -> Gear {
        let blood = self.read_again(&self.blood, Blood::load);
        Gear::new(&self.data, item, self.pools(), blood.map(|b| (b, self.add_index(false))))
    }
}

/// "Next price checks, tick this mod", from the settings. The overlay puts a
/// new choice there (`PanelEvent::Tick`).
#[derive(Default)]
pub struct TickChoices(Mutex<Ticks>);
impl TickChoices {
    fn kept(&self) -> std::sync::MutexGuard<'_, Ticks> { self.0.lock().unwrap_or_else(|e| e.into_inner()) }
    /// As the settings have them now.
    pub fn know(&self, ticks: Ticks) { *self.kept() = ticks }
    pub fn get(&self, f: &StatFilter) -> Option<bool> { self.kept().get(f) }
    /// For the checks until the settings are read again.
    fn set(&self, f: &StatFilter, choice: Option<bool>) { self.kept().set(&mut serde_json::Value::Null, f, choice) }
    /// A new check's rows are picked with them in mind.
    pub fn count_in(&self, o: woke_price::filters::Options) -> woke_price::filters::Options { woke_price::filters::Options { ticks: self.kept().all(), ..o } }
    /// Lays the choices over a new check.
    pub fn apply(&self, stats: &mut [FilterOrGroup]) { self.kept().apply(stats) }
}

/// What a row can do, worked out once after each change.
#[derive(Default, Clone)]
pub(crate) struct Fact {
    /// The catalyst quality behind it, and whether that is searched.
    pub quality: Option<(f64, bool)>,
    /// What its Fractured chip stands at.
    pub fractured: Option<actions::Fracture>,
    /// A total whose mods can be opened, and whether they are.
    pub unfolded: Option<bool>,
    /// One of the mods an open total has under it.
    pub nested: bool,
}

#[derive(Default)]
pub(crate) struct Facts {
    /// What the search says of fractured items as a whole.
    pub fracture: Option<actions::Fracture>,
    rows: HashMap<RowId, Fact>,
    pub all: Option<AllState>,
    pub base: bool,
}
impl Facts {
    pub fn of(&self, id: RowId) -> Fact { self.rows.get(&id).cloned().unwrap_or_default() }
}

/// The tooltip look's own words for leaving a mod out.
fn tooltip_words(items: Vec<MenuItem>) -> Vec<MenuItem> {
    items.into_iter().map(|i| match i {
        MenuItem::Entry(e) if e.action == Action::Exclude => MenuItem::Entry(Entry { label: if e.checked { "Stop Excluding" } else { "Exclude" }.into(), keys: "Middle-click", checked: false, ..e }),
        i => i,
    }).collect()
}

/// Turned no more for so long, the wheel is done.
const WHEEL_RESTS: std::time::Duration = std::time::Duration::from_millis(700);

impl Panel {
    pub(crate) fn act<R>(&mut self, f: impl FnOnce(&mut actions::Panel) -> R) -> R {
        let at = self.at();
        f(&mut actions::Panel::open(&self.data, &self.kit.tables, self.kit.tiers.get(), &self.item, &mut self.presets.presets[at], &mut self.edits))
    }

    pub(crate) fn lay_out(&mut self) {
        self.tooltip.tip = None;
        // A line that was taken off is back once something asks for it again.
        let mut gone = std::mem::take(&mut self.tooltip.gone);
        gone.retain(|id| self.row(*id).is_some_and(|f| f.disabled));
        self.tooltip.gone = gone;
        let opened = self.act(|p| { p.keep_apart(); p.open_totals() });
        let shown = look::order::Shown { opened, ..self.edits.shown(self.hidden_too, &self.preset().filters) };
        self.map_facts();
        self.layout = layout_without(&self.data, &self.item, self.stats(), &shown, &self.maps.owned);
        let nested: Vec<RowId> = self.layout.nested.iter().map(|&at| self.stats()[at].head().id).collect();
        self.facts = self.act(|p| {
            let quality = scope::catalyst_quality(p.stats).cloned();
            let mut facts = Facts { all: Some(p.all_state()), base: p.is_base_on(), fracture: Some(p.whole_fracture()), ..Facts::default() };
            for f in actions::rows(p.stats) {
                facts.rows.insert(f.id, Fact {
                    quality: quality.as_ref().and_then(|q| Some((scope::tag_quality(f, q)?, !q.disabled))),
                    // The chip sits on a fractured mod's row, and on one the row's menu made fractured only.
                    fractured: p.fracture(f.id),
                    unfolded: p.unfolded(f.id),
                    nested: nested.contains(&f.id),
                });
            }
            facts
        });
        if !self.maps.owned.is_empty() { self.facts.all = Some(self.beside_strips(|p| p.act(|p| p.all_state()))) }
    }
    /// After any change to the check.
    pub(crate) fn changed(&mut self, cx: &mut Context<Self>) {
        self.runes_follow_sockets();
        self.lay_out();
        self.note_change(cx);
        self.reroll();
        self.prices_follow(cx);
        self.follow(cx);
        cx.notify();
    }
    pub(crate) fn edit(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut actions::Panel)) {
        self.act(f);
        self.changed(cx);
    }

    /// A click on a total's left side: its mods open as rows of their own, or fold again.
    pub(crate) fn toggle_unfold(&mut self, id: RowId, cx: &mut Context<Self>) {
        let (range, by_value) = (self.kit.player().stat_range, self.is_by_value());
        self.at_full(cx, |this, cx| this.edit(cx, |p| p.toggle_unfold(id, range)));
        // More rows to see isn't a change by hand.
        if by_value { self.by_value = Some(ticks(self.stats())) }
    }

    /// A click on a row's words.
    pub(crate) fn click(&mut self, id: RowId, keys: Keys, cx: &mut Context<Self>) {
        if keys.ctrl || (keys.alt && self.row(id).is_some_and(actions::can_exclude)) { self.retire_tip() }
        let group = self.stats().iter().position(|s| matches!(s, FilterOrGroup::Group(g) if g.meta.id == id));
        self.edit(cx, |p| match group.filter(|_| !keys.ctrl) { Some(at) => p.click_group(at), None => p.click(id, keys) });
    }

    pub(crate) fn open_menu(&mut self, id: RowId, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut items = self.act(|p| p.menu(id));
        if self.as_tooltip() {
            items = tooltip_words(items);
            let at = items.iter().position(|i| matches!(i, MenuItem::Heading(_))).unwrap_or(items.len());
            items.insert(at, MenuItem::Entry(Entry { label: "Remove This Line".into(), action: Action::Remove, keys: "", checked: false }));
        }
        // A row that names an item has that item's menu over its own.
        let item = self.row(id).and_then(super::row::named_item);
        self.item_menu = None;
        if let Some(n) = item { self.open_name_menu(&super::item_menu::Named::Item(n), at, cx) }
        if !items.is_empty() { self.retire_tip(); self.menu = Some(Menu::new(Of::Row(id), at, items)); cx.notify() }
    }
    /// The same of an added mod.
    pub(crate) fn open_added_menu(&mut self, mod_at: usize, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut items = self.act(|p| p.added_menu(mod_at));
        if self.as_tooltip() { items = tooltip_words(items) }
        (self.item_menu, self.adding.menu) = (None, None);
        if !items.is_empty() { self.menu = Some(Menu::new(Of::Added(mod_at), at, items)); cx.notify() }
    }
    pub(crate) fn shut_menu(&mut self) { (self.menu, self.item_menu) = (None, None) }
    /// Does a menu line's work and closes the menu.
    pub(crate) fn pick(&mut self, of: Of, action: Action, cx: &mut Context<Self>) {
        self.shut_menu();
        match of { Of::Row(id) if action == Action::Remove => self.tip_remove(id, cx), Of::Row(id) => self.edit(cx, |p| p.run_from_menu(id, action)), Of::Added(at) => self.run_added(at, action, cx) }
    }
    pub(crate) fn choose_tick(&mut self, id: RowId, choice: Option<bool>, cx: &mut Context<Self>) {
        let Some(row) = self.row(id).cloned() else { return };
        self.kit.choices.set(&row, choice);
        cx.emit(super::PanelEvent::Tick(Box::new(row), choice));
        if let (Some(on), Some(r)) = (choice, self.row_mut(id)) { r.disabled = !on }
        self.changed(cx);
    }

    /// A short note at the window's foot.
    pub fn say(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) { self.say_with(text, None, cx) }
    /// When its note with an Undo came up.
    pub fn undo_since(&self) -> Option<std::time::Instant> { self.undo.as_ref().map(|_| self.note_at) }
    /// The Undo of its note, by its button or Ctrl + Z.
    pub fn undo_note(&mut self, cx: &mut Context<Self>) {
        self.note = None;
        // It may change this very panel, which is in use until this is done.
        if let Some(undo) = self.undo.take() { cx.defer(move |cx| undo(cx)) }
        cx.notify();
    }
    /// The same with an Undo button, a little longer.
    pub fn say_with(&mut self, text: impl Into<SharedString>, undo: Option<super::ties::Undo>, cx: &mut Context<Self>) {
        let stays = Duration::from_millis(if undo.is_some() { 6000 } else { 2500 });
        self.noted += 1;
        (self.note, self.undo, self.note_at) = (Some(text.into()), undo, std::time::Instant::now());
        self.note_gone = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stays).await;
            let _ = this.update(cx, |this, cx| { (this.note, this.undo) = (None, None); cx.notify() });
        }));
        cx.notify();
    }

    /// Another of the item's searches: the mods added by hand go along, except into Bulk, which has no rows to show them.
    pub(crate) fn switch_preset(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if self.presets.active == id { return }
        self.with_catalyst(cx);
        let f = &self.preset().filters;
        let (added, groups) = if id == "filters.preset_bulk" { Default::default() } else { (f.added_mods.clone(), f.added_groups.clone()) };
        self.presets.active = id;
        let f = &mut self.preset_mut().filters;
        if !added.is_empty() { f.added_mods = added }
        if !groups.is_empty() { f.added_groups = groups }
        self.ceilings = self.start_ceilings();
        (self.by_value, self.legacies_open) = (None, false);
        self.league_follows(cx);
        self.changed(cx);
    }

    /// Any, Near or Top on every ticked mod. Runs the search.
    pub(crate) fn roll_all(&mut self, preset: RollPreset, cx: &mut Context<Self>) {
        self.with_catalyst(cx);
        self.beside_strips(|p| rolls::apply_all(&mut p.preset_mut().stats, preset));
        self.by_value = None;
        self.changed(cx);
        self.search(false, false, cx);
    }
    /// Mine, a little wider or narrower with each notch of the wheel over it. One search runs when the wheel rests.
    pub(crate) fn widen(&mut self, wider: bool, cx: &mut Context<Self>) {
        self.with_catalyst(cx);
        let mut moved = false;
        self.beside_strips(|p| moved = rolls::widen_all(&mut p.preset_mut().stats, wider));
        if !moved { return cx.notify() }
        (self.by_value, self.changes.number) = (None, true);
        self.changed(cx);
        self.widened += 1;
        let turn = self.widened;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WHEEL_RESTS).await;
            // Nothing else was picked since.
            let _ = this.update(cx, |this, cx| if this.widened == turn && this.roll_now() == Some(super::list::MINE) { this.search(false, false, cx) });
        }).detach();
    }
    /// The wheel over "Mine", and leaving it.
    pub(crate) fn widens(&self, button: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        self.offers_mine.set(true);
        button.on_scroll(cx.listener(|this, e, _, cx| if let Some(up) = woke_ui::text_input::wheel::notch("all-mine", e, cx) { this.widen(up, cx) }))
    }
    /// "Mine" will be there, before the first drawing: a gem's bar and a map's have other buttons.
    pub fn will_offer_mine(&self) -> bool {
        let others = self.as_tooltip() && (self.gem_tip().is_some() || self.map_tip().is_some() || self.tablet_farms().is_some());
        !others && !self.asks_which() && self.roll_words().contains(&super::list::MINE)
    }
    /// The wheel with Alt held where nothing else is under the mouse: as over "Mine".
    pub fn wheel_beside(&mut self, e: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        if e.modifiers.alt && self.offers_mine.get() && let Some(up) = woke_ui::text_input::wheel::notch("all-mine", e, cx) { self.widen(up, cx) }
    }
    /// The same a notch at a time, from the game under the check.
    pub fn wheel_in_game(&mut self, up: bool, cx: &mut Context<Self>) { if self.offers_mine.get() { self.widen(up, cx) } }
    /// On the check's own ground. A check longer than its window scrolls there, with Alt too.
    pub(crate) fn wheel_on_ground(&mut self, e: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        if self.scroll.max_offset().y < gpui::px(1.) { self.wheel_beside(e, cx) }
    }
    pub(crate) fn roll_one(&mut self, id: RowId, preset: RollPreset, cx: &mut Context<Self>) {
        self.with_catalyst(cx);
        if let Some(r) = self.row_mut(id) { rolls::apply_one(r, preset) }
        self.changed(cx);
    }
    pub(crate) fn price_as_base(&mut self, cx: &mut Context<Self>) {
        self.by_value = None;
        if self.presets.active != "filters.preset_base_item" { self.edit(cx, |p| p.toggle_base()) }
        self.search(false, false, cx);
    }
    /// Tight on the mods that carry the price, loose on the rest.
    pub(crate) fn roll_by_value(&mut self, cx: &mut Context<Self>) {
        self.with_catalyst(cx);
        let (worth, wanted) = (self.worth.mods.clone(), self.wanted_mods().cloned());
        self.beside_strips(|p| {
            let stats = &mut p.preset_mut().stats;
            match &wanted { Some(list) => worth::apply_wanted(stats, list), None => worth::apply(stats, &worth) }
        });
        self.by_value = Some(ticks(self.stats()));
        self.changed(cx);
        self.search(false, false, cx);
    }
    /// "Smart" stays lit until a box or tick is changed by hand.
    pub(crate) fn is_by_value(&self) -> bool {
        self.by_value.as_ref().is_some_and(|t| *t == ticks(self.stats()))
    }

    pub(crate) fn wheel_row(&mut self, id: RowId, end: End, up: bool, cx: &mut Context<Self>) {
        self.changes.number = true;
        let raw = self.tooltip.raw.is_some();
        if self.as_tooltip() { return self.edit(cx, |p| if let Some(r) = p.row(id).and_then(|f| p.reach_as(f, raw)) && let Some(f) = p.row_mut(id) { r.wheel_row(f, end, up); }) }
        self.edit(cx, |p| {
            let top = p.row(id).and_then(|f| p.wheel_top(f));
            if let Some(r) = p.row_mut(id) { number::wheel_row(r, end, up, top); }
        });
    }
}

pub(crate) type Tick = (RowId, bool, Option<f64>, Option<f64>);
/// Every row's tick and boxes, to see whether they changed.
pub(crate) fn ticks(stats: &[FilterOrGroup]) -> Vec<Tick> {
    actions::rows(stats).map(|f| (f.id, f.disabled, f.roll.as_ref().and_then(|r| r.min), f.roll.as_ref().and_then(|r| r.max))).collect()
}
