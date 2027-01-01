//! Everything the Craft window shows of the item on it: worked out anew after each
//! change, away from the window.
use crate::Str;
use crate::actions::{Action, Does, Group, Omen, Op, actions, does, essence_action, omens_for};
use crate::anoint::{Recipe, refusal, takes_anoint};
use crate::catalysts::raised;
use crate::crafts;
use crate::corrupting::{CorruptBlock, Held, With, corrupted_blocks, lists_results, held as corrupting, on_corrupted, unique_blocks};
use crate::divine::{RollRow, roll_rows};
use crate::edits::{Comes, fits};
use crate::emotions::{EmotionRow, emotion_sides};
use crate::engine::{Outcome, essence_outcome, free, limits, outcome, rarity_for, used};
use crate::fates::{Fated, Lands, fates};
use crate::focus::{Part, focus_of, lit_by, own_list};
use crate::implicits::ImplicitRoll;
use crate::item::{CraftItem, Mark, Rarity};
use crate::kit::Brings;
use crate::numbers::{Numbers, stat_lines};
use crate::pool::{Essence, Gen, ModPool, Sides};
use crate::rail::{Place, grade_mark, graded, grades, place, places, told};
use crate::read::Base;
use crate::rows::{Columns, OTHERWORLDLY, Lock, ModRow, State, bone_rows, clashes, columns, essence_grid, essence_row_open, essences_for, lock_mark, lock_text, mod_rows, pool_rows, side_chance};
use crate::runes::Rune;
use crate::sim::{Blood, SURE, can_socket, CorruptShape, Step, corrupt_shape, is_normal, lord_of, mark_label, well_choices};
use crate::special::SpecialData;
use crate::weapon::implicit_lines;
use std::sync::Arc;
use woke_base::names::by_name;

/// What the two boxes show: the mods, the item's rolls, or what corrupting it can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View { #[default] Mods, Rolls, Corrupting, Sockets }
impl View {
    /// Where a currency's work is seen.
    pub fn of(a: Option<&Action>) -> View { match a.map(|a| a.op) { Some(op) if lists_results(op) => View::Corrupting, Some(Op::Values) => View::Rolls, _ => View::Mods } }
}

/// What is in hand: a currency at its grade, or an essence, alloy or emotion.
#[derive(Clone)]
pub struct Pick { pub action: Action, pub essence: Option<Essence>, pub omens: Vec<Omen> }
impl Pick {
    /// What its omens make it do instead.
    pub fn does(&self) -> Option<Does> { does(&self.omens) }
}

/// One of those under an icon: a grade of an orb, a flux.
pub struct Grade { pub id: Str, pub name: Str, /** "II", "Fire". */ pub mark: String, /** Shown by the item itself: a catalyst. */ pub icon: Option<Str>, /** The least level of its modifiers. */ pub level: Option<i32>, /** What part of the menu it's in, and what it is there (Harvest). */ pub head: Option<(&'static str, String)>, /** So many of what. */ pub cost: Vec<(i32, &'static str)>, /** What it does, where its name isn't an item's. */ pub text: Option<Str>, pub usable: bool, pub title: String, /** Nothing on this item level fits it. */ pub empty: bool }
impl Grade {
    /// What it's drawn as: itself, or the first it takes. None: the bench's own hammer.
    pub fn art(&self) -> Option<&str> { if self.text.is_none() { Some(&self.name) } else { self.cost.first().map(|c| c.1) } }
}
/// An icon of the rail, at the one under it last used.
pub struct Orb { pub id: Str, pub now: &'static Action, /** Its grade, where it has one. */ pub mark: String, pub grades: Vec<Grade>, /** In hand, or picked. */ pub on: bool, pub usable: bool }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slots { pub used: i32, pub limit: i32 }
impl Slots { pub fn full(self) -> bool { self.used >= self.limit } }

pub struct Row {
    pub of: ModRow,
    pub part: Part,
    /// Why it can't roll now, and the mark for it.
    pub lock: Option<(String, Lock)>,
    /// The rows it excludes: one mod group.
    pub clashes: Vec<String>,
    /// The best essence that gives it, for a row only essences have.
    pub essence: Option<Str>,
    /// A click puts it on the item.
    pub addable: bool,
    /// A click takes it off.
    pub removable: bool,
    /// The held currency can't touch it.
    pub faded: bool,
}
pub struct List { pub rows: Vec<Row>, pub columns: Columns, /** The new mod's chance to land on this side. */ pub chance: Option<f64> }
/// The mods a rune unlocks, or the Genesis Tree.
pub struct Unlocked { pub part: Part, pub name: Str, pub note: String, pub help: String, pub rune: Option<Str>, pub rows: Vec<Row> }
/// The Well of Souls.
pub struct Well { pub text: String, /** How many mods are still unrevealed. */ pub left: usize, /** Something can be drawn. */ pub any: bool, pub shown: Option<WellDraw> }
#[derive(Clone)]
pub struct WellDraw { pub three: Vec<Arc<crate::pool::CraftMod>>, /** How often they were drawn: the game allows one reroll. */ pub draws: usize }
impl Bench {
    /// Whose a Well choice is: "Normal", "Otherworldly", its lord, or "Abyss".
    pub fn whose(&self, m: &Arc<crate::pool::CraftMod>) -> &'static str { if is_normal(&self.pool, std::slice::from_ref(m)) { "Normal" } else if self.pool.is_otherworldly(m) { OTHERWORLDLY } else { lord_of(m).unwrap_or("Abyss") } }
    /// The most sockets the game gives it: 3, or what its copy had. Craft adds more when asked to.
    pub fn most_sockets(&self) -> i32 { self.steps[0].item.sockets.max(crate::edits::MAX_SOCKETS) }
    pub fn numbers(&self, i: &CraftItem) -> Numbers { self.base.numbers.with(i, &stat_lines(i, &self.runes)) }
    pub fn stacked(&self) -> bool { self.item.rarity == Rarity::Unique }
    /// The bone its desecrated mods come from: the one in hand, or the one for this kind of gear.
    pub fn bone(&self) -> &str {
        let fits = |a: &&Action| a.op == Op::Desecrate && a.name.starts_with("Preserved") && a.classes.is_some_and(|c| c.takes(&self.item.class));
        self.action().filter(|a| a.op == Op::Desecrate).or_else(|| actions(self.item.game).iter().find(fits)).map_or("Preserved Rib", |a| &a.name)
    }
    pub fn held(&self) -> bool { self.held && self.pick.is_some() }
    pub fn action(&self) -> Option<&Action> { self.pick.as_ref().map(|p| &p.action) }
    /// Whether one more mod can go on this side by hand; `rare`: one only Rare items have.
    pub fn room(&self, side: Gen, rare: bool) -> bool { !self.item.finished() && rarity_for(&self.item, side, rare).is_some() }
    pub fn takes(&self, e: &Essence) -> bool { essence_outcome(&self.item, &self.pool, e, &essence_action(e, self.item.game), &[]).ok() }
    /// A part the held currency can't touch.
    pub fn faded(&self, p: &Part) -> bool { !self.narrow && self.focus.as_ref().is_some_and(|f| !f.contains(p)) }
    /// Not when the boxes show only the held currency's own mods, and this isn't one of them.
    pub fn in_focus(&self, p: &Part) -> bool { !self.narrow || self.focus.as_ref().is_some_and(|f| f.contains(p)) }
}

/// The item with all there is to say of it.
pub struct Bench {
    /// Goes up with each change to the item: what is asked for by place is about this one.
    pub rev: u64,
    /// Goes up with each new first item.
    pub run: u64,
    pub steps: Vec<Step>,
    pub at: usize,
    pub item: Arc<CraftItem>,
    /// The item before the step just made.
    pub before: Option<Arc<CraftItem>>,
    pub base: Base,
    pub pool: Arc<ModPool>,
    pub runes: Arc<Vec<Rune>>,
    pub numbers: Numbers,
    pub numbers_before: Numbers,
    pub numbers_bare: Numbers,
    pub implicits: Vec<String>,
    /// It has a white item to go back to.
    pub can_reset: bool,
    pub has_quality: bool,

    pub held: bool,
    pub pick: Option<Pick>,
    pub outcome: Option<Outcome>,
    /// What it would do to the item's mods, and the sides it would add to.
    pub fates: Vec<Fated>,
    pub adding: Sides<Lands>,
    pub can_use: bool,
    pub rail: Vec<Orb>,
    /// The omens that change what is in hand, and which are on.
    pub omens: Vec<(&'static Omen, bool)>,
    pub slots: Sides<Slots>,
    pub free: Sides<i32>,

    pub view: View,
    /// It can hold runes.
    pub sockets: bool,
    pub lists: Sides<List>,
    pub bones: Sides<Vec<Row>>,
    /// What the crafting bench has.
    pub crafts: Sides<Vec<Row>>,
    pub unlocked: Sides<Vec<Unlocked>>,
    pub blood: Vec<Blood>,
    /// The Bloodvial in hand.
    pub vial: Option<&'static str>,
    /// No weights are known for this kind of item.
    pub odds_unknown: bool,
    /** Its mods' weights are worked out from like kinds' (a sword's). */ pub estimated: bool,
    /// The held orb's grade ("II"), or its level ("L50"), for the rows it's too high for.
    pub grade: String,
    pub rolls: Vec<RollRow>,
    pub corrupting: Held,
    /// What each corrupting currency does to a unique, or to an item corrupted already.
    pub blocks: Vec<CorruptBlock>,

    pub lit: Vec<Part>,
    pub focus: Option<Vec<Part>>,
    /// The boxes list only the held currency's own mods.
    pub narrow: bool,

    pub well: Option<Well>,
    /// The Forgemarks on it, in words.
    pub marks: Vec<String>,
    /// Every essence of this gear, in the grid's order, and whether the item takes it now.
    pub essences: Vec<(Essence, bool)>,
    /// The one its button shows.
    pub essence_icon: Str,
    /// The one in hand or last picked, when this gear has it, and its rank's numeral.
    pub essence_now: Option<(Essence, &'static str)>,
    /// By the side they add to (none: nothing on this jewel), and whether the jewel takes them.
    pub emotions: Vec<(Option<Gen>, Vec<(EmotionRow, bool)>)>,
    /// An amulet's.
    pub anoint: Option<Anoint>,
}
pub struct Anoint { /** None: they couldn't be read. */ pub recipes: Option<Arc<Vec<Recipe>>>, pub refusal: Option<&'static str> }

/// What the bench is made from.
pub struct From<'a> {
    pub rev: u64,
    pub run: u64,
    pub steps: &'a [Step],
    pub at: usize,
    pub before: Option<Arc<CraftItem>>,
    pub base: &'a Base,
    pub brings: &'a Brings,
    pub special: Option<&'a SpecialData>,
    pub implicits: Vec<ImplicitRoll>,
    /// The uniques an Orb of Chance can make it.
    pub chances: Vec<String>,
    pub blood: &'a [Blood],
    pub can_reset: bool,
    pub held: bool,
    pub pick: Option<Pick>,
    /// The one of each icon's that was last used.
    pub grade_of: &'a dyn Fn(&Place<'static>) -> &'static Action,
    /// The essence last picked.
    pub essence_last: Option<&'a (Str, Gen)>,
    pub omens_on: &'a [String],
    pub view: View,
    pub well: Option<WellDraw>,
    pub recipes: Option<Arc<Vec<Recipe>>>,
}

fn sides<T>(f: impl Fn(Gen) -> T) -> Sides<T> { Sides { prefix: f(Gen::Prefix), suffix: f(Gen::Suffix) } }

/// What a currency would do; an essence's when one is in hand.
pub fn outcome_of(item: &CraftItem, pool: &ModPool, p: &Pick) -> Outcome {
    match &p.essence { Some(e) => essence_outcome(item, pool, e, &p.action, &p.omens), None => outcome(item, pool, &p.action, &p.omens) }
}
pub fn usable(item: &CraftItem, a: &Action, o: &Outcome) -> bool { o.ok() && item.gone.is_none() && (!item.locked() || on_corrupted(a.op)) }
pub fn shape_of(item: &CraftItem, brings: &Brings, special: Option<&SpecialData>) -> CorruptShape { corrupt_shape(item, !brings.runes.is_empty(), special) }

impl Bench {
    pub fn new(f: From) -> Bench {
        let step = &f.steps[f.at];
        let item = step.item.clone();
        let (i, pool, runes) = (&*item, f.base.pool.opened(&item), f.brings.runes.clone());
        let p = &*pool;
        let all = actions(i.game);
        let action = f.pick.as_ref().map(|x| &x.action);
        let op = action.map(|a| a.op);
        let essence = f.pick.as_ref().and_then(|x| x.essence.as_ref());
        let mut out = f.pick.as_ref().map(|x| outcome_of(i, p, x));
        if f.chances.is_empty() && f.pick.as_ref().is_some_and(|x| x.does() == Some(Does::AnyUnique)) { out = out.map(|o| if o.ok() { o.refuse("No unique of its item class can come of an Orb of Chance.") } else { o }) }
        let stacked = i.rarity == Rarity::Unique;
        let (lim, use_, room) = (limits(i, i.rarity), used(&i.mods), free(i));

        let what = f.pick.as_ref().and_then(Pick::does);
        let rolls = roll_rows(i, what);
        let sockets = i.game == woke_core::Game::Poe2 && i.gone.is_none() && (i.sockets > 0 || (!runes.is_empty() && can_socket(&i.class)));
        let view = match f.view { View::Corrupting if !op.is_some_and(lists_results) && !i.corrupted => View::Mods, View::Rolls if rolls.is_empty() => View::Mods, View::Sockets if !sockets => View::Mods, v => v };

        let rows = sides(|g| if stacked { vec![] } else { mod_rows(i, p, g, out.as_ref()) });
        let chance = sides(|g| if op == Some(Op::Bench) { None } else { match out.as_ref().filter(|o| o.ok()).and_then(|o| o.lands) { Some(l) => Some(l[g]).filter(|p| *p > 0.), None if op == Some(Op::Swap) => out.as_ref().filter(|o| o.ok() && o.has_chances()).map(|o| o.adds[g].iter().filter_map(|l| l.chance).sum()).filter(|p| *p > 0.), None => side_chance(&rows[g]) } });
        let (fated, adding) = out.as_ref().filter(|o| usable(i, &o.action, o)).map_or_else(Default::default, |o| (fates(i, p, f.special, o), crate::fates::lands(i, o)));
        let lit = action.map_or(vec![], |a| lit_by(a, essence, out.as_ref()));
        // A bone lands where its own mods can; the side's share of the pool isn't its.
        let lands = |o: &Outcome, g: Gen| !o.adds[g].is_empty() || (o.action.op != Op::Desecrate && chance[g].is_some());
        let focus = out.as_ref().filter(|_| f.held && essence.is_none()).and_then(|o| focus_of(i, o, &lit, |g| lands(o, g)));
        let narrow = focus.is_some() && f.pick.as_ref().is_some_and(|x| own_list(&x.action, &x.omens));
        let faded = |part: &Part| !narrow && focus.as_ref().is_some_and(|f| !f.contains(part));
        let hand = |g, rare| !i.finished() && rarity_for(i, g, rare).is_some();

        let row = |r: ModRow, clashes: Vec<String>, part: Part, whole: bool| {
            // An essence's own mod on a full side locks only when no essence that gives it
            // works: a Perfect one takes a mod off itself.
            let full = r.state == State::Special && room[r.side] <= 0 && !essence_row_open(i, p, &r.key);
            let can = r.state == State::Can || (r.state == State::Blocked && r.lock == Some(Lock::Full));
            let own = r.on.map(|at| &i.mods[at]);
            Row {
                lock: lock_text(&r, full).zip(lock_mark(&r, full)),
                essence: (r.state == State::Special).then(|| essences_for(&r.key, p).first().map(|e| e.essence.clone())).flatten(),
                addable: can && (!part_is_bone(&part) || r.data.as_ref().is_some_and(|m| fits(i, m, Comes { desecrated: true, ..Comes::default() }).add)) && hand(r.side, part_is_bone(&part)) && (r.data.is_some() || r.tiers.iter().filter(|t| !t.too_high).count() == 1),
                removable: r.state == State::On && own.is_some(),
                faded: whole && faded(&part),
                clashes, part, of: r,
            }
        };
        let list = |g: Gen| {
            let from = &rows[g];
            let mut order: Vec<usize> = (0..from.len()).collect();
            // One steady order, by spawn weight, whatever is held; those only an essence gives come last.
            let last = |r: &ModRow| r.key.contains("|essence|");
            order.sort_by(|a, b| last(&from[*a]).cmp(&last(&from[*b])).then_with(|| from[*b].weight.total_cmp(&from[*a].weight)));
            List {
                columns: columns(from.iter()), chance: chance[g],
                rows: order.into_iter().map(|at| {
                    let r = from[at].clone();
                    let part = if r.state == State::Blocked && r.lock == Some(Lock::Full) { Part::Full(g) } else { Part::Mods(g, r.state) };
                    row(r, clashes(from, at).into_iter().map(|c| from[c].key.clone()).collect(), part, true)
                }).filter(|r| !narrow || focus.as_ref().is_some_and(|f| f.contains(&r.part))).collect(),
            }
        };
        let lists = sides(list);
        // A search from the sockets finds mods too.
        let mods = !stacked && matches!(view, View::Mods | View::Sockets);
        // The lord an omen names for the bone in hand: only that one's mods are listed.
        let bone = f.pick.as_ref().filter(|x| f.held && x.action.op == Op::Desecrate);
        let lord = bone.and_then(|x| x.omens.iter().find_map(|o| o.lord));
        // A bone in hand that can't bring the otherworldly ones doesn't list them.
        let listed = |r: &ModRow| (lord.is_none() || r.lord == lord) && (r.badge != OTHERWORLDLY || r.on.is_some() || bone.is_none_or(|x| x.action.otherworldly));
        let bones = sides(|g| if mods { bone_rows(i, p, g).into_iter().filter(listed).map(|r| row(r, vec![], Part::Bones(g), false)).collect() } else { vec![] });
        let crafts = sides(|g| if !mods { vec![] } else { crafts::rows(i, p, g).into_iter().map(|r| {
            let (part, own) = (Part::Bench(g), r.on.is_some());
            Row { lock: (r.state == State::Blocked).then(|| (r.why.clone(), r.lock.unwrap_or(Lock::Other))), clashes: vec![], essence: None, addable: r.state == State::Can, removable: own, faded: false, part, of: r }
        }).collect() });
        let unlocked = sides(|g| if !mods { vec![] } else {
            pool_rows(i, p, g).into_iter().map(|(name, rows)| {
                let rune = runes.iter().find(|r| r.effect.unlocks.as_deref() == Some(&*name)).map(|r| r.name.clone());
                let part = Part::Pool(g, name.clone());
                let genesis = name.strip_prefix("Genesis ").filter(|k| !k.contains(' '));
                Unlocked {
                    note: match (&genesis, &rune) {
                        (Some(_), _) => "birthed by the Genesis Tree".into(),
                        (_, Some(r)) => format!("with {r} socketed"),
                        _ => format!("with a rune that unlocks {name}"),
                    },
                    help: match genesis {
                        Some(k) => format!("Only on a Ring or Belt the Genesis Tree births, with the node for {k}-related Modifiers. Each is as likely."),
                        None => format!("Only with a rune that says “Can roll {name} modifiers” in a socket. The chances are among these alone, by Craft of Exile's weights."),
                    },
                    rows: rows.into_iter().map(|r| row(r, vec![], part.clone(), false)).collect(),
                    part, name, rune,
                }
            }).collect()
        });

        let rail: Vec<Orb> = places(i, all).into_iter().map(|at| {
            let now = (f.grade_of)(&at);
            let done = |a: &Action| outcome(i, p, a, &[]);
            Orb {
                id: at.id.into(), now, mark: if graded(now) { grade_mark(now).into() } else { String::new() },
                grades: at.all.iter().map(|x| Grade {
                    id: x.id.clone(), name: x.name.clone(), mark: told(x).into(), level: x.min_level.filter(|l| *l > 0), usable: done(x).ok(), head: x.harvest.map(|h| (h.head(), h.word())), cost: x.cost.clone(), text: (x.group == Group::Craft).then(|| x.text.clone()),
                    icon: matches!(x.op, Op::Catalyst | Op::Flux | Op::Forgemark).then(|| x.name.clone()), title: match x.min_level { Some(l) => format!("{}: modifiers of level {l} or more", x.name), None => x.name.to_string() },
                    empty: x.min_level.is_some() && matches!(x.op, Op::Add | Op::Swap | Op::Reroll) && { let o = done(x); o.ok() && o.can_add().next().is_none() },
                }).collect(),
                on: essence.is_none() && action.is_some_and(|x| place(x) == at.id),
                usable: done(now).ok(),
            }
        }).collect();
        let grade = match action {
            Some(a) if grades(a, all).iter().any(|g| g.id == a.id) => grade_mark(a).into(),
            Some(Action { min_level: Some(l), .. }) => format!("L{l}"),
            _ => String::new(),
        };

        let takes = |e: &Essence| essence_outcome(i, p, e, &essence_action(e, i.game), &[]).ok();
        let grid = !i.finished() && !stacked;
        let mut essences: Vec<(Essence, bool)> = p.essences.iter().map(|e| (e.clone(), grid && takes(e))).collect();
        essences.sort_by(|a, b| by_name(&a.0.family, &b.0.family).then_with(|| b.0.level.cmp(&a.0.level)).then_with(|| by_name(&a.0.essence, &b.0.essence)));
        let essence_now = essence.filter(|e| e.emotion.is_none()).map(|e| (e.essence.clone(), e.side)).or_else(|| f.essence_last.cloned())
            .and_then(|(name, side)| { let of = || p.essences.iter().filter(|e| e.essence == name); of().find(|e| e.side == side).or_else(|| of().next()).cloned() })
            .map(|e| {
                let refs: Vec<&Essence> = p.essences.iter().collect();
                let ranks = essence_grid(&refs, &p.essences);
                let at = ranks.rows.iter().find_map(|r| r.cells.iter().position(|c| c.is_some_and(|c| c.essence == e.essence)));
                let mark = at.map_or("", |n| ranks.heads[n].0);
                (e, mark)
            });
        // That one, else the best this item takes.
        let essence_icon = essence_now.as_ref().map(|e| e.0.essence.clone())
            .or_else(|| { let mut best: Vec<_> = essences.iter().filter(|e| !e.0.alloy).collect(); best.sort_by_key(|e| std::cmp::Reverse(e.0.level)); best.iter().find(|e| e.1).map(|e| e.0.essence.clone()) })
            .or_else(|| essences.iter().find(|e| !e.0.alloy).map(|e| e.0.essence.clone()))
            .unwrap_or_else(|| "Essence of Greed".into());
        let emotions = if !grid || f.brings.emotions.is_empty() { vec![] } else {
            emotion_sides(&f.brings.emotions).into_iter().map(|(g, rows)| (g, rows.into_iter().map(|r| {
                let ok = match g { Some(g) => r.only(g).held(None), None => r.held(None) }.is_some_and(|e| takes(&e));
                (r, ok)
            }).collect())).collect()
        };

        let mut shape = shape_of(i, f.brings, f.special);
        shape.sure |= f.pick.as_ref().is_some_and(|p| p.omens.iter().any(|o| o.name == SURE));
        let with = With { chances: &f.chances, does: what, enchants: &f.brings.enchants, shape: &shape, special: f.special, implicits: &f.implicits };
        let blocks = if stacked { unique_blocks(i, &with) } else {
            let was = i.before.as_deref().map(|b| (b, shape_of(b, f.brings, f.special)));
            corrupted_blocks(i, &with, was.as_ref().map(|(b, s)| (*b, s)))
        };
        let well = i.mods.iter().position(|m| m.unrevealed).map(|v| {
            let m = &i.mods[v];
            let from = well_choices(i, p, v);
            let normal = from.iter().filter(|c| is_normal(p, c)).count();
            let said = format!("{} desecrated{} mods{}", from.len() - normal, if normal > 0 { format!(" and {normal} own") } else { String::new() }, m.veil.as_ref().and_then(|v| v.lord).map_or(String::new(), |l| format!(" ({l} only)")));
            let text = match &f.well {
                _ if from.is_empty() => "Nothing in the data fits this unrevealed modifier.".into(),
                Some(w) => format!("Keep one. From {said}: one or more desecrated, the rest by weight (players' counts).{}", if w.draws > 1 { format!(" Rerolled {}×; the game allows one.", w.draws - 1) } else { String::new() }),
                None => format!("This {} comes from {said}.", m.side.word()),
            };
            Well { text, left: i.mods.iter().filter(|m| m.unrevealed).count(), any: !from.is_empty(), shown: f.well }
        });
        let numbers = |i: &CraftItem| f.base.numbers.with(i, &stat_lines(i, &runes));

        Bench {
            rev: f.rev, run: f.run, steps: f.steps.to_vec(), at: f.at,
            numbers: numbers(i), numbers_before: f.before.as_deref().map(numbers).unwrap_or_default(), numbers_bare: f.base.numbers.bare(),
            implicits: i.implicits.clone().unwrap_or_else(|| implicit_lines(&f.base.copy, false)).iter().map(|l| raised(l, i.raise_line(l))).collect(),
            can_reset: f.can_reset, has_quality: f.base.numbers.weapon.is_some() || f.base.numbers.defence.is_some(),
            can_use: op != Some(Op::Bench) && out.as_ref().is_some_and(|o| usable(i, &o.action, o)),
            omens: action.map_or(vec![], |a| omens_for(a, i).into_iter().map(|o| (o, f.omens_on.iter().any(|n| n == o.name))).collect()),
            slots: sides(|g| Slots { used: use_[g], limit: lim[g] }), free: room,
            estimated: p.estimated(),
            odds_unknown: !p.weighted() && !out.as_ref().is_some_and(Outcome::has_chances),
            blood: if mods { f.blood.to_vec() } else { vec![] },
            vial: action.filter(|a| a.mark == Some(Mark::Blood)).and_then(|a| a.vial),
            blocks,
            corrupting: corrupting(op, i, &with),
            marks: if i.finished() { vec![] } else { i.mods.iter().filter_map(|m| m.mark.as_ref()).map(mark_label).collect() },
            anoint: takes_anoint(&i.class).then(|| Anoint { recipes: f.recipes, refusal: refusal(i) }),
            essences: if grid { essences } else { vec![] },
            before: f.before, base: f.base.clone(), held: f.held, pick: f.pick, outcome: out, fates: fated, adding,
            view, sockets, lists, bones, crafts, unlocked, rolls, grade, rail, lit, focus, narrow, well, essence_icon, essence_now, emotions, runes, pool, item,
        }
    }
}
fn part_is_bone(p: &Part) -> bool { matches!(p, Part::Bones(_)) }
