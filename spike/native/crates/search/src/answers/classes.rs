//! What players type for a class of item.
use crate::text::plain;

pub struct Class { pub label: &'static str, words: &'static str, /** As the game's data names them, both games'. */ pub classes: &'static [&'static str] }
impl Class {
    pub fn first(&self) -> &'static str { self.words.split('|').next().unwrap_or("") }
    pub fn has(&self, category: &str) -> bool { self.classes.contains(&category) }
}
const fn c(label: &'static str, words: &'static str, classes: &'static [&'static str]) -> Class { Class { label, words, classes } }
const WEAPONS: &[&str] = &["Bow", "Crossbow", "Spear", "Flail", "Talisman", "TrapTool", "Claw", "Dagger", "Rune Dagger", "Wand", "Sceptre", "Staff", "Warstaff", "One-Handed Axe", "Two-Handed Axe", "One-Handed Mace", "Two-Handed Mace", "One-Handed Sword", "Two-Handed Sword"];
pub static CLASSES: [Class; 31] = [
    c("Helmets", "helmet|helmets|helm|helms", &["Helmet"]),
    c("Body armours", "body armour|body armours|body armor|body|chest|chests", &["Body Armour"]),
    c("Boots", "boots|boot", &["Boots"]),
    c("Gloves", "gloves|glove", &["Gloves"]),
    c("Shields", "shield|shields", &["Shield"]),
    c("Bucklers", "buckler|bucklers", &["Buckler"]),
    c("Foci", "focus|foci", &["Focus"]),
    c("Amulets", "amulet|amulets|ammy|amu", &["Amulet"]),
    c("Rings", "ring|rings", &["Ring"]),
    c("Belts", "belt|belts", &["Belt"]),
    c("Flasks", "flask|flasks", &["Flask"]),
    c("Charms", "charm|charms", &["Charm"]),
    c("Jewels", "jewel|jewels", &["Jewel", "Abyss Jewel", "Cluster Jewel"]),
    c("Quivers", "quiver|quivers", &["Quiver"]),
    c("Tinctures", "tincture|tinctures", &["Tincture"]),
    c("Bows", "bow|bows", &["Bow"]),
    c("Crossbows", "crossbow|crossbows", &["Crossbow"]),
    c("Spears", "spear|spears", &["Spear"]),
    c("Flails", "flail|flails", &["Flail"]),
    c("Talismans", "talisman|talismans", &["Talisman"]),
    c("Traps", "trap|traps", &["TrapTool"]),
    c("Claws", "claw|claws", &["Claw"]),
    c("Daggers", "dagger|daggers", &["Dagger", "Rune Dagger"]),
    c("Wands", "wand|wands", &["Wand"]),
    c("Sceptres", "sceptre|sceptres|scepter|scepters", &["Sceptre"]),
    c("Staves", "staff|staves|staffs", &["Staff", "Warstaff"]),
    c("Quarterstaves", "quarterstaff|quarterstaves|warstaff|warstaves", &["Warstaff"]),
    c("Axes", "axe|axes", &["One-Handed Axe", "Two-Handed Axe"]),
    c("Maces", "mace|maces", &["One-Handed Mace", "Two-Handed Mace"]),
    c("Swords", "sword|swords", &["One-Handed Sword", "Two-Handed Sword"]),
    c("Weapons", "weapon|weapons", WEAPONS),
];
/// PoE 2's quarterstaves aren't staves.
static STAVES2: Class = c("Staves", "staff|staves|staffs", &["Staff"]);

pub struct Asked { pub class: Option<&'static Class>, pub unique: bool, /** Nothing but "unique". */ pub bare: bool }
/// "unique crossbow" is Crossbows, "crossbows" too, without `unique`.
pub fn asked(typed: &str, poe2: bool) -> Asked {
    let q = plain(typed);
    let left: Vec<&str> = q.split(' ').filter(|w| !matches!(*w, "unique" | "uniques" | "")).collect();
    let unique = q.split(' ').any(|w| matches!(w, "unique" | "uniques"));
    let left = left.join(" ");
    let left = left.strip_prefix("for ").or(left.strip_prefix("of ")).unwrap_or(&left);
    let left = left.strip_suffix(" for").or(left.strip_suffix(" of")).unwrap_or(left);
    if left.is_empty() { return Asked { class: None, unique, bare: unique } }
    let class = CLASSES.iter().find(|c| c.words.split('|').any(|w| w == left)).map(|c| if poe2 && c.label == "Staves" { &STAVES2 } else { c });
    Asked { class, unique, bare: false }
}
