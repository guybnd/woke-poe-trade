//! The search box of a map (PoE 1) or waystone (PoE 2), without its drawing:
//! farming buttons, numbers, and the mods it must have or never has. One set of
//! rules for both games, on the check's own rows and its added mods.
use super::catalog::{Catalog, MapMod};
use super::check::{MapCheck, Verdict, is_map_like};
use super::num;
use super::poe2::{self, WaystoneMods};
use super::settings::{Farms, Goal, MapMods, Mode, Rating, Template};
use super::strip::{
    AnyOfBox, At, Kind, KindFacts, Strip, Tile, family, is_line, label_of, min_of, prop, prop_mut, rows, rows_mut, state_of, tile_title,
};
use super::waystones::trade_id;
use super::{State, rounded};
use crate::add::{add_group, groups_of, home, move_to, set_type};
use crate::filters::presets::VIRTUAL;
use crate::filters::types::*;
use crate::filters::waystone::{MANY_MODS, TOP_TIER};
use std::collections::{HashMap, HashSet};
use woke_base::text::base36;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;

const MANY: &str = "# Modifiers";
/// From this tier maps roll More Currency, Maps, Threads and Cards by themselves.
const BONUS_TIER: f64 = 17.;
const BONUSES: [&str; 4] = ["Currency", "Threads", "Maps", "Div Cards"];
/// The tiles always there, three to a line.
const TILES_1: [&str; 6] = ["Drops", "Rarity", "Pack", "Currency", "Maps", "Div Cards"];
const TILES_2: [&str; 6] = ["Rarity", "Pack", "Waystones", "Mon. Rarity", "Effect", "Revives"];
/// Those that show once they are the map's own or searched.
const MORE_1: [&str; 2] = ["Threads", "Quant"];

/// The min a number starts at when the map hasn't got it.
pub fn gentle(label: &str, poe2: bool) -> f64 {
    match (label, poe2) {
        ("Drops", _) => 70.,
        ("Pack", false) => 25.,
        ("Waystones", _) => 100.,
        ("Mon. Rarity", _) => 20.,
        ("Pack" | "Effect", _) => 10.,
        ("Revives", _) => 1.,
        _ => 40.,
    }
}
/// What a tile says for a number.
pub fn tile_name(label: &'static str) -> &'static str { if label == "Div Cards" { "Cards" } else { label } }

impl Goal {
    pub fn of(poe2: bool) -> &'static [Goal] {
        // PoE 2's each ticked one number, which has a button of its own.
        if poe2 { &[] } else { &[Goal::Currency, Goal::Atlas, Goal::Any] }
    }
    pub fn label(self) -> &'static str {
        match self { Goal::Currency => "Currency", Goal::Atlas => "Maps", Goal::Any => "Any", Goal::Rarity => "Rarity", Goal::Pack => "Pack", Goal::Waystones => "Stones", Goal::Monsters => "Monsters" }
    }
    /// The id its button has, and what is saved over it.
    pub fn id(self) -> &'static str {
        match self {
            Goal::Currency => "goal-currency", Goal::Atlas => "goal-atlas", Goal::Any => "goal-any", Goal::Rarity => "goal-rarity",
            Goal::Pack => "goal-pack", Goal::Waystones => "goal-waystones", Goal::Monsters => "goal-monsters",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Goal::Currency => "Farming currency: Rarity and Pack size, with More Currency where maps have it",
            Goal::Atlas => "Farming maps and Threads: Atlas Drops and Pack size, with More Maps and More Threads where maps have them",
            Goal::Any => "No goal: no number is asked for but the map's own",
            Goal::Rarity => "Farming valuables: Item Rarity",
            Goal::Pack => "More monsters: Pack Size",
            Goal::Waystones => "Farming waystones: Waystone Drop Chance",
            Goal::Monsters => "More magic and rare monsters: Monster Rarity",
        }
    }
    fn on(self) -> &'static [&'static str] {
        match self {
            Goal::Any => &[], Goal::Currency => &["Rarity", "Pack", "Currency"], Goal::Atlas => &["Drops", "Pack", "Threads", "Maps"],
            Goal::Rarity => &["Rarity"], Goal::Pack => &["Pack"], Goal::Waystones => &["Waystones"], Goal::Monsters => &["Mon. Rarity"],
        }
    }
}
/// No saved search is in use, where there's no Any button to say so.
pub const NONE: &str = "goal-none";
/// The id of the farming button in use.
fn in_use(farms: &Farms, poe2: bool) -> String {
    if poe2 { return farms.template().map_or_else(|| NONE.to_owned(), |t| t.id.clone()) }
    let goal = if Goal::of(poe2).contains(&farms.goal) { farms.goal } else { Goal::Any };
    farms.template().map_or_else(|| goal.id().to_owned(), |t| t.id.clone())
}

/// Whether a check gets the box: a map or waystone with mods to ask for. By its
/// name always; a copied one only with Map mods' strip on.
pub fn is_shown(item: &ParsedItem, poe2: bool, set: &MapMods) -> bool {
    let copied = item.raw_text != VIRTUAL;
    item.category == Some(ItemCategory::Map) && is_map_like(item) && !item.is_unidentified && item.map_completion_reward.is_none()
        && (!copied || (set.on || poe2) && set.strip_on_price_check && item.rarity != Some(ItemRarity::Unique))
}
/// A waystone's verdict is poe2.rs's: this only fills the place.
pub fn no_check() -> MapCheck {
    MapCheck { mode: Mode::Maps, verdict: Verdict::Run, mods: vec![], juice: None, props: vec![], unknown: vec![], unidentified: false }
}

type Chips = (Option<String>, Option<bool>, Option<CorruptedSearch>);

/// What the box remembers while a check is open.
#[derive(Clone, Default)]
pub struct Kept {
    /// Each preset's numbers as they were made: "Any" brings them back.
    made: HashMap<&'static str, Vec<(RowId, bool, Option<f64>)>>,
    /// The lit farming button.
    lit: Option<String>,
    /// What it put in, taken out by the next one: the map's own mods as they were and as it left them.
    own: Vec<(RowId, State, State)>,
    added: Vec<Vec<String>>,
    /// The kind, 8 mods and Corrupted, before and after a saved button changed them.
    before: Option<(Chips, Chips)>,
    /// The mods in the order first shown: a rating never moves a row.
    order: Vec<RowId>,
}

/// One of the picked mods: the map's own, or an added one by its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick { Own(RowId), Added(usize) }
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// `None`: the search has no row for it.
    pub pick: Option<Pick>,
    pub text: String,
    pub gives: String,
    /// What its rating is saved under.
    pub key: Option<String>,
    pub rating: Rating,
    pub rare_only: bool,
    pub any_of: Option<AnyOfBox>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Farm {
    pub id: String,
    pub name: String,
    /// `None`: one of the player's.
    pub goal: Option<Goal>,
    /// A built-in one that was saved over.
    pub changed: bool,
    pub on: bool,
    pub title: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    pub by_name: bool,
    pub bulk: bool,
    pub farms: Vec<Farm>,
    pub tiles: Vec<Tile>,
    /// Threads can be asked for from the mod list, while it has no tile.
    pub threads: bool,
    pub must: Vec<Row>,
    pub never: Vec<Row>,
    /// The map's own that aren't picked.
    pub own: Vec<Row>,
    pub kinds: Option<KindFacts>,
    /// The 8 mods chip.
    pub many: Option<bool>,
    pub base: Option<(bool, &'static str)>,
    /// Mods rated Unwanted, and those of them not in Never yet.
    pub unwanted: (usize, usize),
    /// Groups the box doesn't show as Must have or Never.
    pub groups: Vec<AddedGroup>,
    /// Rows the box stands in for.
    pub owned: HashSet<RowId>,
}

/// What the box works with, beside the check.
pub struct With<'a> { pub list: &'a Catalog, pub families: Option<&'a WaystoneMods> }

fn is_by_name(at: &At) -> bool { at.item.raw_text == VIRTUAL }
fn many_mut(stats: &mut [FilterOrGroup]) -> Option<&mut StatFilter> { rows_mut(stats).find(|f| f.stat_ref == MANY) }
fn many(stats: &[FilterOrGroup]) -> Option<&StatFilter> { rows(stats).find(|f| f.stat_ref == MANY) }
fn is_many(f: &StatFilter) -> bool { !f.disabled && min_of(f).is_some_and(|m| m >= MANY_MODS) }
fn share(a: &[String], b: &[String]) -> bool { a.iter().any(|id| b.contains(id)) }

/// The added group Must have or Never is.
fn picked_group(groups: &[AddedGroup], never: bool) -> Option<u32> {
    groups.iter().find(|g| g.kind == if never { AddedGroupType::Not } else { AddedGroupType::And }).map(|g| g.id)
}
fn need_group(f: &mut ItemFilters, never: bool) -> u32 {
    if let Some(id) = picked_group(&groups_of(f), never) { return id }
    let id = add_group(f);
    if never { set_type(f, id, AddedGroupType::Not) }
    id
}
/// A Never with nothing in it goes. The first group always stays.
fn drop_empty(f: &mut ItemFilters) {
    let groups = groups_of(f);
    let empty: Vec<u32> = groups.iter().skip(1).filter(|g| g.kind == AddedGroupType::Not && !f.added_mods.iter().any(|m| home(m, &groups) == g.id)).map(|g| g.id).collect();
    f.added_groups.retain(|g| !empty.contains(&g.id));
}
fn corrupted_word(s: CorruptedSearch) -> &'static str { match s { CorruptedSearch::Any => "any", CorruptedSearch::Corrupted => "yes", CorruptedSearch::NotCorrupted => "no" } }

/// The rows of the map's own mods: whose they are, and the rows a mod of
/// several lines has too many.
struct Own { rows: Vec<Row>, spare: Vec<RowId> }
fn waystone_own(at: &At, with: &With, set: &MapMods) -> Own {
    let stats = &at.preset.stats;
    let read = with.families.and_then(|w| poe2::read(&at.item.raw_text, w, &set.poe2));
    let (mut out, mut spare, mut used) = (vec![], vec![], HashSet::new());
    let theirs = |f: &&StatFilter| f.stat_ref != MANY && label_of(f).is_none();
    let row = |f: Option<&StatFilter>, text: String, gives: String, key: Option<String>, rating: Rating| Row {
        pick: f.map(|f| Pick::Own(f.id)), text, gives, key, rating, rare_only: false, any_of: None,
    };
    let says = |line: &str| at.data.stat_by_match(&poe2::template(line)).map(|s| s.0.ref_.clone());
    for (text, family, rating) in read.iter().flat_map(|r| &r.mods) {
        let id = family.and_then(|m| trade_id(at.data, m));
        let lines: Vec<Option<String>> = text.split('\n').map(says).collect();
        let fits = |f: &&StatFilter| !used.contains(&f.id) && theirs(f);
        let f = rows(stats).filter(fits).find(|f| id.as_ref().is_some_and(|id| f.trade_id.contains(id)))
            .or_else(|| rows(stats).filter(fits).find(|f| lines[0].as_ref() == Some(&f.stat_ref)));
        used.extend(f.map(|f| f.id));
        // Its other lines ask for the same mod again.
        for f in rows(stats).filter(theirs).filter(|f| text.contains('\n') && !used.contains(&f.id) && lines.iter().flatten().any(|l| *l == f.stat_ref)) { spare.push(f.id) }
        used.extend(spare.iter().copied());
        let known = family.and_then(|m| with.list.mods.iter().find(|c| c.key == m.key()));
        out.push(row(f, poe2::plain(text), known.map_or(String::new(), |m| m.gives.clone()), family.map(|m| m.key().to_owned()), *rating));
    }
    out.extend(rows(stats).filter(theirs).filter(|f| !used.contains(&f.id)).map(|f| {
        let known = with.list.find(&f.trade_id, &f.stat_ref);
        let rating = known.map_or(Rating::Ok, |m| with.list.rating(m, set));
        row(Some(f), f.text.clone(), String::new(), known.map(|m| m.key.clone()), rating)
    }));
    Own { rows: out, spare }
}

impl Strip {
    fn own(&mut self, at: &At, with: &With, set: &MapMods) -> Own {
        let mut own = if at.data.is_poe2() { waystone_own(at, with, set) } else {
            let rows = self.mod_rows(at).into_iter().map(|r| Row {
                pick: r.filter.map(Pick::Own), text: r.text, gives: String::new(), key: r.rated.then_some(r.matcher), rating: r.rating, rare_only: r.rare_only, any_of: r.any_of,
            }).collect();
            Own { rows, spare: vec![] }
        };
        let order = &mut self.board.order;
        let id = |r: &Row| match r.pick { Some(Pick::Own(id)) => Some(id), _ => None };
        if order.is_empty() { own.rows.sort_by_key(|r| r.rating) }
        for id in own.rows.iter().filter_map(id) { if !order.contains(&id) { order.push(id) } }
        own.rows.sort_by_key(|r| id(r).and_then(|id| order.iter().position(|o| *o == id)).unwrap_or(usize::MAX));
        own
    }

    // ---- once a preset ----

    /// Sets a new check up: a map known by its name asks for its tier alone, a
    /// copied one for what you farm. `kept`: rows with an Always or Never tick of yours.
    pub fn open_board(&mut self, at: &mut At, with: &With, set: &MapMods, kept: &dyn Fn(&StatFilter) -> bool) {
        if !self.applied.insert(at.preset.id) || at.is_bulk() { return }
        let made = rows(&at.preset.stats).filter(|f| label_of(f).is_some()).map(|f| (f.id, f.disabled, min_of(f))).collect();
        self.board.made.insert(at.preset.id, made);
        // A second line of the same mod stays out of the search.
        let spare = self.own(at, with, set).spare;
        for f in rows_mut(at.stats()).filter(|f| spare.contains(&f.id)) { f.disabled = true }
        if is_by_name(at) {
            self.pick_kind(at, "any");
            self.board.lit = Some(if at.data.is_poe2() { NONE } else { Goal::Any.id() }.into());
            return;
        }
        let poe2 = at.data.is_poe2();
        if !poe2 {
            let is_sentinel = |t: &str| t.split_once("buried ").and_then(|(_, r)| r.split_once(' ')).is_some_and(|(_, r)| r.starts_with("Sentinel"));
            // Rare-only content adds to a map's worth: it starts in Must have, unless rated Unwanted or Care.
            let wanted: Vec<RowId> = self.mod_rows(at).into_iter()
                .filter(|r| r.rare_only && r.rating >= Rating::Good && !is_sentinel(&r.text)).filter_map(|r| r.filter)
                .filter(|id| rows(&at.preset.stats).any(|f| f.id == *id && f.map_mod && f.disabled && !kept(f))).collect();
            for id in wanted { self.set_state(at, id, State::Has) }
        }
        let farms = set.farms(poe2);
        let id = in_use(farms, poe2);
        self.farm_on(at, with, farms, &id, kept, false);
        self.board.lit = Some(id);
    }

    // ---- farming ----

    /// `asked`: clicked, so it asks for what the map hasn't got as well.
    fn farm_on(&mut self, at: &mut At, with: &With, farms: &Farms, id: &str, kept: &dyn Fn(&StatFilter) -> bool, asked: bool) {
        // Only what the last button changed goes back, and only if you haven't changed it since.
        for (id, was, left) in std::mem::take(&mut self.board.own) {
            if rows(&at.preset.stats).any(|f| f.id == id && state_of(f) == left) { self.set_state(at, id, was) }
        }
        let gone = std::mem::take(&mut self.board.added);
        at.preset.filters.added_mods.retain(|m| !gone.contains(&m.trade_id));
        drop_empty(&mut at.preset.filters);
        if let Some(((kind, on, search), left)) = self.board.before.take() {
            let now = Self::chips(at);
            if kind != left.0 && now.0 == left.0 && let Some(key) = kind { self.pick_kind(at, &key) }
            if on != left.1 && now.1 == left.1 && let Some(on) = on && let Some(f) = many_mut(at.stats()) { set_many(f, on) }
            if search != left.2 && now.2 == left.2 && let Some(search) = search && let Some(c) = &mut at.preset.filters.corrupted { c.search = search }
        }
        // Its own numbers are asked for as they were made, not by the last button's mins.
        let made = self.board.made.get(at.preset.id).cloned().unwrap_or_default();
        for f in rows_mut(at.stats()).filter(|f| !f.map_extra) {
            if let Some((.., min)) = made.iter().find(|m| m.0 == f.id) && let Some(r) = &mut f.roll { r.min = *min }
        }
        if let Some(t) = farms.farm_templates.iter().find(|t| t.id == id) { return self.lay_template(at, with, t, kept, asked) }
        let poe2 = at.data.is_poe2();
        let goal = Goal::of(poe2).iter().find(|g| g.id() == id).copied().unwrap_or(Goal::Any);
        if goal == Goal::Any {
            for f in rows_mut(at.stats()) {
                let Some((_, off, min)) = made.iter().find(|m| m.0 == f.id) else { continue };
                f.disabled = *off;
                if let Some(r) = &mut f.roll { r.min = *min }
            }
            return;
        }
        let by_name = is_by_name(at);
        let bonus = at.preset.filters.map_tier.is_some_and(|t| !t.disabled && t.value >= BONUS_TIER);
        for f in rows_mut(at.stats()) {
            let Some(label) = label_of(f).filter(|_| !kept(f)) else { continue };
            // Old maps' quantity goes with every goal.
            if label == "Quant" && !f.map_extra { continue }
            let on = goal.on().contains(&label) && (!f.map_extra || by_name && (bonus || !BONUSES.contains(&label)));
            f.disabled = !on;
            if on && f.map_extra && let Some(r) = &mut f.roll { r.min = Some(gentle(label, poe2)) }
        }
    }
    /// The kind, 8 mods and Corrupted as they stand. The last two are a saved button's only by name.
    fn chips(at: &At) -> Chips {
        let (by_name, choices) = (is_by_name(at), Kind::of(at.item).choices());
        (
            Self::current_kind(at, &choices).map(|i| choices[i].key.clone()),
            many(&at.preset.stats).filter(|_| by_name).map(is_many),
            at.preset.filters.corrupted.filter(|_| by_name).map(|c| c.search),
        )
    }
    fn lay_template(&mut self, at: &mut At, with: &With, t: &Template, kept: &dyn Fn(&StatFilter) -> bool, asked: bool) {
        let (by_name, poe2) = (is_by_name(at), at.data.is_poe2());
        for f in rows_mut(at.stats()) {
            let Some(label) = label_of(f) else { continue };
            let on = t.on.iter().any(|o| o == label);
            let least = t.min.get(label).copied();
            if !f.map_extra {
                if !kept(f) { f.disabled = !on }
                let value = f.roll.as_ref().map_or(0., |r| r.value);
                let min = t.min_pct.get(label).map(|pct| template_min(*pct, value)).or(least);
                if !f.disabled && let (Some(min), Some(r)) = (min, &mut f.roll) { r.min = Some(min) }
                continue;
            }
            // Saved before a goal stopped turning these on by itself, a min of 1 may be the goal's: left off.
            let extra = t.extra_min.get(label).copied().filter(|m| t.extra_v == Some(2) || *m > 1.);
            let min = if by_name { least.or(extra).or(Some(gentle(label, poe2))) } else { extra };
            f.disabled = !on || min.is_none();
            if !f.disabled && let Some(r) = &mut f.roll { r.min = min }
        }
        let before = Self::chips(at);
        // A copied map's own kind is none to look for by name.
        if let Some(kind) = t.kind.as_ref().filter(|k| !(by_name && *k == "own")) && rows(&at.preset.stats).any(|f| f.map_kind.is_some()) {
            let key = if kind == "own" { Kind::of(at.item).key() } else { kind.clone() };
            self.pick_kind(at, &key);
        }
        for (all, never) in [(&t.has, false), (&t.not, true)] {
            for ref_ in all {
                let mine = rows(&at.preset.stats).find(|f| is_own_mod(f, poe2) && f.stat_ref == *ref_).map(|f| (f.id, state_of(f), kept(f)));
                if let Some((id, was, kept)) = mine {
                    let to = if never { State::Not } else { State::Has };
                    if kept || was == to { continue }
                    self.set_state(at, id, to);
                    self.board.own.push((id, was, to));
                } else if if never { t.exclude_not } else { asked } && let Some(m) = with.list.mods.iter().find(|m| m.stat_ref == *ref_) {
                    if self.state_of_mod(at, m) != State::Any { continue }
                    self.put(at, m, never);
                    self.board.added.push(m.trade_id.clone());
                }
            }
        }
        if by_name {
            if let Some(on) = t.many && let Some(f) = many_mut(at.stats()) { set_many(f, on) }
            if let Some(word) = &t.corrupted && let Some(c) = &mut at.preset.filters.corrupted {
                c.search = [CorruptedSearch::Any, CorruptedSearch::Corrupted, CorruptedSearch::NotCorrupted].into_iter().find(|s| corrupted_word(*s) == word).unwrap_or(c.search);
            }
        }
        self.board.before = Some((before, Self::chips(at)));
    }
    /// A farming button is pressed: remembered for the next maps.
    pub fn pick_farm(&mut self, at: &mut At, with: &With, set: &mut MapMods, id: &str, kept: &dyn Fn(&StatFilter) -> bool) {
        let poe2 = at.data.is_poe2();
        let farms = set.farms_mut(poe2);
        let saved = farms.farm_templates.iter().any(|t| t.id == id);
        if let Some(g) = Goal::of(poe2).iter().find(|g| g.id() == id) { farms.goal = *g } else if !saved && id != NONE { return }
        farms.farm_template = saved.then(|| id.to_owned());
        self.farm_on(at, with, farms, id, kept, true);
        self.board.lit = Some(id.to_owned());
    }
    /// The search as it stands, for a farming button.
    fn as_template(&self, at: &At, with: &With, id: String, name: String) -> Template {
        let by_name = is_by_name(at);
        let stats = &at.preset.stats;
        let mut t = Template { id, name, extra_v: Some(2), ..Default::default() };
        for f in rows(stats).filter(|f| !f.disabled) {
            let Some(label) = label_of(f) else { continue };
            t.on.push(label.to_owned());
            let Some(min) = min_of(f) else { continue };
            t.min.insert(label.to_owned(), min);
            let value = f.roll.as_ref().map_or(0., |r| r.value);
            // By name every number is one it hasn't got: a copied map without it isn't asked for it.
            if f.map_extra { if !by_name { t.extra_min.insert(label.to_owned(), min); } }
            // Set by hand it stays that number. Left as it was made, it goes by what the next map has.
            else if value > 0. && self.board.made.get(at.preset.id).is_some_and(|made| made.iter().any(|m| m.0 == f.id && m.2 == Some(min))) { t.min_pct.insert(label.to_owned(), rounded(min / value * 1000.) / 10.); }
        }
        if rows(stats).any(|f| f.map_kind.is_some()) {
            let own = Kind::of(at.item);
            let choices = own.choices();
            t.kind = Self::current_kind(at, &choices).map(|i| if !by_name && choices[i].key == own.key() { "own".into() } else { choices[i].key.clone() })
                // By name it starts at any kind: a copied map stays at its own.
                .filter(|k| !(by_name && k == "any"));
        }
        let filters = &at.preset.filters;
        let groups = groups_of(filters);
        for (never, to) in [(false, &mut t.has), (true, &mut t.not)] {
            let mine = rows(stats).filter(|f| is_own_mod(f, at.data.is_poe2()) && state_of(f) == if never { State::Not } else { State::Has }).map(|f| f.stat_ref.clone());
            let group = picked_group(&groups, never);
            let added = filters.added_mods.iter().filter(|m| !m.disabled && Some(home(m, &groups)) == group)
                .map(|m| with.list.find(&m.trade_id, &m.stat_ref).map_or(m.stat_ref.clone(), |c| c.stat_ref.clone()));
            for r in mine.chain(added) { if !to.contains(&r) { to.push(r) } }
        }
        t.exclude_not = !t.not.is_empty();
        t.many = many(stats).map(is_many);
        t.corrupted = filters.corrupted.map(|c| corrupted_word(c.search).to_owned());
        t
    }
    /// The search as a farming button of its own, in use. `ms`: the time, for its id.
    pub fn save_farm(&mut self, at: &At, with: &With, set: &mut MapMods, name: &str, ms: u64) {
        let farms = set.farms_mut(at.data.is_poe2());
        let name = if name.trim().is_empty() { farms.next_template_name() } else { name.trim().to_owned() };
        let t = self.as_template(at, with, format!("t{}", base36(ms)), name);
        self.board.lit = Some(t.id.clone());
        farms.save_template(t);
    }
    /// "Replace with current search" on a farming button.
    pub fn replace_farm(&mut self, at: &At, with: &With, set: &mut MapMods, id: &str) {
        let poe2 = at.data.is_poe2();
        let goal = Goal::of(poe2).iter().find(|g| g.id() == id).copied();
        let farms = set.farms_mut(poe2);
        let Some(name) = goal.map(|g| g.label().to_owned()).or_else(|| farms.farm_templates.iter().find(|t| t.id == id).map(|t| t.name.clone())) else { return };
        if let Some(g) = goal { farms.goal = g }
        farms.save_template(self.as_template(at, with, id.to_owned(), name));
        self.board.lit = Some(id.to_owned());
    }

    // ---- numbers ----

    pub fn press_tile(&mut self, at: &mut At, label: &str) {
        let poe2 = at.data.is_poe2();
        // Made with a min of 1, which finds every map: a number worth asking for.
        if let Some(f) = prop_mut(at.stats(), label).filter(|f| f.map_extra && f.disabled) && let Some(r) = &mut f.roll && r.min.is_none_or(|m| m <= 1.) { r.min = Some(gentle(label, poe2)) }
        self.toggle_prop(at, label);
    }
    pub fn toggle_many(&mut self, at: &mut At) {
        let Some(f) = many_mut(at.stats()) else { return };
        let on = !is_many(f);
        set_many(f, on);
        // Only corrupting gives a map more than six.
        if on && let Some(c) = &mut at.preset.filters.corrupted && c.search == CorruptedSearch::NotCorrupted { c.search = CorruptedSearch::Any }
    }

    // ---- mods ----

    /// Where a mod of the list is now.
    pub fn state_of_mod(&self, at: &At, m: &MapMod) -> State {
        let poe2 = at.data.is_poe2();
        if let Some(s) = rows(&at.preset.stats).filter(|f| is_own_mod(f, poe2) && share(&f.trade_id, &m.trade_id)).map(state_of).find(|s| *s != State::Any) { return s }
        let f = &at.preset.filters;
        let groups = groups_of(f);
        let of = |never| picked_group(&groups, never);
        f.added_mods.iter().filter(|a| !a.disabled && share(&a.trade_id, &m.trade_id)).find_map(|a| {
            let id = Some(home(a, &groups));
            if id == of(false) { Some(State::Has) } else if id == of(true) { Some(State::Not) } else { None }
        }).unwrap_or(State::Any)
    }
    fn put(&mut self, at: &mut At, m: &MapMod, never: bool) {
        let f = &mut at.preset.filters;
        let group = need_group(f, never);
        f.added_mods.push(AddedMod {
            stat_ref: m.stat_ref.clone(), group, weight: None, kind: AddedModKind::Explicit, trade_id: m.trade_id.clone(), options: vec![], min: None, max: None, disabled: false, before_not: None, reversed: false,
        });
    }
    /// A mod of the list goes to Must have or Never, or with `Any` out of both.
    pub fn set_mod(&mut self, at: &mut At, m: &MapMod, state: State) {
        let poe2 = at.data.is_poe2();
        let mine = rows(&at.preset.stats).find(|f| is_own_mod(f, poe2) && share(&f.trade_id, &m.trade_id)).map(|f| f.id);
        if let Some(id) = mine { return self.move_pick(at, Pick::Own(id), state) }
        let f = &at.preset.filters;
        let groups = groups_of(f);
        let ours = [picked_group(&groups, false), picked_group(&groups, true)];
        let have = f.added_mods.iter().position(|a| share(&a.trade_id, &m.trade_id) && ours.contains(&Some(home(a, &groups))));
        match (have, state) {
            (Some(i), _) => self.move_pick(at, Pick::Added(i), state),
            (None, State::Any) => {}
            (None, _) => self.put(at, m, state == State::Not),
        }
    }
    /// A picked mod goes to Must have, Never, or out of the search.
    pub fn move_pick(&mut self, at: &mut At, pick: Pick, state: State) {
        match pick {
            Pick::Own(id) => { self.board.own.retain(|o| o.0 != id); self.set_state(at, id, state) }
            Pick::Added(i) => {
                let f = &mut at.preset.filters;
                let Some(m) = f.added_mods.get_mut(i) else { return };
                m.disabled = false;
                self.board.added.retain(|a| *a != m.trade_id);
                if state == State::Any { f.added_mods.remove(i); } else { let to = need_group(f, state == State::Not); move_to(f, i, to) }
                drop_empty(f);
            }
        }
    }
    /// "My unwanted mods": every mod rated Unwanted goes to Never.
    pub fn never_unwanted(&mut self, at: &mut At, with: &With, set: &MapMods) {
        for m in with.list.mods.iter().filter(|m| with.list.rating(m, set) == Rating::Deadly) { self.set_mod(at, m, State::Not) }
    }

    // ---- the facts ----

    /// What to draw, after a change.
    pub fn board(&mut self, at: &At, with: &With, set: &MapMods) -> Facts {
        let poe2 = at.data.is_poe2();
        let (by_name, bulk) = (is_by_name(at), at.is_bulk());
        let own = self.own(at, with, set);
        let stats = &at.preset.stats;
        let filters = &at.preset.filters;

        let farms = set.farms(poe2);
        let lit = self.board.lit.clone().filter(|id| id.starts_with("goal-") || farms.farm_templates.iter().any(|t| t.id == *id)).unwrap_or_else(|| in_use(farms, poe2));
        let saved = |id: &str| farms.farm_templates.iter().find(|t| t.id == id);
        let mut buttons: Vec<Farm> = Goal::of(poe2).iter().map(|g| {
            let mine = saved(g.id());
            let title = mine.map_or_else(|| g.title().to_owned(), |t| describe(t, with));
            Farm { id: g.id().into(), name: g.label().into(), goal: Some(*g), changed: mine.is_some(), on: lit == g.id(), title }
        }).collect();
        // PoE 2's built-in ones are gone: one that was saved over is a saved search like the others.
        buttons.extend(farms.farm_templates.iter().filter(|t| poe2 || !t.id.starts_with("goal-")).map(|t| Farm { id: t.id.clone(), name: t.name.clone(), goal: None, changed: false, on: lit == t.id, title: describe(t, with) }));

        let tile = |label: &'static str| {
            let f = prop(stats, label)?;
            let own = (!f.map_extra).then(|| f.roll.as_ref().map(|r| r.value)).flatten().or((poe2 && !by_name && label == "Revives").then_some(0.));
            Some(Tile { label, value: own, filter: Some(f.id), on: !f.disabled, min: min_of(f), title: tile_title(label, !f.disabled) })
        };
        let mut tiles: Vec<Tile> = if poe2 { &TILES_2 } else { &TILES_1 }.iter().filter_map(|l| tile(l)).collect();
        if !poe2 { tiles.extend(MORE_1.iter().filter_map(|l| tile(l)).filter(|t| t.on || t.value.is_some())) }

        let groups = groups_of(filters);
        let mut out = Facts {
            by_name, bulk, farms: if bulk { vec![] } else { buttons }, threads: !poe2 && !bulk && !tiles.iter().any(|t| t.label == "Threads") && prop(stats, "Threads").is_some(),
            tiles: if bulk { vec![] } else { tiles },
            must: vec![], never: vec![], own: vec![], kinds: None, many: many(stats).filter(|_| !bulk).map(is_many), base: None, unwanted: (0, 0), groups: vec![],
            owned: rows(stats).filter(|f| f.stat_ref == MANY || label_of(f).is_some() || is_own_mod(f, poe2)).map(|f| f.id).chain(own.spare).collect(),
        };
        let mut has_own = false;
        for r in own.rows {
            let state = match r.pick { Some(Pick::Own(id)) => rows(stats).find(|f| f.id == id).map_or(State::Any, state_of), _ => State::Any };
            has_own |= r.pick.is_some();
            match state { State::Has => out.must.push(r), State::Not => out.never.push(r), State::Any => out.own.push(r) }
        }
        let (must, never) = (picked_group(&groups, false), picked_group(&groups, true));
        for (i, m) in filters.added_mods.iter().enumerate().filter(|(_, m)| !m.disabled) {
            let group = Some(home(m, &groups));
            let to = if group == must { &mut out.must } else if group == never { &mut out.never } else { continue };
            let known = with.list.find(&m.trade_id, &m.stat_ref);
            to.push(Row {
                pick: Some(Pick::Added(i)), text: known.map_or(m.stat_ref.clone(), |k| k.text.clone()), gives: known.map_or(String::new(), |k| k.gives.clone()),
                key: known.map(|k| k.key.clone()), rating: known.map_or(Rating::Ok, |k| with.list.rating(k, set)), rare_only: false, any_of: None,
            });
        }
        out.groups = groups.iter().filter(|g| Some(g.id) != must && Some(g.id) != never).cloned().collect();
        let bad: Vec<&MapMod> = with.list.mods.iter().filter(|m| with.list.rating(m, set) == Rating::Deadly).collect();
        out.unwanted = (bad.len(), bad.iter().filter(|m| self.state_of_mod(at, m) != State::Not).count());
        if rows(stats).any(|f| f.map_kind.is_some()) {
            let kind = Kind::of(at.item);
            let choices = kind.choices();
            let shown = Self::current_kind(at, &choices);
            let title = format!("{}\n[[Click]] to pick another kind", shown.map_or("Your pick of influences".to_owned(), |i| if choices[i].key == "any" { "Searches maps of every kind".into() } else { format!("Searches only {} maps", choices[i].label) }));
            out.kinds = Some(KindFacts { own: if by_name { String::new() } else { kind.key() }, current: shown.map(|i| choices[i].key.clone()), shown, citadel: kind.citadel, title, choices });
        }
        if !by_name && !bulk && (has_own || out.tiles.iter().any(|t| t.value.is_some())) { out.base = Some(self.base(at)) }
        out
    }
}
fn is_own_mod(f: &StatFilter, poe2: bool) -> bool {
    if poe2 { f.stat_ref != MANY && label_of(f).is_none() } else { is_line(f) && family(f).is_none() }
}
fn set_many(f: &mut StatFilter, on: bool) {
    f.disabled = !on;
    if on && let Some(r) = &mut f.roll { (r.min, r.max) = (Some(r.min.unwrap_or(0.).max(MANY_MODS)), None) }
}
/// A template's min on a map's own number.
pub fn template_min(pct: f64, value: f64) -> f64 { rounded(value * pct / 100.).min(value).max(0.) }
/// What a saved button asks for.
fn describe(t: &Template, with: &With) -> String {
    let name = |l: &String| {
        let label = super::strip::PROPS.iter().map(|p| p.0).find(|p| p == l).map_or_else(|| l.clone(), |p| tile_name(p).to_owned());
        match t.min.get(l) { Some(m) => format!("{label} {}+", num(*m)), None => label }
    };
    let text = |r: &String| with.list.mods.iter().find(|m| m.stat_ref == *r).map_or(r.clone(), |m| m.text.replace('\n', ", "));
    let list = |head: &str, all: Vec<String>| (!all.is_empty()).then(|| format!("{head}: {}", all.join("; ")));
    let some = |all: &Vec<String>| {
        let mut out: Vec<String> = all.iter().take(5).map(text).collect();
        if all.len() > 5 { out.push(format!("and {} more", all.len() - 5)) }
        out
    };
    let parts = [list("Numbers", t.on.iter().map(name).collect()), list("Must Have", some(&t.has)), list("Never", some(&t.not)), (t.many == Some(true)).then(|| "8 Mods or More".to_owned())];
    let all: Vec<String> = parts.into_iter().flatten().collect();
    if all.is_empty() { "Asks for no number or mod".into() } else { all.join("\n") }
}
/// With nothing found, the number to lower first: the one asked for furthest over what the map has, else over what's usual.
pub fn lower_first(tiles: &[Tile], poe2: bool) -> Option<&Tile> {
    let over = |t: &Tile| t.min.unwrap_or(0.) / t.value.filter(|v| *v > 0.).unwrap_or_else(|| gentle(t.label, poe2));
    tiles.iter().filter(|t| t.on && t.min.is_some_and(|m| m > 0.)).max_by(|a, b| over(a).total_cmp(&over(b)))
}
/// Whether no map at the tier asked for has eight mods.
pub fn never_many(f: &ItemFilters, poe2: bool) -> bool { poe2 && f.map_tier.is_some_and(|t| !t.disabled && t.value >= TOP_TIER) }
