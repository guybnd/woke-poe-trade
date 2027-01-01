//! Gear and flasks while levelling, off your build (levelling-gear.ts).

use crate::build_rules::weapon_classes;
use crate::currency::{Currency, STEP_NAMES};
use crate::doc::{Action, Block, Cond, Visibility};
use crate::items::{Defence, Ns};
use crate::presets::Weapons;
use crate::tables::get;
use crate::{Ctx, LEVELS_IN_FILE, Str, act, cond, js, l, levelling, tables_gen as t};

pub const TYPE: Str = l!("woke->levelling");
const SECTION: Str = l!("[[0050]] Levelling (woke)");
type Rgb = [f64; 3];
const NORMAL: Rgb = [200.0, 200.0, 200.0];
const MAGIC: Rgb = [136.0, 136.0, 255.0];
const RARE: Rgb = [255.0, 255.0, 119.0];
const BOOTS: Rgb = [0.0, 255.0, 200.0];

/// What a build wears, as far as the rules read it.
#[derive(Debug, Clone, Default)]
pub struct Build<'a> {
    pub weapons: &'a [Str],
    pub rare_bases: &'a [Str],
}

const AR: u8 = 1;
const EV: u8 = 2;
const ES: u8 = 4;
const ALL: u8 = 7;
fn bits(d: Option<Defence>) -> u8 {
    match d {
        None | Some(Defence::Ward) => 0,
        Some(Defence::All) => ALL,
        Some(Defence::Ar) => AR,
        Some(Defence::Ev) => EV,
        Some(Defence::Es) => ES,
        Some(Defence::ArEv) => AR | EV,
        Some(Defence::ArEs) => AR | ES,
        Some(Defence::EvEs) => EV | ES,
    }
}
/// The defences you want: bit 1 armour, 2 evasion, 4 energy shield.
pub fn defences(cx: &Ctx, c: &Currency, w: &Weapons, rare_bases: &[Str]) -> u8 {
    if let Some(own) = c.switch("lvdef").filter(|n| (1.0..=7.0).contains(n)) {
        return own as u8;
    }
    match w.archetype.as_str() {
        "auto" => match rare_bases.iter().fold(0, |b, n| b | bits(cx.items.get(Ns::Item, n).and_then(|i| i.defence))) {
            0 => ALL,
            b => b,
        },
        "caster" | "minion" => ES,
        "melee" => AR,
        "bow" => EV,
        _ => ALL,
    }
}

const ONE_HANDED: &[Str] = &[l!("Claws"), l!("Daggers"), l!("Rune Daggers"), l!("One Hand Axes"), l!("One Hand Maces"), l!("One Hand Swords"), l!("Thrusting One Hand Swords"), l!("Sceptres"), l!("Wands")];
const MELEE2: &[Str] = &[l!("Daggers"), l!("Flails"), l!("One Hand Axes"), l!("One Hand Maces"), l!("One Hand Swords"), l!("Sceptres"), l!("Spears")];
pub struct OffHand {
    pub key: Str,
    pub classes: &'static [Str],
    /// The weapons it goes with.
    pub with: &'static [Str],
}
static OFF_HANDS: [OffHand; 2] = [OffHand { key: l!("Shields"), classes: &[l!("Shields")], with: ONE_HANDED }, OffHand { key: l!("Quivers"), classes: &[l!("Quivers")], with: &[l!("Bows")] }];
static OFF_HANDS2: [OffHand; 4] = [
    OffHand { key: l!("Shields"), classes: &[l!("Tower Shields"), l!("Crest Shields"), l!("Targes")], with: MELEE2 },
    OffHand { key: l!("Bucklers"), classes: &[l!("Bucklers")], with: MELEE2 },
    OffHand { key: l!("Foci"), classes: &[l!("Foci")], with: &[l!("Wands"), l!("Sceptres")] },
    OffHand { key: l!("Quivers"), classes: &[l!("Quivers")], with: &[l!("Bows")] },
];
pub fn off_hands(cx: &Ctx) -> &'static [OffHand] {
    if cx.poe2() { &OFF_HANDS2 } else { &OFF_HANDS }
}

/// What the levelling rules look for.
pub struct Template {
    /// None: every weapon.
    pub weapons: Option<Vec<Str>>,
    pub defences: u8,
    pub off_hands: Vec<Str>,
    pub picked: bool,
}
pub fn template(cx: &Ctx, c: &Currency, w: &Weapons, build: &Build) -> Template {
    let kept = w.classes_for(cx, build.weapons);
    let list = kept.as_deref().unwrap_or(weapon_classes(cx));
    let kinds = off_hands(cx);
    let picked = w.off_hands.as_ref().map(|o| o.iter().filter(|k| kinds.iter().any(|x| x.key == **k)).cloned().collect::<Vec<_>>());
    let auto = || kinds.iter().filter(|k| list.iter().any(|w| k.with.contains(w))).map(|k| k.key.clone()).collect();
    Template { defences: defences(cx, c, w, build.rare_bases), picked: picked.is_some(), off_hands: picked.unwrap_or_else(auto), weapons: kept }
}

/// The off-hands kept with one of them flipped, picked by hand from then on.
pub fn toggle_off_hand(cx: &Ctx, c: &Currency, w: &mut Weapons, build: &Build, key: &str) {
    let now = template(cx, c, w, build).off_hands;
    w.off_hands = Some(off_hands(cx).iter().map(|k| k.key.clone()).filter(|k| now.contains(k) != (k == key)).collect());
}

fn rgb(key: Str, c: &Rgb) -> Action {
    Action::new(key, [c[0], c[1], c[2], 255.0])
}
pub fn actions(step: u8, c: &Rgb) -> Vec<Action> {
    let text = rgb(l!("SetTextColor"), c);
    let edge = rgb(l!("SetBorderColor"), c);
    match step {
        0 => vec![],
        1 => vec![act!("SetFontSize", "30"), text, rgb(l!("SetBorderColor"), &c.map(|x| js::round(x * 0.45))), act!("SetBackgroundColor", "0", "0", "0", "190")],
        2 => vec![act!("SetFontSize", "35"), text, edge, act!("SetBackgroundColor", "20", "20", "20", "230")],
        3 => vec![act!("SetFontSize", "40"), text, edge, act!("SetBackgroundColor", "40", "40", "40", "245"), act!("PlayAlertSound", "2", "200"), act!("MinimapIcon", "2", "White", "Hexagon")],
        _ => vec![
            act!("SetFontSize", "44"),
            act!("SetTextColor", "0", "0", "0", "255"),
            edge,
            act!("SetBackgroundColor", "255", "255", "255", "255"),
            act!("PlayAlertSound", "1", "300"),
            act!("PlayEffect", "White", "Temp"),
            act!("MinimapIcon", "1", "White", "Hexagon"),
        ],
    }
}
fn flask_actions(step: u8, c: &Rgb) -> Vec<Action> {
    let mut a = actions(step, c);
    a.retain(|x| x.key != "PlayAlertSound");
    for x in &mut a {
        if x.key == "MinimapIcon" {
            x.args = vec![l!("2"), l!("Grey"), l!("Raindrop")];
        }
    }
    a
}
fn block(step: u8, conds: Vec<Cond>, note: &str, actions: Vec<Action>) -> Block {
    let comment = Str::from(format!("$type->{TYPE} $tier->s{step} woke: levelling, {}: {note}", STEP_NAMES[step as usize].to_lowercase()));
    let visibility = if step == 0 { Visibility::Hide } else { Visibility::Show };
    Block { section: SECTION, ..Block::made(visibility, comment, TYPE, Str::from(format!("s{step}")), conds, actions) }
}

const LIFE: &[(&str, i64)] = &[("Small", 1), ("Medium", 3), ("Large", 6), ("Greater", 12), ("Grand", 18), ("Giant", 24), ("Colossal", 30), ("Sacred", 36), ("Hallowed", 42), ("Sanctified", 50), ("Divine", 60), ("Eternal", 65)];
const HYBRID: &[(&str, i64)] = &[("Small", 10), ("Medium", 20), ("Large", 30), ("Colossal", 40), ("Sacred", 50), ("Hallowed", 60)];
const LIFE2: &[(&str, i64)] = &[("Lesser", 1), ("Medium", 4), ("Greater", 10), ("Grand", 16), ("Giant", 23), ("Colossal", 30), ("Gargantuan", 40), ("Transcendent", 50), ("Ultimate", 60)];
type Sizes = (Str, &'static str, &'static [(&'static str, i64)]);
static FLASKS: [Sizes; 3] = [(l!("Life Flasks"), "Life", LIFE), (l!("Mana Flasks"), "Mana", LIFE), (l!("Hybrid Flasks"), "Hybrid", HYBRID)];
static FLASKS2: [Sizes; 2] = [(l!("Life Flasks"), "Life", LIFE2), (l!("Mana Flasks"), "Mana", LIFE2)];

/// The last area of each act.
const ACT_END: [i64; 7] = [0, 13, 23, 33, 40, 45, 55];
const ACT_END2: [i64; 7] = [0, 15, 32, 45, 53, 60, 64];
const WEAPON_RECENT: i64 = 5;
const RARE_RECENT: i64 = 10;
const BAND: i64 = 5;
static ARMOUR: &[Str] = &[l!("Helmets"), l!("Body Armours"), l!("Gloves"), l!("Boots"), l!("Shields")];
static ARMOUR2: &[Str] = &[l!("Helmets"), l!("Body Armours"), l!("Gloves"), l!("Boots"), l!("Bucklers"), l!("Crest Shields"), l!("Targes"), l!("Tower Shields"), l!("Foci")];
static JEWELLERY: &[Str] = &[l!("Amulets"), l!("Rings"), l!("Belts")];
static JEWELLERY_BASES: &[Str] = &[
    l!("Ruby Ring"), l!("Sapphire Ring"), l!("Topaz Ring"), l!("Two-Stone Ring"), l!("Leather Belt"), l!("Heavy Belt"), l!("Amber Amulet"), l!("Jade Amulet"),
    l!("Lapis Amulet"), l!("Onyx Amulet"),
];
static JEWELLERY_BASES2: &[Str] = &[
    l!("Ruby Ring"), l!("Sapphire Ring"), l!("Topaz Ring"), l!("Amethyst Ring"), l!("Prismatic Ring"), l!("Heavy Belt"), l!("Plate Belt"), l!("Amber Amulet"),
    l!("Jade Amulet"), l!("Lapis Amulet"), l!("Crimson Amulet"), l!("Azure Amulet"), l!("Stellar Amulet"), l!("Solar Amulet"),
];
const ENSHROUDED: [Str; 6] = [l!("Enshrouded Body Armour"), l!("Enshrouded Boots"), l!("Enshrouded Gloves"), l!("Enshrouded Helmet"), l!("Enshrouded Quiver"), l!("Enshrouded Shield")];

fn bands(from: i64, to: i64) -> impl Iterator<Item = (i64, i64)> {
    (from..=to).step_by(BAND as usize).map(move |lo| (lo, to.min(lo + BAND - 1)))
}
/// Every gear base the game's facts know, sorted.
pub fn gear_bases(cx: &Ctx) -> Vec<Str> {
    let mut v: Vec<Str> = cx.facts.names().filter(|n| cx.gear_class(n).is_some_and(|c| !cx.poe2() || get(t::SLOT2, &c).is_some())).cloned().collect();
    v.sort();
    v
}

struct Maker<'a> {
    cx: Ctx<'a>,
    c: &'a Currency,
    level: Option<usize>,
    last: i64,
    bases: Vec<Str>,
    /// The special bases a hidden rule leaves alone, and those whose name is in another base's.
    spared: Option<(Vec<Str>, Vec<Str>)>,
    out: Vec<Block>,
}
type Conds = Option<Vec<Cond>>;
fn plus(c: &Conds, more: impl IntoIterator<Item = Cond>) -> Conds {
    c.as_ref().map(|c| c.iter().cloned().chain(more).collect())
}
fn area(c: &[Cond], op: &str) -> Option<i64> {
    c.iter().find(|x| x.key == "AreaLevel" && x.op == op).map(|x| js::number(x.first()) as i64)
}
impl Maker<'_> {
    fn until(&self, to: i64) -> Conds {
        levelling::conds(&self.cx, self.c, Some(to as f64))
    }
    fn from(&self, lo: i64, hi: i64) -> Conds {
        let c = self.until(hi)?;
        let start = lo.max(area(&c, ">=").unwrap_or(1));
        if start > hi {
            return None;
        }
        let mut out = Vec::with_capacity(6);
        if start > 1 {
            out.push(cond!("AreaLevel", ">=", start));
        }
        out.extend(c.into_iter().filter(|x| !(x.key == "AreaLevel" && x.op == ">=")));
        Some(out)
    }
    fn put(&mut self, conds: Conds, step: u8, note: &str, c: &Rgb, own: Option<Vec<Action>>) {
        let Some(conds) = conds else { return };
        self.out.push(if step == 0 && self.level == Some(0) && self.cx.tuning.soft_shows_all {
            block(1, conds, &format!("{note} (shown at Soft)"), actions(1, c))
        } else {
            block(step, conds, note, own.unwrap_or_else(|| actions(step, c)))
        });
    }
    /// The special bases these conditions could take: those a hidden rule leaves alone, and those
    /// that need a rule of their own above it (`BaseType !=` looks for the name inside others too).
    fn special(&mut self, conds: &[Cond]) -> (Vec<Str>, Vec<Str>) {
        let poe2 = self.cx.poe2();
        let (spared, inside) = self.spared.get_or_insert_with(|| {
            let r = &self.cx.tables.ranks;
            let mut all: Vec<Str> = r.x1.iter().chain(&r.x2).cloned().collect();
            if !poe2 {
                all.extend(ENSHROUDED);
            }
            all.into_iter().partition(|n| !self.bases.iter().any(|b| b != n && b.contains(n.as_str())))
        });
        let classes = conds.iter().find(|x| x.key == "Class").map(|c| &c.values);
        let up_to = area(conds, "<=").unwrap_or(self.last);
        let fits = |n: &&Str| classes.is_none_or(|c| self.cx.gear_class(n).is_some_and(|x| c.contains(&x))) && self.cx.facts.get(n).map_or(0, |f| f.0 as i64) <= up_to;
        (spared.iter().filter(fits).cloned().collect(), inside.iter().filter(fits).cloned().collect())
    }
    /// What a rule hidden by the strictness still leaves alone.
    fn spare(&self, names: &[Str]) -> Vec<Cond> {
        let poe2 = self.cx.poe2();
        let mut out = Vec::new();
        if !names.is_empty() {
            out.push(cond!("BaseType", "!=", ..names));
        }
        if !poe2 {
            out.extend([cond!("HasInfluence", "", "None"), cond!("FracturedItem", "", "False"), cond!("SynthesisedItem", "", "False")]);
        }
        out.push(cond!("Mirrored", "", "False"));
        out
    }
    fn push(&mut self, conds: Conds, step: u8, note: &str, c: &Rgb, own: Option<Vec<Action>>, my_rare: bool) {
        let tune = self.cx.tuning;
        let until = tune.lv_step_until.get(step as usize).copied().unwrap_or(6.0).max(if my_rare { tune.lv_my_rares_until } else { -1.0 });
        if step > 0 && self.level.is_some_and(|l| l as f64 > until) {
            let Some(mut conds) = conds else { return };
            let (spared, show) = self.special(&conds);
            if !show.is_empty() {
                let mine = conds.iter().cloned().chain([cond!("BaseType", "==", ..&show)]).collect();
                self.put(Some(mine), step, &format!("{note}, exotic"), c, own);
            }
            conds.extend(self.spare(&spared));
            self.put(Some(conds), 0, &format!("{note} (hidden past {})", LEVELS_IN_FILE[until.min(6.0) as usize]), c, None);
        } else {
            self.put(conds, step, note, c, own);
        }
    }
    fn by_rarity(&mut self, conds: Conds, all: bool, step: u8, note: &str, extra: &[Cond]) {
        for (r, c) in &[(l!("Normal"), NORMAL), (l!("Magic"), MAGIC), (l!("Rare"), RARE)][..if all { 3 } else { 2 }] {
            self.push(plus(&conds, std::iter::once(cond!("Rarity", "", r)).chain(extra.iter().cloned())), step, note, c, None, false);
        }
    }
    fn flasks(&mut self) {
        let (last, poe2) = (self.last, self.cx.poe2());
        let two = [(l!("Normal"), NORMAL), (l!("Magic"), MAGIC)];
        for (cls, kind, sizes) in if poe2 { &FLASKS2[..] } else { &FLASKS[..] } {
            for (i, (size, drop)) in sizes.iter().enumerate() {
                let base = format!("{size} {kind} Flask");
                let of = [cond!("Class", "==", cls), cond!("BaseType", "==", base.as_str())];
                let next = sizes.get(i + 1).map_or(last + 1, |s| s.1);
                let after = sizes.get(i + 2).map_or(last + 1, |s| s.1);
                for (r, c) in &two {
                    let one: Vec<Cond> = std::iter::once(cond!("Rarity", "", r)).chain(of.iter().cloned()).collect();
                    let fresh = self.from(*drop, last.min(next - 1));
                    self.put(plus(&fresh, one.clone()), 3, &format!("{base}, the newest size"), c, Some(flask_actions(3, c)));
                    let second = if next <= last { self.from(next, last.min(after - 1)) } else { None };
                    self.put(plus(&second, one), 2, &format!("{base}, one of the two newest sizes"), c, None);
                }
                let old = if after <= last { self.from(after, last) } else { None };
                let more = std::iter::once(cond!("Rarity", "", "Normal", "Magic")).chain(of).chain([cond!("Quality", "<", "1")]);
                self.put(plus(&old, more), 0, &format!("{base} once two newer sizes drop"), &NORMAL, None);
            }
        }
        if poe2 {
            return;
        }
        let lv = levelling::conds(&self.cx, self.c, None);
        for (r, c) in &two {
            let r = cond!("Rarity", "", r);
            let utility = cond!("Class", "==", "Utility Flasks");
            self.put(plus(&lv, [r.clone(), utility.clone(), cond!("BaseType", "==", "Quicksilver Flask")]), 3, "Quicksilver Flasks", c, Some(flask_actions(3, c)));
            self.put(plus(&lv, [r.clone(), utility]), 2, "utility flasks", c, None);
            self.put(plus(&lv, [r, cond!("Class", "==", "Tinctures")]), 2, "tinctures", c, None);
        }
    }
}

/// `level`: the strictness the rules are for.
pub fn blocks(cx: &Ctx, c: &Currency, w: &Weapons, build: &Build, level: Option<usize>) -> Vec<Block> {
    let Some(lv) = levelling::conds(cx, c, None) else { return Vec::new() };
    let poe1 = !cx.poe2();
    let last = levelling::last(cx) as i64;
    let act = if poe1 { &ACT_END } else { &ACT_END2 };
    let armour = if poe1 { ARMOUR } else { ARMOUR2 };
    let weapons = weapon_classes(cx);
    let tpl = template(cx, c, w, build);
    let mut m = Maker { cx: *cx, c, level, last, bases: gear_bases(cx), spared: None, out: Vec::with_capacity(160) };
    let lv = Some(lv);
    let plain = cond!("Rarity", "", "Normal", "Magic");
    let rare = cond!("Rarity", "", "Rare");
    let class = |v: &[Str]| cond!("Class", "==", ..v);

    m.flasks();
    if poe1 {
        m.by_rarity(lv.clone(), true, 4, "5-links and 6-links", &[cond!("LinkedSockets", ">=", "5")]);
    }
    let early = cond!("HasExplicitMod", "", "Runner's", "Sprinter's");
    let late = cond!("HasExplicitMod", "", "Stallion's", "Gazelle's", "Cheetah's", "Hellion's");
    for (to, mods, note) in [(act[5], early, "boots with 10 to 15% movement speed"), (last, late, "boots with 20% movement speed or more")] {
        let conds = m.until(to);
        for (r, text) in [(l!("Magic"), MAGIC), (l!("Rare"), RARE)] {
            let mut a = actions(3, &text);
            a.retain(|x| x.key != "SetBorderColor" && x.key != "MinimapIcon");
            a.extend([rgb(l!("SetBorderColor"), &BOOTS), act!("PlayEffect", "Cyan", "Temp"), act!("MinimapIcon", "1", "Cyan", "Hexagon")]);
            m.push(plus(&conds, [cond!("Rarity", "", r), cond!("Class", "==", "Boots"), mods.clone()]), 3, note, &BOOTS, Some(a), false);
        }
    }
    if poe1 {
        m.by_rarity(lv.clone(), true, 3, "4-links", &[cond!("LinkedSockets", ">=", "4")]);
        m.by_rarity(m.until(act[3]), true, 2, "3-links", &[cond!("LinkedSockets", ">=", "3")]);
        for (w, h) in [(2i64, 2i64), (1, 3)] {
            m.by_rarity(m.until(act[3]), false, 1, "small R-G-B items for a Chromatic Orb", &[cond!("SocketGroup", "", "RGB"), cond!("Width", "<=", w), cond!("Height", "<=", h)]);
        }
    }
    let mine = tpl.weapons.as_deref().unwrap_or(weapons);
    let others: Vec<Str> = weapons.iter().filter(|w| !mine.contains(w)).cloned().collect();
    let off_hands: Vec<Str> = off_hands(cx).iter().filter(|k| !tpl.off_hands.contains(&k.key)).flat_map(|k| k.classes).cloned().collect();
    let quivers = tpl.off_hands.iter().any(|k| k == "Quivers").then_some(l!("Quivers"));
    let off_bases: Vec<Str> = if tpl.defences & ALL == ALL {
        Vec::new()
    } else {
        let off = |n: &Str| {
            let Some(i) = cx.items.get(Ns::Item, n) else { return false };
            i.class.as_ref().is_some_and(|c| armour.contains(c)) && i.defence.is_some() && bits(i.defence) & tpl.defences == 0
        };
        m.bases.iter().filter(|n| off(n)).cloned().collect()
    };
    let jewels: Vec<Str> = JEWELLERY.iter().cloned().chain([l!("Boots")]).chain(quivers.clone()).collect();
    m.push(plus(&lv, [rare.clone(), class(&jewels)]), 2, "rare boots and jewellery", &RARE, None, true);
    let not_mine: Vec<Str> = others.into_iter().chain(off_hands.iter().cloned()).collect();
    if !not_mine.is_empty() {
        m.push(plus(&lv, [rare.clone(), class(&not_mine)]), 1, "rares for other builds", &RARE, None, false);
    }
    if !off_bases.is_empty() {
        m.push(plus(&m.from(act[3] + 1, last), [rare.clone(), cond!("BaseType", "==", ..&off_bases)]), 1, "rare armour in other defences", &RARE, None, false);
    }
    let rare_gear: Vec<Str> = armour.iter().filter(|c| *c != "Boots" && !off_hands.contains(c)).chain(mine).cloned().collect();
    m.push(plus(&lv, [rare.clone(), class(&rare_gear), cond!("Width", ">=", "2"), cond!("Height", ">=", "3")]), 1, "big rares", &RARE, None, true);
    m.push(plus(&m.until(act[3]), [rare.clone(), class(&rare_gear)]), 2, "every rare until Act 3", &RARE, None, true);
    for (lo, hi) in bands(act[3] + 1, last) {
        let conds = plus(&m.from(lo, hi), [rare.clone(), class(&rare_gear), cond!("DropLevel", ">=", lo - RARE_RECENT)]);
        m.push(conds, 2, &format!("rares on a recent base (area {lo} to {hi})"), &RARE, None, true);
    }
    m.push(plus(&lv, [rare, class(&rare_gear)]), 1, "rares on an older base", &RARE, None, true);
    for (lo, hi) in bands(1, last) {
        m.by_rarity(m.from(lo, hi), false, 2, &format!("your weapons on a new base (area {lo} to {hi})"), &[class(mine), cond!("DropLevel", ">=", (lo - WEAPON_RECENT).max(1))]);
    }
    let exotic: Vec<&Str> = cx.ranks.x1.iter().chain(&cx.ranks.x2).collect();
    let off_plain: Vec<&Str> = off_bases.iter().filter(|b| !exotic.contains(b)).collect();
    if !not_mine.is_empty() {
        let not = (!exotic.is_empty()).then(|| cond!("BaseType", "!=", ..exotic.iter().copied()));
        m.push(plus(&lv, [plain.clone(), class(&not_mine)].into_iter().chain(not)), 0, "white and blue gear for other builds", &NORMAL, None, false);
    }
    if !off_plain.is_empty() {
        m.push(plus(&m.from(act[1] + 1, last), [plain, cond!("BaseType", "==", ..off_plain)]), 0, "white and blue armour in other defences", &NORMAL, None, false);
    }
    let my_armour: Vec<Str> = armour.iter().filter(|c| !off_hands.contains(c)).cloned().chain(quivers).collect();
    m.by_rarity(m.until(act[1]), false, 1, "your armour in Act 1", &[class(&my_armour)]);
    for (lo, hi) in bands(act[1] + 1, last) {
        m.by_rarity(m.from(lo, hi), false, 1, &format!("your armour on a new base (area {lo} to {hi})"), &[class(&my_armour), cond!("DropLevel", ">=", lo - WEAPON_RECENT)]);
    }
    m.by_rarity(m.until(act[2]), false, 2, "jewellery until Act 2", &[class(JEWELLERY)]);
    let useful = cond!("BaseType", "==", ..if poe1 { JEWELLERY_BASES } else { JEWELLERY_BASES2 });
    m.by_rarity(m.until(act[6]), false, 2, "useful jewellery bases until Act 6", &[class(JEWELLERY), useful]);
    m.out
}

pub const QUESTLIKE_NOTE: &str = "quest-like items";
/// Why a rule of these shows or hides an item, from its comment: "4-links".
pub fn note_of(comment: &str) -> &str {
    comment.split_once(" woke: levelling, ").and_then(|c| c.1.split_once(": ")).map(|c| c.1).filter(|n| !n.is_empty()).unwrap_or("levelling gear")
}

/// PoE 1: heist targets, trial keys and the like.
pub fn questlike() -> Block {
    let green = [74.0, 230.0, 58.0];
    block(
        4,
        vec![cond!("Class", "==", "Heist Targets", "Labyrinth Items", "Labyrinth Trinkets", "Incursion Items")],
        QUESTLIKE_NOTE,
        vec![
            act!("SetFontSize", "45"),
            rgb(l!("SetTextColor"), &green),
            rgb(l!("SetBorderColor"), &green),
            act!("SetBackgroundColor", "20", "20", "0", "255"),
            act!("PlayAlertSound", "3", "300"),
            act!("PlayEffect", "Green"),
            act!("MinimapIcon", "0", "Green", "Moon"),
        ],
    )
}
