//! Craft: owns the item being worked on, its steps and what is in hand. The window
//! asks it for presses and edits and draws the bench it makes (bench.rs). It works
//! on its own thread, so a long sum holds up neither the window nor the keys.
use crate::{Random, Str, crafts};
use crate::actions::{Action, Does, Omen, Op, action, actions, essence_action, omens, omens_for};
use crate::anoint::{Recipe, refusal, takes_anoint};
use crate::bench::{Bench, From, Pick, View, WellDraw, outcome_of, shape_of, usable};
use crate::corrupting::corrupts;
use crate::divine::{StatOutcome, divine_outcome};
use crate::edits::*;
use crate::engine::rarity_for;
use crate::focus::Part;
use crate::harvest::Harvest;
use crate::item::{CraftItem, Rarity};
use crate::kit::{Brings, Kit};
use crate::pool::{CraftMod, Essence, Gen, INFLUENCES};
use crate::rail::{Place, place, places, rail_for, short_name, toggled};
use crate::read::Base;
use crate::rolls::rolls;
use crate::rows::{essence_grid, essence_type, essences_for};
use crate::runes::RuneGroup;
use crate::setup::{CraftBase, CraftType, carry_mods};
use crate::sim::{free_sockets, Extra, ForgeData, Pressed, Step, draw_reveal, press, press_essence, reforge, reveal, well_choices};
use crate::steps::Steps;
use crate::text::RANGE;
use crate::weapon::implicit_lines;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{BaseType, Game};
use woke_net::prices::units::{PriceUnit, Rates};
use woke_feature::{Cx, Feature, Lane, Played, topics};

pub const KIND: &str = "woke-craft";
/// The item key's target: an item copied for this window.
pub const TARGET: &str = "woke-craft-item";
/// The game's files are let go so long after its window closed.
const KEEP: Duration = Duration::from_secs(70);
/// Presses tried for what a Divine Orb makes of the totals.
const TRIES: usize = 600;

/// What folds in the window. Kept while the app runs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Fold {
    Part(Part),
    /** The sockets in a unique's one view. */ UniqueSockets,
    Anoint, Corruption,
    /** A unique's numbers in their ranges. */ Rolls,
    Runes(RuneGroup),
    /** What one corrupting currency does to a unique. */ Block(&'static str),
}
impl Fold { fn starts_shut(&self) -> bool { matches!(self, Fold::Part(p) if p.starts_shut()) } }
#[derive(Clone, Default)]
pub struct Folds(Arc<HashMap<Fold, bool>>);
impl Folds {
    pub fn open(&self, f: &Fold) -> bool { !self.0.get(f).copied().unwrap_or_else(|| f.starts_shut()) }
    pub fn part(&self, p: &Part) -> bool { self.open(&Fold::Part(p.clone())) }
    fn set(&mut self, f: Fold, open: bool) { if self.open(&f) != open { Arc::make_mut(&mut self.0).insert(f, !open); } }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Phase {
    /// No item: craft from scratch, with a line on why a copied one couldn't be read.
    #[default] Empty,
    Loading,
    /// The game's files couldn't be read.
    Failed,
    Item,
}

/// Bases to start from, by their types.
#[derive(Clone)]
pub struct Bases { pub all: Arc<Vec<CraftBase>>, pub types: Arc<Vec<(&'static str, Vec<CraftType>)>> }
pub struct State {
    /// Its window is open, by what the window said.
    pub shown: bool,
    pub phase: Phase,
    /// Why the item last copied can't be worked on.
    pub why: Option<String>,
    pub game: Game,
    pub bench: Option<Arc<Bench>>,
    pub bases: Option<Bases>,
    pub folds: Folds,
    /// The base and level last set up.
    pub last: (Option<String>, Option<i32>),
    /// The left column's width as dragged.
    pub left: Option<f32>,
    pub hotkey: Option<String>,
    /// What one of each currency in sight is worth in chaos.
    pub worth: Arc<HashMap<Str, f64>>,
    pub rates: Rates,
    /// What a Divine Orb can make of its totals; None while it's being worked out.
    pub divine: Option<Arc<Vec<StatOutcome>>>,
    /// Where the mods come from, and of when.
    pub source: String,
    /// The lists show only this tag's modifiers, as the last item came with it; the number goes up with each.
    pub tag: (u64, Option<String>),
}

/// By place or on a mod: about the bench of that `rev`, and nothing on a later one.
pub enum Edit {
    /** On the item, or with a Forgemark on that mod. */ Slam(Option<usize>),
    Mod(usize, ModEdit),
    /** Off, from its row in the lists. */ TakeOff(usize),
    Add(Arc<CraftMod>, Comes),
    /** Dropped on that mod: it goes in its place. */ Replace(usize, Arc<CraftMod>, Comes),
    /** A Bloodforged suffix, by its text. */ Blood(Str),
    Unsocket(usize), /** Another rune where one stands, by its place. */ ChangeRune(usize, Str),
    /** One of the Well's three. */ Keep(usize),
    /** A mod's line, its number there, and the new one. */ Roll { at: usize, line: usize, k: usize, value: f64 },
}
pub enum Do {
    /** The window came into sight, or went. */ Shown(bool),
    /** A white item of this base. */ Start(String, i32),
    /** Picked in the Ctrl + Space search: its window opens with it. */ Entry(Arc<BaseType>),
    Base(String), Level(i32), Quality(i32), /** A catalyst's type, or none. */ Catalyst(Option<&'static str>), Rarity(Rarity), White, Uncorrupt,
    /** To this step. */ Go(usize),
    /** One back or on. */ Step(i32),
    /** By its place in the rail. */ PickNth(usize),
    /** An orb at this grade; the one in hand again: let go. */ PickUp(Str),
    /** The wheel over an icon of the rail: the next or the last of those under it. */ Grade(Str, bool), /** And over the essences': the next or the last rank of the one it's at. */ Rank(bool),
    LetGo, /** Off the mouse; it stays picked. */ Drop,
    Essence(Str, Gen), Emotion(Str, Option<Gen>), /** The essence that gives this row's mod. */ EssenceOf(String),
    Omen(&'static str),
    On(u64, Edit),
    Use, Reforge, DrawWell, Rune(Str), Sockets(i32), EmptySockets, Anoint(Recipe),
    View(View), Fold(Fold), Left(Option<f32>),
}

/// What waits for the game's files.
enum Wait { Read(String), Entry(Arc<BaseType>), Start(String, i32) }
enum Files { None, Loading, Here(Arc<Kit>), Failed }

pub struct Craft {
    files: Files,
    wait: Option<Wait>,
    /// Its window is in sight.
    shown: bool,
    game: Game,
    why: Option<String>,
    steps: Steps,
    /// What each base brings, so undo across a base change gets it back.
    bases: HashMap<String, Base>,
    /// The copy last pressed: the key on it again carries on.
    last_copy: String,
    tag: (u64, Option<String>),
    /// The last item's class and mod list, and what they bring.
    brings: Option<(Base, Brings)>,
    action: Option<Str>,
    essence: Option<Essence>,
    omens: Vec<String>,
    held: bool,
    grade_of: HashMap<Str, Str>,
    /// The essence last picked: what its icon in the rail is at.
    essence_last: Option<(Str, Gen)>,
    view: View,
    folds: Folds,
    well: Option<WellDraw>,
    divine: Option<Arc<Vec<StatOutcome>>>,
    /// The omen those are with.
    divine_with: Option<Does>,
    rev: u64,
    run: u64,
    bench: Option<Arc<Bench>>,
    worth: Arc<HashMap<Str, f64>>,
    unit: PriceUnit,
    rates: Rates,
    set: Set,
    rnd: Rnd,
    /// When the files go, and whether the Divine Orb's totals are still to be worked out.
    leave: Option<Instant>,
    owes_divine: bool,
    /// What the currency just picked touches is to be unfolded.
    unfold: bool,
    keep: Duration,
}
/// What its entry in the settings says besides what is in hand.
#[derive(Default)]
struct Set { last: (Option<String>, Option<i32>), left: Option<f32>, hotkey: Option<String> }

struct Rnd(u64);
impl Rnd {
    fn new() -> Rnd { Rnd(std::hash::RandomState::new().build_hasher().finish()) }
    /// SplitMix64.
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    /// One of its own for a press.
    fn dice(&mut self) -> impl FnMut() -> f64 + use<> { let mut r = Rnd((self.next() * (1u64 << 53) as f64) as u64); move || r.next() }
}

fn first_step(item: CraftItem, label: &str, note: String) -> Step { Step { item: item.into(), label: label.into(), note, odds: String::new(), used: None, uses: vec![], cost: vec![], roll: None } }
/// A unique has no mod list and numbers of its own: kept apart from its white base's. An influence brings mods of its own.
fn key(i: &CraftItem) -> String { if i.rarity == Rarity::Unique { format!("{}|{}", i.base, i.name) } else if i.influences.is_empty() { i.base.clone() } else { format!("{}|{:?}", i.base, i.influences) } }

impl Default for Craft { fn default() -> Craft { Craft::new() } }
impl Craft {
    pub fn new() -> Craft { Craft::with(None, KEEP) }
    /// With presses that fall the same each time, and another wait before the files go: for tests.
    pub fn with(seed: Option<u64>, keep: Duration) -> Craft {
        Craft {
            files: Files::None, wait: None, shown: false, game: Game::Poe1, why: None, steps: Steps::default(), bases: HashMap::new(), last_copy: String::new(), tag: (0, None), brings: None,
            action: None, essence: None, omens: vec![], held: false, grade_of: HashMap::new(), essence_last: None, view: View::Mods, folds: Folds::default(), well: None, divine: None, divine_with: None,
            rev: 0, run: 0, bench: None, worth: Arc::default(), unit: PriceUnit::default(), rates: Rates::default(), set: Set::default(), rnd: seed.map_or_else(Rnd::new, Rnd), leave: None, owes_divine: false, unfold: false, keep,
        }
    }

    // ---- the game's files ----

    fn kit(&self) -> Option<Arc<Kit>> { if let Files::Here(k) = &self.files { Some(k.clone()) } else { None } }
    fn load(&mut self, cx: &mut Cx<Self>) {
        self.leave = None;
        if !matches!(self.files, Files::None | Files::Failed) { if !self.shown { self.leave_soon(cx) } return }
        self.files = Files::Loading;
        cx.changed();
        let (root, game) = (cx.data_root(), self.game);
        let from = root.clone();
        cx.later(Lane::Aside, move || Kit::load(&from, game), move |got, f, cx| {
            // Another game is played by now, or its files are newer.
            if f.game != game || cx.data_root() != root { f.files = Files::None; f.load(cx); return }
            match got {
                Ok(k) => { for m in &k.extras.missing { cx.log(&format!("craft: {m}")) } f.files = Files::Here(k.into()); f.here(cx) }
                Err(e) => { cx.log(&format!("craft: {e}")); f.files = Files::Failed; f.wait = None; f.empty(); cx.changed() }
            }
        });
    }
    /// The files are here: what waited for them.
    fn here(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        match self.wait.take() {
            Some(Wait::Read(text)) => self.read(&text, cx),
            Some(Wait::Entry(info)) => self.enter(info, cx),
            Some(Wait::Start(base, level)) => self.start_from(&base, level, cx),
            None => {}
        }
        self.rework(cx);
        // Shut while they loaded, or never open.
        if !self.shown { self.leave_soon(cx) }
    }
    fn leave_soon(&mut self, cx: &mut Cx<Self>) { self.leave = Some(Instant::now() + self.keep); self.tick_next(cx) }
    fn tick_next(&self, cx: &mut Cx<Self>) {
        if self.owes_divine { cx.tick_in(Duration::ZERO) } else if let Some(at) = self.leave { cx.tick_in(at.saturating_duration_since(Instant::now())) }
    }
    /// Other files are to be read. One still loading sees that it's out of date.
    fn reload(&mut self, cx: &mut Cx<Self>) {
        if !matches!(self.files, Files::Loading) { self.files = Files::None }
        self.brings = None;
        if self.shown { self.load(cx) }
        cx.changed();
    }
    fn empty(&mut self) {
        self.steps.clear();
        self.bases.clear();
        self.brings = None;
        self.last_copy.clear();
        self.essence = None;
        self.held = false;
        self.moved();
        self.bench = None;
    }

    // ---- the first item ----

    fn read(&mut self, text: &str, cx: &mut Cx<Self>) {
        // The same item again: on from where it was left.
        if text == self.last_copy && !self.steps.list().is_empty() { self.wait = None; self.load(cx); return }
        let Some(kit) = self.kit() else { self.wait = Some(Wait::Read(text.into())); self.load(cx); return };
        self.why = None;
        match kit.read(text) {
            Err(why) => { self.empty(); self.why = Some(why) }
            Ok((item, base)) => {
                self.bases = HashMap::from([(key(&item), base)]);
                self.begin(item, "Your item", "The item as you copied it".into(), cx);
                self.last_copy = text.into();
            }
        }
        self.rework(cx);
    }
    fn enter(&mut self, info: Arc<BaseType>, cx: &mut Cx<Self>) {
        let Some(kit) = self.kit() else { self.wait = Some(Wait::Entry(info)); self.load(cx); return };
        match kit.entry(&info) {
            Some(text) => self.read(&text, cx),
            None => { self.empty(); self.why = Some(format!("Craft can't open {}.", info.ref_name)); self.rework(cx) }
        }
    }
    fn start_from(&mut self, base: &str, level: i32, cx: &mut Cx<Self>) {
        let Some(kit) = self.kit() else { self.wait = Some(Wait::Start(base.into(), level)); self.load(cx); return };
        let Some(b) = kit.base(base) else { return };
        match kit.white(b, level) {
            Err(why) => { self.empty(); self.why = Some(why) }
            Ok((mut item, ctx)) => {
                self.why = None;
                if (ctx.numbers.weapon.is_some() || ctx.numbers.defence.is_some()) && item.quality == 0 { item.quality = CRAFT_QUALITY }
                self.bases = HashMap::from([(b.name.clone(), ctx)]);
                self.last_copy.clear();
                self.remember(base, level, cx);
                let note = format!("A white {base}, item level {level}{}", if item.quality != 0 { format!(", quality {}%", item.quality) } else { String::new() });
                self.begin(item, "New", note, cx);
            }
        }
        self.rework(cx);
    }
    fn begin(&mut self, item: CraftItem, label: &str, note: String, cx: &mut Cx<Self>) {
        self.steps.start(first_step(item, label, note));
        self.essence = None;
        self.held = false;
        self.moved();
        self.run += 1;
        // A new item keeps the last one's currency only if it takes it.
        let item = self.steps.item().expect("just begun").clone();
        let kept = self.orb().is_none_or(|a| rail_for(&item, actions(self.game)).iter().any(|x| x.family() == a.family()));
        if !kept { self.action = None; self.omens.clear(); self.keep_pick(cx) }
        // Corrupted already: what that could do comes first.
        self.view = if item.corrupted && item.rarity != Rarity::Unique { View::Corrupting } else { View::of(self.orb()) };
    }
    fn remember(&mut self, base: &str, level: i32, cx: &mut Cx<Self>) {
        self.set.last = (Some(base.into()), Some(level));
        cx.change_tool(KIND, |w| { w["lastBase"] = base.into(); w["lastLevel"] = level.into() });
    }
    /// A white item of a base, and what it brings.
    fn white(&mut self, b: &CraftBase, of: &CraftItem) -> Option<(Arc<CraftItem>, Base)> {
        let (item, ctx) = self.kit()?.white_of(b, of.level, &of.influences).ok()?;
        let ctx = self.bases.entry(key(&item)).or_insert(ctx).clone();
        Some((item.into(), ctx))
    }
    /// What an item brings; none for one whose base is gone from the data.
    fn ctx(&self, i: &CraftItem) -> Option<&Base> { self.bases.get(&key(i)) }
    /// The implicits an item had before a Vaal Orb's: only for a copy that shows those (PoE 1). Its own
    /// where they're still on it, else its base's at their best.
    fn own_implicits(&self, base: &str, copy: &str) -> Option<Vec<String>> {
        if implicit_lines(copy, true).is_empty() { return None }
        let own = implicit_lines(copy, false);
        if !own.is_empty() { return Some(own) }
        Some(self.kit().and_then(|k| k.base(base).map(|b| b.implicits.iter().map(|l| RANGE.replace_all(l, "$2").into_owned()).collect())).unwrap_or_default())
    }
    /// The item to set a rarity on: uncorrupted, or a unique's white base.
    fn clean(&mut self) -> Option<Arc<CraftItem>> {
        let i = self.steps.item()?.clone();
        if i.rarity != Rarity::Unique {
            if !i.finished() { return Some(i) }
            return Some(uncorrupted(&i, self.own_implicits(&i.base, &self.ctx(&i)?.copy).as_ref()).into());
        }
        let kit = self.kit()?;
        let (white, _) = self.white(kit.white_base(&i)?, &i)?;
        Some(CraftItem { quality: i.quality, catalyst: i.catalyst, sockets: i.sockets, ..(*white).clone() }.into())
    }

    // ---- what is in hand ----

    fn orb(&self) -> Option<&'static Action> { action(self.game, self.action.as_deref()?) }
    fn omens_on(&self, a: &Action) -> Vec<Omen> { self.steps.item().map_or(vec![], |i| omens_for(a, i)).into_iter().filter(|o| self.omens.iter().any(|n| n == o.name)).cloned().collect() }
    fn pick(&self) -> Option<Pick> {
        let action = match &self.essence { Some(e) => essence_action(e, self.game), None => self.orb()?.clone() };
        Some(Pick { omens: self.omens_on(&action), action, essence: self.essence.clone() })
    }
    fn keep_pick(&self, cx: &mut Cx<Self>) { let (a, o) = (self.action.clone(), self.omens.clone()); cx.change_tool(KIND, |w| { w["action"] = json!(a.as_deref()); w["omens"] = json!(o) }) }
    /// The one of an icon's: the picked one, else the last used, else its first.
    fn grade(&self, p: &Place<'static>) -> &'static Action {
        let find = |id: Option<&Str>| p.all.iter().find(|g| Some(&g.id) == id).copied();
        find(self.action.as_ref()).or_else(|| find(self.grade_of.get(p.id))).unwrap_or(p.first)
    }
    fn choose(&mut self, id: &Str, cx: &mut Cx<Self>) {
        let Some(a) = action(self.game, id) else { return };
        let was = self.pick().map(|p| p.action.family().to_owned());
        self.essence = None;
        if was.as_deref() != Some(a.family()) { self.omens.clear() }
        self.action = Some(id.clone());
        self.grade_of.insert(place(a).into(), id.clone());
        self.view = View::of(Some(a));
        // A unique's one view shows what it does in its own part.
        let unique = self.steps.item().is_some_and(|i| i.rarity == Rarity::Unique);
        if unique && self.view == View::Rolls { self.folds.set(Fold::Rolls, true) }
        if unique && corrupts(a.op) {
            self.folds.set(Fold::Corruption, true);
            if let Some(b) = self.bench.as_ref().and_then(|b| b.blocks.iter().find(|b| *b.currency == *a.name)) { self.folds.set(Fold::Block(b.currency), true) }
        }
        self.keep_pick(cx);
        self.unfold = true;
    }

    fn let_go(&mut self, cx: &mut Cx<Self>) {
        self.held = false;
        // A corrupted item's outcomes are its own, whatever was held.
        let own = self.view == View::Corrupting && self.steps.item().is_some_and(|i| i.corrupted);
        if !own && self.view == View::of(self.pick().as_ref().map(|p| &p.action)) { self.view = View::Mods }
        self.essence = None;
        self.action = None;
        self.omens.clear();
        self.keep_pick(cx);
    }
    fn pick_up(&mut self, id: &Str, cx: &mut Cx<Self>) {
        // The one in hand again lets it go; where its work is out of sight, that shows first.
        let seen = |b: &Arc<Bench>| b.stacked() || b.view == View::of(self.orb());
        if self.action.as_ref() == Some(id) && self.essence.is_none() && self.bench.as_ref().is_some_and(seen) { self.let_go(cx); return }
        self.choose(id, cx);
        self.held = true;
    }
    fn pick_essence(&mut self, e: Essence, cx: &mut Cx<Self>) {
        // The same again: let go, or its work shows first when that is out of sight. An emotion's other side holds that side instead.
        if self.view == View::Mods && self.essence.as_ref().is_some_and(|x| x.essence == e.essence && x.side == e.side) { self.essence = None; self.held = false; return }
        if self.pick().is_none_or(|p| p.action.family() != "essence") { self.omens.clear(); self.keep_pick(cx) }
        if e.emotion.is_none() { self.essence_last = Some((e.essence.clone(), e.side)) }
        self.essence = Some(e);
        self.view = View::Mods;
        self.held = true;
        self.unfold = true;
    }

    // ---- the steps ----

    /// What was open for the item as it was.
    fn moved(&mut self) { self.well = None; self.divine = None; self.rev += 1 }
    fn push(&mut self, s: Step) { self.steps.add(s); self.moved() }
    /// The same edit again (dragging the level, a roll) is one step: one Undo takes it all back.
    fn carry_on(&mut self, again: bool, s: Step) { if again { self.steps.replace_last(s); self.moved() } else { self.push(s) } }

    /// Uses what is in hand. `on`: the mod it's put on.
    fn use_it(&mut self, on: Option<usize>) -> bool {
        let (Some(kit), Some(i), Some(p)) = (self.kit(), self.steps.item().cloned(), self.pick()) else { return false };
        let Some(base) = self.ctx(&i).cloned() else { return false };
        let pool = base.pool.opened(&i);
        if !usable(&i, &p.action, &outcome_of(&i, &pool, &p)) { return false }
        let mut dice = self.rnd.dice();
        let turned = RefCell::new(None);
        let got = match &p.essence {
            Some(e) => press_essence(&i, &pool, e, &p.action, &p.omens, &mut dice),
            None if p.action.harvest == Some(Harvest::Influences) => self.influenced(&kit, &i, &p.action, &mut dice),
            None => {
                let brings = self.brings(&kit, &base);
                let special = kit.extras.special.as_ref();
                let white = if i.rarity == Rarity::Unique { self.clean() } else { None };
                let white = white.as_deref().and_then(|w| Some((w, &*self.ctx(w)?.pool)));
                let implicits = kit.extras.implicits.as_ref().map_or(vec![], |f| f.of(&i.class, i.level));
                let chances = if p.action.op == Op::Chance { kit.chances(&i, p.does() == Some(Does::AnyUnique)) } else { vec![] };
                let made = |name: &str| { let (item, base) = kit.unique(name)?; turned.replace(Some((key(&item), base))); Some(item) };
                press(&i, &pool, &p.action, &p.omens, &mut dice, &Extra { corruptions: &brings.enchants, implicits: &implicits, shape: shape_of(&i, &brings, special), special, chances: &chances, target: on, white, made: Some(&made) })
            }
        };
        let Some(Pressed { item, note, odds }) = got else { return false };
        self.bases.extend(turned.into_inner());
        self.push(Step { item: item.into(), label: short_name(&p.action), note, odds, used: Some(p.action.art().into()), uses: vec![], cost: p.action.cost.iter().map(|c| (c.0, c.1.into())).collect(), roll: None });
        true
    }
    /// Harvest's other influences: the item with those, reforged with the modifiers they bring.
    fn influenced(&mut self, kit: &Kit, i: &CraftItem, a: &Action, dice: Random) -> Option<Pressed> {
        let mut left = INFLUENCES.to_vec();
        let influences: Vec<_> = i.influences.iter().map(|_| left.remove((dice() * left.len() as f64) as usize)).collect();
        let item = CraftItem { influences, ..i.clone() };
        // Only the modifiers it can have are others: its implicits and numbers stay its own.
        let (_, fresh) = kit.white_of(kit.base(&i.base)?, i.level, &item.influences).ok()?;
        let was = self.ctx(i)?.clone();
        let base = self.bases.entry(key(&item)).or_insert(Base { pool: fresh.pool, ..was }).clone();
        let item = item.with(i.mods.iter().map(|m| carry_mods(std::slice::from_ref(m), &base.pool, &i.cannot_roll, &i.types).0.pop().unwrap_or_else(|| m.clone())).collect());
        let named = item.influences.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(" and ");
        let rolls = if i.rarity == Rarity::Magic { (1, 2) } else { (4, 6) };
        let got = if i.rarity == Rarity::Normal { Pressed { item: item.clone(), note: String::new(), odds: String::new() } } else { press(&item, &base.pool.opened(&item), &Action { harvest: None, rolls: Some(rolls), ..a.clone() }, &[], dice, &Extra::default())? };
        Some(Pressed { note: format!("Influence: {named}. {}", got.note).trim_end().into(), odds: format!("Each influence as likely (an estimate). {}", got.odds).trim_end().into(), ..got })
    }
    fn edit(&mut self, e: Edit) {
        let Some(i) = self.steps.item().cloned() else { return };
        let mut dice = self.rnd.dice();
        match e {
            Edit::Slam(on) => {
                let Some(p) = self.pick() else { return };
                // A Forgemark goes on the mod you click, nowhere else.
                if p.action.op == Op::Forgemark && on.is_none() { return }
                if self.use_it(on) && p.action.op == Op::Desecrate { self.held = false }
            }
            Edit::Mod(at, how) => if i.mods.get(at).is_some_and(|m| !m.unrevealed || matches!(how, ModEdit::Remove)) { self.push(mod_step(&i, at, &how, &mut dice)) },
            Edit::TakeOff(at) => if at < i.mods.len() { self.push(remove_step(&i, at)) },
            Edit::Add(data, comes) if comes.crafted => if crafts::refusal(&i, &data).is_none() { self.push(crafts::step(&i, &data, &mut dice)) },
            Edit::Add(data, comes) => if !i.finished() && rarity_for(&i, data.side, comes.rare_only()).is_some() && (!comes.desecrated || fits(&i, &data, comes).add) { self.push(add_step(&i, &data, &mut dice, comes)) },
            Edit::Replace(at, data, comes) => if fits(&i, &data, comes).on.contains(&at) { self.push(replace_step(&i, at, &data, &mut dice, comes)) },
            Edit::Blood(text) => {
                let comes = Comes { fractured: true, ..Comes::default() };
                if i.finished() || rarity_for(&i, Gen::Suffix, true).is_none() { return }
                let level = self.kit().and_then(|k| k.extras.forge.as_ref().map(|f| f.level)).unwrap_or(65);
                self.push(add_step(&i, &ForgeData::made(level, &text), &mut dice, comes));
            }
            Edit::Unsocket(at) => if at < i.runes.len() { self.push(unsocket_step(&i, at)) },
            Edit::ChangeRune(at, name) => {
                let Some(r) = self.brings.as_ref().filter(|_| i.gone.is_none() && at < i.runes.len()).and_then(|b| b.1.runes.iter().find(|r| r.name == name).cloned()) else { return };
                let Some(pool) = self.ctx(&i).map(|b| b.pool.opened(&i)) else { return };
                self.push(change_rune_step(&i, &pool, at, &r));
            }
            Edit::Keep(at) => {
                let (Some(v), Some(well), Some(base)) = (i.mods.iter().position(|m| m.unrevealed), self.well.clone(), self.ctx(&i)) else { return };
                let Some(m) = well.three.get(at) else { return };
                let from = well_choices(&i, &base.pool.opened(&i), v).len();
                let next = reveal(&i, v, m, &mut dice);
                let again = match well.draws - 1 { 0 => String::new(), 1 => ", after 1 reroll".into(), n => format!(", after {n} rerolls") };
                let (note, odds) = (format!("Revealed {}", next.mods[v].lines.join(" / ")), format!("Kept 1 of {} shown, from {from} possible{again}", well.three.len()));
                self.push(Step { note, odds, ..first_step(next, "Reveal", String::new()) });
            }
            Edit::Roll { at, line, k, value } => {
                if i.locked() || i.mods.get(at).and_then(|m| m.lines.get(line)).is_none_or(|l| rolls(l).len() <= k) { return }
                let from = self.steps.run_from(|s| s.roll == Some((at, line)));
                if let Some(s) = roll_step(&i, at, line, k, value, from.as_deref()) { self.carry_on(from.is_some(), s) }
            }
        }
    }

    // ---- what is shown ----

    fn brings(&mut self, kit: &Kit, base: &Base) -> Brings {
        if let Some((was, b)) = &self.brings && Arc::ptr_eq(&was.pool, &base.pool) && was.class == base.class && was.defences() == base.defences() { return b.clone() }
        let b = kit.brings(base);
        self.brings = Some((base.clone(), b.clone()));
        // Another jewel: the emotion in hand adds what it adds there, or is let go.
        if let Some((name, side)) = self.essence.as_ref().filter(|e| e.emotion.is_some()).map(|e| (e.essence.clone(), e.side)) {
            self.essence = b.emotions.iter().find(|r| r.name == name).and_then(|r| r.held(Some(side)));
            self.held &= self.essence.is_some();
        }
        b
    }
    fn rework(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let (Some(kit), Some(item)) = (self.kit(), self.steps.item().cloned()) else { return };
        let Some(base) = self.ctx(&item).cloned() else { return };
        let brings = self.brings(&kit, &base);
        let implicits = kit.extras.implicits.as_ref().map_or(vec![], |f| f.of(&item.class, item.level));
        let recipes = if takes_anoint(&item.class) { kit.recipes().map_err(|e| cx.log(&format!("craft: {e}"))).ok() } else { None };
        let pick = self.pick();
        let does = pick.as_ref().and_then(Pick::does);
        let chances = if pick.as_ref().is_some_and(|p| p.action.op == Op::Chance) { kit.chances(&item, does == Some(Does::AnyUnique)) } else { vec![] };
        // The totals are of the Divine Orb in hand, with its omen.
        if self.divine_with != does { (self.divine, self.divine_with) = (None, does) }
        let bench = Bench::new(From {
            rev: self.rev, run: self.run, steps: self.steps.list(), at: self.steps.at(), before: self.steps.before().cloned(),
            base: &base, brings: &brings, special: kit.extras.special.as_ref(), implicits, chances,
            blood: kit.extras.forge.as_ref().map_or(&[], |f| f.blood(&base.pool.kind)),
            can_reset: item.rarity != Rarity::Unique || kit.white_base(&item).is_some(),
            held: self.held, pick, grade_of: &|p| self.grade(p), essence_last: self.essence_last.as_ref(), omens_on: &self.omens, view: self.view, well: self.well.clone(), recipes,
        });
        if std::mem::take(&mut self.unfold) { for p in bench.lit.iter().flat_map(Part::over) { self.folds.set(Fold::Part(p), true) } }
        self.owes_divine = self.divine.is_none() && (bench.stacked() || bench.view == View::Rolls);
        self.bench = Some(bench.into());
        self.price(cx);
        self.tick_next(cx);
    }
    /// What the currencies in sight are worth.
    fn price(&mut self, cx: &mut Cx<Self>) {
        let Some(b) = &self.bench else { return };
        let book = cx.prices();
        self.rates = book.rates(self.unit);
        let oils = b.anoint.iter().filter_map(|a| a.recipes.as_ref()).flat_map(|r| r.iter()).flat_map(|r| &r.oils);
        let steps = b.steps.iter().flat_map(|s| s.used.iter().chain(&s.uses).chain(s.cost.iter().map(|c| &c.1)));
        let takes: Vec<Str> = b.pick.iter().flat_map(|p| &p.action.cost).map(|c| c.1.into()).collect();
        let mut out: HashMap<Str, Option<f64>> = HashMap::new();
        for name in b.pick.iter().map(|p| &p.action.name).chain(&takes).chain(steps).chain(oils) { if !out.contains_key(name) { out.insert(name.clone(), book.worth(name)); } }
        self.worth = Arc::new(out.into_iter().filter_map(|(k, v)| Some((k, v?))).collect());
        cx.changed();
    }
}

impl Feature for Craft {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;
    fn state(&self) -> State {
        let kit = self.kit();
        State {
            shown: self.shown, phase: if self.bench.is_some() { Phase::Item } else { match &self.files { Files::Loading => Phase::Loading, Files::Failed => Phase::Failed, _ => Phase::Empty } },
            why: self.why.clone(), game: self.game, bench: self.bench.clone(),
            bases: kit.as_ref().map(|k| Bases { all: k.bases.clone(), types: k.types.clone() }), source: kit.map_or(String::new(), |k| k.source()),
            folds: self.folds.clone(), last: self.set.last.clone(), left: self.set.left, hotkey: self.set.hotkey.clone(), worth: self.worth.clone(), rates: self.rates, divine: self.divine.clone(), tag: self.tag.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.game = if cx.played().poe2() { Game::Poe2 } else { Game::Poe1 };
        let w = cx.tool(KIND);
        self.action = w["action"].as_str().map(Str::from);
        self.omens = w["omens"].as_array().into_iter().flatten().filter_map(|o| Some(o.as_str()?.to_owned())).collect();
        self.settings(cx);
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let w = cx.tool(KIND);
        // Before windows kept where you put them it opened in the middle each time: one never moved starts there.
        if w.is_object() && w["moved"] != true { cx.change_tool(KIND, |w| { w["anchor"] = json!({ "pos": "cc", "x": 50, "y": 50 }); w["moved"] = true.into() }) }
        self.set = Set {
            last: (w["lastBase"].as_str().map(String::from).or(self.set.last.0.take()), w["lastLevel"].as_i64().map(|l| l as i32).or(self.set.last.1)),
            left: w["leftW"].as_f64().map(|n| n as f32), hotkey: w["hotkey"].as_str().filter(|k| !k.is_empty()).map(String::from),
        };
        self.unit = woke_choices::unit(&cx.settings(), cx.played().poe2());
        self.price(cx);
        cx.changed();
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        self.game = if cx.played().poe2() { Game::Poe2 } else { Game::Poe1 };
        self.wait = None;
        self.why = None;
        self.empty();
        self.set.last = (None, None);
        self.grade_of.clear();
        self.essence_last = None;
        self.reload(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.price(cx) }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        // The craft goes on: its steps bring all they need.
        if topic == topics::DATA { self.reload(cx) }
        if topic == topics::ITEM && data["target"] == TARGET && let Some(text) = data["text"].as_str() {
            cx.open(KIND, Value::Null);
            self.tag = (self.tag.0 + 1, data["tag"].as_str().map(Into::into));
            self.read(text, cx);
            // The same item again changes nothing else.
            if self.tag.1.is_some() && self.view != View::Mods { self.view = View::Mods; self.rework(cx) } else { cx.changed() }
        }
    }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        if self.leave.is_some_and(|at| at <= Instant::now()) {
            self.leave = None;
            if matches!(self.files, Files::Here(_)) { self.files = Files::None }
            (self.bench, self.brings, self.divine, self.owes_divine) = (None, None, None, false);
            cx.changed();
        } else if std::mem::take(&mut self.owes_divine) && let Some(b) = &self.bench {
            let mut dice = self.rnd.dice();
            let all = divine_outcome(&b.item, |i| b.base.numbers.totals(i, &b.runes), &mut dice, TRIES, self.divine_with);
            // Only the totals it can move.
            self.divine = Some(Arc::new(all.into_iter().filter(|s| s.best - s.worst > 0.05).collect()));
            cx.changed();
        }
        self.tick_next(cx);
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Shown(on) => {
                if on && self.shown { return }
                self.shown = on;
                if on { self.load(cx) } else { self.held = false; self.leave_soon(cx) }
                if !on && self.bench.is_none() { return }
            }
            Do::Start(base, level) => { self.start_from(&base, level, cx); return }
            Do::Entry(info) => { cx.open(KIND, Value::Null); self.enter(info, cx); return }
            Do::Left(px) => { self.set.left = px; cx.change_tool(KIND, |w| w["leftW"] = json!(px)); cx.changed(); return }
            Do::Fold(f) => { let open = self.folds.open(&f); self.folds.set(f, !open); cx.changed(); return }
            what => if !self.change(what, cx) { return },
        }
        self.rework(cx);
    }
}
impl Craft {
    /// False: nothing came of it.
    fn change(&mut self, what: Do, cx: &mut Cx<Self>) -> bool {
        let (Some(kit), Some(i)) = (self.kit(), self.steps.item().cloned()) else { return false };
        match what {
            Do::Base(name) => {
                let Some(b) = kit.base(&name).filter(|_| name != i.base) else { return false };
                let Some((white, base)) = self.white(b, &i) else { return false };
                self.remember(&name, i.level, cx);
                let own = self.own_implicits(&name, &base.copy);
                self.push(base_step(&i, &white, &base.pool, own.as_ref()));
            }
            Do::Level(level) => {
                let Some(base) = self.ctx(&i).cloned() else { return false };
                let from = self.steps.run_from(is_level);
                let was = from.as_ref().unwrap_or(&i);
                if from.is_none() && level == i.level { return false }
                self.remember(&was.base.clone(), level, cx);
                // Dragged back to where it was: no step at all.
                if from.is_some() && level == was.level { self.steps.drop_last(); self.moved(); return true }
                let step = level_step(&i, was.level, level, &base.pool.opened(&i));
                self.carry_on(from.is_some(), step);
            }
            Do::Quality(q) => {
                if q == i.quality { return false }
                let from = self.steps.run_from(is_quality);
                self.carry_on(from.is_some(), quality_step(&i, from.as_ref().unwrap_or(&i).quality, q));
            }
            Do::Catalyst(word) => {
                if word == i.catalyst { return false }
                self.push(catalyst_step(&i, word));
            }
            Do::Rarity(r) => {
                if r == i.rarity { return false }
                let Some(clean) = self.clean() else { return false };
                self.push(reset_step(&i, &clean, r));
            }
            Do::White => {
                let (Some(clean), Some(base)) = (self.clean(), self.ctx(&i)) else { return false };
                let mut s = white_step(&clean, base.numbers.weapon.is_some() || base.numbers.defence.is_some());
                if i.rarity == Rarity::Unique { s.note += &format!(", from {}", i.name) }
                if i.corrupted { s.note += ", uncorrupted" }
                self.push(s);
            }
            Do::Uncorrupt => {
                if !i.finished() { return false }
                let own = self.ctx(&i).and_then(|b| self.own_implicits(&i.base, &b.copy));
                self.push(uncorrupt_step(&i, own.as_ref()));
            }
            Do::Go(at) => if self.steps.to(at) { self.moved() } else { return false },
            Do::Step(by) => if self.steps.by(by) { self.moved() } else { return false },
            Do::PickNth(n) => {
                let Some(a) = places(&i, actions(self.game)).get(n).map(|p| self.grade(p)) else { return false };
                self.pick_up(&a.id, cx);
            }
            Do::PickUp(id) => self.pick_up(&id, cx),
            Do::Grade(orb, up) => {
                let Some(p) = places(&i, actions(self.game)).into_iter().find(|p| p.id == &*orb) else { return false };
                let (all, now) = (&p.all, self.grade(&p));
                let Some(at) = all.iter().position(|g| g.id == now.id) else { return false };
                let to = if up { at + 1 } else { at.wrapping_sub(1) };
                let Some(next) = all.get(to) else { return false };
                self.grade_of.insert(orb, next.id.clone());
                if self.essence.is_none() && self.orb().is_some_and(|x| place(x) == p.id) { self.choose(&next.id, cx) }
            }
            Do::Rank(up) => {
                let (Some(base), Some((now, _))) = (self.ctx(&i), self.bench.as_ref().and_then(|b| b.essence_now.clone())) else { return false };
                let all: Vec<&Essence> = base.pool.essences.iter().collect();
                let grid = essence_grid(&all, &base.pool.essences);
                // A rank on the other side only has a row of its own there.
                let kind = essence_type(&now.essence);
                let of = |n: usize, g: Gen| grid.rows.iter().filter(|r| r.kind == kind && r.side == g).find_map(|r| r.cells[n]);
                let ranks: Vec<&Essence> = (0..grid.heads.len()).filter_map(|n| of(n, now.side).or_else(|| of(n, now.side.other()))).collect();
                let Some(at) = ranks.iter().position(|e| e.essence == now.essence) else { return false };
                let Some(next) = ranks.get(if up { at + 1 } else { at.wrapping_sub(1) }).map(|e| (*e).clone()) else { return false };
                self.essence_last = Some((next.essence.clone(), next.side));
                if self.essence.as_ref().is_some_and(|e| e.emotion.is_none()) { self.essence = Some(next) }
            }
            Do::LetGo => self.let_go(cx),
            Do::Drop => if std::mem::take(&mut self.held) { } else { return false },
            Do::Essence(name, side) => {
                let Some(e) = self.ctx(&i).and_then(|b| b.pool.essences.iter().find(|e| e.essence == name && e.side == side).cloned()) else { return false };
                self.pick_essence(e, cx);
            }
            Do::EssenceOf(row) => {
                let (Some(base), Some(b)) = (self.ctx(&i).cloned(), self.bench.clone()) else { return false };
                let all = essences_for(&row, &base.pool);
                let Some(e) = all.iter().find(|e| b.takes(e)).or(all.first()) else { return false };
                if self.essence.as_ref().is_some_and(|x| x.essence == e.essence) { return false }
                self.pick_essence((*e).clone(), cx);
            }
            Do::Emotion(name, side) => {
                let Some(e) = self.brings.as_ref().and_then(|b| b.1.emotions.iter().find(|r| r.name == name)?.held(side)) else { return false };
                self.pick_essence(e, cx);
            }
            Do::Omen(name) => { self.omens = toggled(&self.omens, name, omens(self.game)); self.keep_pick(cx) }
            Do::On(rev, e) => { if rev != self.rev { return false } self.edit(e) }
            Do::Use => return self.use_it(None),
            Do::Reforge => {
                if i.finished() { return false }
                let Some(base) = self.ctx(&i).cloned() else { return false };
                let mut dice = self.rnd.dice();
                let Some(p) = reforge(&i, &base.pool.opened(&i), kit.extras.forge.as_ref(), &mut dice) else { return false };
                self.push(Step { odds: p.odds, ..first_step(p.item, "Reforge", p.note) });
            }
            Do::DrawWell => {
                let (Some(v), Some(base)) = (i.mods.iter().position(|m| m.unrevealed), self.ctx(&i).cloned()) else { return false };
                let pool = base.pool.opened(&i);
                let from = well_choices(&i, &pool, v);
                if from.is_empty() { return false }
                let mut dice = self.rnd.dice();
                self.well = Some(WellDraw { three: draw_reveal(from, &pool, &mut dice), draws: self.well.as_ref().map_or(0, |w| w.draws) + 1 });
                // A click on one of the last three isn't on these.
                self.rev += 1;
            }
            Do::Rune(name) => {
                let Some(r) = self.brings.as_ref().filter(|_| i.gone.is_none()).and_then(|b| b.1.runes.iter().find(|r| r.name == name).cloned()) else { return false };
                let Some(pool) = self.ctx(&i).map(|b| b.pool.opened(&i)) else { return false };
                self.push(rune_step(&i, &pool, &r));
            }
            // More than the game allows too, and on a corrupted item: it's for trying things out.
            Do::Sockets(by) => { if i.gone.is_some() || by == 0 || free_sockets(&i) + by.min(0) < 0 { return false } self.push(socket_step(&i, by)) }
            Do::EmptySockets => if i.rune_lines.is_empty() { return false } else { self.push(empty_sockets_step(&i)) },
            Do::Anoint(r) => { if refusal(&i).is_some() { return false } self.push(anoint_step(&i, &r)) }
            Do::View(v) => {
                self.view = v;
                if v == View::Sockets && i.rarity == Rarity::Unique { self.folds.set(Fold::UniqueSockets, true) }
            }
            Do::Shown(_) | Do::Start(..) | Do::Entry(_) | Do::Left(_) | Do::Fold(_) => {}
        }
        true
    }
}
