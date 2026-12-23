//! What clicks do to the open check, by the price crate's rules, and what each
//! row can do.
use super::Panel;
use super::chips::{DustLine, Folds, Reads};
use super::menu::Menu;
use gpui::{ClipboardItem, Context, Pixels, Point, SharedString};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use woke_core::GameData;
use woke_core::parser::modifiers::StatSource;
use woke_core::parser::mods::ParsedModifier;
use woke_net::prices::units::PriceUnit;
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::actions::runes::Pools;
use woke_price::add::Index;
use woke_price::actions::{self, Action, AllState, Keys, Tiers, number, scope, worth};
use woke_price::look::order::Line;
use woke_price::maps::layout_without;
use woke_price::look::slider::End;
use woke_price::tables::Tables;
use woke_price::*;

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
    pools: OnceLock<Option<Pools>>,
    /// The unit prices show in, and its file.
    unit: (PathBuf, Mutex<PriceUnit>),
    pub(crate) reads: Reads,
    pub(crate) dust: DustLine,
    pub(crate) folds: Folds,
    /// Which swaps to show: today's own settings page isn't here, only its file.
    pub(crate) swap: woke_price::swap::Config,
    /// Map mods' settings and files.
    pub(crate) maps: super::maps::Store,
}
impl Kit {
    pub fn new(data: Arc<GameData>, tables: Tables, files: &Path, kept: &Path) -> Kit {
        Kit { data, tables, tiers: OnceLock::new(), choices: TickChoices::open(kept.join("tick-choices.json")), files: files.into(), add: Default::default(), pools: OnceLock::new(), maps: super::maps::Store::open(kept, &files.to_path_buf()),
            reads: Reads::open(kept), dust: DustLine::read(kept), folds: Folds::open(kept),
            swap: std::fs::read(kept.join("harvest-swap.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(),
            unit: { let file = kept.join("price-unit.json"); let unit = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); (file, Mutex::new(unit)) } }
    }
    /// The app's `data` folder, and this game's kept settings.
    pub(crate) fn files(&self) -> &Path { &self.files }
    pub(crate) fn kept(&self) -> &Path { self.unit.0.parent().unwrap_or(Path::new(".")) }
    pub fn unit(&self) -> PriceUnit { self.unit.1.lock().map(|u| *u).unwrap_or_default() }
    pub(crate) fn set_unit(&self, unit: PriceUnit) {
        if let Ok(mut u) = self.unit.1.lock() { *u = unit }
        if let Some(dir) = self.unit.0.parent() { let _ = std::fs::create_dir_all(dir); }
        let _ = serde_json::to_vec(&unit).map(|b| std::fs::write(&self.unit.0, b));
    }
    pub(crate) fn add_index(&self, map: bool) -> &Index { self.add[map as usize].get_or_init(|| Index::new(&self.data, map)) }
    pub(crate) fn pools(&self) -> Option<&Pools> { self.pools.get_or_init(|| Pools::load(&self.files)).as_ref() }
}

/// "Next price checks, tick this mod": Always (true) or Never, by the row's kind and stat.
pub struct TickChoices { file: PathBuf, kept: Mutex<BTreeMap<String, bool>> }
impl TickChoices {
    fn open(file: PathBuf) -> TickChoices {
        let kept = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        TickChoices { file, kept: Mutex::new(kept) }
    }
    fn key(f: &StatFilter) -> String { format!("{}|{}", f.tag.as_str(), f.stat_ref) }
    pub fn get(&self, f: &StatFilter) -> Option<bool> {
        self.kept.lock().ok()?.get(&Self::key(f)).copied()
    }
    pub fn set(&self, f: &StatFilter, choice: Option<bool>) -> std::io::Result<()> {
        let Ok(mut kept) = self.kept.lock() else { return Ok(()) };
        match choice { Some(on) => kept.insert(Self::key(f), on), None => kept.remove(&Self::key(f)) };
        if let Some(dir) = self.file.parent() { std::fs::create_dir_all(dir)? }
        std::fs::write(&self.file, serde_json::to_vec(&*kept)?)
    }
    /// Lays the choices over a new check. Rows kept off on purpose stay off.
    pub fn apply(&self, stats: &mut [FilterOrGroup]) {
        for s in stats {
            let FilterOrGroup::Row(f) = s else { continue };
            if f.not || f.in_total || f.hidden.is_some() || f.map_kind.is_some() || f.map_extra { continue }
            if let Some(on) = self.get(f) { f.disabled = !on }
        }
    }
}

/// What a row can do, worked out once after each change.
#[derive(Default, Clone)]
pub(crate) struct Fact {
    /// Whether it's open, for a total with mods behind it.
    pub split: Option<bool>,
    pub child: bool,
    /// Its first and last line, for a hybrid mod's box.
    pub hybrid: Option<(bool, bool)>,
    /// The catalyst quality behind it, and whether that is searched.
    pub quality: Option<(f64, bool)>,
    /// A local line's own mod, after a split.
    pub name: String,
    /// Whether it's searched as a fractured mod only.
    pub fractured: Option<bool>,
}

#[derive(Default)]
pub(crate) struct Facts {
    rows: HashMap<RowId, Fact>,
    pub all: Option<AllState>,
    /// The mods to list under each total.
    pub sources: HashMap<RowId, Vec<StatSource>>,
    pub base: bool,
}
impl Facts {
    pub fn of(&self, id: RowId) -> Fact { self.rows.get(&id).cloned().unwrap_or_default() }
}

impl Panel {
    pub(crate) fn act<R>(&mut self, f: impl FnOnce(&mut actions::Panel) -> R) -> R {
        let at = self.at();
        f(&mut actions::Panel::open(&self.data, &self.kit.tables, self.kit.tiers.get(), &self.item, &mut self.presets.presets[at], &mut self.edits))
    }

    pub(crate) fn lay_out(&mut self) {
        let shown = self.edits.shown(self.hidden_too);
        self.map_facts();
        self.layout = layout_without(&self.data, &self.item, self.stats(), &shown, &self.maps.owned);
        let item = self.item.clone();
        self.facts = self.act(|p| {
            let quality = scope::catalyst_quality(p.stats).cloned();
            let mut facts = Facts { all: Some(p.all_state()), base: p.is_base_on(), ..Facts::default() };
            for f in actions::rows(p.stats) {
                let hybrid = p.hybrid_part(f.id);
                let child = p.is_child(f.id);
                let name = f.sources.first().and_then(|s| s.modifier.info.name.clone()).filter(|_| f.in_total && child).unwrap_or_default();
                let open = p.is_split(f.id);
                facts.rows.insert(f.id, Fact {
                    split: p.can_split(f).then_some(open),
                    child,
                    hybrid: hybrid.map(|h| (h.first, h.last)),
                    quality: quality.as_ref().and_then(|q| Some((scope::tag_quality(f, q)?, !q.disabled))),
                    name: if hybrid.is_some_and(|h| h.first) && !name.is_empty() { format!("{name} \u{b7} hybrid") } else { name },
                    fractured: actions::fractured_only_ids(f, &item).map(|_| actions::is_fractured_only(f, &item)),
                });
            }
            facts
        });
        if !self.maps.owned.is_empty() { self.facts.all = Some(self.beside_strips(|p| p.act(|p| p.all_state()))) }
        // Each mod once, under the first line it feeds; faded lines get what's left.
        let mut listed: Vec<Arc<ParsedModifier>> = Vec::new();
        let mut sources = HashMap::new();
        for late in [false, true] {
            for line in &self.layout.lines {
                let Line::Row { at, faded } = line else { continue };
                let FilterOrGroup::Row(f) = &self.stats()[*at] else { continue };
                if *faded != late || f.option.is_some() || f.sources.len() < 2 || self.facts.of(f.id).split == Some(true) { continue }
                let new: Vec<StatSource> = f.sources.iter().filter(|s| !listed.iter().any(|m| Arc::ptr_eq(m, &s.modifier))).cloned().collect();
                listed.extend(new.iter().map(|s| s.modifier.clone()));
                if !new.is_empty() { sources.insert(f.id, new); }
            }
        }
        self.facts.sources = sources;
    }
    /// After any change to the check.
    pub(crate) fn changed(&mut self, cx: &mut Context<Self>) {
        self.lay_out();
        self.reroll();
        self.prices_follow(cx);
        self.follow(cx);
        cx.notify();
    }
    pub(crate) fn edit(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut actions::Panel)) {
        self.act(f);
        self.changed(cx);
    }

    /// A click on a row's words. An unticked line of a hybrid searches the whole
    /// mod; an open total folds back first.
    pub(crate) fn click(&mut self, id: RowId, keys: Keys, cx: &mut Context<Self>) {
        let fact = self.facts.of(id);
        let off = self.row(id).is_some_and(|r| r.disabled && !r.removed_mod);
        let plain = off && !keys.ctrl && !keys.alt;
        if let Some(at) = self.stats().iter().position(|s| matches!(s, FilterOrGroup::Group(g) if g.meta.id == id)) {
            return self.edit(cx, |p| p.click_group(at));
        }
        let done = self.act(|p| match fact {
            Fact { hybrid: Some(_), .. } if off => p.search_mod(id),
            Fact { split: Some(true), .. } if plain => p.toggle_split(id).map(|_| if let Some(r) = p.row_mut(id) { r.disabled = false }),
            _ => { p.click(id, keys); Ok(()) }
        });
        if let Err(e) = done { self.say(e.to_string(), cx) }
        self.changed(cx);
    }

    pub(crate) fn split(&mut self, id: RowId, cx: &mut Context<Self>) { self.run(id, &Action::Split, cx) }

    pub(crate) fn open_menu(&mut self, id: RowId, at: Point<Pixels>, cx: &mut Context<Self>) {
        let mut items = self.act(|p| p.menu(id));
        if !items.is_empty() { self.price_as(id, &mut items) }
        if !items.is_empty() { self.menu = Some(Menu::new(id, at, items)); cx.notify() }
    }
    /// Does a menu line's work and closes the menu, or opens the tiers in its place.
    pub(crate) fn pick(&mut self, id: RowId, action: &Action, cx: &mut Context<Self>) {
        let at = self.menu.take().map(|m| m.at).unwrap_or_default();
        if *action == Action::AllTiers {
            let tiers = self.act(|p| p.tiers_menu(id));
            self.menu = Some(Menu::new(id, at, tiers.into_iter().map(actions::MenuItem::Entry).collect()));
            return cx.notify();
        }
        self.run(id, action, cx);
    }
    fn run(&mut self, id: RowId, action: &Action, cx: &mut Context<Self>) {
        if let Action::Copy(text) = action {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            return self.say("Copied", cx);
        }
        if let Action::PriceAs(mode) = action { return self.run_swap(id, *mode, vec![], cx) }
        match self.act(|p| p.run(id, action)) {
            Ok(false) => self.say("Its mods are already listed on their own.", cx),
            Err(e) => self.say(e.to_string(), cx),
            Ok(true) => {}
        }
        self.changed(cx);
    }
    pub(crate) fn choose_tick(&mut self, id: RowId, choice: Option<bool>, cx: &mut Context<Self>) {
        let Some(row) = self.row(id).cloned() else { return };
        if let Err(e) = self.kit.choices.set(&row, choice) { self.say(format!("Couldn't save that choice: {e}"), cx) }
        if let (Some(on), Some(r)) = (choice, self.row_mut(id)) { r.disabled = !on }
        self.changed(cx);
    }

    /// A short note at the window's foot.
    pub(crate) fn say(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.note = Some(text.into());
        self.note_gone = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(2500)).await;
            let _ = this.update(cx, |this, cx| { this.note = None; cx.notify() });
        }));
        cx.notify();
    }

    /// Another preset: its splits fold, and the mods added by hand go along.
    /// Only the look with preset tabs calls this; the default one hides them.
    #[allow(dead_code)]
    pub(crate) fn switch_preset(&mut self, id: &'static str, cx: &mut Context<Self>) {
        if self.presets.active == id { return }
        self.act(|p| p.leave());
        let f = &self.preset().filters;
        let (added, groups) = (f.added_mods.clone(), f.added_groups.clone());
        self.presets.active = id;
        let f = &mut self.preset_mut().filters;
        if !added.is_empty() { f.added_mods = added }
        if !groups.is_empty() { f.added_groups = groups }
        self.ceilings = self.start_ceilings();
        self.by_value = None;
        self.changed(cx);
    }

    /// Any, Near or Top on every ticked mod. Runs the search.
    pub(crate) fn roll_all(&mut self, preset: RollPreset, cx: &mut Context<Self>) {
        self.beside_strips(|p| rolls::apply_all(&mut p.preset_mut().stats, preset));
        self.by_value = None;
        self.changed(cx);
        self.search(false, false, cx);
    }
    pub(crate) fn roll_one(&mut self, id: RowId, preset: RollPreset, cx: &mut Context<Self>) {
        if let Some(r) = self.row_mut(id) { rolls::apply_one(r, preset) }
        self.changed(cx);
    }
    pub(crate) fn price_as_base(&mut self, cx: &mut Context<Self>) {
        self.by_value = None;
        self.edit(cx, |p| p.toggle_base());
        self.search(false, false, cx);
    }
    /// Tight on the mods that carry the price, loose on the rest.
    pub(crate) fn roll_by_value(&mut self, cx: &mut Context<Self>) {
        let worth = self.worth();
        self.beside_strips(|p| worth::apply(&mut p.preset_mut().stats, &worth));
        self.by_value = Some(ticks(self.stats()));
        self.changed(cx);
        self.search(false, false, cx);
    }
    pub(crate) fn worth(&self) -> Vec<worth::ModWorth> {
        worth::estimate(self.stats(), &worth::WorthInput { seed: &worth::DEFAULT_SEED, ..Default::default() })
    }
    /// "By value" stays lit until a box or tick is changed by hand.
    pub(crate) fn is_by_value(&self) -> bool {
        self.by_value.as_ref().is_some_and(|t| *t == ticks(self.stats()))
    }

    pub(crate) fn wheel_row(&mut self, id: RowId, end: End, up: bool, cx: &mut Context<Self>) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tick_choice_is_kept_and_forgotten() {
        let dir = std::env::temp_dir().join(format!("woke-ticks-{}", std::process::id()));
        let row = StatFilter::new(vec![], "# to maximum Life", "", FilterTag::Property);
        TickChoices::open(dir.join("t.json")).set(&row, Some(false)).unwrap();
        let again = TickChoices::open(dir.join("t.json"));
        let mut stats = vec![FilterOrGroup::Row(row.clone())];
        again.apply(&mut stats);
        assert!(stats[0].head().disabled);
        again.set(&row, None).unwrap();
        assert_eq!(TickChoices::open(dir.join("t.json")).get(&row), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
