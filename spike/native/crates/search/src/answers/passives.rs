//! The passive tree: a keystone or notable by its name or by what it does,
//! "keystones", an ascendancy's own, and what an amulet or ring is anointed for.
use super::*;
use crate::text::{Typed, all_start, mod_words, norm, plain, words};
use crate::world::Ordered;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use woke_core::data::StatOrGroup;
use woke_net::related::locale_cmp;
use woke_net::related::tips::UniqueTip;
use woke_price::filters::pick_list::stat_lines;
use woke_price::filters::pseudo::small::oils_of;
use woke_search_rows::{Cell, CellItem, Row, SortBy, Table, TableRow};

/// In the order they're listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind { Keystone, Notable, Ascendancy, ClusterKeystone, Cluster }
impl Kind {
    fn label(self) -> &'static str { match self { Kind::Keystone => "Keystone", Kind::Notable => "Notable", Kind::Ascendancy => "Ascendancy notable", Kind::ClusterKeystone => "Cluster jewel keystone", Kind::Cluster => "Cluster jewel notable" } }
}
#[derive(Debug)]
pub struct Passive {
    pub name: String,
    norm: String,
    pub kind: Kind,
    pub lines: Vec<String>,
    /// Each line's words, as typed ones are held against them.
    words: Vec<Vec<String>>,
    /// The three oils (PoE 2: Distilled Emotions) that anoint it, lowest tier first.
    oils: Vec<String>,
    /// The ascendancy, or PoE 2's class, whose it is.
    pub owner: Option<String>,
    /// PoE 2: only an anoint gives it.
    pub anoint_only: bool,
    /// PoE 2: its node, as two can share a name.
    key: Option<String>,
}
fn words_of(text: &str) -> Vec<String> { words(&norm(text)).map(String::from).collect() }
impl Passive {
    fn new(name: &str, kind: Kind, stats: &[String]) -> Passive {
        let lines: Vec<String> = stats.iter().flat_map(|s| stat_lines(s)).collect();
        Passive { norm: norm(name), name: name.into(), kind, words: lines.iter().map(|l| words_of(l)).collect(), lines, oils: vec![], owner: None, anoint_only: false, key: None }
    }
}

pub struct Tree { pub all: Vec<Passive>, classes: Vec<(String, Vec<String>)>, /** The uniques that give a keystone. */ gives: HashMap<String, Vec<String>>, recipes: Vec<Recipe> }
/// Anoints an amulet with three oils: which passive, by its place in the list.
struct Recipe { of: usize }

/// The Viridian Wildwood has a Warden of its own; the Ranger's is still "Raider" in the file.
fn shown(ascendancy: &str) -> &str { match ascendancy { "Warden" => "Warden of the Maji", "Raider" => "Warden", a => a } }
const CLASSES: [(&str, &[&str]); 7] = [
    ("Marauder", &["Juggernaut", "Berserker", "Chieftain"]), ("Duelist", &["Slayer", "Gladiator", "Champion"]),
    ("Ranger", &["Deadeye", "Warden", "Pathfinder"]), ("Shadow", &["Assassin", "Trickster", "Saboteur"]),
    ("Witch", &["Necromancer", "Elementalist", "Occultist"]), ("Templar", &["Inquisitor", "Hierophant", "Guardian"]),
    ("Scion", &["Ascendant", "Reliquarian"]),
];

impl Tree {
    pub fn of(w: &World) -> Arc<Tree> { w.kept(|w| if w.poe2 { Tree::poe2(w) } else { Tree::poe1(w) }) }
    fn made(all: Vec<Passive>, classes: Vec<(String, Vec<String>)>, gives: HashMap<String, Vec<String>>) -> Tree {
        let mut seen = HashSet::new();
        let recipes = all.iter().enumerate().filter(|(_, p)| matches!(p.kind, Kind::Notable | Kind::Keystone) && p.oils.len() == 3 && seen.insert((&p.name, &p.oils))).map(|(of, _)| Recipe { of }).collect();
        Tree { all, classes, gives, recipes }
    }
    fn poe1(w: &World) -> Tree {
        #[derive(Default, Deserialize)]
        struct File { nodes: Vec<Vec<serde_json::Value>>, #[serde(default)] clusters: Option<Clusters> }
        #[derive(Default, Deserialize)]
        struct Clusters { #[serde(default)] named: Ordered<Named> }
        #[derive(Deserialize)]
        struct Named { stats: Vec<String>, key: u32 }
        let file: File = w.json("tree/passive-tree.json");
        let mut out: Vec<Passive> = vec![];
        // By name and kind: "Sanctuary" is a notable, and a Guardian's.
        let mut seen: HashSet<(Kind, String)> = HashSet::new();
        for n in &file.nodes {
            let kind = match n.get(3).and_then(|k| k.as_str()) { Some("key") => Kind::Keystone, Some("notable") => Kind::Notable, Some("asc") => Kind::Ascendancy, _ => continue };
            let Some(name) = n.get(4).and_then(|n| n.as_str()).map(str::trim).filter(|n| !n.is_empty()) else { continue };
            // The marks of a class on an ascendancy's tree, not passives.
            if kind == Kind::Ascendancy && (name.ends_with("Ascendancy") || name.ends_with("Display")) { continue }
            if !seen.insert((kind, name.into())) { continue }
            let stats: Vec<String> = n.get(5).and_then(|s| Deserialize::deserialize(s).ok()).unwrap_or_default();
            let mut p = Passive::new(name, kind, &stats);
            if kind == Kind::Ascendancy { p.owner = n.get(11).and_then(|a| a.as_str()).filter(|a| !a.is_empty()).map(|a| shown(a).into()) }
            else { p.oils = oils(w, name).unwrap_or_default() }
            out.push(p);
        }
        for (name, c) in file.clusters.unwrap_or_default().named.0 {
            let kind = if c.key != 0 { Kind::ClusterKeystone } else { Kind::Cluster };
            if seen.insert((kind, name.clone())) { out.push(Passive::new(&name, kind, &c.stats)) }
        }
        let gives = givers(&w.json::<Ordered<UniqueTip>>("tips/uniques.json"), &out);
        Tree::made(out, CLASSES.iter().map(|c| (c.0.into(), c.1.iter().map(|a| (*a).into()).collect())).collect(), gives)
    }
    fn poe2(w: &World) -> Tree {
        #[derive(Default, Deserialize)]
        #[serde(rename_all = "camelCase", default)]
        struct Node { id: u32, kind: String, name: String, stats: Vec<String>, asc: Option<String>, choice_of: Option<u32>, recipe: Vec<String>, anoint_only: bool }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Class { name: String, overrides: BTreeMap<u32, u32>, ascendancies: Vec<Ascendancy> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Ascendancy { id: String, name: Option<String>, overrides: BTreeMap<u32, u32> }
        #[derive(Deserialize)]
        struct Other { name: String, #[serde(default)] stats: Vec<String> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct File { nodes: Vec<Node>, classes: Vec<Class>, overrides: HashMap<u32, Other> }
        let file: File = w.json("poe2/passive-tree.json");
        let name_of: HashMap<&str, Option<&String>> = file.classes.iter().flat_map(|c| &c.ascendancies).map(|a| (&*a.id, a.name.as_ref())).collect();
        let kind_of = |n: &Node| match (&n.asc, &*n.kind) {
            (Some(_), k) => (k == "notable" || n.choice_of.is_some()).then_some(Kind::Ascendancy),
            (_, "keystone") => Some(Kind::Keystone),
            (_, "notable") => Some(Kind::Notable),
            _ => None,
        };
        let mut out: Vec<Passive> = vec![];
        // Two notables can share a name with different lines.
        let mut seen: HashSet<(Kind, Option<String>, String, Vec<String>)> = HashSet::new();
        let mut add = |p: Passive, shared: bool| {
            // The Huntress's "Eagle Eye" is the tree's own: one card.
            if p.name.is_empty() || (shared && seen.contains(&(p.kind, None, p.name.clone(), p.lines.clone()))) { return }
            if seen.insert((p.kind, p.owner.clone(), p.name.clone(), p.lines.clone())) { out.push(p) }
        };
        for n in &file.nodes {
            let Some(kind) = kind_of(n) else { continue };
            // An ascendancy the game hasn't named yet is left out.
            let owner = match &n.asc { None => None, Some(a) => match name_of.get(&**a).copied().flatten() { Some(name) => Some(name.clone()), None => continue } };
            add(Passive { owner, oils: n.recipe.clone(), anoint_only: n.anoint_only, key: Some(n.id.to_string()), ..Passive::new(n.name.trim(), kind, &n.stats) }, false);
        }
        // What a class or an ascendancy reads as something else takes the frame of what it replaces.
        let by_id: HashMap<u32, &Node> = file.nodes.iter().map(|n| (n.id, n)).collect();
        let swaps = file.classes.iter().map(|c| (Some(&c.name), &c.overrides)).chain(file.classes.iter().flat_map(|c| &c.ascendancies).map(|a| (a.name.as_ref(), &a.overrides)));
        for (owner, pairs) in swaps {
            let Some(owner) = owner else { continue };
            for (id, to) in pairs {
                let (Some(kind), Some(o)) = (by_id.get(id).and_then(|n| kind_of(n)), file.overrides.get(to)) else { continue };
                add(Passive { owner: Some(owner.clone()), key: Some(format!("{id}:{to}")), ..Passive::new(o.name.trim(), kind, &o.stats) }, true);
            }
        }
        let classes = file.classes.iter().map(|c| (c.name.clone(), c.ascendancies.iter().filter_map(|a| a.name.clone()).collect())).collect();
        Tree::made(out, classes, HashMap::new())
    }
}
/// The oils that anoint a passive onto an amulet, from its enchant's recipe.
fn oils(w: &World, name: &str) -> Option<Vec<String>> {
    let said = format!("Allocates {name}");
    let recipe = |s: &woke_core::data::Stat| s.anointments.as_ref()?.first().map(|a| a.oils.clone());
    let found = match w.data.stat_by_ref(&said)? { StatOrGroup::Stat(s) => recipe(&s), StatOrGroup::Group(g) => g.stats.iter().find(|s| s.ref_ == said).and_then(recipe) }?;
    oils_of(&found).filter(|o| o.len() == 3).map(|o| o.into_iter().map(String::from).collect())
}
/// "Iron Reflexes", "You have Iron Reflexes while ...": not a jewel's radius, not a minion's.
fn givers(uniques: &Ordered<UniqueTip>, passives: &[Passive]) -> HashMap<String, Vec<String>> {
    let keystones: HashSet<&str> = passives.iter().filter(|p| p.kind == Kind::Keystone).map(|p| &*p.name).collect();
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (name, u) in uniques.iter() {
        for line in u.v.iter().flat_map(|v| v.e.iter().chain(&v.i)).filter(|l| !l.contains('\n')) {
            let said = line.strip_prefix("You have ").unwrap_or(line);
            let Some(k) = [Some(said), said.split_once(" while ").map(|s| s.0), said.split_once(" during ").map(|s| s.0)].into_iter().flatten().find(|k| keystones.contains(k)) else { continue };
            let list = out.entry(k.into()).or_default();
            if !list.contains(name) { list.push(name.clone()) }
        }
    }
    out
}

fn anoint(oils: &[String], cx: &Cx) -> Section {
    let mut rows: Vec<Row> = oils.iter().map(|o| Row::new(o).item(o).chaos(cx.price(o)).bulk()).collect();
    rows.push(Row::new("Total").chaos(cost(oils, cx)).dim());
    Section::rows(rows).label("Anoint")
}
/// None when one has no price: a short sum would read as cheap.
fn cost(oils: &[String], cx: &Cx) -> Option<f64> { oils.iter().try_fold(0., |sum, o| Some(sum + cx.price(o)?)) }

/// `line`: what a search by what it does matched.
fn card(p: &Passive, tree: &Tree, cx: &Cx, line: Option<&str>) -> Card {
    let kind = match &p.owner {
        Some(o) => format!("{o} {}", if p.kind == Kind::Keystone { "keystone" } else { "notable" }),
        None if p.anoint_only => "Anoint-only notable".into(),
        None => p.kind.label().into(),
    };
    let gives = tree.gives.get(&p.name).filter(|_| p.kind == Kind::Keystone);
    let site = if cx.poe2 { "poe2db" } else { "poedb" };
    Card { not_item: Some("a passive skill, though an item may share its name".into()), ..Card::new(
        format!("passive:{}:{}", p.kind.label(), p.key.as_ref().unwrap_or(&p.name)), "Passive tree", &p.name,
        line.map_or(kind.clone(), |l| format!("{kind} · {l}")), if p.kind == Kind::Keystone { "fas fa-dharmachakra" } else { "fas fa-circle-nodes" }) }
        .section(Section::text(if p.lines.is_empty() { vec!["No stats in the tree data.".into()] } else { p.lines.clone() }).label(kind))
        .sections((!p.oils.is_empty()).then(|| anoint(&p.oils, cx)))
        .sections(gives.map(|g| Section::rows(g.iter().map(|n| Row::new(n).item(n).chaos(cx.price(n)).bulk()).collect()).label("Uniques that grant it")))
        .action(Action::copy("Copy name", &p.name)).action(Action::url(site, db_page(cx.poe2, &p.name)))
}

/// Names first, then what they do: "onslaught" lists those that give it.
pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    /// Of each.
    const NAMED: usize = 4;
    const LINES: usize = 8;
    if w.poe2 {
        // "keystones" is the list alone.
        let lists = lists(w, typed, ask);
        if !lists.is_empty() { return lists }
    }
    if crate::text::letters_of(typed) < 4 { return vec![] }
    let (tree, q) = (Tree::of(w), Typed::new(typed));
    let mut named: Vec<(u8, &Passive)> = tree.all.iter().filter_map(|p| Some((q.rank(&p.norm).filter(|r| *r < 2)?, p))).collect();
    // Keystones first on a tie: they're what people look up.
    named.sort_by_key(|(r, p)| (*r, p.kind != Kind::Keystone, p.name.encode_utf16().count()));
    named.truncate(NAMED);
    let parts = mod_words(typed);
    let mut does: Vec<(&Passive, &str)> = if parts.is_empty() { vec![] } else {
        tree.all.iter().filter(|p| !named.iter().any(|n| std::ptr::eq(n.1, *p))).filter_map(|p| Some((p, &*p.lines[p.words.iter().position(|w| all_start(w, &parts))?]))).collect()
    };
    does.sort_by(|a, b| a.0.kind.cmp(&b.0.kind).then_with(|| locale_cmp(&a.0.name, &b.0.name)));
    named.into_iter().map(|(_, p)| card(p, &tree, &ask.cx, None)).chain(does.into_iter().take(LINES).map(|(p, l)| card(p, &tree, &ask.cx, Some(l)))).collect()
}

/// "keystones", "necromancer", "witch ascendancies".
pub fn lists(w: &World, typed: &str, _: &Ask) -> Vec<Card> { list(w, &plain(typed)).into_iter().collect() }
fn list(w: &World, q: &str) -> Option<Card> {
    if q.encode_utf16().count() < 4 { return None }
    let tree = Tree::of(w);
    let card = |id: String, name: &str, sub: String| Card::new(id, "Passives", name, sub, "fas fa-dharmachakra");
    if ["keystone", "keystones", "all keystones", "keystone list"].contains(&q) {
        let mut all: Vec<&Passive> = tree.all.iter().filter(|p| p.kind == Kind::Keystone && p.owner.is_none()).collect();
        all.sort_by(|a, b| locale_cmp(&a.name, &b.name));
        all.dedup_by(|b, a| a.name == b.name);
        let rows: Vec<Row> = all.iter().map(|p| Row::new(&p.name).value(p.lines.first().map_or("", |l| l)).action(Action::search("Open", &p.name))).collect();
        return (!rows.is_empty()).then(|| card("passives:keystones".into(), "Keystones", format!("{} · A to Z", rows.len())).section(Section::rows(rows)));
    }
    let notables = |a: &str| tree.all.iter().filter(|p| p.owner.as_deref() == Some(a) && p.kind == Kind::Ascendancy).collect::<Vec<_>>();
    if let Some(m) = re!(r"^(?:(.+?) ascendanc(?:y|ies)|ascendanc(?:y|ies) (?:of |for )?(.+))$").captures(q) {
        let word = m.get(1).or(m.get(2))?.as_str();
        let (class, all) = tree.classes.iter().find(|c| plain(&c.0) == word)?;
        let all: Vec<&String> = all.iter().filter(|a| tree.all.iter().any(|p| p.owner.as_ref() == Some(*a))).collect();
        if all.is_empty() { return None }
        return Some(card(format!("passives:class:{class}"), &format!("{class} ascendancies"), all.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(" · "))
            .section(Section::rows(all.iter().map(|a| Row::new(*a).value(format!("{} notables", notables(a).len())).action(Action::search("Open", *a))).collect())));
    }
    // What it was called before.
    let was = if q == "raider" { "warden" } else { "" };
    let owner = |q: &str| tree.all.iter().filter_map(|p| p.owner.as_ref()).find(|o| plain(o) == q);
    let owner = owner(q).or_else(|| owner(was))?;
    let all = notables(owner);
    if all.is_empty() { return None }
    let class = tree.classes.iter().find(|c| c.1.contains(owner)).map_or(String::new(), |c| format!("{} ascendancy · ", c.0));
    Some(card(format!("passives:asc:{owner}"), owner, format!("{class}{} notables", all.len())).sections(all.iter().map(|p| Section::text(p.lines.clone()).label(&p.name))))
}

// ---- amulets ----

/// How each game says it.
struct Anoints { id: &'static str, group: &'static str, ask: fn(&str) -> bool, filler: fn(&str) -> bool, short: fn(&str) -> String, name: &'static str, sub: &'static str, oils: &'static str, hint: &'static str, unpriced: &'static str, stash: &'static str }
const OILS: Anoints = Anoints {
    id: "anoint", group: "Amulet anoints",
    ask: |w| re!(r"^(?:anoints?|anointed|anointing|anointments?)$").is_match(w), filler: |w| re!(r"^(?:amulets?|oils?|notables?)$").is_match(w),
    short: |o| o.strip_suffix(" Oil").unwrap_or(o).into(),
    name: "Anoints: cheapest amulet anoints", sub: "three oils each", oils: "Oils",
    hint: "Add a word for what you want (\"anoint life\", \"anoint crit\") to list the notables that do it. Costs are poe.ninja's oil prices added up.",
    unpriced: "poe.ninja has no oil prices for this league yet.", stash: "Oil",
};
const EMOTIONS: Anoints = Anoints {
    id: "poe2:instill", group: "Instilling",
    ask: |w| re!(r"^(?:instil(?:l|ls|led|ling)?|anoints?|anointed|anointing|emotions?|distilled)$").is_match(w), filler: |w| re!(r"^amulets?$").is_match(w),
    // "Concentrated Liquid Isolation" is "Isolation (Concentrated)".
    short: |o| re!(r"^(Ancient )?(?:(Diluted|Concentrated|Potent) )?Liquid ([A-Za-z0-9_]+)$").captures(o).map_or(o.into(), |m| {
        let grade = [m.get(1), m.get(2)].into_iter().flatten().map(|g| g.as_str().trim()).collect::<Vec<_>>().join(" ");
        if grade.is_empty() { m[3].into() } else { format!("{} ({grade})", &m[3]) }
    }),
    name: "Instilling: cheapest anoints", sub: "three Distilled Emotions each", oils: "Distilled Emotions",
    hint: "Add a word for what you want (\"anoint life\", \"instill fire\") to list the notables that do it.",
    unpriced: "poe.ninja has no emotion prices for this league yet.", stash: "Liquid",
};

/// One with its cost, and the line that was asked for when its name isn't.
struct Priced<'a> { p: &'a Passive, cost: Option<f64>, line: Option<&'a str> }
struct Asked<'a> { game: &'a Anoints, cx: &'a Cx<'a>, by_name: bool, /** What was typed, without how to sort it. */ base: String }
impl Asked<'_> {
    /// With no price at all it's A to Z whatever was asked.
    fn sorted<'a>(&self, all: impl Iterator<Item = (&'a Passive, Option<&'a str>)>) -> (Vec<Priced<'a>>, bool, bool) {
        let mut all: Vec<Priced> = all.map(|(p, line)| Priced { p, cost: cost(&p.oils, self.cx), line }).collect();
        let priced = all.iter().any(|a| a.cost.is_some());
        let by_name = self.by_name || !priced;
        let (cost, name) = (|a: &Priced, b: &Priced| a.cost.unwrap_or(f64::INFINITY).total_cmp(&b.cost.unwrap_or(f64::INFINITY)), |a: &Priced, b: &Priced| locale_cmp(&a.p.name, &b.p.name));
        all.sort_by(|a, b| if by_name { name(a, b).then_with(|| cost(a, b)) } else { cost(a, b).then_with(|| name(a, b)) });
        (all, by_name, priced)
    }
    fn table(&self, all: &[Priced]) -> Section {
        let rows = all.iter().take(MOST).map(|a| TableRow { chaos: a.cost, ..TableRow::new(vec![
            Cell::sub(&a.p.name, a.line.or(a.p.lines.first().map(|l| l.as_str())).map(String::from)),
            Cell::items(a.p.oils.iter().map(|o| CellItem { name: o.clone(), label: (self.game.short)(o) }).collect()),
        ]) }).collect();
        Section::table(Table { price_at: Some(2), ..Table::new(&["Notable", self.game.oils, "Cost"], rows) })
    }
    fn sort(&self, by_name: bool) -> Section { Section::default().sort(vec![SortBy::new("Cost", &self.base, !by_name), SortBy::new("Name", format!("{} by name", self.base), by_name)]) }
    fn oils(&self, oils: &[&String]) -> Section { Section::rows(oils.iter().map(|o| Row::new(*o).item(*o).chaos(self.cx.price(o)).bulk()).collect()).label(self.game.oils) }
    fn card(&self, id: String, name: &str, sub: String) -> Card {
        Card::new(id, self.game.group, name, sub, "fas fa-droplet").action(Action::stash(format!("Find {} in stash", self.game.oils.to_lowercase()), self.game.stash))
    }
    fn more(&self, card: Card, all: &[Priced], by_name: bool) -> Card {
        card.section(self.table(all)).sections((all.len() > MOST).then(|| Section::line(format!("And {} more: add a word to narrow.", all.len() - MOST)))).section(self.sort(by_name))
    }
}
/// Rows a card lists.
const MOST: usize = 20;
fn order(by_name: bool) -> &'static str { if by_name { "by name" } else { "cheapest first" } }

/// "anoint": the cheapest. "anoint life": those that do it. "anoint golden":
/// those that take that oil. "... by name": A to Z.
pub fn anoints(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let game = if w.poe2 { &EMOTIONS } else { &OILS };
    let q = plain(typed);
    let mut said: Vec<&str> = q.split(' ').collect();
    // Only when asked: "life" alone is everyone's.
    if said[0].len() < 5 || !(game.ask)(said[0]) { return vec![] }
    // Rings have their own.
    if !w.poe2 && said.iter().any(|w| re!(r"^(?:rings?|towers?|blight(?:ed)?)$").is_match(w)) { return vec![] }
    // A "by" that's still being typed isn't part of the search.
    let mut by_name = false;
    let n = said.len();
    if n > 1 && said[n - 1] == "by" { said.pop(); }
    else if n > 2 && said[n - 2] == "by" && ["name", "cost", "price"].iter().any(|k| k.starts_with(said[n - 1])) { by_name = said[n - 1] == "name"; said.truncate(n - 2) }
    let tree = Tree::of(w);
    let all = || tree.recipes.iter().map(|r| &tree.all[r.of]);
    if tree.recipes.is_empty() { return vec![] }
    let mut oils: Vec<&String> = vec![];
    for o in all().flat_map(|p| &p.oils) { if !oils.contains(&o) { oils.push(o) } }
    let rest: Vec<&str> = said[1..].iter().copied().filter(|w| !(game.ask)(w) && !(game.filler)(w)).collect();
    let words = rest.join(" ");
    let a = Asked { game, cx: &ask.cx, by_name, base: said.join(" ") };
    if rest.is_empty() {
        let (list, by_name, priced) = a.sorted(all().map(|p| (p, None)));
        oils.sort_by(|x, y| ask.cx.price(x).unwrap_or(f64::INFINITY).total_cmp(&ask.cx.price(y).unwrap_or(f64::INFINITY)).then_with(|| locale_cmp(x, y)));
        return vec![a.card(game.id.into(), game.name, format!("{} notables · {}", list.len(), game.sub))
            .section(Section::text(std::iter::once(game.hint).chain((!priced).then_some(game.unpriced)).map(String::from).collect()))
            .section(a.table(&list).label(if by_name { "A to Z" } else { "Cheapest" })).section(a.sort(by_name)).section(a.oils(&oils))];
    }
    let does = |typed: &str| -> Option<Card> {
        let parts = mod_words(typed);
        if parts.is_empty() { return None }
        let (list, by_name, _) = a.sorted(all().filter_map(|p| {
            if all_start(&words_of(&p.name), &parts) { return Some((p, None)) }
            Some((p, Some(p.lines[p.words.iter().position(|w| all_start(w, &parts))?].as_str())))
        }));
        if list.is_empty() { return None }
        let words = parts.join(" ");
        Some(a.more(a.card(format!("{}:{words}", game.id), &format!("Anoints: {words}"), format!("{} · {}", crate::text::count(list.len(), "notable"), order(by_name))), &list, by_name))
    };
    // An oil's name: those that take it, then any that do those words.
    let common = ["oil", "oils", "liquid", "distilled", "emotion", "emotions"];
    let named: Vec<&String> = if rest.iter().all(|w| common.contains(w)) { vec![] } else {
        oils.iter().copied().filter(|o| { let own = plain(o); rest.iter().all(|w| own.split(' ').any(|o| o == *w)) }).collect()
    };
    if !named.is_empty() {
        let (list, by_name, _) = a.sorted(all().filter(|p| p.oils.iter().any(|o| named.contains(&o))).map(|p| (p, None)));
        let what = if named.len() == 1 { named[0].clone() } else { format!("{} {}", named.len(), game.oils.to_lowercase()) };
        let card = a.card(format!("{}:oil:{words}", game.id), &format!("Anoints: {words}"), format!("{} with {what} · {}", list.len(), order(by_name))).section(a.oils(&named));
        return std::iter::once(a.more(card, &list, by_name)).chain(does(&words)).collect();
    }
    // "es" is how players write it.
    does(&rest.iter().map(|w| if *w == "es" { "energy shield" } else { w }).collect::<Vec<_>>().join(" ")).into_iter().collect()
}

// ---- rings ----

/// What two oils put on a ring; `said` is what typed words are held against.
struct Ring { text: String, oils: Vec<String>, said: String }
struct Rings(Vec<Ring>);
fn ring_list(w: &World) -> Rings {
    let mut out = vec![];
    for s in w.data.stats("\"anointments\"", &[]) {
        for a in s.anointments.iter().flatten() {
            let Some(oils) = oils_of(&a.oils).filter(|o| o.len() == 2) else { continue };
            let roll = a.roll;
            // A fixed line when there's one for it, else the line with the number in.
            let text = match s.matchers.iter().find(|m| m.value == Some(roll) && m.negate != Some(true)) {
                Some(m) => m.string.clone(),
                None => {
                    let Some(m) = s.matchers.iter().find(|m| roll < 0. && m.negate == Some(true)).or(s.matchers.first()) else { continue };
                    let n = if roll < 0. && m.negate == Some(true) { -roll } else { roll };
                    re!(" {2,}").replace_all(&m.string.replacen('#', &woke_net::js::num(n), 1), " ").into_owned()
                }
            };
            out.push(Ring { said: norm(&format!("{text} {} towers", s.ref_.replacen('#', "", 1))), text, oils: oils.into_iter().map(String::from).collect() });
        }
    }
    Rings(out)
}
/// "arc tower range", "ring anoint glacial cage".
pub fn rings(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    /// A tower has up to six.
    const MOST: usize = 6;
    let q = plain(typed);
    let (asks, tower) = (|w: &str| re!(r"^(?:blight(?:ed)?|anoints?|anointments?|anointed)$").is_match(w), |w: &str| matches!(w, "tower" | "towers"));
    if !q.split(' ').any(|w| asks(w) || tower(w)) { return vec![] }
    let rest: Vec<&str> = q.split(' ').filter(|w| !asks(w) && !re!(r"^(?:rings?|enchants?|enchantments?|oils?)$").is_match(w)).collect();
    if rest.iter().copied().filter(|w| !tower(w)).collect::<Vec<_>>().join(" ").encode_utf16().count() < 3 { return vec![] }
    let (all, q) = (w.kept(ring_list), Typed::new(&rest.join(" ")));
    let mut hits: Vec<(u8, &Ring)> = all.0.iter().filter_map(|r| Some((q.rank(&r.said).filter(|r| *r < 2)?, r))).collect();
    hits.sort_by_key(|h| (h.0, h.1.text.encode_utf16().count()));
    hits.into_iter().take(MOST).map(|(_, r)| {
        let short: Vec<&str> = r.oils.iter().map(|o| o.strip_suffix(" Oil").unwrap_or(o)).collect();
        Card::new(format!("ring-anoint:{}:{}", r.oils.join("+"), r.text), "Ring anoints", &r.text, format!("Blight ring anoint · {}", short.join(" + ")), "fas fa-ring")
            .section(Section::text(vec![r.text.clone(), "Cassia anoints a ring with two oils. Works on your Blight towers.".into()]).label("Ring anoint"))
            .section(anoint(&r.oils, &ask.cx)).action(Action::url("poedb", "https://poedb.tw/us/Anoint#AnointRings"))
    }).collect()
}
