//! What a unique's own mods make of its base, for a tooltip with no copy behind
//! it: "Physical Damage: (18-22) to (31-37)" and what it asks for. Today's
//! gearStats and attributeNeeds in ui/tooltip/tip-content.ts, for both games.

use super::re;
use super::unique::plain_line;
use serde_json::{Value, json};

/// The least and the most it can be.
pub type Range = [f64; 2];

/// A base before any mods. Its crit in percent and its attacks a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Base { pub armour: Option<Range>, pub evasion: Option<Range>, pub shield: Option<Range>, pub ward: Option<Range>, /** Its low and its high hit. */ pub physical: Option<Range>, /** "Fire" and its low and high hit. */ pub elements: Vec<(String, Range)>, pub crit: f64, pub attacks: f64, pub level: f64, /** Strength, Dexterity, Intelligence. */ pub needs: [f64; 3] }

/// As a listing on the trade site says them: its `properties` and its `requirements`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Numbers { pub properties: Vec<Value>, pub requirements: Vec<Value> }

const ELEMENTS: [&str; 4] = ["Fire", "Cold", "Lightning", "Chaos"];
const ATTRIBUTES: [(&str, &str); 3] = [("Strength", "Str"), ("Dexterity", "Dex"), ("Intelligence", "Int")];

fn range(t: &str) -> Range {
    match re!(r"^([+-]?)\(?(-?[\d.]+)(?:-(-?[\d.]+)\))?$").captures(t) {
        Some(c) => {
            let n = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<f64>().ok());
            let (low, sign) = (n(2).unwrap_or(0.), if &c[1] == "-" { -1. } else { 1. });
            [low * sign, n(3).unwrap_or(low) * sign]
        }
        None => [0.; 2],
    }
}
fn add(a: &mut Range, b: Range) { *a = [a[0] + b[0], a[1] + b[1]] }
/// Raised by so many percent. The two ends in order: a "reduced" range runs high to low.
fn raise(a: Range, inc: Range) -> Range {
    let r = [a[0] * (1. + inc[0] / 100.), a[1] * (1. + inc[1] / 100.)];
    [r[0].min(r[1]), r[0].max(r[1])]
}
fn text(r: Range, digits: usize) -> String {
    // Half goes up, as in the game: 12.5 is 13.
    let one = |n: f64| { let k = 10f64.powi(digits as i32); format!("{:.*}", digits, (n * k + 1e-6).round() / k) };
    let (a, b) = (one(r[0]), one(r[1]));
    if a == b { a } else { format!("({a}-{b})") }
}

#[derive(Clone, Copy, PartialEq)]
enum Key { Armour, Evasion, Shield, Ward, Physical, Speed, Crit }
fn keys(of: &str) -> &'static [Key] {
    use Key::*;
    match of {
        "Armour" => &[Armour],
        "Evasion" | "Evasion Rating" => &[Evasion],
        "Energy Shield" | "maximum Energy Shield" => &[Shield],
        "Armour and Evasion" | "Armour and Evasion Rating" => &[Armour, Evasion],
        "Armour and Energy Shield" => &[Armour, Shield],
        "Evasion and Energy Shield" | "Evasion Rating and Energy Shield" => &[Evasion, Shield],
        "Armour, Evasion and Energy Shield" => &[Armour, Evasion, Shield],
        "Ward" | "Runic Ward" | "maximum Runic Ward" => &[Ward],
        "Physical Damage" => &[Physical],
        "Attack Speed" => &[Speed],
        "Critical Strike Chance" | "Critical Hit Chance" => &[Crit],
        _ => &[],
    }
}

/// `mods`: the lines it surely has. `level`: its own, where it isn't its base's.
pub fn numbers(base: &Base, mods: &[String], level: Option<f64>, poe2: bool) -> Numbers {
    let (mut inc, mut flat) = ([[0f64; 2]; 7], [[0f64; 2]; 7]);
    let mut hits = [[0f64; 2]; 2];
    let mut elements: Vec<(String, [Range; 2])> = base.elements.iter().map(|(e, [a, b])| (e.clone(), [[*a; 2], [*b; 2]])).collect();
    let mut crit = base.crit;
    let mut none: Vec<Key> = vec![];
    let (mut needs, mut asks, mut every) = (base.needs.map(|n| [n, n]), true, [0f64; 2]);
    let mut own_level = false;
    let mut each = [[0f64; 2]; 3];
    let weapon = base.attacks > 0.;
    for m in mods.iter().map(|m| plain_line(m)) {
        let m = m.trim();
        if let Some(c) = re!(r"^Adds (\([\d.]+-[\d.]+\)|[\d.]+) to (\([\d.]+-[\d.]+\)|[\d.]+) (\w+) [Dd]amage$").captures(m) {
            let hit = [range(&c[1]), range(&c[2])];
            if &c[3] == "Physical" {
                add(&mut hits[0], hit[0]);
                add(&mut hits[1], hit[1]);
            } else if ELEMENTS.contains(&&c[3]) {
                match elements.iter_mut().find(|e| e.0 == c[3]) {
                    Some(e) => { add(&mut e.1[0], hit[0]); add(&mut e.1[1], hit[1]) }
                    None => elements.push((c[3].into(), hit)),
                }
            }
        } else if let Some(c) = re!(r"^(\(-?[\d.]+--?[\d.]+\)|[\d.]+)% (increased|reduced) (.+)$").captures(m) {
            let r = if &c[2] == "reduced" { range(&c[1]).map(|n| -n) } else { range(&c[1]) };
            for k in keys(&c[3]) { add(&mut inc[*k as usize], r) }
            if &c[3] == "Attribute Requirements" { add(&mut every, r) }
            if let Some(i) = c[3].strip_suffix(" Requirement").and_then(|a| ATTRIBUTES.iter().position(|x| x.0 == a)) { add(&mut each[i], r) }
        } else if let Some(c) = re!(r"^([+-]?(?:\(-?[\d.]+--?[\d.]+\)|[\d.]+)) (Strength|Dexterity|Intelligence)(?: and (Strength|Dexterity|Intelligence))? Requirement$").captures(m) {
            for (i, a) in ATTRIBUTES.iter().enumerate() { if [c.get(2), c.get(3)].into_iter().flatten().any(|w| w.as_str() == a.0) { add(&mut needs[i], range(&c[1])) } }
        } else if let Some(c) = re!(r"^([+-](?:\(-?[\d.]+--?[\d.]+\)|[\d.]+))(%?) to (.+)$").captures(m) {
            let crits = c[2].len() == 1 && keys(&c[3]) == [Key::Crit];
            for k in keys(&c[3]).iter().filter(|k| crits || c[2].is_empty() && matches!(k, Key::Armour | Key::Evasion | Key::Shield | Key::Ward)) { add(&mut flat[*k as usize], range(&c[1])) }
        } else if let Some(c) = re!(r"^This Weapon's Critical Hit Chance is ([\d.]+)%$").captures(m) {
            crit = c[1].parse().unwrap_or(crit);
            (inc[Key::Crit as usize], flat[Key::Crit as usize]) = ([0.; 2], [0.; 2]);
        } else {
            match m {
                "Has no Armour" => none.push(Key::Armour),
                "Has no Evasion Rating" => none.push(Key::Evasion),
                "Has no Energy Shield" => none.push(Key::Shield),
                "No Physical Damage" => none.push(Key::Physical),
                "Has no Attribute Requirements" => asks = false,
                "Has no Attribute Requirements or Energy Shield" => { (asks, own_level) = (false, true); none.push(Key::Shield) }
                _ => {}
            }
        }
    }
    let mut out = Numbers::default();
    let mut say = |name: &str, value: String, changed: bool| out.properties.push(json!({ "name": name, "values": [[value, u8::from(changed)]], "displayMode": 0 }));
    // Flat defences are the item's own on armour alone: on a ring they are the player's.
    let armour = [base.armour, base.evasion, base.shield, base.ward];
    if armour.iter().any(Option::is_some) {
        for (i, name) in ["Armour", "Evasion Rating", "Energy Shield", if poe2 { "Runic Ward" } else { "Ward" }].into_iter().enumerate() {
            let key = [Key::Armour, Key::Evasion, Key::Shield, Key::Ward][i];
            if none.contains(&key) || armour[i].is_none() && flat[i] == [0.; 2] { continue }
            let mut all = armour[i].unwrap_or_default();
            add(&mut all, flat[i]);
            say(name, text(raise(all, inc[i]), 0), flat[i] != [0.; 2] || inc[i] != [0.; 2]);
        }
    }
    if weapon {
        let two = |low: Range, high: Range, inc: Range| {
            let (low, high) = (text(raise(low, inc), 0), text(raise(high, inc), 0));
            if low.contains('(') || high.contains('(') { format!("{low} to {high}") } else { format!("{low}-{high}") }
        };
        if let Some([low, high]) = base.physical.filter(|p| p[1] > 0. && !none.contains(&Key::Physical)) {
            let own = hits[0] != [0.; 2] || inc[Key::Physical as usize] != [0.; 2];
            let (mut a, mut b) = ([low, low], [high, high]);
            add(&mut a, hits[0]);
            add(&mut b, hits[1]);
            say("Physical Damage", two(a, b, inc[Key::Physical as usize]), own);
        }
        for (name, [low, high]) in &elements { say(&format!("{name} Damage"), two(*low, *high, [0.; 2]), !base.elements.iter().any(|e| e.0 == *name && e.1 == [low[0], high[0]])) }
        if crit > 0. {
            let k = Key::Crit as usize;
            let mut all = [crit, crit];
            add(&mut all, flat[k]);
            say(if poe2 { "Critical Hit Chance" } else { "Critical Strike Chance" }, format!("{}%", text(raise(all, inc[k]), 2)), crit != base.crit || flat[k] != [0.; 2] || inc[k] != [0.; 2]);
        }
        let k = Key::Speed as usize;
        say("Attacks per Second", text(raise([base.attacks; 2], inc[k]), 2), inc[k] != [0.; 2]);
    }
    let level = level.unwrap_or(if own_level { 0. } else { base.level });
    if level > if poe2 { 1. } else { 0. } { out.requirements.push(json!({ "name": "Level", "values": [[level.to_string(), 0]], "displayMode": 0 })) }
    for (i, (_, short)) in ATTRIBUTES.iter().enumerate().filter(|_| asks) {
        let mut r = every;
        add(&mut r, each[i]);
        let need = raise(needs[i], r);
        if need[1] > 0. { out.requirements.push(json!({ "name": short, "values": [[text(need, 0), 0]], "displayMode": 1 })) }
    }
    out
}

impl Numbers {
    /// Only what is so whichever of `all` it is.
    pub fn agreed(all: Vec<Numbers>) -> Numbers {
        let mut all = all.into_iter();
        let mut out = all.next().unwrap_or_default();
        for n in all { out.properties.retain(|p| n.properties.contains(p)); out.requirements.retain(|p| n.requirements.contains(p)) }
        out
    }
    /// The same item on each copy of its base: "102 or 186".
    pub fn either(all: Vec<Numbers>) -> Numbers {
        let mut all = all.into_iter();
        let mut out = all.next().unwrap_or_default();
        for n in all {
            for p in n.properties {
                let Some(had) = out.properties.iter_mut().find(|h| h["name"] == p["name"]) else { out.properties.push(p); continue };
                let (Some(a), Some(b)) = (had["values"][0][0].as_str(), p["values"][0][0].as_str()) else { continue };
                if !a.split(" or ").any(|x| x == b) { had["values"][0][0] = format!("{a} or {b}").into() }
            }
        }
        out
    }
}

/// What a line of an item says it gives: "Trigger Level 20 Spectral Spirits when Equipped".
#[derive(Debug, PartialEq)]
pub struct Gives<'a> { /** The least and most level. */ pub level: Option<(u32, u32)>, /** From the skill's name on. */ pub rest: &'a str, /** It's a support. */ pub supports: bool }
pub fn gives(line: &str) -> Option<Gives<'_>> {
    if let Some(c) = re!(r"^(.*?\b)[Ll]evel (?:(\d+)|\((\d+)-(\d+)\)) (.+)$").captures(line) {
        let n = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
        let before = c.get(1)?.as_str().trim_end();
        let supports = before.ends_with("upported by");
        if supports || re!(r"\b(?:Grants(?: Skill:)?|[Tt]riggers?|[Tt]riggered|[Cc]asts?|[Cc]urses?|[Ss]ummons?|[Uu]ses?|with|by)$").is_match(before) {
            return Some(Gives { level: n(2).map(|l| (l, l)).or(n(3).zip(n(4))), rest: c.get(5)?.as_str(), supports });
        }
    }
    let c = re!(r"^(?:.*\b)?(Grants Skill:|Grants|Triggers?|[Ss]upported by|Curse Enemies with) (.+)$").captures(line)?;
    Some(Gives { level: None, rest: c.get(2)?.as_str(), supports: c[1].ends_with("upported by") })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn said(n: &Numbers) -> Vec<String> {
        n.properties.iter().map(|p| format!("{}: {}{}", p["name"].as_str().unwrap(), p["values"][0][0].as_str().unwrap(), if p["values"][0][1] == 1 { "*" } else { "" }))
            .chain(n.requirements.iter().map(|p| format!("{} {}", p["name"].as_str().unwrap(), p["values"][0][0].as_str().unwrap()))).collect()
    }
    fn lines(l: &[&str]) -> Vec<String> { l.iter().map(|l| l.to_string()).collect() }

    #[test]
    fn a_weapons_own_mods_raise_it() {
        // PoE 2's Greentusk.
        let sword = Base { physical: Some([10., 17.]), crit: 5., attacks: 1000. / 690., level: 8., needs: [11., 15., 0.], ..Base::default() };
        let mods = lines(&["Adds (8-12) to (14-20) Physical Damage", "(10-15)% increased Attack Speed", "+(10-20) to Dexterity"]);
        assert_eq!(said(&numbers(&sword, &mods, Some(10.), true)), ["Physical Damage: (18-22) to (31-37)*", "Critical Hit Chance: 5.00%", "Attacks per Second: (1.59-1.67)*", "Level 10", "Str 11", "Dex 15"]);
        // PoE 1's Starforge: the global line isn't the sword's.
        let sword = Base { physical: Some([62., 129.]), crit: 5., attacks: 1000. / 741., level: 67., needs: [113., 113., 0.], ..Base::default() };
        let mods = lines(&["30% increased Global Physical Damage", "(400-450)% increased Physical Damage", "(5-8)% increased Attack Speed", "Deal no Elemental Damage"]);
        assert_eq!(said(&numbers(&sword, &mods, None, false)), ["Physical Damage: (310-341) to (645-710)*", "Critical Strike Chance: 5.00%", "Attacks per Second: (1.42-1.46)*", "Level 67", "Str 113", "Dex 113"]);
        let two = numbers(&sword, &lines(&["No Physical Damage", "Adds (10-20) to 30 Fire Damage", "+1.5% to Critical Strike Chance", "20% reduced Attack Speed", "Adds 1 to 2 Fire Damage to Spells"]), None, false);
        assert_eq!(said(&two)[..3], ["Fire Damage: (10-20) to 30*", "Critical Strike Chance: 6.50%*", "Attacks per Second: 1.08*"]);
    }
    #[test]
    fn several_that_it_may_be() {
        let of = |armour: f64, mods: &[&str]| numbers(&Base { armour: Some([armour; 2]), level: 5., ..Base::default() }, &lines(mods), None, true);
        assert_eq!(said(&Numbers::agreed(vec![of(10., &["100% increased Armour"]), of(10., &["50% increased Armour"])])), ["Level 5"]);
        assert_eq!(said(&Numbers::either(vec![of(10., &[]), of(20., &[]), of(20., &[])])), ["Armour: 10 or 20", "Level 5"]);
        assert_eq!(said(&of(10., &["+(30-40) to maximum Runic Ward"])), ["Armour: 10", "Runic Ward: (30-40)*", "Level 5"]);
        let staff = Base { physical: Some([1., 2.]), attacks: 1., ..Base::default() };
        assert_eq!(said(&numbers(&staff, &lines(&["Adds (73-157) to (271-367) Chaos damage"]), None, true))[1], "Chaos Damage: (73-157) to (271-367)*");
    }
    #[test]
    fn a_line_says_which_skill() {
        assert_eq!(gives("Trigger Level 20 Spectral Spirits when Equipped"), Some(Gives { level: Some((20, 20)), rest: "Spectral Spirits when Equipped", supports: false }));
        assert_eq!(gives("Grants Skill: Level (1-20) Fireball"), Some(Gives { level: Some((1, 20)), rest: "Fireball", supports: false }));
        assert_eq!(gives("Socketed Gems are Supported by Level 10 Fork"), Some(Gives { level: Some((10, 10)), rest: "Fork", supports: true }));
        assert_eq!(gives("Skills Socketed in your Boots are Supported by level 20 Trap"), Some(Gives { level: Some((20, 20)), rest: "Trap", supports: true }));
        assert_eq!(gives("Trigger Decompose every 1.2 metres travelled").map(|g| g.rest), Some("Decompose every 1.2 metres travelled"));
        assert_eq!(gives("+2 to Level of all Fire Skill Gems"), None);
        assert_eq!(gives("+(50-70) to maximum Life"), None);
    }
    #[test]
    fn armours_own_mods_and_what_it_asks() {
        let garb = Base { armour: Some([100., 120.]), shield: Some([20., 20.]), level: 50., needs: [60., 0., 60.], ..Base::default() };
        let mods = lines(&["100% increased Armour and Energy Shield", "+(10-20) to Armour", "50% reduced Attribute Requirements", "+30 Strength Requirement", "+50 to maximum Life"]);
        assert_eq!(said(&numbers(&garb, &mods, None, false)), ["Armour: (220-280)*", "Energy Shield: 40*", "Level 50", "Str 45", "Int 30"]);
        assert_eq!(said(&numbers(&garb, &lines(&["Has no Attribute Requirements", "Has no Energy Shield", "+600 Strength and Intelligence Requirement"]), Some(12.), false)), ["Armour: (100-120)", "Level 12"]);
        assert_eq!(said(&numbers(&garb, &lines(&["Has no Attribute Requirements or Energy Shield"]), None, false)), ["Armour: (100-120)"]);
        // On a ring Armour is the player's.
        assert!(said(&numbers(&Base::default(), &lines(&["+100 to Armour", "Adds 1 to 2 Fire Damage", "10% increased Attack Speed"]), None, true)).is_empty());
    }
}
