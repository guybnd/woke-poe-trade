//! What a currency (with its omens) does to an item: whether it can be used, which
//! mods it may take, and every mod it may add with its chance from the spawn
//! weights. The same rules in both games; the differences are in actions.rs.
use crate::actions::{Action, Omen, Op, Does, does};
use crate::catalysts::{least, likelier};
use crate::crafts::crafted;
use crate::harvest::{Harvest, turned, type_word};
use crate::item::{CraftItem, ItemMod, Mark, Rarity};
use crate::metamods::{Blocked, Metamods, blocked_by, blocks_on, essence_stopper, is_block, kept, leaves, metamods, sides_text, some_of, types_text, ways};
use crate::pool::{CraftMod, Essence, Gen, ModPool, Sides};
use crate::text::{pct, re, wording};
use crate::{Str, pool};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_base::num::round;
use woke_core::Game;
use woke_net::js::num;

/// Rare jewels take two of each (PoE 2's jewel kinds are named after their base).
fn is_jewel(kind: &str) -> bool { kind.contains("Jewel") || matches!(kind.strip_prefix("Time-Lost_").unwrap_or(kind), "Ruby" | "Emerald" | "Sapphire" | "Diamond") }
/// PoE 2's flasks and charms are never Rare. (PoE 1's flasks have no mod list here.)
pub fn magic_only(kind: Option<&str>) -> bool { matches!(kind, Some("Life_Flasks" | "Mana_Flasks" | "Charms" | "Coins")) }
/// How far past its maximum a Vaal Infuser takes an item's quality.
pub const INFUSED: i32 = 10;
const NO_RARE: &str = "Flasks and charms can't be Rare: they are Normal, Magic or Unique only.";

fn limits_of(rarity: Rarity, kind: Option<&str>) -> Sides<i32> {
    let n = match rarity {
        Rarity::Rare if magic_only(kind) => 1,
        Rarity::Magic => 1,
        Rarity::Rare => if kind.is_some_and(is_jewel) { 2 } else { 3 },
        _ => 0,
    };
    Sides { prefix: n, suffix: n }
}
/// How many mods a reroll rolls: a PoE 1 rare jewel takes 3 or 4, not gear's 4 to 6, and no item more than its room.
pub fn rolls_of(a: &Action, kind: Option<&str>, room: Sides<i32>) -> (usize, usize) {
    let r = a.rolls.unwrap_or((1, 1));
    let (lo, hi) = if a.game == Game::Poe1 && r.1 > 4 && kind.is_some_and(is_jewel) { (3, 4) } else { r };
    let most = (room.prefix + room.suffix) as usize;
    (lo.min(most), hi.min(most))
}
/// How likely each number of mods is. A PoE 1 rare's 4, 5 or 6: 8, 3 and 1 in 12; a jewel's 3 or 4: 65 and 35%
/// (players' counts, as Craft of Exile has them). With less room than that, what's left of it.
pub fn spread(a: &Action, kind: Option<&str>, room: Sides<i32>) -> Vec<(usize, f64)> {
    let r = a.rolls.unwrap_or((1, 1));
    let all: Vec<(usize, f64)> = match r {
        (4, 6) if kind.is_some_and(is_jewel) => vec![(3, 0.65), (4, 0.35)],
        (4, 6) => vec![(4, 8. / 12.), (5, 3. / 12.), (6, 1. / 12.)],
        (lo, hi) => (lo..=hi).map(|n| (n, 1. / (hi - lo + 1) as f64)).collect(),
    };
    let most = (room.prefix + room.suffix) as usize;
    let mut out: Vec<(usize, f64)> = vec![];
    for (n, p) in all { let n = n.min(most); match out.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 += p, None => out.push((n, p)) } }
    out
}
/// "4 (67%), 5 (25%) or 6 (8.3%)"; "1 or 2" where each is as likely.
pub fn spread_text(all: &[(usize, f64)]) -> String {
    let one = |x: &(usize, f64)| if all.iter().all(|o| o.1 == all[0].1) { x.0.to_string() } else { format!("{} ({})", x.0, pct(x.1)) };
    let (last, rest) = all.split_last().expect("one at least");
    if rest.is_empty() { one(last) } else { format!("{} or {}", rest.iter().map(one).collect::<Vec<_>>().join(", "), one(last)) }
}
/// The highest level of the random mods beside a PoE 1 essence's own: "Properties restricted to level 60 and below".
pub fn essence_cap(name: &str) -> Option<i32> { [("Whispering ", 35), ("Muttering ", 45), ("Weeping ", 60), ("Wailing ", 75)].iter().find(|x| name.starts_with(x.0)).map(|x| x.1) }
/// The item's room at this rarity, with what a rune gives and its base gives or takes.
pub fn limits(item: &CraftItem, rarity: Rarity) -> Sides<i32> { limits_with(item, rarity, &item.mods) }
/// The same with only these of its mods: what one gives goes with it.
pub fn limits_with<'a>(item: &'a CraftItem, rarity: Rarity, mods: impl IntoIterator<Item = &'a ItemMod>) -> Sides<i32> {
    let mut l = limits_of(rarity, item.kind.as_deref());
    let extra = item.extra_with(mods);
    let more = |g| extra[g] + item.base_room.map_or(0, |x| x[g]);
    for g in Gen::BOTH { if l[g] != 0 { l[g] = (l[g] + more(g)).max(0) } }
    l
}
/// The mods of each side. A unique's own take no slot.
pub fn used<'a>(mods: impl IntoIterator<Item = &'a ItemMod>) -> Sides<i32> {
    let mut out = Sides::default();
    for m in mods { if !m.unique { out[m.side] += 1 } }
    out
}
fn left(limits: Sides<i32>, used: Sides<i32>) -> Sides<i32> { Sides { prefix: (limits.prefix - used.prefix).max(0), suffix: (limits.suffix - used.suffix).max(0) } }
/// How many more mods each side takes now.
pub fn free(item: &CraftItem) -> Sides<i32> { left(limits(item, item.rarity), used(&item.mods)) }

/// The least rarity with room for one more mod on that side: its own, else the one adding it
/// by hand makes it. `rare`: a mod only a Rare can have (a bone's, a Bloodmark's).
pub fn rarity_for(item: &CraftItem, side: Gen, rare: bool) -> Option<Rarity> {
    let up = [Rarity::Normal, Rarity::Magic, Rarity::Rare];
    let up = &up[..if magic_only(item.kind.as_deref()) { 2 } else { 3 }];
    let at = up.iter().position(|r| *r == item.rarity)?;
    let used = used(&item.mods);
    up[at..].iter().copied().find(|&r| {
        let l = limits(item, r);
        // The other side's mods must fit it too.
        l[side] > used[side] && (r == item.rarity || used[side.other()] <= l[side.other()]) && (!rare || r == Rarity::Rare)
    })
}

/// A ladder of one mod (side, family and wording) and the chance of each tier.
#[derive(Clone, Debug)]
pub struct AddLine {
    pub side: Gen,
    pub family: Str,
    /// The best tier's text the item can roll.
    pub text: Str,
    pub words: Str,
    pub best: i32,
    pub worst: i32,
    /// The sum of its tiers'; none when no tier's weight is known.
    pub chance: Option<f64>,
    pub tiers: Vec<(Arc<CraftMod>, Option<f64>)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /** The chance of each mod being on the item after. */ Exact,
    /** A reroll's: the mod's share of its side's weight, for each one rolled. */ Share,
    /** No chances: unknown weights, desecrated mods. */ None,
}
#[derive(Clone, Debug)]
pub struct Outcome {
    pub action: Action,
    pub omens: Vec<Omen>,
    /// Why it can't be used.
    pub why: Option<String>,
    /// Takes mods the item has.
    pub destructive: bool,
    pub rarity: Rarity,
    pub mode: Mode,
    pub adds: Sides<Vec<AddLine>>,
    /// The mods it may take off, by their place, with their chance of going.
    pub removes: Vec<(usize, f64)>,
    /// An essence's own.
    pub forced: Option<Essence>,
    /// Those whose weight isn't known: left out of the chances.
    pub unknown: usize,
    pub notes: Vec<String>,
    /// What a PoE 1 bench mod makes of this currency, in a few words ("keeps suffixes").
    pub says: Vec<String>,
    /// Where the one modifier it's sure to bring lands (Harvest).
    pub lands: Option<Sides<f64>>,
}
impl Outcome {
    pub fn ok(&self) -> bool { self.why.is_none() }
    pub(crate) fn refuse(self, why: impl Into<String>) -> Outcome { Outcome { why: Some(why.into()), ..self } }
    /// Whether it has chances of its own to show.
    pub fn has_chances(&self) -> bool { self.ok() && self.mode != Mode::None && self.lines().any(|l| l.tiers.iter().any(|t| t.1.is_some())) }
    pub fn lines(&self) -> impl Iterator<Item = &AddLine> { self.adds.iter().flatten() }
    /// Those it can really add now.
    pub fn can_add(&self) -> impl Iterator<Item = &AddLine> { self.lines().filter(|l| l.tiers.iter().any(|t| t.1.is_some_and(|p| p != 0.))) }
    /// The locked sides stay, and those a "1 Prefix Modifier cannot be changed" picks.
    fn keeps(&mut self, meta: &Metamods, more: &str) {
        for (g, k) in &meta.some {
            self.says.push(format!("keeps {k} {}{}", g.word(), if *k == 1 { "" } else { "es" }));
            self.notes.push(format!("{k} {}{}, picked at random, can't be changed.", g.word(), if *k == 1 { "" } else { "es" }));
        }
        let keeps = &meta.keeps;
        if keeps.is_empty() { return }
        self.says.push(format!("keeps {}", sides_text(keeps)));
        self.notes.push(format!("The {} cannot be changed, so they stay.{more}", sides_text(keeps)));
    }
    /// The mods found, of the pool's, with their chances.
    fn lists(&mut self, mods: &[Arc<CraftMod>], seen: &Seen, chances: &Chances) {
        let known = chances.iter().any(Option::is_some);
        if !known { self.mode = Mode::None }
        self.unknown = seen.0.iter().filter(|&&i| mods[i].weight <= 0.).count();
        self.adds = lines_of(seen.0.iter().map(|&i| (&mods[i], if known { chances[i] } else { None })));
    }
}

#[derive(Clone)]
struct Room<'a> { free: Sides<i32>, families: Vec<&'a Str> }
fn room<'a>(mods: impl IntoIterator<Item = &'a ItemMod> + Clone, limits: Sides<i32>) -> Room<'a> {
    Room { free: left(limits, used(mods.clone())), families: mods.into_iter().filter_map(|m| m.data.as_deref()).flat_map(CraftMod::families).collect() }
}
impl<'a> Room<'a> {
    fn has(&self, families: &[Str]) -> bool { families.iter().any(|f| self.families.contains(&f)) }
    fn taking(&self, m: &'a CraftMod) -> Room<'a> {
        let mut out = self.clone();
        out.free[m.side] -= 1;
        out.families.extend(m.families());
        out
    }
}
#[derive(Clone, Default)]
struct Filter { level: i32, min: i32, side: Option<Gen>, blocks: Vec<Blocked>, /** Those that come so many times as often: each of the pool's or not. */ likelier: Option<(Vec<bool>, f64)>, /** Only these of the pool's. */ only: Option<Vec<bool>> }
impl Filter {
    fn weight(&self, mods: &[Arc<CraftMod>], i: usize) -> f64 { mods[i].weight * self.likelier.as_ref().map_or(1., |(which, times)| if which[i] { *times } else { 1. }) }
    fn has(&self, i: usize) -> bool { self.only.as_ref().is_none_or(|o| o[i]) }
    fn lets(&self, m: &CraftMod, r: &Room) -> bool {
        m.level <= self.level && m.level >= self.min && self.side.is_none_or(|s| s == m.side) && r.free[m.side] > 0 && blocked_by(m, &self.blocks).is_none() && !r.has(m.families())
    }
}
/// The places of mods in the pool, each once, as they were found.
#[derive(Default)]
struct Seen(Vec<usize>, HashSet<usize>);
impl Seen { fn add(&mut self, i: usize) { if self.1.insert(i) { self.0.push(i) } } fn is_empty(&self) -> bool { self.0.is_empty() } }
/// By the mods' places in the pool; none for one that can't come.
type Chances = Vec<Option<f64>>;

fn candidates(mods: &[Arc<CraftMod>], r: &Room, f: &Filter) -> Seen { let mut out = Seen::default(); for (i, m) in mods.iter().enumerate() { if f.has(i) && f.lets(m, r) { out.add(i) } } out }
fn weighted(mods: &[Arc<CraftMod>], r: &Room, f: &Filter) -> Vec<usize> { (0..mods.len()).filter(|&i| mods[i].weight > 0. && f.has(i) && f.lets(&mods[i], r)).collect() }
/// The chance of each mod being the one added.
fn draw_once(mods: &[Arc<CraftMod>], r: &Room, f: &Filter) -> Vec<(usize, f64)> {
    let list = weighted(mods, r, f);
    let total = list.iter().fold(0., |n, &i| n + f.weight(mods, i));
    list.into_iter().map(|i| (i, f.weight(mods, i) / total)).collect()
}
/// The chance of each being among `count` added one after another: exact.
fn draw_many(mods: &[Arc<CraftMod>], r: &Room, f: &Filter, count: usize) -> Chances {
    let first = draw_once(mods, r, f);
    let mut out = vec![None; mods.len()];
    for &(i, p) in &first { out[i] = Some(p) }
    if count > 1 {
        for (x, px) in first {
            for (i, p) in draw_many(mods, &r.taking(&mods[x]), f, count - 1).into_iter().enumerate() { if let Some(p) = p { add(&mut out, i, px * p) } }
        }
    }
    out
}
fn add(to: &mut Chances, i: usize, p: f64) { to[i] = Some(to[i].unwrap_or(0.) + p) }
/// Each mod's share of its side's weight: a reroll's view.
fn shares(mods: &[Arc<CraftMod>], r: &Room, f: &Filter) -> Chances {
    let mut out = vec![None; mods.len()];
    let list = weighted(mods, r, f);
    for g in Gen::BOTH {
        let side = || list.iter().copied().filter(|&i| mods[i].side == g);
        let total = side().fold(0., |n, i| n + f.weight(mods, i));
        for i in side() { out[i] = Some(f.weight(mods, i) / total) }
    }
    out
}

/// What one use makes of a mod: its chance to be on the item after, or that it can come and no weights are known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Once { Odds(f64), Unknown }
/// How many times the draws of a reroll are followed, for each way it can start.
const FOLLOWED: usize = 64;
/// The chance that one use of `action` leaves one of these on the item, however many mods it rolls; none: it can't.
pub fn once(item: &CraftItem, pool: &ModPool, action: &Action, want: &dyn Fn(&CraftMod) -> bool) -> Option<Once> {
    let o = outcome(item, pool, action, &[]);
    if !o.ok() { return None }
    if action.op == Op::Flux {
        let into = |at: usize| match action.harvest { Some(Harvest::Turn(what, from, to)) => turned(item, pool, at, what, from, to), _ => fluxed(item, pool, at, action.element.unwrap_or("")) };
        return Some(o.removes.iter().filter(|r| into(r.0).is_some_and(|m| want(&m))).map(|r| r.1).sum::<f64>()).filter(|p| *p > 0.).map(Once::Odds);
    }
    if !matches!(action.op, Op::Add | Op::Swap | Op::Reroll) || !o.lines().flat_map(|l| &l.tiers).any(|t| want(&t.0)) { return None }
    if !o.has_chances() { return Some(Once::Unknown) }
    let odds = if action.op == Op::Reroll || (action.op == Op::Swap && action.count.is_some_and(|n| n > 1)) { followed(item, pool, action, o.rarity, want) } else { o.lines().flat_map(|l| &l.tiers).filter(|t| want(&t.0)).filter_map(|t| t.1).sum() };
    (odds > 0.).then_some(Once::Odds(odds))
}
/// The same for one that draws several, each from what the ones before left. The draws are followed as if none
/// of these came, and their share at each draw is what was missed: far steadier than counting how often one comes.
fn followed(item: &CraftItem, pool: &ModPool, a: &Action, rarity: Rarity, want: &dyn Fn(&CraftMod) -> bool) -> f64 {
    let (mods, limits) = (&pool.mods, limits(item, rarity));
    let typed = |t: &str| -> Vec<bool> { mods.iter().map(|m| pool.counts.is(m, t)).collect() };
    let likelier = match a.harvest { Some(Harvest::Same(times)) => { let on = pool.counts.on(&item.mods); Some((mods.iter().map(|m| pool.counts.share(m, on)).collect(), times)) } _ => None };
    let all = Filter { level: item.level, min: a.min_level.unwrap_or(0), likelier, ..Filter::default() };
    let sure = a.harvest.and_then(Harvest::sure).map(|t| Filter { only: Some(typed(t)), blocks: item.cannot_roll.clone(), ..all.clone() });
    // What stays, how likely that is, and how many come then.
    let ways = ways(item);
    let mut starts: Vec<(Vec<&ItemMod>, f64, Vec<(usize, f64)>)> = vec![];
    for w in &ways {
        let of = ways.len() as f64;
        if a.op == Op::Reroll {
            let stay: Vec<&ItemMod> = w.mods.iter().zip(kept(w)).filter(|x| x.1).map(|x| x.0).collect();
            let come = spread(a, item.kind.as_deref(), limits).into_iter().map(|(n, p)| (n.saturating_sub(stay.len()).max(sure.is_some() as usize), p)).collect();
            starts.push((stay, 1. / of, come));
        } else {
            let sets = some_of(&removable(w, &[]), a.count.unwrap_or(1));
            for gone in &sets { starts.push((w.mods.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|m| m.1).collect(), 1. / (of * sets.len() as f64), vec![(gone.len(), 1.)])) }
        }
    }
    let mut seed = 7u64;
    let mut rnd = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    let times = (FOLLOWED / starts.len().max(1)).max(8);
    let mut sum = 0.;
    for (stay, how, come) in &starts {
        let f = Filter { blocks: blocks_on(item, stay.iter().copied()), ..all.clone() };
        let (first, most) = (room(stay.iter().copied(), limits_with(item, rarity, stay.iter().copied())), come.iter().map(|c| c.0).max().unwrap_or(0));
        for _ in 0..times {
            let (mut s, mut missed) = (first.clone(), vec![1.]);
            for k in 0..most {
                let list = draw_once(mods, &s, sure.as_ref().filter(|_| k == 0).unwrap_or(&f));
                let hit: f64 = list.iter().filter(|x| want(&mods[x.0])).map(|x| x.1).sum();
                missed.push(missed[k] * (1. - hit).max(0.));
                let mut left = rnd() * (1. - hit);
                let Some(next) = list.iter().filter(|x| !want(&mods[x.0])).find(|x| { left -= x.1; left <= 0. }).or_else(|| list.iter().rfind(|x| !want(&mods[x.0]))) else { break };
                s = s.taking(&mods[next.0]);
            }
            sum += how / times as f64 * come.iter().map(|(n, p)| p * (1. - missed[(*n).min(missed.len() - 1)])).sum::<f64>();
        }
    }
    sum
}

/// Ladders, most likely first; those of no known weight have no chance.
pub fn lines_of<'a>(all: impl Iterator<Item = (&'a Arc<CraftMod>, Option<f64>)>) -> Sides<Vec<AddLine>> {
    let mut groups: Vec<AddLine> = vec![];
    // A rune's mod can read as the item's own (Marksman's Critical Hit Chance): each has its own tiers.
    let mut by: HashMap<(Gen, &Str, &Str, Option<&Str>), usize> = HashMap::new();
    for (m, p) in all {
        let at = *by.entry((m.side, &m.family, &m.words, m.pool.as_ref())).or_insert_with(|| {
            groups.push(AddLine { side: m.side, family: m.family.clone(), text: m.text.clone(), words: m.words.clone(), best: m.tier, worst: m.tier, chance: None, tiers: vec![] });
            groups.len() - 1
        });
        let g = &mut groups[at];
        g.tiers.push((m.clone(), p));
        if m.tier < g.best { g.best = m.tier; g.text = m.text.clone() }
        g.worst = g.worst.max(m.tier);
        if let Some(p) = p { g.chance = Some(g.chance.unwrap_or(0.) + p) }
    }
    let mut out = Sides::<Vec<AddLine>>::default();
    for mut g in groups { g.tiers.sort_by_key(|t| t.0.tier); out[g.side].push(g) }
    for g in Gen::BOTH { out[g].sort_by(|a, b| b.chance.unwrap_or(-1.).total_cmp(&a.chance.unwrap_or(-1.)).then_with(|| a.first().order(b.first()))) }
    out
}
impl AddLine {
    /// The mod its text is from.
    fn first(&self) -> &CraftMod { self.tiers.iter().map(|t| &t.0).find(|m| m.text == self.text).expect("one of its tiers") }
    pub fn has(&self, m: &ItemMod) -> bool { self.tiers.iter().any(|t| pool::same(m, &t.0)) }
}

/// The mods a removal can take: never fractured ones or a locked side's; an omen narrows it.
fn removable(item: &CraftItem, omens: &[Omen]) -> Vec<usize> {
    let stay = kept(item);
    let side = omens.iter().find_map(|o| o.side);
    let mut list: Vec<usize> = (0..item.mods.len()).filter(|&i| !stay[i] && side.is_none_or(|s| s == item.mods[i].side) && (item.mods[i].desecrated || !omens.iter().any(|o| o.desecrated))).collect();
    if omens.iter().any(|o| o.lowest) {
        let level = |i: usize| crate::fates::mod_level(&item.mods[i]);
        if let Some(low) = list.iter().filter_map(|&i| level(i)).min() { list.retain(|&i| level(i) == Some(low)) }
    }
    list
}
fn each_as_likely(list: &[usize]) -> Vec<(usize, f64)> { list.iter().map(|&i| (i, 1. / list.len() as f64)).collect() }

/// What Scouring leaves (PoE 1): Normal with nothing on it, Magic with one modifier, as it
/// was with two or more (poewiki, Orb of Scouring).
pub fn cleared_rarity(was: Rarity, kept: usize) -> Rarity { match kept { 0 => Rarity::Normal, 1 => Rarity::Magic, _ => was } }

/// "Desecrating an item with the Mark of the Abyssal Lord modifier always removes that
/// modifier, replacing it with an Unrevealed Desecrated modifier of a higher tier" (keywords.json).
fn is_abyss_mark(m: &ItemMod) -> bool { !m.fractured && m.lines.iter().any(|l| l.contains("Mark of the Abyssal Lord")) }
pub struct Replaces { pub sides: Vec<Gen>, pub out: Vec<usize>, /** The Mark of the Abyssal Lord: always. */ pub mark: bool }
/// What a bone replaces: the Mark of the Abyssal Lord always (the new mod goes on its side, or
/// the omen's); else, when it has no room, the sides its mods could go on and the mods there it
/// may replace. None when there is room.
pub fn bone_replaces(item: &CraftItem, pool: &ModPool, limits: Sides<i32>, side: Option<Gen>) -> Option<Replaces> {
    if let Some(i) = item.mods.iter().position(is_abyss_mark) { return Some(Replaces { sides: vec![side.unwrap_or(item.mods[i].side)], out: vec![i], mark: true }) }
    let free = left(limits, used(&item.mods));
    let sides: Vec<Gen> = Gen::BOTH.into_iter().filter(|&g| side.is_none_or(|s| s == g) && limits[g] > 0 && pool.desecrated.iter().any(|d| d.side == g)).collect();
    if sides.is_empty() || sides.iter().any(|&g| free[g] > 0) { return None }
    let out = item.mods.iter().enumerate().filter(|(_, m)| sides.contains(&m.side) && !m.fractured && !m.unique).map(|m| m.0).collect();
    Some(Replaces { sides, out, mark: false })
}

/// The mods a Forgemark can go on: not fractured, desecrated, a unique's own, or marked
/// already; a Bloodvial's only on a suffix.
pub fn markable(item: &CraftItem, a: &Action) -> Vec<usize> {
    item.mods.iter().enumerate().filter(|(_, m)| !m.fractured && !m.desecrated && !m.unrevealed && !m.unique && m.mark.is_none() && (a.mark != Some(Mark::Blood) || m.side == Gen::Suffix)).map(|m| m.0).collect()
}

fn takes(a: &Action) -> String { a.takes.iter().map(|r| r.name()).collect::<Vec<_>>().join(" or ") }
fn class_word(item: &CraftItem) -> &str { if item.class.is_empty() { "this item" } else { &item.class } }

/// Whether a line has a number with a range: "+30(20-30)%".
fn ranged(line: &str) -> bool { re!(r"[0-9]\(-?[0-9.]+--?[0-9.]+\)").is_match(line) }
/// Why no currency changes a locked item.
fn stuck(item: &CraftItem) -> &'static str { if item.sanctified { "The item is sanctified: no currency changes it." } else { "The item is corrupted: no currency changes it." } }
/// The modifier a flux makes of the one at this place: the same words with its element, at the same tier.
/// Chaos Resistance has six tiers to the others' eight (Craft of Exile's list of equivalents).
pub fn fluxed(item: &CraftItem, pool: &ModPool, at: usize, to: &str) -> Option<Arc<CraftMod>> {
    let m = &item.mods[at];
    let own = m.data.as_ref().filter(|_| !m.fractured && !m.unrevealed && !m.unique)?;
    let from = ["Fire", "Cold", "Lightning"].into_iter().find(|e| *e != to && own.words.contains(e))?;
    // Not "Damage Penetrates #% Fire Resistance".
    if !re!(r"^\+?[^ ]+ to (?:Maximum )?(?:Fire|Cold|Lightning)(?: and Chaos)? Resistances?$").is_match(&own.words) { return None }
    let words = if to == "Chaos" && own.words.contains(" and Chaos") { return None } else { own.words.replace(from, to) };
    // The list it is of (a desecrated one stays one), and its place in it; an essence's own is found by its text.
    let ladder = |list: &'static str, words: &str| {
        let list = match list { "mods" => &pool.mods, "desecrated" => &pool.desecrated, "unlocked" => &pool.unlocked, _ => &pool.otherworldly };
        let mut of: Vec<Arc<CraftMod>> = list.iter().filter(|x| x.side == m.side && *x.words == *words).cloned().collect();
        of.sort_by_key(|x| x.level);
        of
    };
    let (list, was, step) = ["mods", "desecrated", "unlocked", "otherworldly"].into_iter().find_map(|l| {
        let of = ladder(l, &own.words);
        let at = of.iter().position(|x| Arc::ptr_eq(x, own)).or_else(|| of.iter().position(|x| x.text == own.text))?;
        Some((l, of.len(), at))
    })?;
    let same = ladder(list, &words);
    let step = if (was, same.len()) == (8, 6) { [0, 1, 2, 3, 3, 4, 4, 5][step] } else { step };
    let new = same.get(step.min(same.len().checked_sub(1)?))?;
    let taken = item.mods.iter().enumerate().any(|(i, x)| i != at && x.data.as_ref().is_some_and(|d| new.clashes(d.families())));
    (!taken).then(|| new.clone())
}
/// An Omen of Putrefaction's "up to 6 Unrevealed modifiers", also with a rune that gives more room.
pub const PUTREFIED: i32 = 6;
/// The item as an Omen of Putrefaction leaves it for its unrevealed mods: only the fractured ones still on.
pub fn putrefied(item: &CraftItem) -> CraftItem { item.changed(item.pick(|i| item.mods[i].fractured)) }
/// An Omen of Homogenising Exaltation or Coronation is among them.
pub(crate) fn homogenises(omens: &[Omen]) -> bool { omens.iter().any(|o| o.name.contains("Homogenising")) }
/// The outcome of using `action` with `omens` active on the item.
pub fn outcome(item: &CraftItem, pool: &ModPool, action: &Action, omens: &[Omen]) -> Outcome {
    let mut o = Outcome { action: action.clone(), omens: omens.to_vec(), why: None, destructive: false, rarity: action.becomes.unwrap_or(item.rarity), mode: Mode::Exact, adds: Sides::default(), removes: vec![], forced: None, unknown: 0, notes: vec![], says: vec![], lands: None };
    let kind = item.kind.as_deref();
    if item.rarity == Rarity::Unique && !action.takes.contains(&Rarity::Unique) { return o.refuse("Can't be used on a Unique item.") }
    match action.op {
        Op::Architect => {
            if !item.corrupted { return o.refuse("Takes a corrupted item.") }
            if item.enchant2.is_some() { return o.refuse(if item.twice() { "Already corrupted twice." } else { "Already has two corruption enchantments." }) }
            o.mode = Mode::None;
            o.notes.push("Half the time a second corruption enchantment, half the time the item is destroyed (guides; GGG publishes no odds).".into());
            return o;
        }
        Op::Cultivate | Op::Sacrifice | Op::Siphon => {
            if !item.corrupted { return o.refuse("Takes a corrupted item.") }
            if !action.takes.contains(&item.rarity) { return o.refuse(format!("Takes a {} item.", takes(action))) }
            if action.classes.is_some_and(|c| !c.takes(&item.class)) { return o.refuse(format!("Doesn't take {}.", class_word(item))) }
            if action.op == Op::Sacrifice && item.enchant.is_none() { return o.refuse("Needs a corruption enchantment to upgrade.") }
            if action.op == Op::Siphon && item.mods.iter().all(|m| m.fractured || m.unrevealed) { return o.refuse("No modifier it can siphon.") }
            o.mode = Mode::None;
            o.notes.push(if action.op == Op::Cultivate { "A Vaal unique: 1 or 2 of its modifiers replaced from its own pool. Any other unique: replaced by another corrupted unique of its class." } else if action.op == Op::Siphon { "After its kills (how many isn't published), a random modifier goes down a tier and the others' numbers rise, to 10% past their best." } else { "Upgrades its corruption enchantment and removes a random modifier." }.into());
            return o;
        }
        _ => {}
    }
    if item.locked() { return o.refuse(stuck(item)) }
    if item.mirrored { return o.refuse("The item is mirrored: it can't be changed.") }
    if !action.takes.contains(&item.rarity) { return o.refuse(format!("Takes a {} item; this one is {}.", takes(action), item.rarity.name())) }
    if o.rarity == Rarity::Rare && item.rarity != Rarity::Rare && magic_only(kind) { return o.refuse(NO_RARE) }
    // A Fracturing Orb needs "at least 4 Fracturable modifiers", and "Desecrated Modifiers cannot be Fractured".
    let counted = item.mods.iter().filter(|m| action.op != Op::Fracture || !m.desecrated).count();
    if let Some(least) = action.min_mods.filter(|&n| counted < n) {
        return o.refuse(format!("Needs at least {least} modifiers{}; this item has {counted}.", if counted < item.mods.len() { " that can be fractured (a desecrated one can't)" } else { "" }));
    }
    if action.classes.is_some_and(|c| !c.takes(&item.class)) { return o.refuse(format!("Doesn't take {}.", class_word(item))) }
    if let Some(most) = action.max_level.filter(|&n| item.level > n) { return o.refuse(format!("Takes items of level {most} or lower; this one is {}.", item.level)) }
    if kind.is_none() && matches!(action.op, Op::Add | Op::Reroll | Op::Swap | Op::Desecrate | Op::Forgemark) { return o.refuse("No mod list for this kind of item yet.") }
    if action.op == Op::Forgemark { return forgemark(o, item, pool) }
    match action.harvest {
        Some(Harvest::Add(_)) if !item.influences.is_empty() => return o.refuse("Doesn't take an influenced item."),
        Some(Harvest::Influences | Harvest::With(crate::harvest::INFLUENCE)) if item.influences.is_empty() => return o.refuse("Takes an influenced item."),
        Some(Harvest::Influences) => {
            o.mode = Mode::None;
            o.destructive = !item.mods.is_empty();
            o.notes.push("As many influences as it has, each as likely (an estimate), then reforged with what those bring.".into());
            return o;
        }
        _ => {}
    }

    let side = omens.iter().find_map(|o| o.side);
    let count = omens.iter().find_map(|o| o.count).or(action.count).unwrap_or(1);
    let meta = metamods(item.game, &item.mods);
    let f = Filter { level: item.level, min: action.min_level.unwrap_or(0), side, blocks: blocks_on(item, &item.mods), only: None, likelier: likelier(item, omens).map(|(word, times)| (pool.mods.iter().map(|m| item.types.of(m, word)).collect(), times)) };
    let mut f = f;
    // The types Harvest looks at: a sure one's, and for "the same types" those of the item it was pressed on.
    let typed = |t: &str| -> Vec<bool> { pool.mods.iter().map(|m| pool.counts.is(m, t)).collect() };
    let sure = action.harvest.and_then(Harvest::sure);
    if let Some(Harvest::Same(times)) = action.harvest { let on = action.like.unwrap_or_else(|| pool.counts.on(&item.mods)); f.likelier = Some((pool.mods.iter().map(|m| pool.counts.share(m, on)).collect(), times)) }
    if action.op != Op::Reroll && let Some(t) = sure { f.only = Some(typed(t)); if matches!(action.harvest, Some(Harvest::With(_))) { f.blocks = item.cannot_roll.clone() } }
    // "Homogenising": only those sharing a type with one it had when it was pressed.
    let alike = homogenises(omens);
    if alike && !pool.counts.empty() {
        let on = action.like.unwrap_or_else(|| pool.counts.on(&item.mods));
        if on == 0 { return o.refuse("No modifier on it has a type for the omen to match.") }
        f.only = Some(pool.mods.iter().map(|m| pool.counts.share(m, on)).collect());
    }
    let base = &item.cannot_roll;
    if !base.is_empty() && matches!(action.op, Op::Add | Op::Reroll) { o.notes.push(format!("Its implicit: can't roll {}.", types_text(base, "or"))) }
    let limits = limits(item, o.rarity);
    if let Some(s) = side { o.notes.push(format!("Only {}es ({}).", s.word(), omens.iter().find(|o| o.side.is_some()).expect("it has a side").name)) }
    if let Some(n) = action.min_level { o.notes.push(format!("Only modifiers of level {n} or more.")) }

    match action.op {
        Op::Desecrate => {
            // "Items with Desecrated Modifiers cannot be Desecrated again" (keywords.json, Abyssalify).
            if item.mods.iter().any(|m| m.desecrated) { return o.refuse("Has a desecrated modifier: it can't be desecrated again.") }
            let any = Filter { level: 100, ..f };
            o.mode = Mode::None;
            if does(omens) == Some(Does::Putrefy) {
                let bare = putrefied(item);
                let s = room(&bare.mods, self::limits(&bare, bare.rarity));
                let open = (s.free.prefix.max(0) + s.free.suffix.max(0)).min(PUTREFIED);
                if open < 1 { return o.refuse("Fractured modifiers fill every slot: nothing it can replace.") }
                let from: Vec<_> = pool.bones(action.otherworldly).cloned().collect();
                let list = candidates(&from, &s, &any);
                if list.is_empty() { return o.refuse("No desecrated modifier fits this item.") }
                o.adds = lines_of(list.0.iter().map(|&i| (&from[i], None)));
                o.destructive = true;
                o.removes = (0..item.mods.len()).filter(|&i| !item.mods[i].fractured).map(|i| (i, 1.)).collect();
                o.notes.push(format!("Every modifier goes{}, up to {open} unrevealed ones come, and the item is corrupted. Each is then revealed at the Well of Souls.", if bare.mods.is_empty() { "" } else { " but the fractured ones" }));
                o.notes.push("The game says \"up to 6\" and not how many: Craft fills every open slot.".into());
                return o;
            }
            let mut s = room(&item.mods, limits);
            let full = bone_replaces(item, pool, limits, side);
            if let Some(full) = &full {
                let g = full.sides[0];
                if full.mark && left(limits, used(item.mods.iter().enumerate().filter(|(i, _)| *i != full.out[0]).map(|m| m.1)))[g] < 1 { return o.refuse(format!("No free {} slot.", g.word())) }
                if full.out.is_empty() { return o.refuse(format!("Every {} is fractured: nothing it can replace.", full.sides.iter().map(|s| s.word()).collect::<Vec<_>>().join(" and "))) }
                s.free = Sides { prefix: full.sides.contains(&Gen::Prefix) as i32, suffix: full.sides.contains(&Gen::Suffix) as i32 };
            }
            let from: Vec<_> = pool.bones(action.otherworldly).cloned().collect();
            let list = candidates(&from, &s, &any);
            if full.is_some() && list.is_empty() { return Outcome { mode: Mode::Exact, ..o }.refuse("No desecrated modifier fits this item.") }
            o.adds = lines_of(list.0.iter().map(|&i| (&from[i], None)));
            if let Some(full) = full {
                o.destructive = true;
                o.removes = each_as_likely(&full.out);
                o.notes.push(if full.mark { "It always replaces the Mark of the Abyssal Lord.".into() } else { format!("No room for it, so it replaces one of the {}es at random (1 in {} each; fractured ones stay).", full.sides.iter().map(|s| s.word()).collect::<Vec<_>>().join(" or "), full.out.len()) });
            }
            o.notes.push("Desecrated modifiers have no published weights: no chances.".into());
            if list.is_empty() { o.refuse("No desecrated modifier fits this item.") } else { o }
        }
        Op::Add => {
            let s = room(&item.mods, limits);
            let open = side.map_or(s.free.prefix + s.free.suffix, |g| s.free[g]);
            if open < 1 { return o.refuse(side.map_or("No free prefix or suffix slot.".into(), |g| format!("No free {} slot.", g.word()))) }
            if !meta.blocks.is_empty() {
                let what = types_text(&meta.blocks, "or");
                o.says.push(format!("no {what}"));
                o.notes.push(format!("The item can't roll {what}, so it adds none."));
            }
            let all = candidates(&pool.mods, &s, &f);
            if all.is_empty() { return o.refuse(if alike { "No modifier that fits shares a type with one on the item.".into() } else if f.blocks.is_empty() { "No modifier can roll: every family is taken or the item level is too low.".into() } else { format!("No modifier can roll: the item can't roll {}, and no other fits.", types_text(&f.blocks, "or")) }) }
            // Without their types there's no telling what can come: no chance is better than a made-up one.
            let blind = alike && pool.counts.empty();
            o.lists(&pool.mods, &all, &if blind { vec![None; pool.mods.len()] } else { draw_many(&pool.mods, &s, &f, count.min(open as usize)) });
            if count > 1 { o.notes.push(format!("Adds {count}: the chance is of each one being among them.")) }
            if omens.iter().any(|x| x.name.contains("Catalysing")) { o.notes.push(match likelier(item, omens) {
                Some((word, times)) => format!("Catalysing: uses up its {}% quality; {word} modifiers come {} times as often (Craft of Exile's numbers, GGG publishes none).", item.quality, num(round(times * 10.) / 10.)),
                None => "Catalysing: it has no catalyst quality to use up, so this omen changes nothing.".into(),
            }) }
            if alike { o.notes.push(if blind { "Homogenising: only modifiers sharing a type with one on the item can roll. The data doesn't say which do, so no chances." } else { "Homogenising: only modifiers sharing a type with one on the item can roll." }.into()) }
            o
        }
        Op::Swap => {
            o.destructive = true;
            if removable(item, omens).is_empty() { return o.refuse("No modifier it can remove.") }
            if omens.iter().any(|x| x.lowest) { for m in item.mods.iter().filter(|m| !m.fractured && m.mark.is_none() && side.is_none_or(|g| g == m.side) && crate::fates::mod_level(m).is_none()) { o.notes.push(format!("Unknown level: {}", m.lines.join(" / "))) } }
            let rarity = o.rarity;
            // What the item is with these gone. A side omen limits what goes, not what comes (sim.rs leaves it off the add).
            let after = |gone: &[usize]| {
                let rest: Vec<&ItemMod> = item.mods.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|m| m.1).collect();
                (room(rest.iter().copied(), limits_with(item, rarity, rest.iter().copied())), Filter { side: None, blocks: blocks_on(item, rest), ..f.clone() })
            };
            let n = action.count.unwrap_or(1);
            // Harvest's leaves room for the one it adds.
            let goes = |w: &CraftItem| { let mut l = removable(w, omens); if sure.is_some() { l.retain(|&r| { let (s, f) = after(&[r]); !draw_once(&pool.mods, &s, &f).is_empty() }) } l };
            let lists: Vec<Vec<usize>> = ways(item).iter().map(goes).filter(|l| !l.is_empty()).collect();
            if let Some(t) = sure {
                if lists.is_empty() { return o.refuse(format!("No {} modifier fits this item.", type_word(t))) }
                o.notes.push("Which one goes isn't published: any that leaves room for the new one, each as likely.".into());
            }
            // Every set that can go, one in how many.
            let sets: Vec<(Vec<usize>, f64)> = lists.iter().flat_map(|l| { let all = some_of(l, n); let of = (all.len() * lists.len()) as f64; all.into_iter().map(move |x| (x, of)) }).collect();
            o.removes = (0..item.mods.len()).map(|i| (i, sets.iter().filter(|s| s.0.contains(&i)).map(|s| 1. / s.1).sum::<f64>())).filter(|r| r.1 > 0.).collect();
            if item.game == Game::Poe1 {
                o.keeps(&meta, "");
                let off = o.removes.iter().any(|r| is_block(&item.mods[r.0]));
                if !meta.blocks.is_empty() { o.notes.push(format!("The item can't roll {}, so none is added{}.", types_text(&meta.blocks, "or"), if off { ", unless the modifier saying so goes" } else { "" })) }
            }
            let (mut seen, mut sum) = (Seen::default(), vec![None; pool.mods.len()]);
            for (gone, of) in &sets {
                let (s, f) = after(gone);
                for i in candidates(&pool.mods, &s, &f).0 { seen.add(i) }
                for (i, p) in draw_once(&pool.mods, &s, &f) { add(&mut sum, i, p / of) }
            }
            o.lists(&pool.mods, &seen, &sum);
            let n = sets.iter().map(|s| s.0.len()).max().unwrap_or(0);
            o.notes.push(if n > 1 { format!("{n} random modifiers go first, then {n} come: a chance is for the first of those.") } else { "Removes a random modifier first: the removed one's family can come back too.".into() });
            o
        }
        Op::Remove => {
            o.destructive = true;
            let out = removable(item, omens);
            if out.is_empty() { return o.refuse(if omens.iter().any(|x| x.desecrated) { "No desecrated modifier to remove." } else { "No modifier it can remove." }) }
            o.keeps(&meta, "");
            if !meta.blocks.is_empty() { o.notes.push(format!("\"Cannot roll\" doesn't protect {}: it can still remove them.", types_text(&meta.blocks, "or"))) }
            let w = leaves(item);
            let all: f64 = out.iter().map(|&i| w[i]).sum();
            let k = (count as f64).min(all);
            o.removes = out.iter().map(|&i| (i, k * w[i] / all)).collect();
            o.mode = Mode::None;
            if item.mods.iter().any(|m| m.fractured) { o.notes.push("Fractured modifiers stay.".into()) }
            o
        }
        Op::Reroll => {
            let stays = kept(item);
            let stay = || item.mods.iter().zip(&stays).filter(|x| *x.1).map(|x| x.0);
            let n_kept = stay().count();
            o.destructive = n_kept < item.mods.len();
            let s = Room { free: left(limits, used(stay())), families: stay().filter_map(|m| m.data.as_deref()).flat_map(CraftMod::families).collect() };
            // Only the blocks that stay on the item count: the new mods roll once the rest are off.
            let held = metamods(item.game, stay()).blocks;
            let off: Vec<Blocked> = meta.blocks.iter().copied().filter(|b| !held.contains(b) && !base.contains(b)).collect();
            let f = Filter { blocks: blocks_on(item, stay()), ..f };
            let mut all = candidates(&pool.mods, &s, &f);
            if all.is_empty() { return o.refuse("No modifier can roll on this item.") }
            // Harvest's sure one is drawn first; a bench "Cannot roll" doesn't keep that off (Craft of Exile's rule).
            let first = sure.map(|t| draw_once(&pool.mods, &s, &Filter { only: Some(typed(t)), blocks: base.clone(), ..f.clone() }));
            if let (Some(t), Some(l)) = (sure, &first) && l.is_empty() { return o.refuse(format!("No {} modifier can roll on this item.", type_word(t))) }
            o.keeps(&meta, " Its open slots can still fill.");
            if !held.is_empty() {
                let what = types_text(&held, "or");
                o.says.push(format!("no {what}"));
                o.notes.push(format!("The item keeps its \"Cannot roll\" modifier, so no {what} roll."));
            }
            if !off.is_empty() {
                let what = types_text(&off, "and");
                o.says.push(format!("can roll {what}"));
                o.notes.push(format!("Its \"Cannot roll\" modifier is rerolled away with the other suffixes, so {what} can roll. \"Suffixes Cannot Be Changed\" would keep it."));
            }
            o.mode = Mode::Share;
            let mut chances = shares(&pool.mods, &s, &f);
            if let (Some(t), Some(first)) = (sure, first) {
                let mut lands = Sides::default();
                for (i, p) in first { all.add(i); chances[i] = Some(p); lands[pool.mods[i].side] += p }
                o.lands = Some(lands);
                let word = type_word(t);
                o.says.push(format!("{word} guaranteed"));
                o.notes.push(format!("One {word} modifier is guaranteed: a {word} row's chance is of being that one, by weight (an estimate). Others are as with a Chaos Orb."));
            }
            if let Some(Harvest::Same(times)) = action.harvest { o.notes.push(format!("Modifiers that share a type with one on the item come {} times as often.", num(times))) }
            o.lists(&pool.mods, &all, &chances);
            let (lo, hi) = rolls_of(action, kind, limits);
            o.notes.push(format!("Rolls {} modifiers. A chance is the mod's share of its side's weight, for each one rolled there.", spread_text(&spread(action, kind, limits))));
            if let Some((most, name)) = omens.iter().find_map(|x| x.most.map(|m| (m, x.name))) {
                // The omen fills its side first, so the split is known; each mod's share within its side is unchanged.
                let split = |n: usize| {
                    let fresh = n.saturating_sub(n_kept) as i32;
                    let a = s.free[most].min(fresh);
                    let b = s.free[most.other()].min(fresh - a);
                    let say = |k: i32, g: Gen| format!("{k} {}{}", g.word(), if k == 1 { "" } else { "es" });
                    if most == Gen::Prefix { format!("{} and {}", say(a, most), say(b, Gen::Suffix)) } else { format!("{} and {}", say(b, Gen::Prefix), say(a, most)) }
                };
                let how = if lo == hi { split(lo) } else { format!("{} to {}", split(lo), split(hi)) };
                o.notes.push(format!("Most {}es ({name}): {how}{}.", most.word(), if n_kept > 0 { " new" } else { "" }));
            }
            if stay().any(|m| m.fractured) { o.notes.push("Fractured modifiers stay.".into()) }
            o
        }
        Op::Clear => {
            let goes = leaves(item);
            let n = (item.mods.len() as f64 - goes.iter().sum::<f64>()).round() as usize;
            o.mode = Mode::None;
            if !(meta.keeps.is_empty() && meta.some.is_empty()) && n == item.mods.len() { return o.refuse("No modifier it can remove.") }
            o.destructive = n < item.mods.len();
            o.removes = goes.iter().copied().enumerate().filter(|g| g.1 > 0.).collect();
            o.rarity = cleared_rarity(item.rarity, n);
            o.keeps(&meta, "");
            if n > 0 { o.notes.push(format!("With {} left the item is {}.", if n == 1 { "one modifier".into() } else { format!("{n} modifiers") }, o.rarity.name())) }
            o
        }
        Op::Values if does(omens) == Some(Does::Implicits) => {
            o.mode = Mode::None;
            if !item.implicit_rolls.iter().any(|l| ranged(l)) { return o.refuse("It has no implicit with a number to roll.") }
            o.notes.push("Rerolls the numbers of its implicit modifiers; the others stay as they are.".into());
            o
        }
        Op::Values if does(omens) == Some(Does::Sanctify) => {
            o.mode = Mode::None;
            if item.rarity != Rarity::Rare { return o.refuse(format!("Omen of Sanctification works on a Rare item; this one is {}.", item.rarity.name())) }
            o.notes.push("Multiplies each modifier's numbers as they are by 0.78 to 1.22. No currency changes it afterwards.".into());
            o
        }
        Op::Chance => {
            o.mode = Mode::None;
            o.destructive = !matches!(does(omens), Some(Does::Spare | Does::AnyUnique));
            o.notes.push("About 1 in 20 for a common unique by players' counts, far less for a rare one. A boss's own never comes.".into());
            o
        }
        Op::Values => {
            o.mode = Mode::None;
            o.keeps(&meta, " Their numbers stay too.");
            o.notes.push("Rerolls the numbers of every modifier within its tier; no modifier changes.".into());
            o
        }
        Op::Corrupt => {
            o.mode = Mode::None;
            o.notes.push("Corrupts the item: no change, a corrupted modifier or a reroll. In PoE 1 sockets can turn white too. No currency changes it after that.".into());
            if !meta.keeps.is_empty() {
                o.says.push(format!("keeps {} if rerolled", sides_text(&meta.keeps)));
                o.notes.push(format!("If it is rerolled as a rare, the {} stay.", sides_text(&meta.keeps)));
            }
            o
        }
        Op::Fracture => {
            if item.fractured || item.mods.iter().any(|m| m.fractured) { return o.refuse("The item is already fractured.") }
            o.removes = each_as_likely(&(0..item.mods.len()).filter(|&i| !item.mods[i].desecrated).collect::<Vec<_>>());
            o.mode = Mode::None;
            o.notes.push("Locks one of these in place (listed with its chance of being the one).".into());
            o
        }
        Op::Flux if let Some(Harvest::Turn(what, from, to)) = action.harvest => {
            let lists: Vec<Vec<usize>> = ways(item).iter().map(|w| (0..w.mods.len()).filter(|&i| turned(w, pool, i, what, from, to).is_some()).collect::<Vec<_>>()).filter(|l| !l.is_empty()).collect();
            if lists.is_empty() { return o.refuse(format!("No {from} {what} modifier it can turn to {to}.")) }
            o.keeps(&meta, "");
            o.removes = (0..item.mods.len()).map(|i| (i, lists.iter().filter(|l| l.contains(&i)).map(|l| 1. / (l.len() * lists.len()) as f64).sum::<f64>())).filter(|r| r.1 > 0.).collect();
            o.mode = Mode::None;
            o.notes.push(format!("The {to} one is of the same tier, or the nearest, freshly rolled. Crafted ones don't turn, nor one whose {to} twin is on."));
            o
        }
        Op::Bench => {
            if pool.bench.is_empty() { return o.refuse(format!("The bench has no modifiers for {}.", class_word(item))) }
            o.mode = Mode::None;
            let (has, most) = crafted(item);
            if has > 0 { o.says.push(format!("{has} of {most} crafted")) }
            o
        }
        Op::Uncraft => {
            o.mode = Mode::None;
            o.removes = item.mods.iter().enumerate().filter(|(_, m)| m.crafted && !m.fractured).map(|m| (m.0, 1.)).collect();
            if o.removes.is_empty() { o.refuse("Has no crafted modifier.") } else { o }
        }
        Op::Flux => {
            let to = action.element.unwrap_or("");
            let can: Vec<usize> = (0..item.mods.len()).filter(|&i| fluxed(item, pool, i, to).is_some()).collect();
            if can.is_empty() { return o.refuse(format!("No resistance modifier it can turn to {to}.")) }
            o.removes = each_as_likely(&can);
            o.mode = Mode::None;
            o.notes.push(format!("Turns one of these into {to} Resistance of the same tier{}, freshly rolled. Left out: one whose {to} twin is on already.", if to == "Chaos" { " or the nearest" } else { "" }));
            o
        }
        Op::Essence => o.refuse("Pick an essence from the essence list."),
        Op::Catalyst => {
            let (word, most) = (action.element.expect("a catalyst's type"), item.top_quality());
            if !item.takes_catalyst(action) { return o.refuse(format!("Doesn't take {}.", class_word(item))) }
            if item.catalyst == Some(word) && item.quality >= most { return o.refuse(format!("Its {word} quality is at {most}%, the maximum.")) }
            o.mode = Mode::None;
            let typed = CraftItem { catalyst: Some(word), quality: 1, ..item.clone() };
            let n = item.mods.iter().filter(|m| typed.by_catalyst(m) > 0).count();
            o.says.push(format!("raises {n} of {}", item.mods.len()));
            o.notes.push(format!("Adds {}% on item level {}, to {most}% at most (Craft of Exile's numbers, GGG publishes none).", match least(item) { 1 => "1 or 2".into(), n => n.to_string() }, item.level));
            if let Some(was) = item.catalyst.filter(|w| *w != word) { o.notes.push(format!("Its {}% {was} quality goes.", item.quality)) }
            o
        }
        Op::Infuse => {
            let top = item.top_quality();
            if item.quality < top { return o.refuse(format!("Takes an item at its maximum quality: {top}% or more; this one has {}%.", item.quality)) }
            if item.quality >= top + INFUSED { return o.refuse(format!("Its quality is at {}%, the most an Infuser gives.", item.quality)) }
            o.mode = Mode::None;
            o.notes.push(format!("Adds 1 or 2% quality, up to {}%, or corrupts the item: {} of the time here, by players' counts.", top + INFUSED, pct(crate::sim::infuse_corrupts(item))));
            o
        }
        Op::Volatile => {
            if item.class.ends_with("Jewels") { return o.refuse("Takes unique equipment, not jewels.") }
            o.mode = Mode::None;
            o.notes.push("Randomises its values, past their range by players' reports, or destroys it. How often isn't published.".into());
            o
        }
        Op::Architect | Op::Cultivate | Op::Sacrifice | Op::Siphon | Op::Forgemark => o,
    }
}

fn forgemark(mut o: Outcome, item: &CraftItem, pool: &ModPool) -> Outcome {
    let mark = o.action.mark.unwrap_or(Mark::Forge);
    // poe2db: "you cannot Forgemark an item that already has a Fractured Modifier".
    if item.mods.iter().any(|m| m.fractured) { return o.refuse("Has a fractured modifier: it can't be Forgemarked.") }
    if mark == Mark::Blood && item.mods.iter().any(|m| m.mark.as_ref().is_some_and(|m| m.kind == Mark::Blood)) { return o.refuse("Already has a Bloodmark (one per item).") }
    let on = markable(item, &o.action);
    if on.is_empty() { return o.refuse(if mark == Mark::Blood { "No suffix it can mark." } else { "No modifier it can mark." }) }
    o.mode = Mode::None;
    // What the Reforging Bench may turn it into, on each side it can go (the marked mod's family
    // is free again). The chance is that of a mark on one of that side's mods, whichever you click.
    if mark == Mark::Forge {
        let limits = limits(item, item.rarity);
        let (mut seen, mut sum) = (Seen::default(), vec![None; pool.mods.len()]);
        for side in Gen::BOTH {
            let on: Vec<usize> = on.iter().copied().filter(|&i| item.mods[i].side == side).collect();
            let f = Filter { level: item.level, min: o.action.min_level.unwrap_or(0), side: Some(side), likelier: None, only: None, blocks: vec![] };
            for &t in &on {
                let s = room(item.mods.iter().enumerate().filter(move |(i, _)| *i != t).map(|m| m.1), limits);
                for i in candidates(&pool.mods, &s, &f).0 { seen.add(i) }
                for (i, p) in draw_once(&pool.mods, &s, &f) { add(&mut sum, i, p / on.len() as f64) }
            }
        }
        o.mode = Mode::Exact;
        o.lists(&pool.mods, &seen, &sum);
        if !seen.is_empty() { o.notes.push("A chance is for a mark on a modifier of that side.".into()) }
    }
    o.notes.push(match mark {
        Mark::Upgrade => "The Reforging Bench raises the marked modifier by one tier and fractures it.",
        Mark::Blood => "The Reforging Bench turns the mark into a Bloodforged suffix of this vial (level 65; no weights published, so each as likely).",
        Mark::Forge => "The Reforging Bench turns the mark into a new fractured modifier of the same side, by the usual weights.",
    }.into());
    o
}

/// PoE 2's essences that swap a mod on a Rare item; the rest upgrade a Magic item to Rare. Every
/// alloy swaps: "Removes a random modifier and augments a Rare item with a new guaranteed modifier".
pub fn swaps(essence: &str) -> bool { re!(r"^Perfect |^Bloodbound Essence$|^Essence of (?:Hysteria|Delirium|Horror|Insanity|the Abyss|the Breach|the Sanguar)$| Alloy$").is_match(essence) }

/// Whether a copied mod that the jewel's own list doesn't have is this emotion's. Its Prefix and
/// Suffix versions count as one ("(40-60)% increased Effect of Suffixes" / "of Prefixes").
fn is_emotion_mod(m: &ItemMod, add: &Essence) -> bool {
    let either = |s: &str| re!(r"\b(?:Prefix|Suffix)(?:es)?\b").replace_all(s, "side").into_owned();
    m.data.is_none() && !m.lines.is_empty() && either(&m.lines.iter().map(|l| wording(l)).collect::<Vec<_>>().join("\n")) == either(&add.words)
}
/// The mods a Liquid Emotion can take and what each lets it add: the added mod needs room on its
/// side once the other is gone, and no mod of its family left.
pub fn emotion_pairs<'e>(item: &CraftItem, emotion: &'e Essence) -> Vec<(usize, &'e Essence)> {
    let mut out = vec![];
    for gone in removable(item, &[]) {
        let rest = || item.mods.iter().enumerate().filter(move |(i, _)| *i != gone).map(|m| m.1);
        let s = room(rest().collect::<Vec<_>>(), limits_with(item, Rarity::Rare, rest()));
        for add in std::iter::once(emotion).chain(emotion.alts()) {
            if s.free[add.side] > 0 && !rest().any(|m| is_emotion_mod(m, add)) && !s.has(&pool::parts(&add.family)) { out.push((gone, add)) }
        }
    }
    out
}
/// The mods a Liquid Emotion can add now, in its own order.
pub fn emotion_adds<'e>(item: &CraftItem, emotion: &'e Essence) -> Vec<&'e Essence> {
    let fit = emotion_pairs(item, emotion);
    std::iter::once(emotion).chain(emotion.alts()).filter(|a| fit.iter().any(|f| std::ptr::eq(f.1, *a))).collect()
}
pub(crate) fn first_of_each(pairs: &[(usize, &Essence)]) -> Vec<usize> { let mut out: Vec<usize> = pairs.iter().map(|p| p.0).collect(); out.dedup(); out }

fn emotion_outcome(mut o: Outcome, item: &CraftItem, emotion: &Essence) -> Outcome {
    if item.rarity != Rarity::Rare { return o.refuse("Liquid Emotions take a Rare jewel.") }
    o.destructive = true;
    let pairs = emotion_pairs(item, emotion);
    if pairs.is_empty() { return o.refuse(if removable(item, &[]).is_empty() { "No modifier it can remove." } else { "No room for its modifier once one is gone." }) }
    // Craft takes the removal to leave room (as with a Perfect essence); the game's own rule isn't published.
    o.removes = each_as_likely(&first_of_each(&pairs));
    o.notes.push("Removes a random modifier, then adds its own, crafted.".into());
    if !emotion.alts().is_empty() { o.notes.push("It adds one of its two modifiers: which one isn't published, so Craft picks one that fits.".into()) }
    o
}

/// Whether the item has a mod only an essence gives: one the simulator added from an essence,
/// or one whose text no orb rolls on this kind of item.
pub fn has_essence_mod(item: &CraftItem, pool: &ModPool) -> bool {
    let of = |is: &dyn Fn(&Essence) -> bool| pool.essences.iter().any(is);
    item.mods.iter().filter_map(|m| m.data.as_ref()).any(|d| of(&|e| e.essence == d.name) || (of(&|e| e.words == d.words) && d.pool.is_none() && !pool.mods.iter().any(|m| m.words == d.words && m.pool.is_none())))
}
/// The sides an essence's mod can go on with these mods on the item: a free slot there and no mod of its family.
pub fn essence_sides<'a>(mods: impl IntoIterator<Item = &'a ItemMod> + Clone, limits: Sides<i32>, e: &Essence) -> Vec<Gen> {
    let s = room(mods, limits);
    if s.has(&pool::parts(&e.family)) { return vec![] }
    e.sides.iter().copied().filter(|&g| s.free[g] > 0).collect()
}

/// An essence's: its own mod, and what it takes or rolls besides.
pub fn essence_outcome(item: &CraftItem, pool: &ModPool, e: &Essence, action: &Action, omens: &[Omen]) -> Outcome {
    let mut o = Outcome { action: action.clone(), omens: omens.to_vec(), why: None, destructive: false, rarity: action.becomes.unwrap_or(item.rarity), mode: Mode::None, adds: Sides::default(), removes: vec![], forced: Some(e.clone()), unknown: 0, notes: vec![], says: vec![], lands: None };
    if item.locked() { return o.refuse(stuck(item)) }
    if item.mirrored { return o.refuse("The item is mirrored: it can't be changed.") }
    if e.emotion.is_some() { return emotion_outcome(o, item, e) }
    let either = |join: &str, a: &str| e.sides.iter().map(|g| format!("{a}{}", g.word())).collect::<Vec<_>>().join(join);
    if e.sides.len() > 1 { o.notes.push(format!("Adds {} ({}).", either(" or ", "a "), e.text.replace('\n', " / "))) }
    if magic_only(item.kind.as_deref()) { return o.refuse(NO_RARE) }
    let families = pool::parts(&e.family);
    if item.game == Game::Poe2 {
        // One essence modifier for each item. Alloys share the essences' table, so Craft counts them
        // in this rule (open: the game's own rule isn't published).
        if has_essence_mod(item, pool) { return o.refuse("The item already has an essence or alloy modifier: one per item.") }
        let swap = swaps(&e.essence);
        let takes = if swap { Rarity::Rare } else { Rarity::Magic };
        if item.rarity != takes { return o.refuse(format!("{} takes a {} item.", e.essence, takes.name())) }
        o.rarity = Rarity::Rare;
        let limits = limits(item, Rarity::Rare);
        if swap {
            o.destructive = true;
            let out = removable(item, omens);
            if out.is_empty() { return o.refuse("No modifier it can remove.") }
            // Its mod must fit once one is gone. Craft takes only such a removal, each as likely.
            let fits: Vec<usize> = out.into_iter().filter(|&r| !essence_sides(item.mods.iter().enumerate().filter(move |(i, _)| *i != r).map(|m| m.1), limits_with(item, Rarity::Rare, item.mods.iter().enumerate().filter(|(i, _)| *i != r).map(|m| m.1)), e).is_empty()).collect();
            if fits.is_empty() { return o.refuse(format!("No room for its {}.", either(" or ", ""))) }
            o.removes = each_as_likely(&fits);
            o.notes.push("Removes a random modifier, then adds the guaranteed one.".into());
            return o;
        }
        if room(&item.mods, limits).has(&families) { return o.refuse("The item already has a modifier of that family.") }
        if essence_sides(&item.mods, limits, e).is_empty() { return o.refuse(format!("No free {} slot.", either(" or ", ""))) }
        o.notes.push("Upgrades to Rare, adding the guaranteed modifier.".into());
        return o;
    }
    // The game: "You can't use this currency on items with a modifier that affects mod outcomes."
    if let Some(line) = essence_stopper(item) { return o.refuse(format!("Can't be used on an item with \"{line}\".")) }
    // Whispering to Wailing: "left click a normal item to apply it"; Screaming up: "a normal or rare item".
    if item.rarity != Rarity::Normal && ["Whispering ", "Muttering ", "Weeping ", "Wailing "].iter().any(|p| e.essence.starts_with(p)) { return o.refuse("Takes a Normal item.") }
    if !matches!(item.rarity, Rarity::Normal | Rarity::Rare) { return o.refuse("Takes a Normal or Rare item.") }
    o.rarity = Rarity::Rare;
    o.destructive = item.mods.iter().any(|m| !m.fractured);
    let stay = item.mods.iter().filter(|m| m.fractured);
    let mut s = room(stay.clone(), limits(item, Rarity::Rare));
    if s.has(&families) { return o.refuse("A fractured modifier of that family stays on the item.") }
    let Some(side) = e.sides.iter().copied().find(|&g| s.free[g] > 0) else { return o.refuse(format!("No free {} slot (fractured modifiers stay).", either(" or ", ""))) };
    s.free[side] -= 1;
    s.families.extend(families.iter());
    let f = Filter { level: essence_cap(&e.essence).map_or(item.level, |c| c.min(item.level)), min: 0, side: None, likelier: None, only: None, blocks: blocks_on(item, stay) };
    o.mode = Mode::Share;
    let unknown = o.unknown;
    o.lists(&pool.mods, &candidates(&pool.mods, &s, &f), &shares(&pool.mods, &s, &f));
    o.unknown = unknown;
    o.notes.push("Reforges the item as Rare: the guaranteed modifier and 3 to 5 random ones. A chance is the mod's share of its side's weight.".into());
    if let Some(cap) = essence_cap(&e.essence) { o.notes.push(format!("The random ones are of level {cap} or below.")) }
    o
}
