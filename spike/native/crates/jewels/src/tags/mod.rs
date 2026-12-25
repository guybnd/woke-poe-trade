//! Tags: those a build has and a notable or a mod names, and the picture and colour each is
//! drawn with.
pub mod table;
use crate::words::Words;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group { Damage, Skill, Minions, Weapon, Ailments, Crit, Buffs, Charges, Defence, Recovery, Other }
impl Group {
    pub const ALL: [Group; 11] = [Group::Damage, Group::Skill, Group::Minions, Group::Weapon, Group::Ailments, Group::Crit, Group::Buffs, Group::Charges, Group::Defence, Group::Recovery, Group::Other];
    pub fn label(self) -> &'static str { ["Damage type", "Skill kind", "Minions", "Weapon", "Ailments & DoT", "Crit & speed", "Buffs & debuffs", "Charges", "Defence", "Recovery", "Flasks & other"][self as usize] }
}
pub struct Tag {
    pub id: &'static str,
    pub group: Group,
    notable: &'static str,
    gem: Option<&'static str>,
    /// A kind of damage or hit: on a minion build it's worth little unless the line is about minions.
    pub damage: bool,
    /// Yours only: a line about minions doesn't light it.
    pub own: bool,
}
const fn t(id: &'static str, group: Group, notable: &'static str, gem: Option<&'static str>, damage: bool, own: bool) -> Tag { Tag { id, group, notable, gem, damage, own } }

/// A game's tags, made ready once.
pub struct Tags { pub list: &'static [Tag], notable: Vec<Words>, gem: Vec<Option<Words>>, minion: Words, defence: Words, not_defence: Option<Words>, movement: Words, /** The Minions tag's weight that makes a minion build. */ pub minion_build: f64 }
pub fn of(poe2: bool) -> &'static Tags {
    static BOTH: [LazyLock<Tags>; 2] = [LazyLock::new(|| Tags::new(false)), LazyLock::new(|| Tags::new(true))];
    &BOTH[usize::from(poe2)]
}
impl Tags {
    fn new(poe2: bool) -> Tags {
        let list: &'static [Tag] = if poe2 { &table::POE2 } else { &table::POE1 };
        Tags {
            list, notable: list.iter().map(|t| Words::new(t.notable)).collect(), gem: list.iter().map(|t| t.gem.map(Words::new)).collect(),
            minion: Words::new(table::MINION_LINE[usize::from(poe2)]), defence: Words::new(table::DEFENCE_LINE[usize::from(poe2)]), not_defence: poe2.then(|| Words::new(table::NOT_DEFENCE)), movement: Words::new(table::MOVEMENT_GEM),
            minion_build: if poe2 { 2. } else { 3. },
        }
    }
    pub fn at(&self, id: &str) -> Option<usize> { self.list.iter().position(|t| t.id == id) }
    pub fn get(&self, id: &str) -> Option<&'static Tag> { self.list.iter().find(|t| t.id == id) }
    pub(crate) fn minion(&self, line: &str) -> bool { self.minion.in_line(line) }
    pub(crate) fn defence(&self, line: &str) -> bool { !self.not_defence.as_ref().is_some_and(|n| n.in_line(line)) && self.defence.in_line(line) }
    /// The tags a line in lower case names.
    pub(crate) fn named<'a>(&'a self, line: &'a str) -> impl Iterator<Item = (usize, &'static Tag)> + 'a { self.list.iter().enumerate().filter(move |(i, _)| self.notable[*i].in_line(line)) }
    /// Whether a gem gives the tag away, for the tags that gems do.
    pub(crate) fn by_gem(&self, i: usize, gem: &str) -> bool {
        let low = gem.to_lowercase();
        self.gem[i].as_ref().is_some_and(|g| (self.list[i].id == "Movement skills" || !self.movement.in_line(&low)) && g.in_line(&low))
    }
    pub(crate) fn has_gems(&self, i: usize) -> bool { self.gem[i].is_some() }
}

// ---- the tags of rare jewels' mods ----

pub struct RareTag { pub id: &'static str, /** Its picture in images/tag-icons/<game>. */ pub art: Option<&'static str>, pub colour: u32, test: &'static str, /** The build tags that light it. */ from: &'static [&'static str] }
const fn r(id: &'static str, art: Option<&'static str>, colour: u32, test: &'static str, from: &'static [&'static str]) -> RareTag { RareTag { id, art, colour, test, from } }

pub const RARE: [RareTag; 19] = [
    r("Meta", Some("meta"), 0x7fd6c8, r"$^", &[]),
    r("Attack", Some("attack"), 0xc9c4ba, r"\battack|\bmelee|projectile|\bbows?\b|crossbow|spear|\bmaces?\b|\baxes?\b|\bswords?\b|\bclaws?\b|\bdaggers?\b|quarterstaff|\bflails?\b|accuracy|one hand|two hand|dual wield|\bshield\b|\bstrikes?\b|\bslams?\b|unarmed|\bweapons?\b", &["Attacks", "Melee", "Projectiles", "Bows", "Strikes", "Slams", "Two-handed", "One-handed", "Dual wield", "Axes", "Swords", "Maces & sceptres", "Claws & daggers", "Unarmed", "Accuracy", "Attack speed", "Shield"]),
    r("Caster", Some("caster"), 0xb48cff, r"\bspells?\b|cast speed|\bwands?\b|\bstaff|\bstaves\b|\bfocus\b|archon|invocat|meta skills|\bbrands?\b|\bsceptres?\b", &["Spells", "Cast speed", "Brands", "Triggered spells", "Wands", "Staves"]),
    r("Minion", Some("minion"), 0x9fd36a, r"minion|companion|\bsummon|spectre|zombie|skeleton|golem|raging spirit|\bpersistent\b|\boffering", &["Minions", "Spectres", "Golems", "Skeletons", "Zombies", "Raging Spirits", "Offerings", "Minion life", "Minion damage"]),
    r("Physical", Some("physical"), 0xd8cfc0, r"physical|bleed|impale|armour break|\bbreak\b.*armour", &["Physical", "Bleed", "Impale"]),
    r("Fire", Some("fire"), 0xe0613f, r"\bfire\b|ignite|burning|flammab|elemental damage|elemental resist|all elemental", &["Fire", "Ignite", "Burning", "Elemental"]),
    r("Cold", Some("cold"), 0x5f9fe0, r"\bcold\b|freez|chill|frozen|elemental damage|elemental resist|all elemental", &["Cold", "Freeze", "Chill", "Elemental"]),
    r("Lightning", Some("lightning"), 0xe8c94c, r"lightning|shock|electrocut|elemental damage|elemental resist|all elemental", &["Lightning", "Shock", "Elemental"]),
    r("Chaos", Some("chaos"), 0xc06ad8, r"\bchaos\b|poison|wither", &["Chaos", "Poison"]),
    r("Critical", Some("critical"), 0xf0d27a, r"critical", &["Crit"]),
    r("Ailment", Some("ailment"), 0x8fbf5a, r"ailment|ignite|freez|chill|shock|bleed|poison|electrocut|damage over time|\bstun\b|\bdaze|\bblind|\bmaim|\bhinder", &["Damage over time", "Bleed", "Poison", "Ignite", "Freeze", "Chill", "Shock", "Non-damaging ailments"]),
    r("Life", Some("life"), 0xd2483a, r"\blife\b|leech|regenerat.*life", &["Life", "Leech", "Regeneration", "Low life"]),
    r("Mana", Some("mana"), 0x4a7fe0, r"\bmana\b", &["Mana", "Mana cost"]),
    r("Defence", Some("defence"), 0x7fb0e8, r"\barmour\b|evasion|energy shield|\bblock\b|resistances?\b|suppress|\bward\b|deflect|damage taken|recoup|\bavoid", &["Energy shield", "Armour", "Evasion", "Ward", "Block", "Spell block", "Spell suppression", "Max resistances", "Stun avoidance", "Damage taken as", "Recoup", "Chaos Inoculation"]),
    r("Speed", Some("speed"), 0x6fbf73, r"\bspeed\b|\bfaster\b|movement", &["Attack speed", "Cast speed", "Movement speed"]),
    r("Area", Some("area"), 0xd9a35f, r"area of effect|\bradius\b", &["Area", "Area of effect"]),
    r("Curse & aura", Some("curse"), 0xa58ad8, r"\bcurse|\bhex|\baura|herald|\bmarks?\b|\bbanner|presence|reservation", &["Curses", "Marks", "Auras", "Heralds", "Banners", "Reservation"]),
    r("Charges", Some("charges"), 0xe0a85a, r"\bcharges?\b|\bflasks?\b|\bcharms?\b|\btinctures?\b", &["Endurance charges", "Frenzy charges", "Power charges", "Flasks"]),
    r("Attributes", Some("attributes"), 0xc9a86a, r"\bstrength\b|dexterity|intelligence|all attributes", &["Strength", "Dexterity", "Intelligence", "Attribute stacking"]),
];

/// A mod that names none of them.
pub const OTHER: RareTag = r("Other", None, 0xa0978a, "$^", &[]);
/// It changes the jewel itself: every build wants it, so it always shows.
pub const META: &str = "Meta";
pub fn rare(id: &str) -> &'static RareTag { RARE.iter().find(|t| t.id == id).unwrap_or(&OTHER) }

static RARE_WORDS: LazyLock<Vec<Words>> = LazyLock::new(|| RARE.iter().map(|t| Words::new(t.test)).collect());
fn hide_shield(low: &str) -> String { low.replace("energy shield", "energyshield") }
fn is_meta(low: &str) -> bool {
    static META: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?m)effect of (?:small|notable) passive skills in radius|^upgrades radius to|increased effect of (?:prefixes|suffixes)|(?:prefix|suffix) modifiers? allowed").expect("a fixed pattern"));
    META.is_match(low)
}
/// The tags a mod's text names, in the list's order; "Other" when none.
pub fn of_mod(text: &str) -> Vec<&'static str> {
    static PENETRATES: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"penetrat[a-z0-9_]*[^.\n]*").expect("a fixed pattern"));
    let low = text.to_lowercase();
    if is_meta(&low) { return vec![META] }
    // By what a Time-Lost jewel's passives grant, not by "Radius" itself.
    let line = low.split('\n').map(|l| ["notable", "small"].iter().find_map(|k| l.strip_prefix(k)?.strip_prefix(" passive skills in radius also grant ")).unwrap_or(l)).collect::<Vec<_>>().join("\n");
    let (line, defence) = (hide_shield(&line), PENETRATES.replace_all(&low, "").into_owned());
    let out: Vec<_> = RARE.iter().zip(&*RARE_WORDS).filter(|(t, w)| w.in_line(if t.id == "Defence" { &defence } else { &line })).map(|(t, _)| t.id).collect();
    if out.is_empty() { vec![OTHER.id] } else { out }
}
/// The tags a build's own light: "Spells" lights Caster.
pub fn from_build<S: AsRef<str>>(tags: &[S]) -> Vec<&'static str> { RARE.iter().filter(|t| t.from.iter().any(|f| tags.iter().any(|b| b.as_ref() == *f))).map(|t| t.id).collect() }

// ---- how a tag is drawn ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look { pub id: &'static str, pub art: Option<&'static str>, pub colour: u32, /** In one game's tree alone. */ only: Option<bool> }
/// Names with a passive's picture of their own that no rare jewel tag is for.
const OWN: [(Look, &[&str]); 19] = [
    (look("Armour", "armour", 0xc9c4ba, None), &["armour"]),
    (look("Evasion", "evasion", 0x6fbf73, None), &["evasion"]),
    (look("Energy Shield", "energy-shield", 0x7fb0e8, None), &["energy shield", "energy shield recharge"]),
    (look("Resistance", "resistance", 0xd9a35f, None), &["resistance", "resistances", "max resistances"]),
    (look("Curse", "curse", 0xa58ad8, None), &["curse", "curses", "hex", "hexes"]),
    (look("Aura", "aura", 0xe3b8ff, None), &["aura", "auras"]),
    (look("Bow", "bow", 0xc9c4ba, None), &["bow", "bows"]),
    (look("Channelling", "channelling", 0xb48cff, None), &["channelling"]),
    (look("Totems", "totem", 0xd9a35f, None), &["totems"]),
    (look("Warcries", "warcry", 0xe0613f, None), &["warcries"]),
    (look("Skill duration", "duration", 0x7fb0e8, None), &["skill duration"]),
    (look("Corpses", "corpse", 0x9fd36a, None), &["corpses"]),
    (look("Rage", "rage", 0xe0613f, None), &["rage"]),
    (look("Staves", "staff", 0xc9c4ba, None), &["staves", "quarterstaves"]),
    (look("Traps", "trap", 0xd9a35f, Some(false)), &["traps"]),
    (look("Grenades", "grenade", 0xe0a85a, Some(true)), &["grenades"]),
    (look("Remnants", "remnant", 0xb48cff, Some(true)), &["remnants"]),
    (look("Shapeshift", "shapeshift", 0x9fd36a, Some(true)), &["shapeshift"]),
    (look("Thorns", "thorns", 0xd8cfc0, Some(true)), &["thorns"]),
];
const fn look(id: &'static str, art: &'static str, colour: u32, only: Option<bool>) -> Look { Look { id, art: Some(art), colour, only } }
/// Any tag by its name, whichever tab's it is.
pub fn look_of(name: &str) -> Look {
    let low = name.to_lowercase();
    if let Some((l, _)) = OWN.iter().find(|o| o.1.contains(&&*low)) { return *l }
    let words = hide_shield(&low);
    let hit = RARE.iter().find(|t| t.id.to_lowercase() == low)
        .or_else(|| RARE.iter().find(|t| t.from.iter().any(|f| f.to_lowercase() == low)))
        .or_else(|| RARE.iter().zip(&*RARE_WORDS).find(|(t, w)| w.in_line(if t.id == "Defence" { &low } else { &words })).map(|x| x.0))
        .unwrap_or(&OTHER);
    Look { id: hit.id, art: hit.art, colour: hit.colour, only: None }
}
impl Look { pub fn picture(&self, poe2: bool) -> Option<String> { self.art.filter(|_| self.only.is_none_or(|o| o == poe2)).map(|a| format!("/images/tag-icons/{}/{a}.webp", if poe2 { "poe2" } else { "poe1" })) } }
