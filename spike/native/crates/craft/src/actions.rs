//! What each currency and omen does to an item, as data. A new currency is a new
//! row here, not new code, as long as it does one of the things of `Op`.
//! The least modifier levels of PoE 2's Greater and Perfect orbs are the game's
//! (poe2db's item pages, 1.0, December 2026).
use crate::harvest::{self, Harvest};
use crate::Str;
use crate::catalysts::{self, CATALYSING};
use crate::item::{CraftItem, Mark, Rarity};
use crate::pool::{Essence, Gen};
use std::sync::LazyLock;
use woke_core::Game;
use Game::{Poe1, Poe2};
use Rarity::{Magic, Normal, Rare, Unique};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /** Adds `count` random mods. */ Add,
    /** Takes every mod but fractured ones and rolls new ones (Alteration, Chaos in PoE 1). */ Reroll,
    /** Takes one random mod, then adds one (Chaos in PoE 2). */ Swap,
    /** Takes `count` random mods (Annulment). */ Remove,
    /** Takes every mod but fractured ones (Scouring). */ Clear,
    /** Rerolls the numbers (Divine). */ Values,
    /** Vaal Orb. */ Corrupt,
    /** Fracturing Orb. */ Fracture,
    /** Architect's Orb: a second enchantment on a corrupted item, or it's destroyed. */ Architect,
    /** Vaal Cultivation Orb: a corrupted Vaal unique's mods from its own pool. */ Cultivate,
    /** Orb of Sacrifice: a corrupted rare's enchantment upgraded, a mod gone. */ Sacrifice,
    /** Vaal Siphoner: a corrupted rare's mod gone, the others' numbers up. */ Siphon,
    /** A Vaal Infuser: quality past 20%, or the item is corrupted. */ Infuse,
    /** Volatile Vaal Orb (PoE 1): a unique's numbers past their range, or it's destroyed. */ Volatile,
    /** A flux: a random resistance modifier turned into its element's. */ Flux,
    /** A catalyst: quality of its type. */ Catalyst,
    /** An essence, alloy or Liquid Emotion: its own mod. */ Essence,
    /** An abyssal bone: an unrevealed desecrated mod. */ Desecrate,
    /** Orb of Chance (PoE 2): a Normal item becomes a unique of its base, or is destroyed. */ Chance,
    /** A Forgemark on the mod you click: the Reforging Bench turns every mark into a fractured mod. */ Forgemark,
    /** The crafting bench (PoE 1): the mod you click in its lists. */ Bench,
    /** Takes the bench's own mods off. */ Uncraft,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group { Basic, Other, Bone, Forge, Craft }

/// The item classes a currency takes, by the copy's "Item Class:": these, and those with one of these words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Classes { are: &'static [&'static [&'static str]], have: &'static [&'static str] }
impl Classes { pub fn takes(&self, class: &str) -> bool { self.are.iter().any(|l| l.contains(&class)) || self.have.iter().any(|w| class.contains(w)) } }
const HELD: &[&str] = &["Bows", "Crossbows", "Wands", "Staves", "Sceptres", "Quarterstaves", "Flails", "Daggers", "Spears", "Claws", "Talismans", "Traps"];
const BLADES: &[&str] = &["Mace", "Sword", "Axe"];
const CASTER: &[&str] = &["Wands", "Staves", "Sceptres"];
const MARTIAL: &[&str] = &["Bows", "Crossbows", "Quarterstaves", "Flails", "Daggers", "Spears", "Claws", "Talismans"];
const JEWELLERY: &[&[&str]] = &[&["Amulets", "Rings", "Belts"]];
const WORN: &[&str] = &["Body Armours", "Helmets", "Gloves", "Boots", "Shields", "Bucklers", "Foci"];

#[derive(Clone, Debug)]
pub struct Action {
    pub id: Str,
    /// The item's name, for its icon, price and tooltip.
    pub name: Str,
    pub game: Game,
    pub group: Group,
    pub takes: &'static [Rarity],
    pub op: Op,
    pub becomes: Option<Rarity>,
    /// Mods added or removed.
    pub count: Option<usize>,
    /// How many a reroll rolls, from and to.
    pub rolls: Option<(usize, usize)>,
    /// A mod's level must be at least this.
    pub min_level: Option<i32>,
    /// Needs this many mods on the item (Fracturing Orb: 4).
    pub min_mods: Option<usize>,
    /// The highest item level it takes (Gnawed bones: 64).
    pub max_level: Option<i32>,
    pub classes: Option<Classes>,
    pub mark: Option<Mark>,
    pub vial: Option<&'static str>,
    /// The Altered Collarbone: the otherworldly mods too.
    pub otherworldly: bool,
    /// A flux's element ("Fire"), a catalyst's type ("Mana").
    pub element: Option<&'static str>,
    /// One of Harvest's crafts.
    pub harvest: Option<Harvest>,
    /// The types the item had when it was pressed (Harvest's "the same types").
    pub like: Option<u64>,
    /// What it takes, where that isn't one of itself.
    pub cost: Vec<(i32, &'static str)>,
    pub text: Str,
}
impl Action {
    pub fn new(game: Game, id: &str, name: &str, group: Group, takes: &'static [Rarity], op: Op, text: &str) -> Action {
        Action { id: id.into(), name: name.into(), game, group, takes, op, becomes: None, count: None, rolls: None, min_level: None, min_mods: None, max_level: None, classes: None, mark: None, vial: None, otherworldly: false, element: None, harvest: None, like: None, cost: vec![], text: text.into() }
    }
    /// "exalt:greater" is "exalt", "bone:ancient-rib" is "bone": what omens go by.
    pub fn family(&self) -> &str { if self.op == Op::Desecrate { "bone" } else { self.id.split(':').next().unwrap_or("") } }
    /// The item it shows as: its own, or the first it takes.
    pub fn art(&self) -> &str { self.cost.first().map_or(&self.name, |c| c.1) }
}

/// What an omen makes a currency do instead of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /** A bone: every mod off, unrevealed ones in their place, and the item corrupted. */ Putrefy,
    /** Divine: the numbers past their range too, and nothing changes the item after. */ Sanctify,
    /** Divine: only the implicits' numbers. */ Implicits,
    /** Chance: the item stays when it fails. */ Spare,
    /** Chance: always a unique, of any base of its class. */ AnyUnique,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Omen {
    pub name: &'static str,
    /// The families it changes.
    pub(crate) on: &'static [&'static str],
    /** Adds or removes only mods of this side. */ pub side: Option<Gen>,
    /** So many instead. */ pub count: Option<usize>,
    /** Chaos: takes the lowest level mod. */ pub lowest: bool,
    /** Annulment: takes only desecrated mods. */ pub desecrated: bool,
    /** Alchemy: the side that gets the most mods. */ pub most: Option<Gen>,
    /** A bone: only this Abyss lord's at the Well of Souls. */ pub lord: Option<&'static str>,
    pub does: Option<Does>,
    /// The item classes it's for; none: all its currency takes.
    pub classes: Option<&'static [&'static str]>,
    pub text: &'static str,
}

/// Greater and Perfect versions of a PoE 2 orb: the same with a least modifier level.
fn tiered(out: &mut Vec<Action>, a: Action, greater: i32, perfect: i32) {
    let up = |name: &str, level| Action { id: format!("{}:{}", a.id, name.to_lowercase()).into(), name: format!("{name} {}", a.name).into(), min_level: Some(level), ..a.clone() };
    out.extend([a.clone(), up("Greater", greater), up("Perfect", perfect)]);
}

/// A game's catalysts: one orb of the rail, with each type under it.
fn catalysts(out: &mut Vec<Action>, game: Game, family: &str, named: &str, takes: &str) {
    out.extend(catalysts::all(game).iter().enumerate().map(|(i, (name, word))| {
        let id = if i == 0 { family.to_owned() } else { format!("{family}:{}", word.to_lowercase()) };
        Action { element: Some(word), ..Action::new(game, &id, &format!("{named}{name}"), Group::Other, &[Normal, Magic, Rare, Unique], Op::Catalyst, &format!("Adds quality that raises {word} modifiers on {takes}. Replaces other quality types")) }
    }));
}
fn poe2() -> Vec<Action> {
    let basic = |id, name, takes, op, text| Action::new(Poe2, id, name, Group::Basic, takes, op, text);
    let other = |id: &str, name: &str, takes, op, text: &str| Action::new(Poe2, id, name, Group::Other, takes, op, text);
    const ALL: &[Rarity] = &[Normal, Magic, Rare, Unique];
    let mut out = vec![];
    tiered(&mut out, Action { becomes: Some(Magic), count: Some(1), ..basic("transmute", "Orb of Transmutation", &[Normal], Op::Add, "Upgrades a Normal item to a Magic item with 1 modifier") }, 44, 70);
    tiered(&mut out, Action { count: Some(1), ..basic("aug", "Orb of Augmentation", &[Magic], Op::Add, "Augments a Magic item with a new random modifier") }, 44, 70);
    tiered(&mut out, Action { becomes: Some(Rare), count: Some(1), ..basic("regal", "Regal Orb", &[Magic], Op::Add, "Upgrades a Magic item to a Rare item, adding 1 modifier") }, 35, 50);
    out.push(Action { becomes: Some(Rare), rolls: Some((4, 4)), ..basic("alch", "Orb of Alchemy", &[Normal, Magic], Op::Reroll, "Upgrades a Normal or Magic item to a Rare item with 4 random modifiers") });
    out.push(basic("chance", "Orb of Chance", &[Normal], Op::Chance, "Unpredictably either upgrades a Normal item to Unique rarity or destroys it"));
    tiered(&mut out, Action { count: Some(1), ..basic("exalt", "Exalted Orb", &[Rare], Op::Add, "Augments a Rare item with a new random modifier") }, 35, 50);
    tiered(&mut out, Action { count: Some(1), ..basic("chaos", "Chaos Orb", &[Rare], Op::Swap, "Removes a random modifier and augments a Rare item with a new random modifier") }, 35, 50);
    out.extend([
        Action { count: Some(1), ..other("annul", "Orb of Annulment", &[Magic, Rare], Op::Remove, "Removes a random modifier from an item") },
        other("divine", "Divine Orb", &[Magic, Rare, Unique], Op::Values, "Randomises the numeric values of the random modifiers on an item"),
        Action { min_mods: Some(4), ..other("fracture", "Fracturing Orb", &[Rare], Op::Fracture, "Fractures a random modifier on a Rare item with at least 4 modifiers, locking it in place") },
        other("vaal", "Vaal Orb", ALL, Op::Corrupt, "Corrupts an item, modifying it unpredictably"),
        other("architect", "Architect's Orb", ALL, Op::Architect, "Modifies a Corrupted Equipment or Jewel item unpredictably or destroys it"),
        other("cultivate", "Vaal Cultivation Orb", &[Unique], Op::Cultivate, "Replaces up to 2 modifiers on a Corrupted Vaal Unique; replaces other Uniques with a Corrupted Unique of the same Item Class"),
        Action { classes: Some(Classes { are: JEWELLERY, have: &[] }), ..other("siphon", "Vaal Siphoner", &[Rare], Op::Siphon, "Once a Corrupted Rare Jewellery item has its kills: lowers a random modifier's tier and improves the others' values") },
    ]);
    for (name, element, from) in [("Blazing", "Fire", "Cold or Lightning"), ("Chilling", "Cold", "Fire or Lightning"), ("Crackling", "Lightning", "Fire or Cold"), ("Void", "Chaos", "Fire, Cold or Lightning")] {
        out.push(Action { element: Some(element), ..other(&format!("flux-{}", element.to_lowercase()), &format!("{name} Flux"), &[Magic, Rare], Op::Flux, &format!("Transforms a random {from} Resistance modifier into an equivalent {element} Resistance modifier")) });
    }
    for (id, name, are, have, what) in [("arcanist", "Vaal Arcanist's Infuser", &[CASTER][..], &[][..], "a Wand, Staff or Sceptre"), ("armourer", "Vaal Armourer's Infuser", &[WORN], &[], "an Armour"), ("blacksmith", "Vaal Blacksmith's Infuser", &[MARTIAL], BLADES, "a Martial Weapon")] {
        out.push(Action { classes: Some(Classes { are, have }), ..other(&format!("infuse-{id}"), name, ALL, Op::Infuse, &format!("Improves the quality of {what} past its maximum, up to 30%, with a chance of Corrupting it")) });
    }
    out.push(Action { classes: Some(Classes { are: &[&["Amulets", "Rings"]], have: &[] }), ..other("infuse-catalysing", "Vaal Catalysing Infuser", ALL, Op::Infuse, "Improves the quality of a Ring or Amulet up to 10% past its maximum, with a chance of Corrupting it") });
    catalysts(&mut out, Poe2, "catalyst", "", "a ring or amulet");
    catalysts(&mut out, Poe2, "refined", "Refined ", "a jewel");
    const SACRIFICES: [(&str, &[&[&str]], &[&str]); 4] = [("Kamasa", &[&["Amulets", "Rings", "Belts"]], &[]), ("Kopec", &[WORN], &[]), ("Yaomac", &[&["Quivers"], HELD], BLADES), ("Yugul", &[&["Jewels"]], &[])];
    for (who, are, have) in SACRIFICES {
        out.push(Action { classes: Some(Classes { are, have }), ..Action::new(Poe2, &format!("sacrifice-{}", who.to_lowercase()), &format!("{who}'s Orb of Sacrifice"), Group::Other, &[Rare], Op::Sacrifice, "Upgrades a Corruption Enchantment and removes a random Modifier") });
    }
    // Abyssal bones: one for each kind of gear; Ancient ones roll mods of level 40 or more.
    // poe2db: Gnawed "Maximum Item Level: 64"; Ancient "Minimum Modifier Level: 40".
    for (bone, are, have, what) in [("Jawbone", &[HELD, &["Quivers"]][..], &["Sword", "Axe", "Mace", "Spear", "Flail", "Dagger", "Claw"][..], "Weapon or Quiver"), ("Rib", &[WORN], &[], "Armour"), ("Collarbone", &[&["Amulets", "Rings", "Belts"]], &[], "Amulet, Ring or Belt")] {
        for (age, min_level, max_level) in [("Gnawed", None, Some(64)), ("Preserved", None, None), ("Ancient", Some(40), None)] {
            out.push(Action {
                count: Some(1), min_level, max_level, classes: Some(Classes { are, have }),
                ..Action::new(Poe2, &format!("bone:{}-{}", age.to_lowercase(), bone.to_lowercase()), &format!("{age} {bone}"), Group::Bone, &[Rare], Op::Desecrate, &format!("Desecrates a Rare {what}: adds an unrevealed modifier you pick at the Well of Souls"))
            });
        }
    }
    // Two of a single grade (poe2db): no level limits.
    let alone = |id: &str, name: &str, are, text: &str| Action { count: Some(1), classes: Some(Classes { are, have: &[] }), ..Action::new(Poe2, id, name, Group::Bone, &[Rare], Op::Desecrate, text) };
    out.push(Action { otherworldly: true, ..alone("bone:altered-collarbone", "Altered Collarbone", JEWELLERY, "Desecrates a Rare Amulet, Ring or Belt with a chance for otherworldly modifiers: adds an unrevealed modifier you pick at the Well of Souls") });
    out.push(alone("bone:preserved-cranium", "Preserved Cranium", &[&["Jewels"]], "Desecrates a Rare Jewel: adds an unrevealed modifier you pick at the Well of Souls"));
    forgemarks(&mut out);
    out
}

/// Conquerors of Wraeclast's metals, hides and gold (poe2db, 1.0), and the Bloodvials
/// (their gear: the game's ConquerorsCurrencyTypes). Greater marks reveal mods of level 35
/// or more, Perfect 50; the Sanguar ones take items up to level 35; a Bloodvial marks a suffix.
fn forgemarks(out: &mut Vec<Action>) {
    let mut mark = |id: &str, name: &str, are, have, kind, min_level, max_level, vial, text: &str| out.push(Action {
        classes: Some(Classes { are, have }), mark: Some(kind), min_level, max_level, vial, ..Action::new(Poe2, id, name, Group::Forge, &[Rare], Op::Forgemark, text)
    });
    for (id, are, have, what, low, greater, perfect, up) in [
        ("iron", &[HELD, &["Quivers"]][..], BLADES, "a Weapon or Quiver", "Crimson Iron", "Sanguine Iron", "Sovereign Iron", "Sanguar Resin"),
        ("hide", &[WORN, &["Belts"]], &[][..], "an Armour or Belt", "Scarlet Hide", "Incurable Hide", "Undying Hide", "Sanguar Thread"),
        ("gold", &[&["Amulets", "Rings"]], &[], "an Amulet or Ring", "Vermilion Gold", "Auric Gold", "Eternal Gold", "Sanguar Oil"),
    ] {
        mark(&format!("forge-{id}"), low, are, have, Mark::Forge, None, None, None, &format!("Applies a Forgemark in place of a modifier of your choice on {what}"));
        mark(&format!("forge-{id}:greater"), greater, are, have, Mark::Forge, Some(35), None, None, &format!("Applies a Greater Forgemark in place of a modifier of your choice on {what}"));
        mark(&format!("forge-{id}:perfect"), perfect, are, have, Mark::Forge, Some(50), None, None, &format!("Applies a Perfect Forgemark in place of a modifier of your choice on {what}"));
        mark(&format!("upgrade-{id}"), up, are, have, Mark::Upgrade, None, Some(35), None, &format!("Applies an Upgrading Forgemark to a modifier of your choice on {what}: the Reforging Bench raises its tier by one"));
    }
    mark("forge-bloodstone", "Raw Bloodstone", &[&["Jewels"]], &[], Mark::Forge, None, None, None, "Applies a Forgemark in place of a modifier of your choice on a rare Jewel");
    for (vial, are, have, what) in [("Komaki", &[HELD][..], BLADES, "a Weapon"), ("Eldra", &[&["Body Armours", "Helmets", "Gloves", "Boots"]], &[], "an Armour item"), ("Rithva", &[&["Amulets", "Rings"]], &[], "an Amulet or Ring"), ("Sevira", &[&["Amulets", "Belts"]], &[], "an Amulet or Belt")] {
        mark(&format!("blood-{}", vial.to_lowercase()), &format!("Bloodvial of {vial}"), are, have, Mark::Blood, Some(65), None, Some(vial), &format!("Applies a Bloodmark in place of a suffix of your choice on {what}: it becomes an exclusive Bloodforged suffix"));
    }
}

fn poe1() -> Vec<Action> {
    let basic = |id, name, takes, op, text| Action::new(Poe1, id, name, Group::Basic, takes, op, text);
    let other = |id, name, takes, op, text| Action::new(Poe1, id, name, Group::Other, takes, op, text);
    let mut out = vec![
        Action { becomes: Some(Magic), rolls: Some((1, 2)), ..basic("transmute", "Orb of Transmutation", &[Normal], Op::Reroll, "Upgrades a normal item to a magic item") },
        Action { rolls: Some((1, 2)), ..basic("alt", "Orb of Alteration", &[Magic], Op::Reroll, "Reforges a magic item with new random modifiers") },
        Action { count: Some(1), ..basic("aug", "Orb of Augmentation", &[Magic], Op::Add, "Enchants a magic item with a new random modifier") },
        Action { becomes: Some(Rare), count: Some(1), ..basic("regal", "Regal Orb", &[Magic], Op::Add, "Upgrades a magic item to a rare item") },
        Action { becomes: Some(Rare), rolls: Some((4, 6)), ..basic("alch", "Orb of Alchemy", &[Normal], Op::Reroll, "Upgrades a normal item to a rare item") },
        Action { rolls: Some((4, 6)), ..basic("chaos", "Chaos Orb", &[Rare], Op::Reroll, "Reforges a rare item with new random modifiers") },
        Action { count: Some(1), ..basic("exalt", "Exalted Orb", &[Rare], Op::Add, "Enchants a rare item with a new random modifier") },
        Action { count: Some(1), ..other("annul", "Orb of Annulment", &[Magic, Rare], Op::Remove, "Removes a random modifier from an item") },
        Action { becomes: Some(Normal), ..other("scour", "Orb of Scouring", &[Magic, Rare], Op::Clear, "Removes all modifiers from an item") },
        other("divine", "Divine Orb", &[Magic, Rare, Unique], Op::Values, "Randomises the numeric values of the random modifiers on an item"),
        other("vaal", "Vaal Orb", &[Normal, Magic, Rare, Unique], Op::Corrupt, "Corrupts an item, modifying it unpredictably"),
        other("volatile", "Volatile Vaal Orb", &[Unique], Op::Volatile, "Randomises the values of a unique equipment's modifiers and corrupts it, or destroys it"),
    ];
    catalysts(&mut out, Poe1, "catalyst", "", "a ring, amulet or belt");
    let bench = |id, name, takes, op, text, cost| Action { cost, ..Action::new(Poe1, id, name, Group::Craft, takes, op, text) };
    out.extend([
        bench("bench", "Crafting Bench", &[Normal, Magic, Rare], Op::Bench, "Pick a modifier from its lists: it goes on crafted", vec![]),
        bench("bench:remove", "Remove Crafted Modifiers", &[Magic, Rare], Op::Uncraft, "Removes the crafted modifiers", vec![(1, "Orb of Scouring")]),
        Action { count: Some(1), ..bench("bench:one", "Reroll a modifier", &[Rare], Op::Swap, "Removes a random modifier and adds a new one", vec![(8, "Chaos Orb")]) },
        Action { count: Some(3), ..bench("bench:three", "Reroll 3 modifiers", &[Rare], Op::Swap, "Removes three random modifiers and adds three new ones", vec![(3, "Chaos Orb")]) },
    ]);
    out.extend(harvest::crafts());
    out
}

pub fn actions(game: Game) -> &'static [Action] {
    static ONE: LazyLock<Vec<Action>> = LazyLock::new(poe1);
    static TWO: LazyLock<Vec<Action>> = LazyLock::new(poe2);
    if game == Poe2 { &TWO } else { &ONE }
}
pub fn action(game: Game, id: &str) -> Option<&'static Action> { actions(game).iter().find(|a| &*a.id == id) }

static OMENS: LazyLock<Vec<Omen>> = LazyLock::new(|| {
    const P: Option<Gen> = Some(Gen::Prefix);
    const S: Option<Gen> = Some(Gen::Suffix);
    let o = |name, on, text| Omen { name, on, text, ..Omen::default() };
    vec![
        Omen { side: P, ..o("Omen of Sinistral Exaltation", &["exalt"], "Exalted Orb adds only prefixes") },
        Omen { side: S, ..o("Omen of Dextral Exaltation", &["exalt"], "Exalted Orb adds only suffixes") },
        Omen { count: Some(2), ..o("Omen of Greater Exaltation", &["exalt"], "Exalted Orb adds two modifiers") },
        o("Omen of Homogenising Exaltation", &["exalt"], "Exalted Orb adds a modifier of the same type as one on the item (not counted in the chances)"),
        o(CATALYSING, &["exalt"], "Exalted Orb uses up the item's catalyst quality to make that type of modifier likelier"),
        Omen { side: P, ..o("Omen of Sinistral Coronation", &["regal"], "Regal Orb adds only a prefix") },
        Omen { side: S, ..o("Omen of Dextral Coronation", &["regal"], "Regal Orb adds only a suffix") },
        o("Omen of Homogenising Coronation", &["regal"], "Regal Orb adds a modifier of the same type as one on the item (not counted in the chances)"),
        Omen { most: P, ..o("Omen of Sinistral Alchemy", &["alch"], "Orb of Alchemy rolls the most prefixes it can") },
        Omen { most: S, ..o("Omen of Dextral Alchemy", &["alch"], "Orb of Alchemy rolls the most suffixes it can") },
        Omen { side: P, ..o("Omen of Sinistral Annulment", &["annul"], "Orb of Annulment removes only a prefix") },
        Omen { side: S, ..o("Omen of Dextral Annulment", &["annul"], "Orb of Annulment removes only a suffix") },
        Omen { count: Some(2), ..o("Omen of Greater Annulment", &["annul"], "Orb of Annulment removes two modifiers") },
        Omen { desecrated: true, ..o("Omen of Light", &["annul"], "Orb of Annulment removes only desecrated modifiers") },
        Omen { side: P, ..o("Omen of Sinistral Erasure", &["chaos"], "Chaos Orb removes only a prefix") },
        Omen { side: S, ..o("Omen of Dextral Erasure", &["chaos"], "Chaos Orb removes only a suffix") },
        Omen { lowest: true, ..o("Omen of Whittling", &["chaos"], "Chaos Orb removes the lowest level modifier") },
        Omen { side: P, ..o("Omen of Sinistral Crystallisation", &["essence"], "A Perfect or corrupted essence removes only a prefix") },
        Omen { side: S, ..o("Omen of Dextral Crystallisation", &["essence"], "A Perfect or corrupted essence removes only a suffix") },
        Omen { side: P, ..o("Omen of Sinistral Necromancy", &["bone"], "An abyssal bone adds only a prefix") },
        Omen { side: S, ..o("Omen of Dextral Necromancy", &["bone"], "An abyssal bone adds only a suffix") },
        Omen { does: Some(Does::Putrefy), ..o("Omen of Putrefaction", &["bone"], "An abyssal bone replaces every modifier with up to 6 unrevealed ones and corrupts the item") },
        Omen { does: Some(Does::Sanctify), ..o("Omen of Sanctification", &["divine"], "Divine Orb sanctifies a Rare item: each modifier's values ×0.78–1.22, and nothing changes it after") },
        Omen { does: Some(Does::Implicits), ..o("Omen of the Blessed", &["divine"], "Divine Orb rerolls only the implicit modifiers") },
        Omen { does: Some(Does::Spare), ..o("Omen of Chance", &["chance"], "Orb of Chance doesn't destroy the item") },
        Omen { does: Some(Does::AnyUnique), ..o("Omen of the Ancients", &["chance"], "Orb of Chance makes it a random unique of the same item class") },
        o("Omen of Corruption", &["vaal"], "Vaal Orb always changes the item"),
        // Which lord each guarantees: the omens' own text (poe2db, 1.0).
        Omen { lord: Some("Ulaman"), ..o("Omen of the Sovereign", &["bone"], "A bone on a weapon or jewellery reveals only Ulaman modifiers") },
        Omen { lord: Some("Amanamu"), ..o("Omen of the Liege", &["bone"], "A bone on a weapon or jewellery reveals only Amanamu modifiers") },
        Omen { lord: Some("Kurgal"), ..o("Omen of the Blackblooded", &["bone"], "A bone on a weapon or jewellery reveals only Kurgal modifiers") },
    ]
});
pub fn omens(game: Game) -> &'static [Omen] { if game == Poe2 { &OMENS } else { &[] } }
/// Those that change this action. A lord's is for the "next Weapon or Jewellery Desecration
/// attempt" (its own text): not a Rib's or a Cranium's, which take armour and jewels.
pub fn omens_of(a: &Action) -> impl Iterator<Item = &'static Omen> {
    let (family, neither) = (a.family().to_owned(), a.id.ends_with("-rib") || a.id.ends_with("-cranium"));
    omens(a.game).iter().filter(move |o| o.on.contains(&family.as_str()) && !(o.lord.is_some() && neither))
}

/// Those that change this action on this item: an Omen of Sanctification waits for "your next Divine Orb used on a Rare item".
pub fn omens_for(a: &Action, item: &CraftItem) -> Vec<&'static Omen> { omens_of(a).filter(|o| o.classes.is_none_or(|c| c.contains(&&*item.class)) && (o.does != Some(Does::Sanctify) || item.rarity == Rare) && (o.name != CATALYSING || item.takes_catalysts())).collect() }
pub fn does(omens: &[Omen]) -> Option<Does> { omens.iter().find_map(|o| o.does) }

/// What holding an essence, alloy or Liquid Emotion does.
pub fn essence_action(e: &Essence, game: Game) -> Action {
    let made = |id, takes, text| Action::new(game, id, &e.essence, Group::Other, takes, Op::Essence, text);
    if e.emotion.is_some() { made("emotion", &[Rare], "Removes a random modifier from a rare jewel and adds its own, crafted") }
    else if e.alloy { made("essence", &[Rare], "Removes a random modifier from a rare item and adds this one") }
    else { made("essence", &[Normal, Magic, Rare], if game == Poe1 { "Rerolls the item as a rare with this mod" } else { "Adds this mod: a magic item turns rare; Perfect ones swap a mod on a rare" }) }
}
