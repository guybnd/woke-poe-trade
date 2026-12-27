//! The Trial of Chaos' modifiers and the Sekhemas' afflictions, each with how
//! dangerous it is: the player's own rating (Map mods, Trials), else ours.
use super::*;
use crate::text::{letters_of, plain, rank};
use woke_search_rows::{Cell, Table, TableRow, Tip};

#[derive(Clone, Deserialize)]
struct Modifier { name: String, family: String, tier: u32, text: String }
#[derive(Deserialize)]
struct Affliction { name: String, major: bool, text: String }
#[derive(Default, Deserialize)]
struct File { chaos: Vec<Modifier>, afflictions: Vec<Affliction> }
/// `families`: a modifier's tiers, the lowest first. `afflictions`: each once.
struct Trials { families: Vec<Vec<Modifier>>, afflictions: Vec<Affliction> }
impl Trials {
    fn read(w: &World) -> Trials {
        let file: File = w.json("poe2/trials.json");
        let mut families: Vec<Vec<Modifier>> = vec![];
        for m in file.chaos { match families.iter_mut().find(|f| f[0].family == m.family) { Some(f) => f.push(m), None => families.push(vec![m]) } }
        for f in &mut families { f.sort_by_key(|m| m.tier) }
        let mut seen = std::collections::HashSet::new();
        Trials { families, afflictions: file.afflictions.into_iter().filter(|a| seen.insert((a.name.clone(), a.text.clone()))).collect() }
    }
}

struct Rated(serde_json::Value);
impl Rated {
    fn of(cx: &Cx) -> Rated { Rated((cx.tool)("woke-map-mods").map_or(serde_json::Value::Null, |w| w["poe2"]["trials"]["ratings"].clone())) }
    fn get(&self, key: String) -> Option<&'static str> { let r = self.0[key].as_str()?; ["Mild", "Care", "Deadly"].into_iter().find(|k| *k == r) }
    /// A family is rated as a whole; without a rating, each tier by where it stands in it.
    fn chaos(&self, m: &Modifier, top: u32) -> &'static str {
        // Whatever the build: you can't act, can't hurt them, or take more the longer you stay.
        const ENDS: [&str; 7] = ["Escalating Damage Taken", "Occasional Impotence", "Blood Mist", "Stalking Shade", "Reduced Resistances", "Reduced Recovery", "Damaged Defences"];
        const NUISANCE: [&str; 7] = ["Resistant Monsters", "Shielding Monsters", "Unstoppable Monsters", "Prismatic Monsters", "Random Projectiles", "Volatile Fiends", "Drought"];
        let f = &*m.family;
        if f.starts_with("Wager") { return "Trade-off" }
        let (best, upper) = (m.tier >= top, m.tier * 2 > top);
        self.get(format!("chaos:{f}")).unwrap_or(if ENDS.contains(&f) { if best || upper { "Deadly" } else { "Care" } } else if NUISANCE.contains(&f) { if best { "Care" } else { "Mild" } } else if best { "Deadly" } else if upper { "Care" } else { "Mild" })
    }
    fn affliction(&self, name: &str) -> &'static str {
        self.get(format!("sekhemas:{name}")).unwrap_or(match name {
            "Corrosive Concoction" | "Chiselled Stone" | "Ghastly Scythe" | "Branded Balbalakh" | "Death Toll" | "Deadly Snare" | "Honed Claws" | "Hungry Fangs" | "Haemorrhage" | "Dishonoured Tattoo" | "Weakened Flesh" => "Deadly",
            "Tradition's Demand" | "Season of Famine" | "Trade Tariff" | "Tattered Blindfold" | "Veiled Sight" | "Costly Aid" | "Gate Toll" | "Golden Smoke" | "Purple Smoke" => "Mild",
            _ => "Care",
        })
    }
}
fn line(text: &str) -> String { text.replace('\n', " · ") }
/// "II" of "Time Paradox II".
fn numeral(m: &Modifier) -> &str { re!(" (I|II|III|IV|V|VI)$").captures(&m.name).and_then(|c| c.get(1)).map_or("I", |n| n.as_str()) }
fn numerals(f: &[Modifier]) -> Vec<&str> { pool::once(f.iter().map(numeral), |n| *n) }

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    if letters_of(&q) < 4 { return vec![] }
    let (all, rated) = (w.kept(Trials::read), Rated::of(&ask.cx));
    if all.families.is_empty() { return vec![] }
    let asks = |words: &[&str]| words.iter().any(|w| w.starts_with(&*q) || q.starts_with(w));
    let mut out = vec![];
    if asks(&["trial of chaos", "ultimatum", "inscribed ultimatum", "trialmaster", "trials"]) { out.push(chaos(&all, &rated)) }
    if asks(&["trial of the sekhemas", "sekhemas", "afflictions", "affliction", "barya", "djinn barya"]) { out.push(sekhemas(&all, &rated)) }
    if !out.is_empty() { return out }
    // One by its name, typed far enough to mean it, with the numeral or without: "drought iii".
    let name = re!(" (?:i|ii|iii|iv|v|vi|[0-9])$").replace(&q, "");
    let near = |n: &str| letters_of(&name) >= letters_of(n).min(8) && rank(n, &name) == Some(0);
    let families = all.families.iter().filter(|f| near(&f[0].family)).map(|f| family(f, &rated));
    let names = pool::once(all.afflictions.iter().map(|a| &*a.name), |n| *n);
    families.chain(names.into_iter().filter(|n| near(n)).map(|n| affliction(&all, n, &rated))).take(4).collect()
}
fn chaos(all: &Trials, rated: &Rated) -> Card {
    let rows = all.families.iter().map(|f| {
        let (top, names) = (&f[f.len() - 1], numerals(f));
        TableRow::new(vec![Cell::sub(&top.name, Some(line(&top.text))), if names.len() > 1 { format!("{}-{}", names[0], names[names.len() - 1]) } else { names[0].into() }.into(), rated.chaos(top, top.tier).into()])
    }).collect();
    Card::new("poe2:trials:chaos", "Trials", "Trial of Chaos modifiers", format!("{} modifiers a round can offer · danger at the top tier", all.families.len()), "fas fa-skull")
        .section(Section::line("An Inscribed Ultimatum shows no modifiers: the trial offers three each round. Type one's name (\"drought\") for every tier.")).section(Section::table(Table::new(&["Modifier", "Tiers", "Danger"], rows)))
}
fn family(f: &[Modifier], rated: &Rated) -> Card {
    // Not the bare name: that's a gem's too ("Impending Doom").
    let (name, top) = (&f[0].family, f[f.len() - 1].tier);
    let title = format!("{name} (Trial of Chaos)");
    Card::new(format!("poe2:trials:chaos:{name}"), "Trials", name, format!("Trial of Chaos modifier · {}", numerals(f).join(", ")), "fas fa-skull").tip(Tip::of(&title)).title(title)
        .section(Section::table(Table::new(&["Tier", "Does", "Danger"], f.iter().map(|m| TableRow::new(vec![numeral(m).into(), line(&m.text).into(), rated.chaos(m, top).into()])).collect())))
}
fn sekhemas(all: &Trials, rated: &Rated) -> Card {
    let of = |major: bool| all.afflictions.iter().filter(|a| a.major == major).map(|a| TableRow::new(vec![(&*a.name).into(), line(&a.text).into(), rated.affliction(&a.name).into()])).collect::<Vec<_>>();
    let (major, minor) = (of(true), of(false));
    let sub = format!("{} major, {} minor", major.len(), minor.len());
    let list = |rows, label: &str| Section::table(Table::new(&["Affliction", "Does", "Danger"], rows)).label(label);
    Card::new("poe2:trials:afflictions", "Trials", "Trial of the Sekhemas afflictions", sub, "fas fa-hourglass-half").section(list(major, "Major")).section(list(minor, "Minor"))
}
fn affliction(all: &Trials, name: &str, rated: &Rated) -> Card {
    let mine: Vec<&Affliction> = all.afflictions.iter().filter(|a| a.name == name).collect();
    Card::new(format!("poe2:trials:affliction:{name}"), "Trials", name, format!("{} affliction · {}", if mine.iter().any(|a| a.major) { "Major" } else { "Minor" }, rated.affliction(name)), "fas fa-hourglass-half")
        .section(Section::text(mine.iter().map(|a| line(&a.text)).collect()))
}
