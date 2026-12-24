//! What Map mods' strip does to a map's search: the numbers, the kind, each
//! mod's Any / Has / Not, the farming goal and templates, and Base map
//! (TypeScript's MapModStrip.vue, goal-chips.ts, goal.ts, map-kind.ts).
use super::check::{MapCheck, Verdict, is_map_like};
use super::settings::{Goal, MapMods, Rating, Template};
use super::{State, count, num, rounded};
use crate::add::{groups_of, home};
use crate::filters::pseudo::maps::{KIND_FAMILIES, own_option};
use crate::filters::types::*;
use std::collections::{HashMap, HashSet};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::ModifierMechanic;
use woke_core::{GameData, js};

/// Each number's label and the row that searches it.
pub const PROPS: [(&str, &str); 8] = [
    ("Drops", "item.map_atlas_drops"),
    ("Quant", "item.map_item_quantity"),
    ("Rarity", "item.map_item_rarity"),
    ("Pack", "item.map_pack_size"),
    ("Currency", "pseudo.pseudo_map_more_currency_drops"),
    ("Threads", "pseudo.pseudo_map_more_scarab_drops"),
    ("Maps", "pseudo.pseudo_map_more_map_drops"),
    ("Div cards", "pseudo.pseudo_map_more_card_drops"),
];
fn label_of(f: &StatFilter) -> Option<&'static str> {
    let id = f.trade_id.first()?;
    PROPS.iter().find(|(_, p)| p == id).map(|(l, _)| *l)
}
fn raises(label: &str) -> &'static str {
    match label {
        "Drops" => "Atlas Drops raises Maps, Threads and league resources found (Splinters, Hiveblood, Lifeforce), not currency. It also counts as Item Rarity.",
        "Quant" => "Item Quantity: more items of every kind (old maps and charts only).",
        "Rarity" => "Item Rarity makes drops better: higher rarity means better currency from monsters, and more magic, rare and unique items.",
        "Pack" => "Pack size: more monsters, so more of everything.",
        "Currency" => "T17 bonus: more currency items dropped.",
        "Threads" => "T17 bonus: more Threads dropped.",
        "Maps" => "T17 bonus: more maps dropped.",
        _ => "T17 bonus: more divination cards dropped.",
    }
}

impl Goal {
    pub const ALL: [Goal; 3] = [Goal::Currency, Goal::Atlas, Goal::Any];
    pub fn label(self) -> &'static str {
        match self { Goal::Currency => "Currency", Goal::Atlas => "Maps & Threads", Goal::Any => "Any" }
    }
    pub fn title(self) -> &'static str {
        match self {
            Goal::Currency => "Farming currency: Rarity, Pack size and More Currency start on. Remembered for the next maps.",
            Goal::Atlas => "Farming maps and Threads: Atlas Drops, Pack size, More Maps and More Threads start on. Remembered for the next maps.",
            Goal::Any => "No goal: the numbers start as they always did.",
        }
    }
    fn on(self) -> &'static [&'static str] {
        match self {
            Goal::Any => &["Drops", "Rarity", "Pack", "Currency", "Threads", "Div cards"],
            Goal::Currency => &["Rarity", "Pack", "Currency"],
            Goal::Atlas => &["Drops", "Pack", "Threads", "Maps"],
        }
    }
    /// The numbers ringed for it.
    fn keys(self) -> &'static [&'static str] { if self == Goal::Any { &[] } else { self.on() } }
    /// Whether a number starts off; `None`: as made.
    fn turns_off(self, label: &str) -> Option<bool> { (label != "Quant").then(|| !self.on().contains(&label)) }
    /// Whether a number the map hasn't got shows as an off tile; `None`: no goal decides it.
    fn shows_extra(self, label: &str) -> Option<bool> {
        ["Currency", "Threads", "Maps"].contains(&label).then(|| self != Goal::Any && self.on().contains(&label))
    }
}

// ------------------------------------------------------------ the map's kind

#[derive(Debug, Clone, PartialEq)]
pub struct KindChoice {
    pub key: String,
    pub label: String,
    /// Elder or Shaper, Citadel, Originator, as `MapKindRow::pick`.
    picks: [String; 3],
}
impl KindChoice {
    pub fn is_wide(&self) -> bool { self.key == "any" || self.key == "any-originator" }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind { elder: Option<u32>, pub citadel: Option<u32>, originator: bool }
impl Kind {
    pub fn of(item: &ParsedItem) -> Kind {
        let own = |i: usize| own_option(item, &KIND_FAMILIES[i]);
        Kind { elder: own(0), citadel: own(1), originator: own(2).is_some() }
    }
    pub fn key(self) -> String {
        let base = match (self.elder, self.citadel) { (Some(2), _) => "elder", (Some(1), _) => "shaper", (_, Some(_)) => "citadel", _ => "normal" };
        format!("{base}{}", if self.originator { " Originator" } else { "" })
    }
    /// The menu: each kind without the Originator, then with it.
    pub fn choices(self) -> Vec<KindChoice> {
        let citadel = self.citadel.map_or("has:1,2,3,4".to_owned(), |c| format!("has:{c}"));
        let conqueror = match self.citadel { Some(1) => "Baran", Some(2) => "Veritania", Some(3) => "Al-Hezmin", Some(4) => "Drox", _ => "Conqueror" };
        let mut out = Vec::new();
        for (key, label, elder, citadel) in [
            ("normal", "Normal", "not", "not"), ("elder", "Elder", "has:2", "not"),
            ("shaper", "Shaper", "has:1", "not"), ("citadel", conqueror, "not", citadel.as_str()),
        ] {
            let with = |key: String, label: String, orig: &str| KindChoice { key, label, picks: [elder.into(), citadel.into(), orig.into()] };
            out.push(with(key.into(), label.into(), "not"));
            out.push(with(format!("{key} Originator"), if key == "normal" { "Originator".into() } else { format!("{label} Originator") }, "has"));
        }
        let any = |key: &str, label: &str, orig: &str| KindChoice { key: key.into(), label: label.into(), picks: ["off".into(), "off".into(), orig.into()] };
        out.push(any("any-originator", "Any Originator", "has"));
        out.push(any("any", "Any kind", "off"));
        out
    }
}
fn family(f: &StatFilter) -> Option<usize> {
    let kind = f.map_kind.as_ref()?;
    KIND_FAMILIES.iter().position(|k| k.name == kind.family)
}

// ------------------------------------------------------------ rows

fn rows(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    stats.iter().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None })
}
fn rows_mut(stats: &mut [FilterOrGroup]) -> impl Iterator<Item = &mut StatFilter> {
    stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None })
}
fn row_mut(stats: &mut [FilterOrGroup], id: RowId) -> Option<&mut StatFilter> { rows_mut(stats).find(|f| f.id == id) }
fn prop<'a>(stats: &'a [FilterOrGroup], label: &str) -> Option<&'a StatFilter> { rows(stats).find(|f| label_of(f) == Some(label)) }
fn prop_mut<'a>(stats: &'a mut [FilterOrGroup], label: &str) -> Option<&'a mut StatFilter> { rows_mut(stats).find(|f| label_of(f) == Some(label)) }
fn is_line(f: &StatFilter) -> bool { f.map_mod || f.map_line }
fn min_of(f: &StatFilter) -> Option<f64> { f.roll.as_ref()?.min }
pub fn state_of(f: &StatFilter) -> State { if f.disabled { State::Any } else if f.not { State::Not } else { State::Has } }
fn is_any_of(f: &StatFilter) -> bool { f.trade_id.len() > 1 }
fn is_rare_only(f: &StatFilter) -> bool { f.tag == FilterTag::Mechanic(ModifierMechanic::RareOnly) }
fn starts(text: &str, with: &str) -> bool { text.get(..with.len()).is_some_and(|t| t.eq_ignore_ascii_case(with)) }
/// The influence is what the map is: Base map never touches it.
fn is_identity(f: &StatFilter) -> bool {
    let citadel = || {
        let rest = f.stat_ref.get("Map contains ".len()..)?;
        let (name, rest) = rest.split_once(' ')?;
        Some(!name.is_empty() && starts(rest, "Citadel"))
    };
    let t = &f.stat_ref;
    starts(t, "Area is influenced by") || starts(t, "Map is occupied by") || (starts(t, "Map contains ") && citadel() == Some(true))
}
/// The rows Base map unticks: all but the map's lines, its kind and its influence.
fn is_plain(s: &FilterOrGroup) -> bool {
    match s { FilterOrGroup::Group(_) => true, FilterOrGroup::Row(f) => !is_line(f) && f.map_kind.is_none() && !is_identity(f) }
}
/// Never past the map's own number, or the search leaves this map out.
fn clamp_min(f: &StatFilter, n: f64) -> f64 {
    let own = f.roll.as_ref().map_or(0., |r| r.value);
    if f.map_extra { n.max(0.) } else { n.max(0.).min(own) }
}
fn turn(f: &mut StatFilter, on: bool) {
    f.disabled = !on;
    // An added number with no minimum would search nothing: at least 1.
    if on && f.map_extra && let Some(r) = &mut f.roll { r.min = r.min.or(Some(1.)) }
}
/// A template's min on a map's own number.
pub fn template_min(pct: f64, value: f64) -> f64 { rounded(value * pct / 100.).min(value).max(0.) }

/// The rows the strip stands in for, and those the list never shows on a map.
pub fn owned(stats: &[FilterOrGroup], strip: bool) -> HashSet<RowId> {
    rows(stats).filter(|f| {
        f.room_strip || f.valdo_void || f.map_kind.is_some() || f.map_extra
            || (strip && (is_line(f) || label_of(f).is_some() || KIND_FAMILIES.iter().any(|k| f.trade_id.first().is_some_and(|id| id == k.id))))
    }).map(|f| f.id).collect()
}
pub fn is_shown(item: &ParsedItem, set: &MapMods) -> bool {
    set.on && set.strip_on_price_check && is_map_like(item) && !item.is_unidentified && item.map_completion_reward.is_none()
}

// ------------------------------------------------------------ what it shows

#[derive(Debug, Clone, PartialEq)]
pub struct AnyOfBox { pub label: String, pub on: bool, pub title: String }
#[derive(Debug, Clone, PartialEq)]
pub struct ModRow {
    pub text: String,
    pub matcher: String,
    pub rating: Rating,
    /// Rated by Map mods; else a line it skips.
    pub rated: bool,
    pub filter: Option<RowId>,
    pub state: State,
    pub rare_only: bool,
    pub any_of: Option<AnyOfBox>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub label: &'static str,
    /// `None`: not on this map.
    pub value: Option<f64>,
    /// `None`: the bulk search has no such row.
    pub filter: Option<RowId>,
    pub on: bool,
    pub min: Option<f64>,
    pub goal_key: bool,
    pub faded: bool,
    pub title: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct KindFacts {
    pub choices: Vec<KindChoice>,
    pub own: String,
    pub current: Option<String>,
    /// The choice its button names.
    pub shown: Option<usize>,
    pub citadel: Option<u32>,
    pub title: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Exclude { pub on: bool, pub title: String }
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateButton { pub id: String, pub name: String, pub on: bool, pub title: String }
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    /// `None`: a mod couldn't be read.
    pub tone: Option<Verdict>,
    pub badge: &'static str,
    pub headline: &'static str,
    pub juice: Option<f64>,
    pub summary: String,
    pub picked: String,
    /// The Farming row shows.
    pub farming: bool,
    /// `None` while a template is in use.
    pub goal: Option<Goal>,
    pub templates: Vec<TemplateButton>,
    pub exclude: Option<Exclude>,
    pub kinds: Option<KindFacts>,
    pub has_filters: bool,
    pub base_only: bool,
    pub base_title: &'static str,
    pub tiles: Vec<Tile>,
    /// Numbers for the + menu.
    pub extra_off: Vec<&'static str>,
    pub rows: Vec<ModRow>,
}

struct Snapshot { preset: &'static str, on: Vec<RowId>, mods: Vec<(RowId, State)>, added: Vec<AddedMod>, exclude: bool }

/// What the strip remembers while a check is open.
#[derive(Default)]
pub struct Strip {
    /// The mods in the order first shown: a rating never moves a row.
    order: Vec<String>,
    /// Presets the goal has set once: clicks after that are kept.
    applied: HashSet<&'static str>,
    /// The roll range each row was made with, for when Has follows Not.
    made: HashMap<(&'static str, RowId), (Option<f64>, Option<f64>)>,
    cleared: Option<Snapshot>,
    exclude_paused: bool,
}

/// What every step works on.
pub struct At<'a> { pub data: &'a GameData, pub item: &'a ParsedItem, pub check: &'a MapCheck, pub preset: &'a mut FilterPreset }
impl At<'_> {
    fn is_map(&self) -> bool { self.item.category == Some(ItemCategory::Map) }
    fn is_bulk(&self) -> bool { self.preset.id == "filters.preset_bulk" }
    fn stats(&mut self) -> &mut Vec<FilterOrGroup> { &mut self.preset.stats }
}

impl Strip {
    fn mod_rows(&mut self, at: &At) -> Vec<ModRow> {
        let mut used = HashSet::new();
        let stats = &at.preset.stats;
        let row = |f: Option<&StatFilter>, text: &str, matcher: &str, rating: Rating, rated: bool| ModRow {
            text: text.to_owned(), matcher: matcher.to_owned(), rating, rated,
            filter: f.map(|f| f.id), state: f.map_or(State::Any, state_of), rare_only: f.is_some_and(is_rare_only),
            any_of: f.and_then(|f| {
                let any = f.any_of.as_ref()?;
                let (on, n, label) = (is_any_of(f), any.ids.len(), &any.label);
                let title = if on { format!("Ticked: Has and Not count any {label} (all {n} kinds). Untick to count only this one.") }
                    else { format!("Unticked: Has and Not count only this {label}. Tick to count any of the {n} kinds.") };
                Some(AnyOfBox { label: any.label.clone(), on, title })
            }),
        };
        let mut rated: Vec<ModRow> = at.check.mods.iter().map(|m| {
            let says = |f: &StatFilter| f.stat_ref == m.matcher || f.sources.iter().any(|s| s.stat.stat.matchers.iter().any(|w| w.string == m.matcher));
            let f = rows(stats).find(|f| f.map_mod && !used.contains(&f.id) && says(f));
            used.extend(f.map(|f| f.id));
            row(f, &m.text, &m.matcher, m.rating, true)
        }).collect();
        for r in &rated { if !self.order.contains(&r.matcher) { self.order.push(r.matcher.clone()) } }
        rated.sort_by_key(|r| self.order.iter().position(|m| *m == r.matcher));
        let mut out: Vec<ModRow> = rows(stats).filter(|f| is_line(f) && !used.contains(&f.id)).map(|f| row(Some(f), &f.text, &f.stat_ref, Rating::Ok, false)).collect();
        out.append(&mut rated);
        out
    }

    pub fn set_state(&mut self, at: &mut At, id: RowId, state: State) {
        let key = (at.preset.id, id);
        let Some(f) = row_mut(at.stats(), id) else { return };
        f.disabled = state == State::Any;
        f.not = state == State::Not;
        if let Some(r) = &mut f.roll {
            let made = *self.made.entry(key).or_insert((r.min, r.max));
            (r.min, r.max) = if state == State::Not { (None, None) } else { made };
        }
    }
    pub fn toggle_any_of(&mut self, at: &mut At, id: RowId) {
        let Some(f) = row_mut(at.stats(), id) else { return };
        let on = is_any_of(f);
        if let Some(any) = &f.any_of { f.trade_id = if on { any.exact.clone() } else { any.ids.clone() } }
    }

    pub fn toggle_prop(&mut self, at: &mut At, label: &str) {
        if let Some(f) = prop_mut(at.stats(), label) { let on = f.disabled; turn(f, on) }
    }
    pub fn add_extra(&mut self, at: &mut At, label: &str) {
        if let Some(f) = prop_mut(at.stats(), label) { turn(f, true) }
    }
    /// The wheel moves the min and turns the number on. False: nothing changed.
    pub fn wheel(&mut self, at: &mut At, label: &str, up: bool) -> bool {
        let Some(f) = prop_mut(at.stats(), label) else { return false };
        // A number the map hasn't got turns on only with a click.
        if f.roll.is_none() || (f.map_extra && f.disabled) { return false }
        let now = min_of(f).or(f.roll.as_ref().map(|r| r.value)).unwrap_or(0.);
        let to = clamp_min(f, now + if up { 1. } else { -1. });
        if let Some(r) = &mut f.roll { r.min = Some(to) }
        f.disabled = false;
        true
    }
    /// A typed min; empty searches any amount. What the box then shows.
    pub fn type_min(&mut self, at: &mut At, label: &str, n: Option<f64>) -> Option<f64> {
        let f = prop_mut(at.stats(), label)?;
        let to = n.filter(|n| n.is_finite()).map(|n| clamp_min(f, js::round(n))).or(f.map_extra.then_some(1.));
        f.roll.as_mut()?.min = to;
        to
    }

    pub fn pick_kind(&mut self, at: &mut At, key: &str) {
        let Some(c) = Kind::of(at.item).choices().into_iter().find(|c| c.key == key) else { return };
        for f in rows_mut(at.stats()) {
            if let Some(i) = family(f) {
                f.disabled = c.picks[i] == "off";
                if let Some(k) = &mut f.map_kind { k.pick = c.picks[i].clone() }
            } else if f.map_line && starts(&f.stat_ref, "Map is occupied by") {
                // A guardian comes only with the Elder: another kind would find nothing.
                f.disabled = c.picks[0] != "has:2";
            }
        }
    }

    fn current_kind(at: &At, choices: &[KindChoice]) -> Option<usize> {
        let fits = |c: &KindChoice| rows(&at.preset.stats).all(|f| family(f).is_none_or(|i| {
            let pick = f.map_kind.as_ref().map_or("off", |k| k.pick.as_str());
            c.picks[i] == if f.disabled { "off" } else { pick }
        }));
        choices.iter().position(fits)
    }

    // ---------------------------------------- goals and templates

    fn apply_goal(&mut self, at: &mut At, goal: Goal, kept: &dyn Fn(&StatFilter) -> bool) {
        for (label, _) in &at.check.props {
            if let Some(off) = goal.turns_off(label) && let Some(f) = prop_mut(&mut at.preset.stats, label) && !kept(f) { f.disabled = off }
        }
        for f in rows_mut(at.stats()).filter(|f| f.map_extra) {
            if label_of(f).and_then(|l| goal.shows_extra(l)) == Some(false) && !kept(f) { f.disabled = true }
        }
    }
    fn apply_template(&mut self, at: &mut At, t: &Template, kept: &dyn Fn(&StatFilter) -> bool) {
        let on = |l: &str| t.on.iter().any(|o| o == l);
        for (label, _) in &at.check.props {
            let Some(f) = prop_mut(&mut at.preset.stats, label) else { continue };
            if !kept(f) { f.disabled = !on(label) }
            if !f.disabled && let (Some(pct), Some(r)) = (t.min_pct.get(*label), &mut f.roll) { r.min = Some(template_min(*pct, r.value)) }
        }
        for f in rows_mut(at.stats()).filter(|f| f.map_extra) {
            let Some(label) = label_of(f) else { continue };
            // Saved before a goal stopped turning these on by itself, a min of 1 may be the goal's: left off.
            let min = t.extra_min.get(label).copied().filter(|m| on(label) && (t.extra_v == Some(2) || *m > 1.));
            f.disabled = min.is_none();
            if let (Some(m), Some(r)) = (min, &mut f.roll) { r.min = Some(m) }
        }
        if let Some(kind) = &t.kind && rows(&at.preset.stats).any(|f| f.map_kind.is_some()) {
            let key = if kind == "own" { Kind::of(at.item).key() } else { kind.clone() };
            self.pick_kind(at, &key);
        }
        let not: Vec<RowId> = rows(&at.preset.stats).filter(|f| f.map_mod && t.not.contains(&f.stat_ref)).map(|f| f.id).collect();
        for id in not { self.set_state(at, id, State::Not) }
    }
    /// Sets a new set of filters to what you farm, once. `kept`: rows with an
    /// Always or Never tick of yours.
    pub fn start(&mut self, at: &mut At, set: &MapMods, kept: &dyn Fn(&StatFilter) -> bool) {
        if !at.is_map() || !self.applied.insert(at.preset.id) { return }
        let is_sentinel = |t: &str| t.split_once("buried ").and_then(|(_, r)| r.split_once(' ')).is_some_and(|(_, r)| r.starts_with("Sentinel"));
        // Rare-only content adds to a map's worth: it starts Has, unless rated Bad or Care.
        let wanted: Vec<RowId> = self.mod_rows(at).into_iter()
            .filter(|r| r.rare_only && r.rating >= Rating::Good && !is_sentinel(&r.text)).filter_map(|r| r.filter)
            .filter(|id| rows(&at.preset.stats).any(|f| f.id == *id && f.map_mod && f.disabled && !kept(f))).collect();
        for id in wanted { self.set_state(at, id, State::Has) }
        if let Some(t) = set.template() { self.apply_template(at, &t.clone(), kept) }
        else if set.goal != Goal::Any { self.apply_goal(at, set.goal, kept) }
    }
    pub fn set_goal(&mut self, at: &mut At, set: &mut MapMods, goal: Goal, kept: &dyn Fn(&StatFilter) -> bool) {
        self.leave_base(at, set);
        (set.farm_template, set.goal) = (None, goal);
        self.apply_goal(at, goal, kept);
    }
    pub fn pick_template(&mut self, at: &mut At, set: &mut MapMods, id: &str, kept: &dyn Fn(&StatFilter) -> bool) {
        let Some(t) = set.farm_templates.iter().find(|t| t.id == id).cloned() else { return };
        self.leave_base(at, set);
        set.farm_template = Some(t.id.clone());
        self.apply_template(at, &t, kept);
    }
    /// The strip's picks as a template, kept in `set` and in use. `ms`: the time, for its id.
    pub fn save(&mut self, at: &At, set: &mut MapMods, name: &str, ms: u64) {
        let name = if name.trim().is_empty() { set.next_template_name() } else { name.trim().to_owned() };
        let mut t = Template { id: format!("t{}", base36(ms)), extra_v: Some(2), ..Default::default() };
        let stats = &at.preset.stats;
        for (label, _) in &at.check.props {
            let Some(f) = prop(stats, label).filter(|f| !f.disabled) else { continue };
            t.on.push((*label).to_owned());
            if let Some(r) = &f.roll && let Some(min) = r.min && r.value > 0. { t.min_pct.insert((*label).to_owned(), rounded(min / r.value * 1000.) / 10.); }
        }
        for f in rows(stats).filter(|f| f.map_extra && !f.disabled) {
            let Some(label) = label_of(f) else { continue };
            t.on.push(label.to_owned());
            if let Some(min) = min_of(f) { t.extra_min.insert(label.to_owned(), min); }
        }
        let kind = Kind::of(at.item);
        let choices = kind.choices();
        t.kind = Self::current_kind(at, &choices).map(|i| if choices[i].key == kind.key() { "own".into() } else { choices[i].key.clone() });
        let here: Vec<&StatFilter> = rows(stats).filter(|f| f.map_mod).collect();
        t.not = here.iter().filter(|f| state_of(f) == State::Not).map(|f| f.stat_ref.clone()).collect();
        // Over a template with Exclude on: its Not mods this map hasn't got stay.
        if let Some(prev) = set.farm_templates.iter().find(|o| o.name == name && o.exclude_not) {
            t.exclude_not = true;
            for r in &prev.not { if !t.not.contains(r) && !here.iter().any(|f| f.stat_ref == *r) { t.not.push(r.clone()) } }
        }
        let mut seen = HashSet::new();
        t.not.retain(|r| seen.insert(r.clone()));
        t.name = name;
        set.save_template(t);
    }

    fn exclude_on(&self, set: &MapMods) -> bool { !self.exclude_paused && set.template().is_some_and(|t| t.exclude_not) }
    pub fn toggle_exclude(&mut self, set: &mut MapMods) {
        let Some(id) = set.template().map(|t| t.id.clone()) else { return };
        let Some(t) = set.farm_templates.iter_mut().find(|t| t.id == id) else { return };
        if std::mem::take(&mut self.exclude_paused) && t.exclude_not { return }
        t.exclude_not = !t.exclude_not;
    }
    /// The template's Not mods this map hasn't got, in the search's Not group.
    fn template_not(&self, at: &At, set: &MapMods) -> Vec<TemplateNotMod> {
        let Some(t) = set.template().filter(|_| self.exclude_on(set) && !at.is_bulk() && at.is_map()) else { return vec![] };
        let here = |r: &str| rows(&at.preset.stats).any(|f| f.map_mod && f.stat_ref == r);
        t.not.iter().filter(|r| !here(r)).filter_map(|r| {
            let mut ids: Vec<String> = Vec::new();
            for s in at.data.stat_by_ref(r).map(|s| s.into_stats()).unwrap_or_default().iter().filter(|s| s.ref_ == *r) {
                for id in s.trade.ids.get("explicit").into_iter().flatten() { if !ids.contains(id) { ids.push(id.clone()) } }
            }
            (!ids.is_empty()).then(|| TemplateNotMod { stat_ref: r.clone(), trade_id: ids })
        }).collect()
    }

    // ---------------------------------------- Base map

    fn is_base(&self, at: &At, set: &MapMods) -> bool {
        at.preset.stats.iter().filter(|s| is_plain(s)).all(|s| s.head().disabled)
            && rows(&at.preset.stats).filter(|f| is_line(f) && !is_identity(f)).all(|f| f.disabled)
            && at.preset.filters.added_mods.iter().all(|m| m.disabled)
            && !self.exclude_on(set)
    }
    fn leave_base(&mut self, at: &mut At, set: &MapMods) {
        if self.cleared.is_some() && self.is_base(at, set) { self.toggle_base(at, set) }
    }
    /// Unticks everything but what the map is; a second time brings it back.
    pub fn toggle_base(&mut self, at: &mut At, set: &MapMods) {
        if !self.is_base(at, set) {
            let stats = &at.preset.stats;
            let s = Snapshot {
                preset: at.preset.id,
                on: stats.iter().filter(|s| is_plain(s) && !s.head().disabled).map(|s| s.head().id).collect(),
                mods: rows(stats).filter(|f| is_line(f) && !is_identity(f) && !f.disabled).map(|f| (f.id, state_of(f))).collect(),
                added: at.preset.filters.added_mods.iter().filter(|m| !m.disabled).cloned().collect(),
                exclude: self.exclude_on(set),
            };
            for f in at.stats().iter_mut().filter(|f| is_plain(f)) { f.head_mut().disabled = true }
            for (id, _) in &s.mods { self.set_state(at, *id, State::Any) }
            for m in &mut at.preset.filters.added_mods { m.disabled = true }
            self.exclude_paused |= s.exclude;
            self.cleared = Some(s);
        } else if let Some(s) = self.cleared.take() {
            if s.exclude { self.exclude_paused = false }
            // Only rows still on show: another preset has its own.
            if s.preset != at.preset.id { return }
            for f in at.stats().iter_mut().map(|f| f.head_mut()).filter(|f| s.on.contains(&f.id)) { f.disabled = false }
            for (id, state) in s.mods { self.set_state(at, id, state) }
            for m in &mut at.preset.filters.added_mods {
                if s.added.iter().any(|a| a.stat_ref == m.stat_ref && a.kind == m.kind && a.trade_id == m.trade_id) { m.disabled = false }
            }
        }
    }

    // ---------------------------------------- the facts

    /// What to draw, after a change. Also hands "Exclude my bad mods" to the search.
    pub fn facts(&mut self, at: &mut At, set: &MapMods) -> Facts {
        at.preset.filters.template_not = self.template_not(at, set);
        let rows_shown = self.mod_rows(at);
        let at = &*at;
        let stats = &at.preset.stats;
        let c = at.check;
        let template = set.template();
        let ringed = |l: &str| template.map_or_else(|| set.goal.keys().contains(&l), |t| t.on.iter().any(|o| o == l));
        let picking = template.is_some() || set.goal != Goal::Any;
        let has_props = c.props.iter().any(|(l, _)| prop(stats, l).is_some());

        let mut tiles: Vec<Tile> = c.props.iter().map(|&(label, value)| {
            let f = prop(stats, label);
            let on = f.is_some_and(|f| !f.disabled);
            let title = match f {
                Some(_) => format!("{label}: {}\n\n{}", raises(label), if on { "In the search. Type or scroll the minimum, click to leave it out." } else { "Click to search at least this, or scroll to set the minimum." }),
                None if at.is_bulk() => format!("{label}: The bulk search finds maps by type only. Switch to the normal search to use this number."),
                None => label.to_owned(),
            };
            Tile { label, value: Some(value), filter: f.map(|f| f.id), on, min: f.and_then(min_of), goal_key: f.is_some() && ringed(label), faded: f.is_some() && picking && !ringed(label) && !on, title }
        }).collect();
        let mut extra_off = Vec::new();
        for f in rows(stats).filter(|f| f.map_extra) {
            let Some(label) = label_of(f) else { continue };
            let on = !f.disabled;
            let shown_off = match template {
                Some(t) => set.goal.shows_extra(label).is_some() && t.on.iter().any(|o| o == label),
                None => set.goal.shows_extra(label) == Some(true),
            };
            if !on && !shown_off { extra_off.push(label); continue }
            let ends = if on { "Not on this map: searching maps with at least the minimum. Click to remove it." } else { "Not on this map, so not searched. Click to search maps with at least 1." };
            tiles.push(Tile { label, value: None, filter: Some(f.id), on, min: min_of(f), goal_key: ringed(label), faded: false, title: format!("{label}: {}\n\n{ends}", raises(label)) });
        }

        let kind = Kind::of(at.item);
        let choices = kind.choices();
        let own = kind.key();
        let current = Self::current_kind(at, &choices);
        let base_only = self.is_base(at, set);
        let base_mods: Vec<&StatFilter> = rows(stats).filter(|f| is_line(f) && !is_identity(f)).collect();
        let kinds = rows(stats).any(|f| f.map_kind.is_some()).then(|| {
            let shown = if current.is_some_and(|i| choices[i].key == "any") { choices.iter().position(|c| c.key == own) } else { current };
            let title = match current.map(|i| &choices[i]) {
                None => "Pick which kind of map to search".to_owned(),
                Some(c) if c.key == "any" => "Searching maps of every kind. Click to pick a kind.".to_owned(),
                Some(c) => format!("Searching only {} maps{}. Kinds list at different prices. Click for the others.", c.label, if c.key == own { " (this map's kind)" } else { "" }),
            };
            KindFacts { current: current.map(|i| choices[i].key.clone()), shown, citadel: kind.citadel, title, own: own.clone(), choices: choices.clone() }
        });

        let templates = set.farm_templates.iter().map(|t| {
            let mut parts = vec![if t.on.is_empty() { "No numbers on".to_owned() } else { format!("{} on", t.on.join(", ")) }];
            if let Some(k) = &t.kind {
                let name = if k == "own" { "the map's own" } else { choices.iter().find(|c| c.key == *k).map_or(k.as_str(), |c| c.label.as_str()) };
                parts.push(format!("Kind: {name}"));
            }
            if !t.not.is_empty() { parts.push(format!("{} set to Not{}", count(t.not.len(), "mod", "mods"), if t.exclude_not { ", left out of every search" } else { "" })) }
            TemplateButton { id: t.id.clone(), name: t.name.clone(), on: template.is_some_and(|a| a.id == t.id), title: format!("Your template {}: {}. Remembered for the next maps.", t.name, parts.join("; ")) }
        }).collect();
        let exclude = template.filter(|t| !t.not.is_empty() && !at.is_bulk()).map(|t| {
            let on = self.exclude_on(set);
            let away = t.not.iter().filter(|r| !rows(stats).any(|f| f.map_mod && f.stat_ref == **r)).count();
            let mods = format!("{} set to Not", count(t.not.len(), "mod", "mods"));
            Exclude { on, title: if on { format!("On: every search leaves out maps with any of {}'s {mods} ({away} not on this map). Click to turn off.", t.name) }
                else { format!("Off: only this map's own mods are set to Not. Turn on to leave out maps with any of {}'s {mods}, on every map.", t.name) } }
        });

        let summary = [
            (c.rated(Rating::Deadly), "mod your build can't run", "mods your build can't run"), (c.rated(Rating::Warn), "risky mod", "risky mods"),
            (c.rated(Rating::Good), "good mod", "good mods"), (c.unknown.len(), "mod I couldn't read", "mods I couldn't read"),
        ].into_iter().filter(|(n, ..)| *n > 0).map(|(n, one, many)| count(n, one, many)).collect::<Vec<_>>().join(" \u{b7} ");
        let groups = groups_of(&at.preset.filters);
        let added: Vec<&AddedMod> = at.preset.filters.added_mods.iter().filter(|m| !m.disabled).collect();
        let is_not = |m: &AddedMod| { let id = home(m, &groups); groups.iter().any(|g| g.id == id && g.kind == AddedGroupType::Not) };
        let added_not = added.iter().filter(|m| is_not(m)).count();
        let states = |s: State| base_mods.iter().filter(|f| state_of(f) == s).count();
        let not = states(State::Not) + at.preset.filters.template_not.len() + added_not;
        let picked = [(states(State::Has), "has ", ""), (not, "not ", ""), (added.len() - added_not, "+", " added")]
            .into_iter().filter(|(n, ..)| *n > 0).map(|(n, a, b)| format!("{a}{n}{b}")).collect::<Vec<_>>().join(" \u{b7} ");

        Facts {
            tone: (!c.unsure()).then_some(c.verdict),
            badge: c.badge(),
            headline: if c.verdict == Verdict::Run && !c.unknown.is_empty() { "Couldn't read every mod" } else { "" },
            juice: c.juice, summary, picked,
            farming: has_props && at.is_map(),
            goal: template.is_none().then_some(set.goal),
            templates, exclude, kinds,
            has_filters: has_props || !base_mods.is_empty(),
            base_only,
            base_title: match (base_only, self.cleared.is_some()) {
                (true, true) => "Searching the plain map. Click to bring back the numbers and mods you had ticked.",
                (true, false) => "Searching the plain map: no number or mod is ticked.",
                _ => "Plain map: unticks every number, mod and line below (its kind stays). Click again to undo. Press Search to run it.",
            },
            tiles, extra_off, rows: rows_shown,
        }
    }
}

fn base36(mut n: u64) -> String {
    let mut out = Vec::new();
    loop {
        out.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
        if n == 0 { return out.iter().rev().collect() }
    }
}
/// A number tile's text: "84%", or a dash for one the map hasn't got.
pub fn tile_text(t: &Tile) -> String { t.value.map_or("\u{2013}".into(), |v| format!("{}%", num(v))) }

#[cfg(test)]
mod tests {
    use super::*;
    use woke_core::parser::modifiers::ModifierType;

    fn line(ref_: &str) -> StatFilter {
        let mut f = StatFilter::new(vec!["x".into()], ref_, ref_, FilterTag::Type(ModifierType::Implicit));
        f.map_line = true;
        f
    }

    #[test]
    fn the_influence_is_what_the_map_is() {
        assert!(is_identity(&line("Area is Influenced by the Originator's Memories")));
        assert!(is_identity(&line("Map contains Baran's Citadel")));
        assert!(is_identity(&line("Map is occupied by The Purifier")));
        assert!(!is_identity(&line("Map contains a Vaal Side Area")));
    }

    #[test]
    fn a_goal_decides_all_but_quantity() {
        assert_eq!(Goal::Currency.turns_off("Quant"), None);
        assert_eq!(Goal::Currency.turns_off("Drops"), Some(true));
        assert_eq!(Goal::Any.turns_off("Maps"), Some(true));
        assert_eq!(Goal::Atlas.shows_extra("Threads"), Some(true));
        assert_eq!(Goal::Any.shows_extra("Threads"), Some(false));
        assert_eq!(Goal::Atlas.shows_extra("Div cards"), None);
    }

    #[test]
    fn a_kind_has_ten_choices_and_its_own_key() {
        let k = Kind { elder: Some(2), citadel: None, originator: true };
        assert_eq!(k.key(), "elder Originator");
        let c = k.choices();
        assert_eq!(c.len(), 10);
        assert_eq!(c[7].label, "Conqueror Originator");
        assert_eq!(Kind { elder: None, citadel: Some(4), originator: false }.choices()[6].label, "Drox");
    }

    #[test]
    fn a_templates_min_stays_inside_the_maps_number() {
        assert_eq!(template_min(90., 84.), 76.);
        assert_eq!(template_min(120., 84.), 84.);
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
    }
}
