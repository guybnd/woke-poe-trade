//! Which mods add up to which trade-site total, in the order they're applied.

pub struct Part {
    /// PoE 1's wording; PoE 2's is the same without a leading "+".
    pub ref_: &'static str,
    pub multiplier: f64,
    pub required: bool,
    /// The mod keeps a row of its own on a unique.
    pub keep: bool,
    /// Counted in PoE 1 only: PoE 2's attributes don't give Life or Mana the same way.
    pub poe1: bool,
}

pub struct Rule {
    pub pseudo: &'static str,
    pub ticked: bool,
    pub group: Option<&'static str>,
    /// Its rows go when this rule has one.
    pub replaces: Option<&'static str>,
    pub parts: Vec<Part>,
}

fn part(ref_: &'static str) -> Part {
    Part { ref_, multiplier: 1.0, required: false, keep: false, poe1: false }
}
fn needs(ref_: &'static str) -> Part {
    Part { required: true, ..part(ref_) }
}

const Y: bool = true;
const N: bool = false;
/// Fire, cold, lightning, chaos.
const RESISTANCES: [(&str, [bool; 4]); 12] = [
    ("+#% to All Resistances", [Y, Y, Y, Y]),
    ("+#% to all Elemental Resistances", [Y, Y, Y, N]),
    ("+#% to Fire Resistance", [Y, N, N, N]),
    ("+#% to Cold Resistance", [N, Y, N, N]),
    ("+#% to Lightning Resistance", [N, N, Y, N]),
    ("+#% to Fire and Lightning Resistances", [Y, N, Y, N]),
    ("+#% to Fire and Cold Resistances", [Y, Y, N, N]),
    ("+#% to Cold and Lightning Resistances", [N, Y, Y, N]),
    ("+#% to Chaos Resistance", [N, N, N, Y]),
    ("+#% to Fire and Chaos Resistances", [Y, N, N, Y]),
    ("+#% to Cold and Chaos Resistances", [N, Y, N, Y]),
    ("+#% to Lightning and Chaos Resistances", [N, N, Y, Y]),
];
/// Strength, dexterity, intelligence.
const ATTRIBUTES: [(&str, [bool; 3]); 7] = [
    ("+# to all Attributes", [Y, Y, Y]),
    ("+# to Strength", [Y, N, N]),
    ("+# to Dexterity", [N, Y, N]),
    ("+# to Intelligence", [N, N, Y]),
    ("+# to Strength and Intelligence", [Y, N, Y]),
    ("+# to Strength and Dexterity", [Y, Y, N]),
    ("+# to Dexterity and Intelligence", [N, Y, Y]),
];

fn count(of: &[bool]) -> usize {
    of.iter().filter(|&&x| x).count()
}
/// The mods that give the i-th of a table's kinds.
fn giving<const K: usize>(table: &[(&'static str, [bool; K])], i: usize) -> Vec<Part> {
    let gives = table.iter().filter(|(_, kinds)| kinds[i]);
    gives.map(|&(ref_, kinds)| Part { keep: count(&kinds) > 1, ..part(ref_) }).collect()
}
/// Life from Strength, Mana from Intelligence.
fn with_attribute(main: &'static str, i: usize) -> Vec<Part> {
    let half = |p| Part { multiplier: 0.5, keep: true, poe1: true, ..p };
    std::iter::once(needs(main)).chain(giving(&ATTRIBUTES, i).into_iter().map(half)).collect()
}

fn rule(pseudo: &'static str, parts: Vec<Part>) -> Rule {
    Rule { pseudo, ticked: false, group: None, replaces: None, parts }
}
fn one(pseudo: &'static str, ref_: &'static str) -> Rule {
    rule(pseudo, vec![part(ref_)])
}
/// A total only with a mod of its own, which then counts the wider mods too.
fn own(pseudo: &'static str, ref_: &'static str, wider: &[&'static str]) -> Rule {
    rule(pseudo, std::iter::once(needs(ref_)).chain(wider.iter().map(|w| part(w))).collect())
}
impl Rule {
    fn ticked(self) -> Rule {
        Rule { ticked: true, ..self }
    }
    fn group(self, group: &'static str) -> Rule {
        Rule { group: Some(group), ..self }
    }
    fn replaces(self, group: &'static str) -> Rule {
        Rule { replaces: Some(group), ..self }
    }
}

pub const CHAOS_TOTAL: &str = "+#% total to Chaos Resistance";

/// No Movement Speed total: the site's adds a rune, enchant or implicit to the
/// mod, so a 35% search listed 30% boots with a 5% rune.
pub fn rules() -> Vec<Rule> {
    let elemental = RESISTANCES
        .iter()
        .filter(|(_, r)| count(&r[..3]) > 0)
        .map(|&(ref_, r)| Part { multiplier: count(&r[..3]) as f64, keep: r[3], ..part(ref_) })
        .collect();
    let elements = "#% increased Elemental Damage";
    let spells = "#% increased Spell Damage";
    let fire = "#% increased Fire Damage";
    let crit = "#% increased Global Critical Strike Chance";
    // A total worded as its own mod.
    let same = |ref_| one(ref_, ref_);
    let element = |ref_| own(ref_, ref_, &[elements]).replaces("incr_ele_dmg");
    let spell = |ref_| own(ref_, ref_, &[spells]).replaces("incr_spell_dmg");
    vec![
        rule("+#% total Elemental Resistance", elemental).ticked(),
        rule("+#% total to Fire Resistance", giving(&RESISTANCES, 0)).group("to_x_ele_res"),
        rule("+#% total to Cold Resistance", giving(&RESISTANCES, 1)).group("to_x_ele_res"),
        rule("+#% total to Lightning Resistance", giving(&RESISTANCES, 2)).group("to_x_ele_res"),
        rule(CHAOS_TOTAL, giving(&RESISTANCES, 3)),
        one("+# total to all Attributes", "+# to all Attributes").group("to_all_attrs"),
        rule("+# total to Strength", giving(&ATTRIBUTES, 0)).group("to_x_attr"),
        rule("+# total to Dexterity", giving(&ATTRIBUTES, 1)).group("to_x_attr"),
        rule("+# total to Intelligence", giving(&ATTRIBUTES, 2)).group("to_x_attr"),
        rule("+# total maximum Life", with_attribute("+# to maximum Life", 0)).ticked(),
        rule("+# total maximum Mana", with_attribute("+# to maximum Mana", 2)),
        one("#% total increased maximum Energy Shield", "#% increased maximum Energy Shield"),
        one("+# total maximum Energy Shield", "+# to maximum Energy Shield"),
        one("+#% total Attack Speed", "#% increased Attack Speed"),
        one("+#% total Cast Speed", "#% increased Cast Speed"),
        one("#% total increased Physical Damage", "#% increased Global Physical Damage"),
        one("+#% Global Critical Strike Chance", crit).group("global_crit_chance"),
        own("+#% total Critical Strike Chance for Spells", "#% increased Spell Critical Strike Chance", &[crit])
            .replaces("global_crit_chance"),
        one("+#% Global Critical Strike Multiplier", "+#% to Global Critical Strike Multiplier"),
        same(elements).group("incr_ele_dmg"),
        element("#% increased Lightning Damage"),
        element("#% increased Cold Damage"),
        element(fire).group("incr_fire_dmg"),
        same(spells).group("incr_spell_dmg"),
        spell("#% increased Lightning Spell Damage"),
        spell("#% increased Cold Spell Damage"),
        spell("#% increased Fire Spell Damage"),
        element("#% increased Elemental Damage with Attack Skills"),
        own("#% increased Burning Damage", "#% increased Burning Damage", &[fire, elements])
            .replaces("incr_fire_dmg"),
        one("# Life Regenerated per Second", "Regenerate # Life per second"),
        one("#% of Life Regenerated per Second", "Regenerate #% of Life per second"),
        same("#% of Physical Attack Damage Leeched as Life"),
        same("#% of Physical Attack Damage Leeched as Mana"),
        same("#% increased Mana Regeneration Rate"),
    ]
}
