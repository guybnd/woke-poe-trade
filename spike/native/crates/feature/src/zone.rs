//! Where you are, from the game's log: which icons have something to say
//! follows from it. Ported from shared/zone.ts, campaign/log-parse.ts,
//! poe2/client-log.ts and poe2/area-rules.ts.
use crate::facts::Facts;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Campaign, Town, Hideout, Map, Lab, Boss, Other }
impl Kind {
    pub fn name(self) -> &'static str {
        match self { Kind::Campaign => "campaign", Kind::Town => "town", Kind::Hideout => "hideout", Kind::Map => "map", Kind::Lab => "lab", Kind::Boss => "boss", Kind::Other => "other" }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Zone {
    pub area: String,
    pub level: Option<u32>,
    /// The instance's own number: the same one again when you come back through a portal.
    pub seed: String,
    /// Empty between the area's line and the one that names it.
    pub name: String,
    pub kind: Option<Kind>,
    /// Entered while the app was watching, not read back from the log.
    pub live: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    Area { id: String, level: u32, seed: String },
    Zone(String),
    Level { who: String, class: String, level: u32 },
    Opening,
    Afk(bool),
    Death(String),
}

fn digits(s: &str) -> Option<(u32, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    Some((s[..end].parse().ok()?, &s[end..]))
}
/// `Generating level 83 area "MapWorldsStrand" with seed 12`, after "Generating level ".
fn area(rest: &str) -> Option<(Said, &str)> {
    let (level, rest) = digits(rest)?;
    let (id, rest) = rest.strip_prefix(" area \"")?.split_once('"').filter(|(id, _)| !id.is_empty())?;
    let (seed, rest) = rest.strip_prefix(" with seed ").map(|r| r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()))).filter(|s| !s.0.is_empty()).unwrap_or(("", rest));
    Some((Said::Area { id: id.into(), level, seed: seed.into() }, rest))
}
/// `Name (Class) is now level 12`.
fn level(t: &str) -> Option<Said> {
    let (who, rest) = t.split_once(" (")?;
    let (class, rest) = rest.split_once(") is now level ")?;
    let plain = !who.is_empty() && !who.contains(char::is_whitespace) && !class.is_empty() && !class.contains(')');
    Some(Said::Level { who: who.into(), class: class.into(), level: rest.trim_end().parse().ok()? }).filter(|_| plain)
}
fn entered(t: &str) -> Option<Said> {
    let name = t.strip_prefix("You have entered ")?;
    Some(Said::Zone(name.strip_suffix('.').unwrap_or(name).into())).filter(|_| !name.is_empty())
}
/// What the game itself says: after "] : ". Players' chat never has it there.
fn system(line: &str) -> Option<&str> { line.split_once("] : ").map(|s| s.1) }

fn poe1(line: &str) -> Option<Said> {
    if let Some((said, _)) = line.split_once("Generating level ").and_then(|s| area(s.1)) { return Some(said) }
    let t = system(line)?;
    entered(t).or_else(|| level(t))
}
/// Scenes that are screens, not places.
fn is_screen(name: &str) -> bool {
    let numbered = |p: &str| name.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    matches!(name, "(null)" | "(unknown)" | "Interlude" | "Atlas") || numbered("Act ") || numbered("Interlude ")
}
/// The part after "[INFO Client 1234] ".
fn body(line: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(at) = line[from..].find(" Client ") {
        let (before, after) = (&line[..from + at], &line[from + at + 8..]);
        let tag = before.rsplit_once('[').is_some_and(|(_, t)| !t.is_empty() && t.bytes().all(|b| b.is_ascii_uppercase()));
        if tag && let Some((_, rest)) = digits(after) && let Some(rest) = rest.strip_prefix("] ") { return Some(rest.trim_end()) }
        from += at + 8;
    }
    None
}
fn poe2(line: &str) -> Option<Said> {
    let t = body(line)?;
    if t.starts_with('[') {
        let name = t.strip_prefix("[SCENE] Set Source [")?.strip_suffix(']')?.trim();
        return (!is_screen(name)).then(|| Said::Zone(name.into()))
    }
    if let Some(rest) = t.strip_prefix("Generating level ") { return area(rest).filter(|a| a.1.is_empty()).map(|a| a.0) }
    let t = t.strip_prefix(": ")?;
    level(t).or_else(|| entered(t))
}

/// What a line of the log says, in the running game's way. English lines only.
pub fn read(line: &str, in_poe2: bool) -> Option<Said> {
    if let Some(s) = if in_poe2 { poe2(line) } else { poe1(line) } { return Some(s) }
    if line.contains("***** LOG FILE OPENING *****") { return Some(Said::Opening) }
    let t = system(line)?;
    if let Some(m) = t.strip_prefix("AFK mode is now ") { return if m.starts_with("ON") { Some(Said::Afk(true)) } else if m.starts_with("OFF") { Some(Said::Afk(false)) } else { None } }
    let who = t.trim_end().strip_suffix(" has been slain.")?;
    Some(Said::Death(who.into())).filter(|_| !who.is_empty() && !who.contains(char::is_whitespace))
}

fn has(s: &str, part: &str) -> bool { s.to_ascii_lowercase().contains(part) }
fn act_id(id: &str) -> Option<u32> {
    let (_, rest) = digits(id)?;
    let (act, rest) = digits(rest.strip_prefix('_')?)?;
    (rest.starts_with('_') && (1..=11).contains(&act)).then_some(act)
}
/// The act of a campaign area: "1_3_7" is act 3's. None for maps, hideouts and PoE 2.
pub fn act(id: &str) -> Option<u32> { act_id(id) }

// PoE 2's areas by its own table, or by the shape of an id it doesn't know.
fn claimable(id: &str) -> bool { has(id, "maphideout") && id.to_ascii_lowercase().starts_with("maphideout") && has(id, "_claimable") && id.to_ascii_lowercase().ends_with("_claimable") }
/// PoE 2: reached from inside a map, and back to the same one.
pub fn side(id: &str) -> bool {
    id.starts_with("Abyss_Depths") || id.starts_with("Abyss_Boss") || id == "Delirium_HungerBoss"
        || id.strip_prefix("ExpeditionSubArea_").is_some_and(|r| !r.starts_with("Kalguur_Act") && !(r.ends_with("Boss") && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')))
}
fn boss2(f: &Facts, id: &str) -> bool {
    if let Some(k) = f.kinds.get(id) { return matches!(k.as_str(), "boss" | "pinnacle") }
    let l = id.to_ascii_lowercase();
    l.contains("uberboss") || l.ends_with("_pinnacle") || l.starts_with("breachdomain") || l.contains("leagueboss") || l.ends_with("_towerboss") || l.ends_with("_hungerboss") || l.starts_with("abyss_boss") || l.ends_with("_vampire_arena")
}
fn map2(f: &Facts, id: &str) -> bool {
    if claimable(id) { return true }
    if let Some(k) = f.kinds.get(id) { return matches!(k.as_str(), "map" | "unique-map") }
    let l = id.to_ascii_lowercase();
    l.starts_with("map") && !(l.contains("hideout") || l.contains("uberboss") || l.starts_with("mapleagueportal") || l.starts_with("mapvoidreliquary")) && !side(id)
}
/// A town, or a hub that works like one: stash and no monsters.
pub fn town_like(f: &Facts, id: &str) -> bool {
    let l = id.to_ascii_lowercase();
    if f.poe2 {
        if claimable(id) { return false }
        if l == "abyss_hub" { return true }
        if let Some(k) = f.kinds.get(id) { return matches!(k.as_str(), "town" | "hideout" | "hub") }
        return l.contains("hideout") || l.ends_with("_town")
    }
    l.ends_with("_town") || ["hideout", "heisthub", "menagerie", "sanctumfoyer", "abyss_hub"].iter().any(|h| l.contains(h)) || l == "kalguuransettlersleague"
}

pub fn kind(f: &Facts, id: &str, name: &str) -> Kind {
    let l = id.to_ascii_lowercase();
    if f.arenas.names.contains_key(name) || f.arenas.areas.contains_key(&l) || (f.poe2 && !id.is_empty() && boss2(f, id)) { return Kind::Boss }
    if f.poe2 && !id.is_empty() && map2(f, id) { return Kind::Map }
    if l.contains("hideout") || has(name, "hideout") { return Kind::Hideout }
    if (l.contains("labyrinth") && !l.contains("_trials_")) || matches!(name, "Aspirants' Plaza" | "Aspirant's Trial") { return Kind::Lab }
    if !id.is_empty() && town_like(f, id) { return Kind::Town }
    if l.starts_with("map") { return Kind::Map }
    if act_id(id).is_some() { return Kind::Campaign }
    Kind::Other
}

impl Zone {
    /// True when it changed.
    pub fn hear(&mut self, f: &Facts, said: &Said, live: bool) -> bool {
        match said {
            Said::Area { id, level, seed } => {
                let k = kind(f, id, "");
                *self = Zone { area: id.clone(), level: Some(*level), seed: seed.clone(), name: String::new(), kind: Some(k), live };
                true
            }
            Said::Zone(name) if *name != self.name => {
                self.kind = Some(kind(f, &self.area, name));
                self.name = name.clone();
                true
            }
            _ => false,
        }
    }
    pub fn act(&self) -> Option<u32> { act_id(&self.area) }
    pub fn at_home(&self) -> bool { matches!(self.kind, Some(Kind::Town | Kind::Hideout)) }
}

// ---- an icon put away for "this map", "this visit" and so on ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule { /** Kept through trips home, ended by another instance. */ Run, Lab, Zone }
#[derive(Clone, PartialEq, Debug)]
pub struct Here { rule: Rule, area: String, seed: String, pub phrase: &'static str }

impl Here {
    pub fn of(z: &Zone) -> Here {
        let (phrase, rule) = match z.kind {
            Some(Kind::Map) => ("this map", Rule::Run),
            Some(Kind::Boss) => ("this fight", Rule::Run),
            Some(Kind::Lab) => ("this lab", Rule::Lab),
            Some(Kind::Town | Kind::Hideout) => ("this visit", Rule::Zone),
            _ => ("this zone", Rule::Zone),
        };
        Here { rule, area: z.area.clone(), seed: z.seed.clone(), phrase }
    }
    pub fn ended(&self, z: &Zone) -> bool {
        let same = z.area == self.area && z.seed == self.seed;
        match self.rule { Rule::Lab => z.kind != Some(Kind::Lab), Rule::Run => !same && !z.at_home(), Rule::Zone => !same }
    }
}
