//! What waystones, precursor tablets and Expedition can roll, by reward, by
//! text and by name, with the player's ratings (Map mods); the Planner; and
//! "juice breach": what gives more of something.
use super::*;
use crate::text::{letters_of, plain, rank};
use serde_json::Value;
use woke_net::js::num;
use woke_price::maps::plan;
use woke_price::maps::settings::{Rating, Ratings};
use woke_price::maps::shared;
use woke_search_rows::{Cell, Table, TableRow, Tip};

type Roll = [f64; 2];
/// `lines`: with "#" for each number. `rewards`: what it adds, in %. `tiers`: each tier's numbers, the weakest first.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct Waystone { lines: Vec<String>, kind: String, source: String, rewards: Ordered<f64>, tiers: Vec<Vec<Roll>> }
/// `tablets`: those it's on; none for all of them.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Tablet { lines: Vec<String>, kind: String, name: String, rolls: Vec<Roll>, tablets: Option<Vec<String>> }
#[derive(Default, Deserialize)]
struct Mods { waystone: Vec<Waystone>, tablet: Vec<Tablet> }
impl Waystone {
    fn gives(&self, reward: &str) -> f64 { self.rewards.get(reward).copied().unwrap_or(0.) }
    fn gives_text(&self) -> String { self.rewards.iter().map(|(k, v)| format!("{}% more {}", num(*v), word(k))).collect::<Vec<_>>().join(", ") }
}
impl Tablet { fn is_on(&self, tablet: &str) -> bool { self.tablets.iter().flatten().any(|t| t == tablet) } }
fn word(reward: &str) -> &str { match reward { "rarity" => "Item Rarity", "pack" => "Pack Size", "waystones" => "Waystones found", "magicRare" => "Monster Rarity", "effect" => "Monster Effectiveness", r => r } }
fn side(kind: &str) -> &'static str { if kind == "P" { "Prefix" } else { "Suffix" } }
/// "5–9 / 11–15".
fn rolls(r: &[Roll]) -> String { r.iter().map(|[a, b]| if a == b { num(*a) } else { format!("{}–{}", num(*a), num(*b)) }).collect::<Vec<_>>().join(" / ") }

const MAP_MODS: &str = "woke-map-mods";
const WAYSTONES: &str = "https://poe2db.tw/us/Waystones#WaystonesMods";
const MOST: usize = 24;
/// What the player set in Map mods; nothing is rated until it was opened in PoE 2.
struct Mine { poe2: Option<woke_price::maps::settings::Poe2>, planner: Value }
impl Mine {
    fn of(cx: &Cx) -> Mine {
        let w = (cx.tool)(MAP_MODS).unwrap_or_default();
        Mine { poe2: if w["poe2"].is_object() { shared::read(&w).map(|m| m.poe2) } else { None }, planner: w["poe2"]["planner"].clone() }
    }
    fn waystone(&self, key: &str) -> Option<Rating> { self.poe2.as_ref()?.waystone.ratings.get(key) }
    fn tablet(&self, key: &str) -> Option<Rating> { self.poe2.as_ref()?.tablet.ratings.get(key) }
    fn remnants(&self) -> Ratings { self.poe2.as_ref().map(|p| p.expedition.ratings.clone()).unwrap_or_default() }
}
fn card(cx: &Cx, id: String, name: impl Into<String>, sub: impl Into<String>, icon: &str, source: &str) -> Card {
    Card::new(id, "Atlas", name, sub, icon).actions((cx.on)(MAP_MODS).then(|| Action::tool("Open Map mods", MAP_MODS))).action(Action::url("Source: poe2db", source))
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    if letters_of(&q) < 4 { return vec![] }
    let mut out = mods(&w.kept(|w| w.json("poe2/waystone-mods.json")), &q, &ask.cx);
    out.extend(expedition(&w.kept(|w| w.json("poe2/expedition-mods.json")), &q, &ask.cx));
    out
}
fn mods(all: &Mods, q: &str, cx: &Cx) -> Vec<Card> {
    let (of_waystones, of_mods, of_tablets) = (re!(r"\bwaystones?\b|\bmaps?\b"), re!(r"\bmods?\b|\bmodifiers?\b"), re!(r"\b(?:precursor )?tablets?\b"));
    let one = crate::text::one_line;
    if all.waystone.is_empty() { return vec![] }
    let mine = Mine::of(cx);
    if of_tablets.is_match(q) && (of_mods.is_match(q) || re!(r"^(?:\w+ )?(?:precursor )?tablets?$").is_match(q)) {
        let kind = all.tablet.iter().filter_map(|m| m.tablets.as_ref()).flatten().find(|t| q.contains(&t.to_lowercase()));
        let rest = of_mods.replace(&of_tablets.replace(q, " "), " ").into_owned();
        let rest = one(&kind.map_or(rest.clone(), |k| rest.replacen(&k.to_lowercase(), " ", 1)));
        let says = |m: &Tablet| letters_of(&rest) < 3 || m.name.to_lowercase().contains(&rest) || m.lines.iter().any(|l| l.to_lowercase().contains(&rest));
        let mut list: Vec<&Tablet> = all.tablet.iter().filter(|m| kind.is_none_or(|k| m.tablets.is_none() || m.is_on(k)) && says(m)).collect();
        list.sort_by_key(|m| m.tablets.is_none());
        let name = kind.map_or("Precursor tablet mods".into(), |k| format!("{k} Tablet mods"));
        let id = format!("poe2-tablet:{}:{rest}", kind.map_or("all", |k| k));
        return if list.is_empty() { vec![] } else { vec![tablets(cx, &mine, id, name, &list, kind.map(|k| &**k))] };
    }
    let (waystone, asked) = (of_waystones.is_match(q), of_mods.is_match(q));
    let reward = || {
        let q = of_waystones.replace(q, " ");
        [(re!("monsters? rarity|magic|rares?"), "magicRare"), (re!("rarity"), "rarity"), (re!("pack"), "pack"), (re!("waystones?|maps?"), "waystones"), (re!("effectiveness|harder"), "effect")].into_iter().find(|r| r.0.is_match(&q)).map(|r| r.1)
    };
    if waystone && re!(r"\bplan(?:ner)?\b").is_match(q) { return planned(all, reward().filter(|r| *r != "effect"), &mine, cx).into_iter().collect() }
    if waystone && asked && re!(r"\bmore\b|\bbest\b|\bfor\b").is_match(q) && let Some(r) = reward() { return by_reward(all, r, &mine, cx).into_iter().collect() }
    if waystone && re!(r"\bdanger(?:ous)?\b|\bpresets?\b|\bweaknesses\b|\bdeadly\b|\bbad\b|\bavoid\b").is_match(q) { return vec![dangers(&mine, cx)] }
    let of = |source: &str| all.waystone.iter().filter(|m| m.source == source).collect::<Vec<_>>();
    if waystone && asked && re!(r"\bdesecrated\b|\babyss").is_match(q) { return vec![waystones(cx, &mine, "poe2-waystone:desecrated".into(), "Desecrated waystone mods".into(), &of("desecrated"))] }
    let name = of_mods.replace(q, "");
    let mut out: Vec<Card> = all.tablet.iter().filter(|m| !m.name.is_empty() && (m.name.to_lowercase() == q || (asked && rank(&m.name, name.trim()) == Some(0)))).take(3)
        .map(|m| tablets(cx, &mine, format!("poe2-tablet-name:{}:{}", m.name, m.lines[0]), format!("Tablet mod: {}", m.name), &[m], None)).collect();
    // By what it says only with "waystone" or "mod", or plain searches would fill with them.
    if !waystone && !asked { return out }
    let rest = one(&of_mods.replace(&of_waystones.replace(q, " "), " "));
    if letters_of(&rest) < 3 {
        if waystone && asked { out.push(waystones(cx, &mine, "poe2-waystone:all".into(), "Waystone mods".into(), &of("waystone"))) }
        return out;
    }
    let hits: Vec<&Waystone> = all.waystone.iter().filter(|m| m.lines.iter().any(|l| l.to_lowercase().contains(&rest))).collect();
    if !hits.is_empty() { out.push(waystones(cx, &mine, format!("poe2-waystone:text:{rest}"), format!("Waystone mods with \"{rest}\""), &hits)) }
    out
}
fn rated(r: Option<Rating>, tab: &str) -> String { r.map_or_else(|| format!("Not rated yet: rate it in Map mods, {tab} tab"), |r| format!("Your rating: {}", r.title())) }
fn waystones(cx: &Cx, mine: &Mine, id: String, name: String, list: &[&Waystone]) -> Card {
    let sub = if let [m] = list { Some(m.gives_text()).filter(|t| !t.is_empty()).unwrap_or(m.lines[0].clone()) } else { format!("{} mods", list.len()) };
    card(cx, id, name, sub, "fas fa-map", WAYSTONES).sections(list.iter().take(MOST).map(|m| {
        let mut text = m.lines.clone();
        if !m.tiers.is_empty() { text.push(format!("Rolls {}", m.tiers.iter().map(|t| rolls(t)).collect::<Vec<_>>().join(", "))) }
        if !m.rewards.0.is_empty() { text.push(format!("Adds {}", m.gives_text())) }
        text.push(rated(mine.waystone(&m.lines[0]), "Waystones"));
        Section::text(text).label(format!("{}{}", if m.source == "desecrated" { "Desecrated " } else { "" }, side(&m.kind)))
    }))
}
fn tablets(cx: &Cx, mine: &Mine, id: String, name: String, list: &[&Tablet], kind: Option<&str>) -> Card {
    let sub = if let [m] = list { m.lines[0].clone() } else { format!("{} mods", list.len()) };
    let c = card(cx, id, name, sub, "fas fa-map", &format!("https://poe2db.tw/us/{}_Tablet", kind.unwrap_or("Breach"))).sections(list.iter().take(MOST).map(|m| {
        let mut text = m.lines.clone();
        if !m.rolls.is_empty() { text.push(format!("Rolls {}", rolls(&m.rolls))) }
        text.push(m.tablets.as_ref().map_or("Every tablet type".into(), |t| format!("{} Tablet only", t.join(", "))));
        text.push(rated(mine.tablet(&m.lines[0]), "Tablets"));
        Section::text(text).label(if m.name.is_empty() { side(&m.kind).into() } else { format!("{} · {}", m.name, side(&m.kind)) })
    }));
    match kind { Some(k) => c.tip(Tip::of(format!("{k} Tablet"))), None => c }
}
fn by_reward(all: &Mods, reward: &str, mine: &Mine, cx: &Cx) -> Option<Card> {
    let mut list: Vec<&Waystone> = all.waystone.iter().filter(|m| m.gives(reward) > 0.).collect();
    list.sort_by(|a, b| b.gives(reward).total_cmp(&a.gives(reward)).then_with(|| locale_cmp(&a.lines[0], &b.lines[0])));
    let (best, of) = (list.first()?.gives(reward), format!("More {}", word(reward)));
    let rows = list.iter().take(MOST).map(|m| TableRow::new(vec![Cell::sub(m.lines.join(", "), Some(m.gives_text())), format!("+{}%", num(m.gives(reward))).into(), mine.waystone(&m.lines[0]).unwrap_or(Rating::Ok).word().into()])).collect();
    Some(card(cx, format!("poe2-waystone-reward:{reward}"), format!("Waystone mods with more {}", word(reward)), format!("{} mods, best +{}%", list.len(), num(best)), "fas fa-map", WAYSTONES)
        .section(Section::table(Table::new(&["Mod", &of, "Yours"], rows))).section(Section::line("In PoE 2 every waystone mod adds its reward on top of its danger: Bad mods you skip cost you these.")))
}

/// What a build can't or shouldn't run: a name, whom it hurts, and the mods.
const DANGERS: [(&str, &str, &[&str]); 15] = [
    ("Less recovery", "Life and Energy Shield recovery is cut: leech, regen and recoup builds", &["Players have #% less Recovery Rate of Life and Energy Shield"]),
    ("Max res down", "Lower maximum resistances: every build takes more elemental damage", &["#% maximum Player Resistances"]),
    ("No damage windows", "You deal no damage for part of every few seconds: slow or channelled builds", &["Players and their Minions deal no damage for # out of every # seconds"]),
    ("Skill spam", "Each skill used recently slows you: builds that cast or attack a lot", &["Players have #% less Movement and Skill Speed for each time they've used a Skill Recently"]),
    ("Cursed", "Enfeeble, Temporal Chains or Elemental Weakness on you", &["Players are periodically Cursed with Enfeeble", "Players are periodically Cursed with Temporal Chains", "Players are periodically Cursed with Elemental Weakness"]),
    ("Less cooldown", "Slower cooldowns: builds on cooldown skills", &["Players have #% less Cooldown Recovery Rate"]),
    ("Fewer flask charges", "Flask-reliant builds", &["Players gain #% reduced Flask Charges"]),
    ("Crit builds", "Monsters take less extra damage from critical hits", &["Monsters take #% reduced Extra Damage from Critical Hits"]),
    ("Curse builds", "Your curses are weaker on monsters", &["#% less effect of Curses on Monsters"]),
    ("Elemental penetration", "Monster hits ignore part of your elemental resistances", &["Monster Damage Penetrates #% Elemental Resistances"]),
    ("Extra chaos", "Monsters add chaos damage: low chaos resistance or Chaos Inoculation", &["Monsters deal #% of Damage as Extra Chaos"]),
    ("Armour break", "Monsters break your armour: armour builds", &["Monsters Break Armour equal to #% of Physical Damage dealt"]),
    ("Monster accuracy", "Monsters hit more often: evasion builds", &["Monsters have #% increased Accuracy Rating"]),
    ("Bad ground", "Ignited, chilled, shocked or mana siphoning ground", &["Area has patches of Ignited Ground", "Area has patches of Chilled Ground", "Area has patches of Shocked Ground", "Area has patches of Mana Siphoning Ground"]),
    ("Marked for Death", "Killing a rare or unique marks you for death", &["Players are Marked for Death for # seconds"]),
];
fn dangers(mine: &Mine, cx: &Cx) -> Card {
    // A group's rating is the one all of its mods have.
    let of = |mods: &[&str]| { let r = mine.waystone(mods[0]); r.filter(|r| *r != Rating::Ok && mods.iter().all(|m| mine.waystone(m) == Some(*r))) };
    let used = DANGERS.iter().filter(|d| of(d.2).is_some()).count();
    let rows = DANGERS.iter().map(|(name, whom, mods)| { let row = Row::new(*name).note(*whom); match of(mods) { Some(r) => row.value(r.word()), None => row.value("Not rated").dim() } }).collect();
    let sub = format!("{} build weaknesses{}", DANGERS.len(), if used > 0 { format!(" · {used} rated") } else { String::new() });
    card(cx, "poe2-waystone:presets".into(), "Dangerous waystone mods", sub, "fas fa-skull-crossbones", WAYSTONES).section(Section::rows(rows))
        .sections(DANGERS.iter().map(|d| Section::text(d.2.iter().map(|m| m.to_string()).collect()).label(d.0)))
        .section(Section::line("Rate a whole group at once from the Presets row in Map mods, Waystones tab: Care, then Bad."))
}

/// The Planner's mods for a reward, ticked as the player has them, and its search.
fn planned(all: &Mods, reward: Option<&str>, mine: &Mine, cx: &Cx) -> Option<Card> {
    const REWARDS: [&str; 4] = ["rarity", "pack", "waystones", "magicRare"];
    let reward = reward.or(mine.planner["goal"].as_str()).filter(|r| REWARDS.contains(r)).unwrap_or("rarity");
    let counts = plan::Counts::read(&mine.planner, 2);
    let of = |m: &Waystone| plan::Mod { key: m.lines[0].clone(), lines: m.lines.clone(), prefix: m.kind == "P", value: m.gives(reward) };
    let bad = |key: &str| mine.waystone(key) == Some(Rating::Deadly);
    let list = plan::listed(all.waystone.iter().map(of));
    if list.is_empty() { return None }
    let avoid: Vec<plan::Mod> = all.waystone.iter().map(of).filter(|m| bad(&m.key) && !list.iter().any(|l| l.key == m.key)).collect();
    let line = match reward { "rarity" => r"em rarity: \+", "pack" => r"ck size: \+", "waystones" => r"op chance: \+", _ => r"(ster rarity|re monsters): \+" };
    let total = mine.planner["total"].as_f64().filter(|t| *t > 0.).map(|t| (line, t as u32, reward == "waystones"));
    let plan = plan::Waystones::new(all.waystone.iter().map(|m| &m.lines[..]).collect(), &counts, total);
    let ticks = plan.ticks(&list, &avoid, bad);
    let mut sub = format!("At least {} of {} ticked mods", counts.need, ticks.ticked.len());
    if let Some(p) = counts.problem(&ticks.ticked) { sub += &format!(" · {p}") }
    let of = format!("More {}", word(reward));
    let rows = list.iter().take(MOST).map(|m| TableRow::new(vec![Cell::sub(m.lines.join(", "), Some(if m.prefix { "Prefix" } else { "Suffix" }.into())), format!("+{}%", num(m.value)).into(), if ticks.ticked.iter().any(|t| t.key == m.key) { "yes" } else { "no" }.into()])).collect();
    let (says, copy) = match plan.stash(&ticks) {
        plan::Stash::Found(t) => (format!("Stash search: {t}"), Some(t)),
        plan::Stash::None(why) => (why, None),
        plan::Stash::Many => ("Too many combinations for a stash search.".into(), None),
        plan::Stash::Long(_) => ("Too long for the stash box: use the trade search in Map mods, Planner tab.".into(), None),
    };
    let mut c = card(cx, format!("poe2-waystone-plan:{reward}"), format!("Waystone planner: {}", word(reward)), sub, "fas fa-map", WAYSTONES).section(Section::table(Table::new(&["Mod", &of, "Ticked"], rows))).section(Section::line(says));
    if let Some(t) = copy { c.actions.insert(0, Action::copy("Copy stash search", t)) }
    Some(c)
}

// ---- Expedition ----

#[derive(Default, Deserialize)]
struct Remnant { lines: Vec<String>, kind: String }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Island { lines: Vec<String>, /** Never rolled: the biome or a Saga picks it. */ boss: Option<String>, level: Option<f64> }
#[derive(Default, Deserialize)]
struct Expedition { remnant: Vec<Remnant>, island: Vec<Island> }

fn expedition(all: &Expedition, q: &str, cx: &Cx) -> Option<Card> {
    const LOGBOOKS: &str = "https://poe2db.tw/us/Expedition_Logbook";
    if all.remnant.is_empty() { return None }
    let (of_mods, logbook) = (re!(r"\bmods?\b|\bmodifiers?\b"), re!(r"\blog ?books?\b").is_match(q));
    if re!(r"\bremnants?\b").is_match(q) {
        let rest = crate::text::one_line(&re!(r"\bexpedition\b").replace(&of_mods.replace(&re!(r"\bremnants?\b").replace(q, " "), " "), " "));
        if letters_of(&rest) < 3 { return Some(remnants(cx, "poe2-remnant:all".into(), "Remnant mods".into(), all.remnant.iter().collect())) }
        let hits: Vec<&Remnant> = all.remnant.iter().filter(|m| m.lines.iter().any(|l| l.to_lowercase().contains(&rest))).collect();
        return (!hits.is_empty()).then(|| remnants(cx, format!("poe2-remnant:text:{rest}"), format!("Remnant mods with \"{rest}\""), hits));
    }
    if (logbook || re!(r"\bislands?\b").is_match(q)) && of_mods.is_match(q) {
        let list: Vec<String> = all.island.iter().filter(|m| m.boss.is_none()).map(|m| m.lines.join(", ")).collect();
        return Some(card(cx, "poe2-expedition:islands".into(), "Logbook island mods", format!("{} mods a revealed island can have", list.len()), "fas fa-book", LOGBOOKS).section(Section::text(list)));
    }
    if !re!(r"\bsagas?\b").is_match(q) && !(logbook && re!(r"\bboss(?:es)?\b|\bhow\b|\bsaga").is_match(q)) { return None }
    let sagas = ["Medved", "Vorana", "Uhtred", "Olroth"].map(|b| (b, format!("Your next Logbook's biome has {b} in it"))).into_iter().chain([("Aldur", "Adds special mods to the Grand Expeditions your next Logbook reveals".into())]);
    let bosses: Vec<Row> = all.island.iter().filter(|m| m.boss.is_some()).map(|m| Row::new(m.lines[0].strip_prefix("Area contains ").unwrap_or(&m.lines[0])).value(format!("Area level {}+", m.level.map_or("?".into(), num)))).collect();
    let c = card(cx, "poe2-expedition:sagas".into(), "Logbooks and Sagas", "A Saga picks your next Logbook's boss", "fas fa-book", LOGBOOKS)
        .section(Section::line("Expedition Logbook (0.5): reveals an Ocean Biome on the Atlas with at least one Grand Expedition. Used at a Logbook Expedition node; it has no mods of its own."))
        .section(Section::rows(sagas.map(|(b, does)| { let name = format!("{b}'s Saga"); Row::new(&name).value(does).item(name) }).collect()).label("Sagas: active in your inventory, they change the next reveal"));
    Some(if bosses.is_empty() { c } else { c.section(Section::rows(bosses).label("Bosses, by the area level they need")) })
}
fn remnants(cx: &Cx, id: String, name: String, mut list: Vec<&Remnant>) -> Card {
    let mine = Mine::of(cx).remnants();
    // Two may share their first line, so it's rated by all of them.
    let of = |m: &Remnant| mine.get(&m.lines.join("\n")).unwrap_or_default();
    let n = list.iter().filter(|m| of(m) != Rating::Ok).count();
    let sub = if let [m] = &list[..] { of(m).title().into() } else { format!("{} mods{}", list.len(), if n > 0 { format!(", {n} rated") } else { String::new() }) };
    list.sort_by_key(|m| of(m));
    let rows = list.iter().take(40).map(|m| TableRow::new(vec![m.lines.join(", ").into(), if m.kind == "S" { "Upside" } else { "Downside" }.into(), of(m).word().into()])).collect();
    card(cx, id, name, sub, "fas fa-gem", "https://poe2db.tw/us/Expedition#RemnantMod").section(Section::table(Table::new(&["Mod", "Side", "Yours"], rows)))
        .section(Section::line("Rate remnant mods in Map mods, Expedition tab: the price check of a Logbook or Saga lists your Bad and Care ones."))
}

// ---- juice ----

/// What can be wanted more of. `reward`: the waystones' that adds the same. `lines`: a tablet's that gives it. `tablet`: a mechanic's own.
struct Want { id: &'static str, label: &'static str, words: &'static [&'static str], reward: &'static str, lines: &'static str, tablet: &'static str }
const fn want(id: &'static str, label: &'static str, words: &'static [&'static str], reward: &'static str, lines: &'static str, tablet: &'static str) -> Want { Want { id, label, words, reward, lines, tablet } }
const WANTS: [Want; 14] = [
    want("rarity", "Item rarity", &["rarity", "item rarity", "iir"], "rarity", "Rarity of Items", ""),
    want("pack", "Pack size", &["pack", "pack size", "packs", "density"], "pack", r"(?i)Pack Size|extra packs?\b", ""),
    want("waystones", "Waystones", &["waystones", "waystone", "sustain", "maps", "quantity", "quant"], "waystones", "Quantity of Waystones", ""),
    want("monsters", "Magic and rare monsters", &["magic", "rares", "rare monsters", "monsters", "monster rarity"], "magicRare", "increased (?:number of )?(?:Magic|Rare) Monsters|Monster Rarity|additional Rare Monsters", ""),
    want("encounters", "Encounters", &["encounters", "shrines", "strongboxes", "essences", "exiles", "chests", "spirits"], "", "Shrine|Strongbox|Essence|Rogue Exile|Rare Chest|Azmeri Spirit|Summoning Circle", ""),
    want("gold", "Gold", &["gold"], "", "Gold found", ""),
    want("xp", "Experience", &["xp", "exp", "experience"], "", "Experience", ""),
    want("abyss", "Abyss", &["abyss"], "", "", "Abyss"),
    want("breach", "Breach", &["breach"], "", "", "Breach"),
    want("delirium", "Delirium", &["delirium"], "", "", "Delirium"),
    want("expedition", "Expedition", &["expedition"], "", "", "Expedition"),
    want("ritual", "Ritual", &["ritual"], "", "", "Ritual"),
    want("temple", "Temple", &["temple"], "", "", "Temple"),
    want("overseer", "Map bosses", &["boss", "bosses", "overseer"], "", "", "Overseer"),
];
/// Each want's tablet mods, any tablet's first, then the biggest roll.
struct Juice(Vec<Vec<usize>>);
impl Juice {
    fn read(w: &World) -> Juice {
        let all = w.kept(|w| w.json::<Mods>("poe2/waystone-mods.json"));
        let top = |m: &Tablet| m.rolls.first().map_or(0., |r| r[1]);
        Juice(WANTS.iter().map(|g| {
            let lines = (!g.lines.is_empty()).then(|| regex::Regex::new(g.lines).expect("a fixed pattern"));
            let mut list: Vec<usize> = (0..all.tablet.len()).filter(|i| { let m = &all.tablet[*i]; (!g.tablet.is_empty() && m.is_on(g.tablet)) || lines.as_ref().is_some_and(|r| m.lines.iter().any(|l| r.is_match(l))) }).collect();
            list.sort_by(|a, b| { let (a, b) = (&all.tablet[*a], &all.tablet[*b]); a.tablets.is_some().cmp(&b.tablets.is_some()).then(top(b).total_cmp(&top(a))) });
            list
        }).collect())
    }
}
/// "Map has 30-40% increased Magic Monsters".
fn filled(lines: &[String], rolls: &[Roll]) -> String {
    let mut rolls = rolls.iter();
    let text = lines.join(" / ");
    text.split('#').enumerate().map(|(i, part)| if i == 0 { part.to_string() } else { format!("{}{part}", rolls.next().map_or("#".into(), |[a, b]| if a == b { num(*a) } else { format!("{}-{}", num(*a), num(*b)) })) }).collect()
}
impl Tablet {
    /// Temple's have no name in the data.
    fn named(&self) -> String { if self.name.is_empty() || self.name.starts_with("TowerIncursion") { format!("{} mod", self.tablets.as_ref().and_then(|t| t.first()).map_or("Tablet", |t| t)) } else { self.name.clone() } }
    fn cell(&self) -> Cell { Cell::sub(self.named(), Some(filled(&self.lines, &self.rolls))) }
    fn on(&self) -> String { self.tablets.as_ref().filter(|t| !t.is_empty()).map_or("Any tablet".into(), |t| t.join(", ")) }
}
pub fn juice(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    if letters_of(&q) < 4 { return vec![] }
    let asked = re!(r"^(?:juice|juicing|tablets?)(?: for)? (.+)$").captures(&q).or_else(|| re!(r"^(.+) juice$").captures(&q)).and_then(|m| m.get(1)).map(|m| re!(" tablets?$").replace(m.as_str().trim(), "").into_owned());
    let all_of_it = matches!(&*q, "juice" | "juicing" | "tablets for" | "tablet for") || "juice advisor".starts_with(&*q);
    let find = |want: &str| WANTS.iter().position(|g| g.words.contains(&want)).or_else(|| WANTS.iter().position(|g| letters_of(want) >= 3 && g.words.iter().any(|w| w.starts_with(want))));
    let goal = asked.and_then(|a| find(&a));
    if !all_of_it && goal.is_none() { return vec![] }
    let (all, lists) = (w.kept(|w| w.json::<Mods>("poe2/waystone-mods.json")), w.kept(Juice::read));
    if all.tablet.is_empty() { return vec![] }
    let card = |id: String, name: String, sub: String| Card::new(id, "Juice", name, sub, "fas fa-flask").actions((ask.cx.on)(MAP_MODS).then(|| Action::tool("Open Map mods", MAP_MODS)));
    let Some((i, g)) = goal.filter(|_| !all_of_it).map(|i| (i, &WANTS[i])) else {
        let rows = WANTS.iter().zip(&lists.0).map(|(g, list)| TableRow::new(match list.first().map(|i| &all.tablet[*i]) { Some(m) => vec![g.label.into(), m.cell(), m.on().into()], None => vec![g.label.into(), "—".into(), "—".into()] })).collect();
        return vec![card("poe2:juice".into(), "Juice advisor".into(), "Tablet and waystone mods by what you want more of".into())
            .section(Section::line("Type juice and a goal (\"juice rarity\", \"juice breach\") for every tablet mod and waystone mod that gives it.")).section(Section::table(Table::new(&["Goal", "Best tablet mod", "Tablet"], rows)))];
    };
    let (tablets, label) = (&lists.0[i], g.label.to_lowercase());
    let mut add: Vec<&Waystone> = all.waystone.iter().filter(|m| !g.reward.is_empty() && m.gives(g.reward) > 0.).collect();
    add.sort_by(|a, b| b.gives(g.reward).total_cmp(&a.gives(g.reward)));
    let mut c = card(format!("poe2:juice:{}", g.id), format!("Juice for {label}"), format!("{}{}", crate::text::count(tablets.len(), "tablet mod"), if add.is_empty() { String::new() } else { format!(" · {} waystone mods", add.len()) }));
    c = c.section(if tablets.is_empty() { Section::line("No precursor tablet mod gives this.") } else {
        Section::table(Table::new(&["Mod", "Kind", "Tablet"], tablets.iter().take(20).map(|i| { let m = &all.tablet[*i]; TableRow::new(vec![m.cell(), side(&m.kind).into(), m.on().into()]) }).collect())).label("Tablet mods")
    });
    if !add.is_empty() {
        let rows = add.iter().take(8).map(|m| TableRow::new(vec![filled(&m.lines, m.tiers.last().map_or(&[], |t| t)).into(), format!("{}%", num(m.gives(g.reward))).into()])).collect();
        c = c.section(Section::table(Table::new(&["Mod", "Adds"], rows)).label("Waystone mods that add it")).section(Section::line(format!("{} waystone mods add {label}; it stacks with the tablets. Rate them in Map mods to see them on Alt+M.", add.len())));
    }
    vec![c.section(Section::line("A tablet works on the maps around its tower and is used up after a number of maps: its uses show on the tablet itself."))]
}
