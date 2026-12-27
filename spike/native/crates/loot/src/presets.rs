//! The ready-made changes (presets.ts, loot-presets.ts). What only fits
//! someone else's filter is kept in the settings and does nothing here.

use crate::currency::{self, Currency};
use crate::doc::{Action, Block, Cond, Doc, Visibility};
use crate::label_look::LabelLook;
use crate::look::Rgb;
use crate::edits::OWN;
use crate::own_rules::{self, added};
use crate::style::{SOUND_KEYS, num};
use crate::tuning::Game;
use crate::weight_settings::{self, Weights};
use crate::{Ctx, Str, act, build_rules, cond, js, l, tables_gen as t};
use serde::Serialize;
use serde_json::Value;

pub const TYPE: Str = l!("woke->preset");
const SECTION: Str = l!("Presets");
const MAPS_FROM: i64 = 68;
const EARLY_MAPS_TO: i64 = 77;
pub const DUST_ILVL: i64 = 82;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct On {
    pub on: bool,
}
macro_rules! valued {
    ($($name:ident { $field:ident $key:literal }),+) => {
        $(#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
        pub struct $name {
            pub on: bool,
            #[serde(rename = $key, serialize_with = "num")]
            pub $field: f64,
        })+
    };
}
valued!(Under { chaos "chaos" }, Keep { tiers "keepTiers" }, Size { size "size" }, Tier { tier "tier" }, Volume { percent "percent" });

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recipe {
    pub on: bool,
    pub slots: Vec<Str>,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dust {
    pub on: bool,
    pub from_prices: bool,
    #[serde(serialize_with = "num")]
    pub line: f64,
}
/// White bases worth an Orb of Chance.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chancing {
    pub on: bool,
    /// Shown from this many divines.
    #[serde(serialize_with = "num")]
    pub div: f64,
    /// Also shown when one unique is worth this many divines.
    #[serde(serialize_with = "num")]
    pub chase: f64,
    pub off: Vec<Str>,
    pub extra: Vec<Str>,
}
crate::words! {
    pub enum Archetype {
        Auto "auto",
        Caster "caster",
        Melee "melee",
        Bow "bow",
        Minion "minion",
        Custom "custom",
    }
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Weapons {
    pub on: bool,
    pub archetype: Archetype,
    pub classes: Vec<Str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_hands: Option<Vec<Str>>,
}
impl Weapons {
    /// The weapon classes picked; None shows all.
    pub fn classes_for(&self, cx: &Ctx, build: &[Str]) -> Option<Vec<Str>> {
        let list = |one: &[&str], two: &[&str]| Some(if cx.poe2() { two } else { one }.iter().map(|c| Str::from(*c)).collect());
        match self.archetype {
            Archetype::Auto => (!build.is_empty()).then(|| build.to_vec()),
            Archetype::Custom => Some(self.classes.iter().filter(|c| build_rules::weapon_classes(cx).contains(c)).cloned().collect()),
            Archetype::Caster => list(&["Wands", "Sceptres", "Rune Daggers", "Daggers", "Staves"], &["Wands", "Sceptres", "Staves"]),
            Archetype::Melee => list(
                &["Claws", "Daggers", "One Hand Axes", "One Hand Maces", "One Hand Swords", "Thrusting One Hand Swords", "Sceptres", "Staves", "Warstaves", "Two Hand Axes", "Two Hand Maces", "Two Hand Swords"],
                &["Daggers", "Flails", "One Hand Axes", "One Hand Maces", "One Hand Swords", "Quarterstaves", "Spears", "Talismans", "Two Hand Axes", "Two Hand Maces", "Two Hand Swords"],
            ),
            Archetype::Bow => list(&["Bows"], &["Bows", "Crossbows", "Traps"]),
            Archetype::Minion => list(&["Wands", "Sceptres", "Rune Daggers", "Staves"], &["Wands", "Sceptres", "Staves"]),
        }
    }
    /// One class flipped. A list that is a build type's goes back to that type;
    /// your build's own goes back to following it.
    pub fn toggle(&mut self, cx: &Ctx, build: &[Str], class: &str) {
        let all = build_rules::weapon_classes(cx);
        let start = self.classes_for(cx, build).unwrap_or_else(|| all.to_vec());
        let picked: Vec<Str> = all.iter().filter(|c| start.contains(c) != (*c == class)).cloned().collect();
        let same = |list: &[Str]| list.len() == picked.len() && list.iter().all(|c| picked.contains(c));
        let builds: Vec<Str> = all.iter().filter(|c| build.contains(c)).cloned().collect();
        let of = |a: Archetype| Weapons { archetype: a, ..self.clone() }.classes_for(cx, &[]).unwrap_or_default();
        let like = if !build.is_empty() && same(&builds) { Some(Archetype::Auto) } else { [Archetype::Caster, Archetype::Melee, Archetype::Bow, Archetype::Minion].into_iter().find(|a| same(&of(*a))) };
        self.classes = if like.is_some() { vec![] } else { picked };
        self.archetype = like.unwrap_or(Archetype::Custom);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Presets {
    pub cheap_currency: Under,
    pub chaos_recipe: Recipe,
    pub quiet: Keep,
    pub bigger: Size,
    pub colour_blind: On,
    pub six_sockets: On,
    pub dust: Dust,
    pub hide_gear: On,
    pub cheap_cards: Under,
    pub low_maps: Tier,
    pub hide_flasks: On,
    pub cheap_uniques: Under,
    pub chancing: Chancing,
    pub cheap_splinters: Under,
    pub ms_boots: On,
    pub hide_rgb: On,
    pub vendor_quality: On,
    pub volume: Volume,
    pub beams: Keep,
    pub weapons: Weapons,
    pub look: LabelLook,
    pub low_tiers: Tier,
    /// Only for someone else's filter: kept as saved.
    #[serde(skip_serializing_if = "Value::is_null")]
    pub gear: Value,
    pub weights: Weights,
    pub currency: Currency,
    #[serde(skip_serializing_if = "Value::is_null")]
    pub cluster_prices: Value,
}

/// The chaos recipe's: key, name, classes and colour.
pub const SLOTS: [(&str, &str, &[Str], Rgb); 8] = [
    ("body", "body armours", &[l!("Body Armours")], [255.0, 80.0, 80.0]),
    ("helmet", "helmets", &[l!("Helmets")], [255.0, 170.0, 60.0]),
    ("gloves", "gloves", &[l!("Gloves")], [240.0, 230.0, 80.0]),
    ("boots", "boots", &[l!("Boots")], [90.0, 220.0, 90.0]),
    ("belt", "belts", &[l!("Belts")], [80.0, 210.0, 230.0]),
    ("amulet", "amulets", &[l!("Amulets")], [110.0, 140.0, 255.0]),
    ("ring", "rings", &[l!("Rings")], [200.0, 110.0, 255.0]),
    ("weapon", "small weapons", &[l!("Daggers"), l!("Rune Daggers"), l!("Wands"), l!("Sceptres"), l!("Claws"), l!("One Hand Maces")], [230.0, 230.0, 230.0]),
];
const OFF_HANDS: [&str; 4] = ["Shields", "Bucklers", "Foci", "Quivers"];

impl Presets {
    /// Reads what was saved, and fills in what's missing (normalizePresets).
    /// `restored`: from an old save point, whose older units still need moving.
    pub fn read(p: &Value, game: Game, restored: bool) -> Presets {
        let on = |k: &str| On { on: p[k]["on"] == true };
        let within = |k: &str, f: &str, lo: f64, hi: f64, or: f64| p[k][f].as_f64().map_or(or, |v| v.clamp(lo, hi));
        let under = |k: &str, or: f64| Under { on: on(k).on, chaos: within(k, "chaos", 0.1, 50.0, or) };
        let keep = |k: &str| Keep { on: on(k).on, tiers: js::round(within(k, "keepTiers", 2.0, 5.0, 2.0)) };
        let texts = |v: &Value| v.as_array().map(|l| js::unique(l.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).map(Str::from)));
        let slots = match p["chaosRecipe"]["slots"].as_array() {
            Some(l) => l.iter().filter_map(Value::as_str).filter(|s| SLOTS.iter().any(|x| x.0 == *s)).map(Str::from).collect(),
            None => SLOTS.iter().map(|s| Str::from(s.0)).collect(),
        };
        let w = &p["weapons"];
        let archetype = w["archetype"].as_str().and_then(Archetype::parse).unwrap_or(Archetype::Auto);
        let picked = texts(&w["classes"]).unwrap_or_default();
        let classes = js::unique(t::WEAPON_CLASSES.iter().chain(t::WEAPON_CLASSES2).cloned());
        let mut weights = weight_settings::normalize(&p["weights"], game, restored);
        weights.with_never(&p["gear"]["moves"]);
        Presets {
            cheap_currency: under("cheapCurrency", 1.0),
            chaos_recipe: Recipe { on: on("chaosRecipe").on, slots },
            quiet: keep("quiet"),
            bigger: Size { on: on("bigger").on, size: js::round(within("bigger", "size", 25.0, 45.0, 36.0)) },
            colour_blind: on("colourBlind"),
            six_sockets: on("sixSockets"),
            dust: Dust { on: on("dust").on, from_prices: p["dust"]["fromPrices"] == true, line: js::round(within("dust", "line", 100.0, 1e6, 5000.0)) },
            hide_gear: on("hideGear"),
            cheap_cards: under("cheapCards", 2.0),
            low_maps: Tier { on: on("lowMaps").on, tier: js::round(within("lowMaps", "tier", 2.0, 17.0, 14.0)) },
            hide_flasks: on("hideFlasks"),
            cheap_uniques: under("cheapUniques", 1.0),
            chancing: Chancing {
                on: p["chancing"]["on"].as_bool().unwrap_or(true),
                div: within("chancing", "div", 0.1, 1000.0, 2.0),
                chase: within("chancing", "chase", 1.0, 10000.0, 50.0),
                off: texts(&p["chancing"]["off"]).unwrap_or_default(),
                extra: texts(&p["chancing"]["extra"]).unwrap_or_default(),
            },
            cheap_splinters: under("cheapSplinters", 1.0),
            ms_boots: on("msBoots"),
            hide_rgb: on("hideRgb"),
            vendor_quality: on("vendorQuality"),
            volume: Volume { on: on("volume").on, percent: js::round(within("volume", "percent", 5.0, 100.0, 60.0)) },
            beams: keep("beams"),
            weapons: Weapons {
                on: w["on"] == true,
                archetype,
                classes: if archetype == Archetype::Custom { classes.into_iter().filter(|c| picked.contains(c)).collect() } else { vec![] },
                off_hands: texts(&w["offHands"]).map(|l| l.into_iter().filter(|k| OFF_HANDS.contains(&k.as_str())).collect()),
            },
            look: LabelLook::read(&p["look"]),
            low_tiers: Tier { on: on("lowTiers").on, tier: js::round(within("lowTiers", "tier", 2.0, 5.0, 3.0)) },
            gear: p["gear"].clone(),
            weights,
            currency: Currency::read(&p["currency"], game),
            cluster_prices: p["clusterPrices"].clone(),
        }
    }
    /// Switches our own filter has no control for any more, back as a new
    /// filter has them (dropOldSwitches): on, nobody could turn them off again.
    pub fn own(mut self, game: Game) -> Presets {
        let fresh = Presets::read(&Value::Null, game, false);
        self.weapons.on = fresh.weapons.on;
        macro_rules! back {
            ($($f:ident)*) => { $(if self.$f.on != fresh.$f.on { self.$f = fresh.$f; })* };
        }
        back!(quiet beams hide_flasks six_sockets vendor_quality dust hide_gear low_tiers cheap_cards cheap_uniques cheap_splinters);
        self
    }
}

/// Settings older saves kept in presets, moved into the Loot settings (migratedPresets).
pub fn migrated(p: &Presets) -> Currency {
    let mut c = p.currency.clone();
    let was = c.switch("rcmig").unwrap_or(0.0);
    if !c.on || was == 2.0 {
        return c;
    }
    let moved = was != 0.0;
    if moved && !p.hide_rgb.on && c.switch("rcrgb") == Some(1.0) {
        put_switch(&mut c, "rcrgb", None);
    }
    if moved && !p.six_sockets.on && c.switch("rcsix") == Some(0.0) {
        put_switch(&mut c, "rcsix", None);
    }
    put_switch(&mut c, "rcmig", Some(2.0));
    if !moved {
        if p.hide_rgb.on {
            put_switch(&mut c, "rcrgb", Some(0.0));
        }
        if p.cheap_currency.on && c.line == 0.2 {
            c.line = p.cheap_currency.chaos.clamp(0.01, 10.0);
        }
        if p.low_maps.on && c.map_from == 1 {
            c.map_from = p.low_maps.tier as i64;
        }
    }
    c
}

fn put_switch(c: &mut Currency, k: &str, v: Option<f64>) {
    match v {
        Some(v) => {
            c.cat_mode.insert(Str::from(k), Value::from(v as i64));
        }
        None => {
            c.cat_mode.shift_remove(k);
        }
    }
}

fn dressed(mut b: Block, c: Rgb, size: i64) -> Block {
    b.actions = vec![
        act!("SetFontSize", size),
        act!("SetTextColor", c[0], c[1], c[2], "255"),
        act!("SetBorderColor", c[0], c[1], c[2], "255"),
        act!("SetBackgroundColor", "20", "20", "20", "230"),
    ];
    b
}
fn flasks(op: Cond) -> Vec<Cond> {
    vec![op, cond!("Rarity", "", "Normal", "Magic"), cond!("Class", "==", "Life Flasks", "Mana Flasks", "Hybrid Flasks", "Utility Flasks")]
}
/// Boots with movement speed until maps, which start at area level 65 in PoE 2.
pub fn speed_boots(cx: &Ctx) -> Block {
    let conds = vec![
        cond!("AreaLevel", "<", if cx.poe2() { 65 } else { MAPS_FROM }),
        cond!("Rarity", "", "Magic", "Rare"),
        cond!("Class", "==", "Boots"),
        cond!("HasExplicitMod", "", "Runner's", "Sprinter's", "Stallion's", "Gazelle's", "Cheetah's", "Hellion's"),
    ];
    let mut b = added(TYPE, l!("msboots"), "boots with movement speed while levelling", conds, Visibility::Show, SECTION);
    b.actions = vec![
        act!("SetFontSize", "42"),
        act!("SetBorderColor", "0", "255", "200", "255"),
        act!("SetBackgroundColor", "0", "40", "35", "240"),
        act!("PlayAlertSound", "2", "300"),
        act!("PlayEffect", "Cyan", "Temp"),
        act!("MinimapIcon", "2", "Cyan", "Kite"),
    ];
    b
}
/// The PoE 1 presets that add rules on top of the filter.
pub fn blocks(cx: &Ctx, p: &Presets, dust: &[Str], build_weapons: &[Str]) -> Vec<Block> {
    use Visibility::{Hide, Show};
    let mut out = Vec::new();
    let make = |tier: Str, note: &str, conds: Vec<Cond>, v| added(TYPE, tier, note, conds, v, SECTION);
    let levelling = || cond!("AreaLevel", "<", MAPS_FROM);
    if p.dust.on && p.dust.from_prices && !dust.is_empty() {
        let conds = vec![cond!("Rarity", "==", "Unique"), cond!("Replica", "", "False"), cond!("Foulborn", "", "False"), cond!("ItemLevel", ">=", DUST_ILVL), cond!("BaseType", "==", ..dust)];
        let mut b = make(l!("dust"), &format!("uniques worth {} dust per chaos or more", js::num(p.dust.line)), conds, Show);
        b.actions = vec![
            act!("SetFontSize", "45"),
            act!("SetTextColor", "175", "96", "37", "255"),
            act!("SetBorderColor", "175", "96", "37", "255"),
            act!("SetBackgroundColor", "10", "30", "45", "255"),
            act!("PlayEffect", "Purple"),
            act!("MinimapIcon", "1", "Purple", "Star"),
        ];
        out.push(b);
    }
    if p.six_sockets.on {
        let conds = vec![cond!("Sockets", ">=", "6"), cond!("Rarity", "<=", "Rare")];
        out.push(dressed(make(l!("sixsockets"), "6-socket items for the vendor", conds, Show), [200.0; 3], 38));
    }
    if p.chaos_recipe.on {
        for (key, label, classes, rgb) in SLOTS.iter().filter(|s| p.chaos_recipe.slots.iter().any(|x| x == s.0)) {
            let mut conds = vec![cond!("Rarity", "==", "Rare"), cond!("Identified", "", "False"), cond!("ItemLevel", ">=", "60"), cond!("ItemLevel", "<=", "74"), cond!("Class", "==", ..*classes)];
            if *key == "weapon" {
                conds.push(cond!("Height", "<=", "3"));
            }
            out.push(dressed(make(format!("recipe{key}").into(), &format!("chaos recipe: {label}"), conds, Show), *rgb, 36));
        }
    }
    if p.ms_boots.on {
        out.push(speed_boots(cx));
    }
    if p.vendor_quality.on {
        let mut conds = vec![cond!("AreaLevel", "<=", EARLY_MAPS_TO), cond!("Quality", ">=", "20")];
        conds.extend(flasks(cond!("ItemLevel", "<", "82")));
        out.push(dressed(make(l!("vendorflasks"), "20% quality flasks for the vendor", conds, Show), [120.0, 220.0, 255.0], 38));
    }
    if p.weapons.on
        && let Some(keep) = p.weapons.classes_for(cx, build_weapons)
    {
        let others: Vec<&Str> = build_rules::weapon_classes(cx).iter().filter(|c| !keep.contains(c)).collect();
        if !others.is_empty() {
            let conds = |rarity| vec![levelling(), rarity, cond!("Class", "==", ..others.iter().copied()), cond!("LinkedSockets", "<", "5"), cond!("Sockets", "<", "6")];
            out.push(make(l!("otherweapons"), "white and blue weapons for other builds while levelling", conds(cond!("Rarity", "", "Normal", "Magic")), Hide));
            let mut dim = make(l!("otherweaponsrare"), "rare weapons for other builds, dimmed, while levelling", conds(cond!("Rarity", "", "Rare")), Show);
            dim.actions = vec![act!("SetFontSize", "26"), act!("SetBorderColor", "0", "0", "0", "0"), act!("SetBackgroundColor", "0", "0", "0", "150"), act!("DisableDropSound", "True")];
            out.push(dim);
        }
    }
    if p.hide_flasks.on {
        let mut conds = vec![cond!("AreaLevel", ">=", MAPS_FROM)];
        conds.extend(flasks(cond!("Quality", "<", "20")));
        out.push(make(l!("hideflasks"), "flasks under 20% quality once in maps", conds, Hide));
    }
    out
}

/// Beams and icons in colours that are easier to tell apart.
pub fn colour_blind(b: &mut Block) -> bool {
    let mut touched = false;
    for a in &mut b.actions {
        let i = match a.key.as_str() {
            "PlayEffect" => 0,
            "MinimapIcon" => 1,
            _ => continue,
        };
        let Some(arg) = a.args.get_mut(i) else { continue };
        *arg = match arg.as_str() {
            "Green" => l!("Blue"),
            "Brown" => l!("Yellow"),
            "Red" => l!("Orange"),
            "Pink" => l!("Purple"),
            _ => continue,
        };
        touched = true;
    }
    touched
}
pub fn scale_volume(b: &mut Block, percent: f64) -> bool {
    let mut touched = false;
    for a in b.actions.iter_mut().filter(|a| SOUND_KEYS.contains(&a.key.as_str())) {
        let Some(n) = a.args.get(1).map(|v| js::number(v)).filter(|n| n.is_finite()) else { continue };
        a.args[1] = js::num(js::round(n * percent / 100.0).max(1.0));
        touched = true;
    }
    touched
}
/// How far down its section a rule is: 1 the loudest.
fn tier_number(b: &Block) -> Option<f64> {
    if let Some(n) = b.tier.strip_prefix('s').filter(|n| matches!(*n, "1" | "2" | "3" | "4" | "5")) {
        let n = js::number(n);
        return match b.kind.as_str() {
            currency::TYPE => Some(6.0 - n),
            weight_settings::TYPE => Some(5.0 - n),
            _ => None,
        };
    }
    let rest = b.tier.strip_prefix('t')?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0).then(|| js::number(&rest[..digits]))
}
fn quieter(b: &mut Block, p: &Presets) -> bool {
    let Some(n) = tier_number(b) else { return false };
    let had = b.actions.len();
    let mut drop = |on: bool, tiers: f64, gone: fn(&Action) -> bool| {
        if on && n > tiers {
            b.actions.retain(|a| !gone(a));
        }
    };
    drop(p.quiet.on, p.quiet.tiers, |a| SOUND_KEYS.contains(&a.key.as_str()));
    drop(p.beams.on, p.beams.tiers, |a| a.key == "PlayEffect" || a.key == "MinimapIcon");
    b.actions.len() < had
}
/// Bigger labels: the size a label never goes under. None for hidden ones and
/// the rules you made or set for one item.
pub fn label_floor(b: &Block, p: &Size) -> Option<f64> {
    (p.on && !b.hidden() && b.kind != own_rules::TYPE && b.kind != OWN).then_some(p.size)
}
pub fn bigger_label(b: &mut Block, p: &Size) -> bool {
    let Some(floor) = label_floor(b, p) else { return false };
    let at = b.actions.iter().position(|a| a.key == "SetFontSize");
    // A Continue rule with no size leaves it to the rules below.
    if at.is_none() && b.goes_on || at.map_or(32.0, |i| js::number(b.actions[i].args.first().map_or("", |v| v))) >= floor {
        return false;
    }
    let size = act!("SetFontSize", floor);
    match at {
        Some(i) => b.actions[i] = size,
        None => b.actions.insert(0, size),
    }
    true
}
/// The presets that change rules already there; gives how many.
pub fn change(doc: &mut Doc, p: &Presets) -> usize {
    let mut changed = 0;
    for b in doc.blocks_mut() {
        if b.disabled || b.kind == own_rules::TYPE {
            continue;
        }
        let mut touched = p.volume.on && p.volume.percent < 100.0 && scale_volume(b, p.volume.percent);
        if p.colour_blind.on && b.kind != OWN {
            touched |= colour_blind(b);
        }
        touched |= bigger_label(b, &p.bigger);
        touched |= quieter(b, p);
        if touched {
            b.dirty = true;
            changed += 1;
        }
    }
    changed
}
/// Once the Loot sections are on, these presets only count while levelling.
pub fn levelling_only(doc: &mut Doc) {
    for b in doc.blocks_mut().filter(|b| b.kind == TYPE) {
        if ["sixsockets", "vendorflasks"].iter().any(|t| b.tier.starts_with(t)) {
            b.conditions.push(cond!("AreaLevel", "<", MAPS_FROM));
            b.dirty = true;
        }
    }
}
