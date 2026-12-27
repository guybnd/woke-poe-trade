//! What the trials throw at you, and how bad: the Trial of Chaos' modifiers
//! and the Sekhemas' afflictions, rated by what they do or as the player says
//! (TypeScript's trials-guide.ts and the Trials tab).
use super::Tip;
use serde::Deserialize;
use serde_json::{Map, Value, json};

#[derive(Debug, Clone, Deserialize)]
pub struct Modifier { pub name: String, pub family: String, pub tier: u32, pub text: String }
#[derive(Debug, Clone, Deserialize)]
pub struct Affliction { pub name: String, pub major: bool, pub text: String }
#[derive(Deserialize)]
struct File { chaos: Vec<Modifier>, afflictions: Vec<Affliction> }

/// `Trade`: a wager, more rewards for more danger; nothing to rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Danger { Mild, Care, Deadly, Trade }
impl Danger {
    /// What a player can say.
    pub const OWN: [Danger; 3] = [Danger::Mild, Danger::Care, Danger::Deadly];
    pub fn word(self) -> &'static str { ["Mild", "Care", "Deadly", "Trade-off"][self as usize] }
    pub fn next(self) -> Danger { match self { Danger::Mild => Danger::Care, Danger::Care => Danger::Deadly, _ => Danger::Mild } }
}
/// These can end a run at their top tier, whatever the build.
const ENDERS: [&str; 7] = ["Escalating Damage Taken", "Occasional Impotence", "Blood Mist", "Stalking Shade", "Reduced Resistances", "Reduced Recovery", "Damaged Defences"];
/// These only make monsters slower to kill.
const NUISANCE: [&str; 7] = ["Resistant Monsters", "Shielding Monsters", "Unstoppable Monsters", "Prismatic Monsters", "Random Projectiles", "Volatile Fiends", "Drought"];
/// They hit hard or take Honour away; the mild ones cost only rewards or sight.
const BAD: [&str; 11] = ["Corrosive Concoction", "Chiselled Stone", "Ghastly Scythe", "Branded Balbalakh", "Death Toll", "Deadly Snare", "Honed Claws", "Hungry Fangs", "Haemorrhage", "Dishonoured Tattoo", "Weakened Flesh"];
const MILD: [&str; 9] = ["Tradition's Demand", "Season of Famine", "Trade Tariff", "Tattered Blindfold", "Veiled Sight", "Costly Aid", "Gate Toll", "Golden Smoke", "Purple Smoke"];

fn one_line(t: &str) -> String { t.replace('\n', " · ") }
/// A family of modifiers, its tiers upwards.
#[derive(Debug, Clone)]
pub struct Family { pub name: String, pub tiers: Vec<Modifier> }
impl Family {
    pub fn wager(&self) -> bool { self.name.starts_with("Wager") }
    pub fn key(&self) -> String { format!("chaos:{}", self.name) }
    pub fn top(&self) -> &Modifier { &self.tiers[self.tiers.len() - 1] }
    /// By where the tier is in its family, then by what the family does.
    pub fn danger(&self, tier: u32) -> Danger {
        if self.wager() { return Danger::Trade }
        let (last, upper) = (tier >= self.top().tier, tier * 2 > self.top().tier);
        let is = |all: &[&str]| all.contains(&self.name.as_str());
        if is(&ENDERS) { if last || upper { Danger::Deadly } else { Danger::Care } }
        else if is(&NUISANCE) { if last { Danger::Care } else { Danger::Mild } }
        else if last { Danger::Deadly } else if upper { Danger::Care } else { Danger::Mild }
    }
    pub fn line(&self) -> String { one_line(&self.top().text) }
    pub fn tip(&self) -> Tip {
        let n = self.tiers.len();
        Tip {
            head: "Trial of Chaos modifier".into(), text: self.tiers.iter().map(|t| format!("{}: {}", t.name, one_line(&t.text))).collect(),
            notes: vec![if self.wager() { "A wager: more rewards for more danger".into() } else { format!("{n} tier{}, rated at the top one", if n == 1 { "" } else { "s" }) }],
        }
    }
}
/// Afflictions of one name: Ghastly Scythe is for 1, 2 or 3 rooms.
#[derive(Debug, Clone)]
pub struct Named { pub name: String, pub major: bool, pub texts: Vec<String> }
impl Named {
    pub fn key(&self) -> String { format!("sekhemas:{}", self.name) }
    pub fn danger(&self) -> Danger { danger_of(&self.name) }
    pub fn line(&self) -> String { self.texts.join(" / ") }
    pub fn tip(&self) -> Tip { Tip { head: format!("{} affliction", if self.major { "Major" } else { "Minor" }), text: self.texts.clone(), notes: vec![] } }
}
pub fn danger_of(affliction: &str) -> Danger { if BAD.contains(&affliction) { Danger::Deadly } else if MILD.contains(&affliction) { Danger::Mild } else { Danger::Care } }

pub struct Trials { pub chaos: Vec<Family>, /** Each once. */ pub afflictions: Vec<Affliction>, pub named: Vec<Named> }
impl Trials {
    /// `poe2/trials.json`.
    pub fn read(json: &[u8]) -> Result<Trials, serde_json::Error> {
        let f: File = serde_json::from_slice(json)?;
        let mut chaos: Vec<Family> = vec![];
        for m in f.chaos { match chaos.iter_mut().find(|c| c.name == m.family) { Some(c) => c.tiers.push(m), None => chaos.push(Family { name: m.family.clone(), tiers: vec![m] }) } }
        for c in &mut chaos { c.tiers.sort_by_key(|t| t.tier) }
        let mut afflictions: Vec<Affliction> = vec![];
        for a in f.afflictions { if !afflictions.iter().any(|o| o.name == a.name && o.text == a.text) { afflictions.push(Affliction { text: a.text, ..a }) } }
        let mut named: Vec<Named> = vec![];
        for a in &afflictions {
            let text = one_line(&a.text);
            match named.iter_mut().find(|n| n.name == a.name) {
                Some(n) => { n.major |= a.major; if !n.texts.contains(&text) { n.texts.push(text) } }
                None => named.push(Named { name: a.name.clone(), major: a.major, texts: vec![text] }),
            }
        }
        Ok(Trials { chaos, afflictions, named })
    }
}
/// The player's own word for a family or an affliction; it holds on every tier.
pub fn own(ratings: &Value, key: &str) -> Option<Danger> { let r = ratings[key].as_str()?; Danger::OWN.into_iter().find(|d| d.word() == r) }
/// Kept even when it's what the app says too: that is the top tier's. The same one again takes it off.
pub fn rate(ratings: &mut Value, key: &str, to: Danger) {
    let was = own(ratings, key);
    if !ratings.is_object() { *ratings = Map::new().into() }
    if let Some(o) = ratings.as_object_mut() {
        o.shift_remove(key);
        if was != Some(to) { o.insert(key.into(), json!(to.word())); }
    }
}
