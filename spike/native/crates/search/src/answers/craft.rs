//! PoE 1's crafts at today's prices: the bench's and Harvest's ("fire res ring",
//! "6 link", "cold to fire"), and the Blood Altar's ("farr", "aspect").
use super::*;
use crate::text::{count, fold_accents, letters_of, small};
use crate::world::Ordered;
use serde::Deserialize;
use woke_net::js::locale;
use woke_search_rows::{Cell, Does, Row, Table, TableRow, Tip};

// ---- the table ----

/// How many of a currency, by its place in the table.
type Cost = Vec<(f64, usize)>;
#[derive(Default, Deserialize)]
struct File { cur: Vec<String>, cls: Vec<String>, bench: Vec<Family>, harvest: Vec<(String, Cost)> }
/// A craft's tiers: its line, cost, item classes, and where it unlocks. `s`: "p" prefix, "s" suffix.
#[derive(Deserialize)]
struct Family { f: String, s: Option<String>, r: Vec<(String, Cost, Vec<usize>, String)> }
/// With each line's words.
struct Crafts { file: File, bench: Vec<Vec<Vec<String>>>, harvest: Vec<Vec<String>> }

fn words(s: &str) -> Vec<String> { crate::text::words(&s.to_lowercase().replace(['\'', '’'], "")).map(String::from).collect() }
/// Every typed word starts one of the line's; in order when it says "to".
fn matches(line: &[String], typed: &[String], ordered: bool) -> bool {
    let mut from = 0;
    typed.iter().all(|w| {
        // "prefixes" finds "prefix".
        let one = if w.encode_utf16().count() > 4 { w.strip_suffix("es").or(w.strip_suffix('s')).unwrap_or(w) } else { w };
        let Some(i) = line.iter().skip(from).position(|h| h.starts_with(one)) else { return false };
        if ordered { from += i + 1 }
        true
    })
}

// ---- what's typed ----

#[derive(Clone, Copy, PartialEq)]
enum Only { Bench, Harvest }
struct Query { words: Vec<String>, only: Option<Only>, classes: Option<Vec<&'static str>>, /** Searched as words when nothing fits the item. */ items: Vec<String>, ordered: bool }
const WEAPONS: [&str; 4] = ["One Hand Melee", "Two Hand Melee", "One Hand Ranged", "Two Hand Ranged"];
const ARMOUR: [&str; 5] = ["Body Armour", "Gloves", "Boots", "Helmet", "Shield"];
fn classes(word: &str) -> Option<&'static [&'static str]> {
    Some(match word {
        "ring" | "rings" => &["Ring"], "amulet" | "amulets" | "ammy" => &["Amulet"], "belt" | "belts" => &["Belt"], "quiver" => &["Quiver"], "body" | "chest" => &["Body Armour"], "glove" | "gloves" => &["Gloves"],
        "boot" | "boots" => &["Boots"], "helm" | "helmet" => &["Helmet"], "shield" => &["Shield"], "weapon" => &WEAPONS, "bow" => &["Two Hand Ranged"], "wand" => &["One Hand Ranged"], "flask" => &["Flask"], "jewel" => &["Jewel"],
        "tincture" => &["Tincture"], "map" | "maps" => &["Map"], _ => return None,
    })
}
/// Short words players type.
fn long(word: &str) -> Option<&'static [&'static str]> {
    Some(match word {
        "ms" => &["movement", "speed"], "ele" => &["elemental"], "phys" => &["physical"], "crit" => &["critical"], "aspd" => &["attack", "speed"], "cspd" => &["cast", "speed"],
        // Only Harvest's swaps say "similar-tier".
        "swap" => &["similar"], "augment" => &["add"], "multimod" => &["can", "have", "up", "crafted"], _ => return None,
    })
}
const SKIPPED: [&str; 17] = ["to", "into", "a", "an", "the", "of", "with", "on", "mod", "mods", "modifier", "modifiers", "craft", "crafts", "crafting", "recipe", ""];
fn read(typed: &str) -> Query {
    let number = |n: &str| ["two", "three", "four", "five", "six"][n.parse::<usize>().unwrap_or(2) - 2];
    let text = typed.to_lowercase();
    let text = re!(r"\b([2-6])\s*l(?:inks?|inked)?\b").replace_all(&text, |m: &regex::Captures| format!("{} linked sockets", number(&m[1])));
    let text = re!(r"\b([2-6])\s*s(?:ockets?)?\b").replace_all(&text, |m: &regex::Captures| format!("{} sockets", number(&m[1])));
    let list = words(&text);
    let mut q = Query { words: vec![], only: None, classes: None, items: vec![], ordered: re!(r"\s(to|into)\s").is_match(&text) };
    for (i, w) in list.iter().enumerate() {
        // "energy shield", "flask effect": a mod's words, not the item.
        let of_mod = match &**w { "shield" => i > 0 && matches!(&*list[i - 1], "energy" | "spell"), "flask" => list.get(i + 1).is_some_and(|n| ["effect", "charge", "duration"].iter().any(|s| n.starts_with(s))), _ => false };
        match &**w {
            "bench" => q.only = Some(Only::Bench),
            "harvest" | "horticraft" | "horticrafting" | "lifeforce" => q.only = Some(Only::Harvest),
            _ => if let Some(c) = classes(w).filter(|_| !of_mod) { q.classes.get_or_insert_default().extend(c); q.items.push(w.clone()) }
                else if let Some(l) = long(w) { q.words.extend(l.iter().map(|w| w.to_string())) }
                else if !SKIPPED.contains(&&**w) { q.words.push(w.clone()) },
        }
    }
    // Harvest's crafts don't go by item: its words are read.
    if q.only == Some(Only::Harvest) && q.classes.take().is_some() { q.words.append(&mut q.items) }
    q
}

// ---- cards ----

const BENCH: &str = "Crafting bench";
const HARVEST: &str = "Harvest crafts";
fn bench_page() -> Action { Action::url("Bench list on poedb", "https://poedb.tw/us/Crafting_Bench") }
fn harvest_page() -> Action { Action::url("Harvest crafts on poedb", "https://poedb.tw/us/Horticrafting") }

fn short(currency: &str) -> &str {
    match currency {
        "Chaos Orb" | "Divine Orb" | "Exalted Orb" | "Regal Orb" | "Vaal Orb" | "Blessed Orb" | "Sacred Orb" | "Instilling Orb" | "Jeweller's Orb" => currency.trim_end_matches(" Orb"),
        "Crystallised Rancour" => "Rancour",
        "Wild Crystallised Lifeforce" | "Vivid Crystallised Lifeforce" | "Primal Crystallised Lifeforce" | "Sacred Crystallised Lifeforce" => currency.trim_end_matches(" Crystallised Lifeforce"),
        _ => currency.strip_prefix("Orb of ").unwrap_or(currency),
    }
}
impl File {
    fn cost(&self, cost: &Cost) -> String { cost.iter().map(|(n, c)| format!("{} {}", locale(*n), short(&self.cur[*c]))).collect::<Vec<_>>().join(" + ") }
    fn chaos(&self, cost: &Cost, cx: &Cx) -> Option<f64> { cost.iter().map(|(n, c)| Some(n * cx.price(&self.cur[*c])?)).sum() }
}
/// "Armour, rings, amulets" for a list of classes.
fn on_items(of: &[&str]) -> String {
    let mut left: Vec<&str> = vec![];
    for c in of { if !left.contains(c) { left.push(c) } }
    let mut out: Vec<String> = vec![];
    for (set, name) in [(&WEAPONS[..], "Weapons"), (&ARMOUR[..], "Armour")] {
        if set.iter().all(|c| left.contains(c)) { left.retain(|c| !set.contains(c)); out.push(name.into()) }
    }
    for c in left { let name = if c == "Map Like Items" { "Other map items" } else { c }; out.push(if out.is_empty() { name.into() } else { name.to_lowercase() }) }
    out.join(", ")
}
/// "+(15–25) to maximum Life" is "15–25"; a line without a number stays whole.
fn roll(line: &str) -> String {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let numbers: Vec<&str> = re!(r"\((-?[0-9.]+–-?[0-9.]+)\)|-?[0-9]+(?:\.[0-9]+)?").captures_iter(line).filter_map(|m| {
        if let Some(range) = m.get(1) { return Some(range.as_str()) }
        let n = m.get(0)?;
        let alone = !line[..n.start()].ends_with(|c: char| part(c) || c == '(' || c == '-') && !line[n.end()..].starts_with(|c: char| part(c) || c == ')');
        alone.then_some(n.as_str())
    }).collect();
    if numbers.is_empty() { line.into() } else { numbers.join(" / ") }
}
fn family_name(f: &Family) -> String {
    let line = &f.r[0].0;
    if !line.contains(|c: char| c.is_ascii_digit()) || f.f.starts_with("Socket") || f.f.starts_with("Fortune") { return if f.f.contains(" / ") { line.split('\n').next().unwrap_or("").into() } else { f.f.clone() } }
    re!(r"\(-?[0-9.]+–-?[0-9.]+\)|-?[0-9]+(?:\.[0-9]+)?").replace_all(line, "#").replace('\n', " / ")
}
fn bench_card(file: &File, i: usize, only: Option<&[&'static str]>, cx: &Cx) -> Card {
    let f = &file.bench[i];
    let tiers: Vec<_> = f.r.iter().filter(|r| only.is_none_or(|o| r.2.iter().any(|c| o.contains(&&*file.cls[*c])))).collect();
    let side = f.s.as_deref().and_then(|s| match s { "p" => Some("prefix"), "s" => Some("suffix"), _ => None });
    let rows: Vec<TableRow> = tiers.iter().map(|(line, cost, classes, unlocks)| TableRow {
        chaos: file.chaos(cost, cx),
        ..TableRow::new(vec![roll(line).into(), Cell::sub(file.cost(cost), Some(unlocks.clone())), on_items(&classes.iter().map(|c| &*file.cls[*c]).collect::<Vec<_>>()).into()])
    }).collect();
    let mut sub = vec![if let [one] = tiers[..] { file.cost(&one.1) } else { format!("{} tiers", tiers.len()) }];
    sub.extend(side.map(String::from));
    if tiers.len() > 1 { sub.extend(rows.iter().filter_map(|r| r.chaos).max_by(f64::total_cmp).map(|c| format!("up to {}", cx.rates.price(c)))) }
    let about = [Some(BENCH.to_string()), side.map(String::from), only.map(|o| format!("on {}", on_items(o).to_lowercase()))].into_iter().flatten().collect::<Vec<_>>().join(" · ");
    Card::new(format!("bench:{i}"), BENCH, family_name(f), sub.join(" · "), "fas fa-hammer").section(Section::line(format!("{about}. Small text is where the recipe unlocks.")))
        .section(Section::table(Table { price_at: Some(2), ..Table::new(&["Roll", "Cost", "Price", "Items"], rows) })).action(bench_page())
}
/// A Harvest craft in a few words.
fn harvest_name(line: &str) -> String {
    let a = |of: &str| if of.starts_with(['A', 'E', 'I', 'O', 'U']) { "an" } else { "a" };
    if let Some(m) = re!(r"^Reforge an? (Influenced )?Rare item with random modifiers, including an? ([A-Za-z0-9_]+) modifier$").captures(line) { return format!("Reforge {}with {} {} modifier", if m.get(1).is_some() { "influenced " } else { "" }, a(&m[2]), &m[2]) }
    if let Some(m) = re!(r"^Change a modifier that grants (.+?) into a similar-tier modifier that grants (.+)$").captures(line) { return format!("{} mod to {}", &m[1], &m[2]) }
    if let Some(m) = re!(r"^Add a new ([A-Za-z0-9_]+) modifier and remove another random modifier").captures(line) { return format!("Add {} {} mod, remove one", a(&m[1]), &m[1]) }
    if let Some(m) = re!(r"^Enchant an? (.+?)\. Quality does not increase its [^,]+, (?:grants |has )?(.+)$").captures(line) { return format!("{} enchant: {}", &m[1], &m[2]) }
    if let Some(m) = re!(r"^Change a stack of (.+?) into").captures(line) { return format!("Change {}", &m[1]) }
    line.split(". ").next().unwrap_or(line).into()
}
fn harvest_card(file: &File, i: usize, cx: &Cx) -> Card {
    let (line, cost) = &file.harvest[i];
    let mut rows: Vec<Row> = cost.iter().map(|(n, c)| { let name = &file.cur[*c]; Row::new(format!("{} × {name}", locale(*n))).chaos(cx.price(name).map(|p| p * n)).item(name) }).collect();
    if cost.len() > 1 { rows.push(Row::new("Total").chaos(file.chaos(cost, cx))) }
    let name = harvest_name(line);
    Card::new(format!("harvest:{i}"), HARVEST, &name, file.cost(cost), "fas fa-seedling").title(name).section(Section::line(line)).section(Section::rows(rows).label("Cost")).action(harvest_page())
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = read(typed);
    if q.words.is_empty() {
        if q.classes.is_some() || typed.split_whitespace().count() != 1 { return vec![] }
        return match q.only {
            Some(Only::Harvest) => vec![Card::new("harvest:hint", HARVEST, HARVEST, "Add a word: speed, swap, fossil", "fas fa-seedling").section(Section::line("Add what you want to do: \"harvest speed\", \"cold to fire\", \"harvest fossil\", \"harvest enchant\".")).action(harvest_page())],
            Some(Only::Bench) => vec![Card::new("bench:hint", BENCH, BENCH, "Add a mod: life, fire res, 6 link", "fas fa-hammer").section(Section::line("Add the mod: \"bench life\", \"fire res ring\", \"6 link\", \"prefixes cannot\".")).action(bench_page())],
            None => vec![],
        };
    }
    let long = |w: &String| w.encode_utf16().count();
    if q.words.iter().any(|w| long(w) < 2 && !w.contains(|c: char| c.is_ascii_digit())) || (q.only.is_none() && q.words.iter().map(long).sum::<usize>() < 3) { return vec![] }
    let all = w.kept(|w| {
        let file: File = w.json("craft-data.json");
        Crafts { bench: file.bench.iter().map(|f| f.r.iter().map(|r| words(&r.0)).collect()).collect(), harvest: file.harvest.iter().map(|h| words(&h.0)).collect(), file }
    });
    let file = &all.file;
    let mut out = vec![];
    if q.only != Some(Only::Harvest) {
        let find = |typed: &[String], on: Option<&[&'static str]>| {
            let mut hits: Vec<(usize, usize)> = file.bench.iter().enumerate().filter(|(i, f)| all.bench[*i].iter().any(|l| matches(l, typed, q.ordered)) && on.is_none_or(|o| f.r.iter().any(|r| r.2.iter().any(|c| o.contains(&&*file.cls[*c])))))
                // Its own name first, then the shorter.
                .map(|(i, f)| { let name = words(&f.f); (if matches(&name, typed, false) { 0 } else { 200 } + name.len(), i) }).collect();
            hits.sort_by_key(|h| h.0);
            hits
        };
        let mut on = q.classes.as_deref();
        let mut hits = find(&q.words, on);
        // Maybe the item was a word of the mod.
        if hits.is_empty() && on.take().is_some() { hits = find(&[&q.words[..], &q.items].concat(), None) }
        out.extend(hits.into_iter().take(if q.only.is_some() { 12 } else { 4 }).map(|h| bench_card(file, h.1, on, &ask.cx)));
    }
    if q.only != Some(Only::Bench) && q.classes.is_none() {
        let mut hits: Vec<usize> = (0..file.harvest.len()).filter(|i| matches(&all.harvest[*i], &q.words, q.ordered)).collect();
        hits.sort_by_key(|i| file.harvest[*i].0.encode_utf16().count());
        // An element's swaps are 8.
        out.extend(hits.into_iter().take(if q.only.is_some() { 16 } else { 10 }).map(|i| harvest_card(file, i, &ask.cx)));
    }
    out
}

// ---- the Blood Altar ----

/// `g`, `r`: the game's heading and result, "Create a Unique", "Ring". `n`: what else it says. `red`: beasts of any kind.
#[derive(Deserialize)]
struct Recipe { g: String, r: String, #[serde(default)] n: Vec<String>, b: Vec<String>, #[serde(default)] red: usize }
#[derive(Default, Deserialize)]
struct Altar { recipes: Vec<Recipe>, /** A spirit boss's uniques, by its first name. */ dens: Ordered<Vec<String>> }
impl Recipe {
    fn title(&self) -> String {
        let (g, r) = (&*self.g, &*self.r);
        match g {
            "Create a Unique" => format!("Unique {r}"), "Create a Rare" => format!("Rare {r}"), "Open a Portal" => format!("Portal {r}"),
            "Create Currency Items" => woke_base::text::capital(r.strip_prefix("A stack of ").unwrap_or(r)),
            "Create an Imprint" => format!("Imprint {}", small(r)), "Corrupt a Map" => format!("Corrupt a map {}", small(r)), "Convert this Unique Item" => format!("Turn a unique {}", small(r)),
            "Add a Mod to a Life or Mana Flask" => format!("Life or mana flask: {}", small(r)), "Add a Mod to a Utility Flask" => format!("Utility flask: {}", small(r)),
            // The game's own spelling.
            _ if g.starts_with("Fracture ") => format!("{} {}", if g.contains("Modifers") { g.replacen("Modifers", "mods", 1) } else { g.replacen("Modifer", "mod", 1) }, small(r)),
            _ if ["Apply", "Modify an Item", "Sacrifice"].iter().any(|s| g.starts_with(s)) => format!("{g} {}", small(r)),
            _ => r.into(),
        }
    }
}
fn short_beast(name: &str) -> &str { name.split(',').next().unwrap_or(name) }

pub fn beasts(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const MOST: usize = 8;
    if letters_of(typed) < 3 { return vec![] }
    let own = |s: &str| words(&fold_accents(&s.to_lowercase()));
    let text = typed.to_lowercase();
    let text = re!(r"\b6\s*l(?:inks?|inked)?\b").replace_all(&text, "six linked");
    let text = re!(r"\b6\s*s(?:ockets?)?\b").replace_all(&text, "six socket");
    let q: Vec<String> = own(&text).into_iter().filter_map(|w| Some(match &*w {
        // They say it's about beasts, not which recipe.
        "beast" | "beasts" | "bestiary" | "beastcraft" | "beastcrafting" | "altar" | "blood" | "recipe" | "recipes" | "craft" | "einhar" => return None,
        "links" => "link".into(), "max" => "maximum".into(), "fractured" => "fracture".into(), _ => w,
    })).collect();
    if q.is_empty() { return vec![] }
    let hit = |line: &[String]| q.iter().all(|w| line.iter().any(|h| h.starts_with(&**w) || (w.encode_utf16().count() > 4 && w.strip_suffix('s').is_some_and(|w| h.starts_with(w)))));
    let all = w.kept(|w| w.json::<Altar>("bestiary-data.json"));
    let (mut titled, mut named) = (vec![], vec![]);
    for (i, r) in all.recipes.iter().enumerate() {
        let mut line = own(&format!("{} {} {} {}", r.title(), r.g, r.r, r.n.join(" ")));
        if hit(&line) { titled.push(i); continue }
        line.extend(own(&r.b.join(" ")));
        if hit(&line) { named.push((r.b.iter().filter_map(|b| ask.cx.price(b)).sum::<f64>(), i)) }
    }
    // What a recipe makes first, then those with such a beast, the dearest first.
    named.sort_by(|a, b| b.0.total_cmp(&a.0));
    titled.into_iter().chain(named.into_iter().map(|n| n.1)).take(MOST).map(|i| beast_card(&all, i, &ask.cx)).collect()
}
fn beast_card(all: &Altar, i: usize, cx: &Cx) -> Card {
    let r = &all.recipes[i];
    let trade = |label: String, b: &str| Action::new(label, Does::Trade(b.into()));
    let mut rows: Vec<Row> = r.b.iter().map(|b| Row::new(b).tip(Tip::of(b).kind("Beast")).chaos(cx.price(b)).action(trade(format!("Search trade for {b}"), b))).collect();
    if r.red > 0 { rows.push(Row::new(format!("{} of any kind", count(r.red, "red beast"))).dim().value("any red")) }
    if r.b.len() > 1 && let Some(sum) = r.b.iter().map(|b| cx.price(b)).sum::<Option<f64>>() { rows.push(Row::new("Named beasts").chaos(sum)) }
    let boss = (r.g == "Open a Portal").then(|| re!(r"^to ([A-Z][a-z]+)'").captures(&r.r)).flatten().map(|m| m[1].to_string());
    let den = boss.and_then(|b| Some((all.dens.get(&b).filter(|d| !d.is_empty())?, b))).map(|(drops, b)| Section::rows(drops.iter().map(|d| Row::new(d).item(d).chaos(cx.price(d))).collect()).label(format!("{b} drops")));
    let needs = r.b.iter().map(|b| short_beast(b).to_string()).chain((r.red > 0).then(|| format!("{} red beast", r.red))).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(" + ");
    Card::new(format!("beast:{i}"), "Blood Altar", r.title(), needs, "fas fa-paw").section(Section::text(std::iter::once(format!("{}: {}", r.g, r.r)).chain(r.n.iter().cloned()).collect()))
        .section(Section::rows(rows).label("Beasts")).sections(den).actions(r.b.iter().map(|b| trade(format!("Trade: {}", short_beast(b)), b))).action(Action::url("poedb", "https://poedb.tw/us/Bestiary_Recipe"))
}
