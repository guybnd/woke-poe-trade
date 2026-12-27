//! Items by name, each a card with its facts; and by a mod they have.
use super::*;
use super::gem_levels::Levels;
use super::uncut::Kind as Uncut;
use crate::answers::keywords::{unique_lines, varies};
use crate::answers::pool::{Mod, Mods, Side, kind_of_base, template};
use crate::answers::worth::shown;
use crate::groups::{MODS, RUNE_MODS};
use crate::text::{Typed, norm};
use woke_base::text::finished;
use woke_core::data::{ArmourInfo, BaseType, Augment as Socketed};
use woke_net::js::num;
use woke_search_rows::{CardItem, Does, Rung, Table, TableRow, Tip};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Unique, Base, Gem, Waystone, Rune, Omen, Currency, Other }
const KINDS: usize = 8;
impl Kind {
    fn of(i: &BaseType) -> Kind {
        match (i.namespace, i.craftable.as_ref().map_or("", |c| c.category.as_str())) {
            (Namespace::Unique, _) => Kind::Unique,
            (Namespace::Gem, _) => Kind::Gem,
            (_, "Map") if i.map.is_some() => Kind::Waystone,
            (_, "SoulCore") => Kind::Rune,
            (_, "Omen") => Kind::Omen,
            (_, "Currency") => Kind::Currency,
            (_, c) if JEWELLERY.contains(&c) || MARTIAL.contains(&c) || ARMOUR.contains(&c) => Kind::Base,
            _ => Kind::Other,
        }
    }
    fn group(self) -> &'static str { crate::groups::POE2_ITEMS[self as usize] }
    fn icon(self) -> &'static str { match self { Kind::Gem => "fas fa-gem", Kind::Waystone => "fas fa-map", Kind::Omen => "fas fa-eye", Kind::Rune => "fas fa-circle-dot", _ => "fas fa-cube" } }
}
/// Bases too, though no weapon or armour. A trap isn't a martial weapon: a rune's "Martial weapons" doesn't mean it.
const JEWELLERY: [&str; 12] = ["Amulet", "Ring", "Belt", "Quiver", "Staff", "Wand", "Sceptre", "Flask", "Charm", "Jewel", "Relic", "TrapTool"];
pub const MARTIAL: [&str; 14] = ["Bow", "Claw", "Crossbow", "Dagger", "Flail", "One Hand Axe", "One Hand Mace", "One Hand Sword", "Spear", "Talisman", "Two Hand Axe", "Two Hand Mace", "Two Hand Sword", "Warstaff"];
pub const ARMOUR: [&str; 7] = ["Helmet", "Body Armour", "Boots", "Gloves", "Buckler", "Focus", "Shield"];
fn category_label(c: &str) -> &str {
    match c {
        "" => "Item", "SoulCore" => "Socketable", "MapFragment" => "Fragment", "PinnacleKey" => "Pinnacle key", "VaultKey" => "Reliquary key", "TowerAugment" => "Precursor tablet",
        "MiscMapItem" => "Map item", "UncutSkillGem" => "Uncut gem", "BrequelFruit" => "Brequel fruit", "ExpeditionLogbook" => "Logbook", "TrapTool" => "Trap",
        "MetaSkillGem" => "Meta gem", "Active Skill Gem" => "Skill gem", "Support Skill Gem" => "Support gem", c => c,
    }
}

// ---- the list ----

struct Entry { name: String, norm: String, ns: Namespace, kind: Kind, category: String, icon: String, tier: Option<u32>, /** Every base a unique is on. */ bases: Vec<String>, /** A rune's: where, and what it gives there. */ mods: Vec<(String, String)>, /** Each copy's of a base that's listed more than once. */ armours: Vec<ArmourInfo> }
impl Entry { fn id(&self) -> String { format!("poe2:{}:{}", self.ns.as_str(), self.name) } }
struct Index { all: Vec<Entry>, /** A unique's place first, then a gem's, then an item's. */ by_name: HashMap<String, usize>, /** The uniques on a base. */ on: HashMap<String, Vec<String>>, /** Each unique's mod lines, as written and in small letters. */ lines: HashMap<String, Vec<(String, String)>> }
impl Index {
    fn read(w: &World) -> Index {
        let (mut at, mut all, mut on) = (HashMap::<(Namespace, String), usize>::new(), Vec::<Entry>::new(), HashMap::<String, Vec<String>>::new());
        for i in w.data.items("\"namespace\":\"", &[]) {
            if i.name.is_empty() || !matches!(i.namespace, Namespace::Unique | Namespace::Gem | Namespace::Item) { continue }
            // The trade site's placeholders never drop.
            if i.name == "INCOMPLETE" || i.name.starts_with("[DNT]") { continue }
            let category = i.craftable.as_ref().map_or("", |c| c.category.as_str());
            if category == "QuestItem" { continue }
            let kind = Kind::of(&i);
            let n = match at.get(&(i.namespace, i.name.clone())) {
                Some(n) => {
                    // A gem whose copies disagree (Unleash) is what its art says.
                    let had = &mut all[*n];
                    if category == "Support Skill Gem" && had.icon.contains("Support") { (had.category, had.kind) = (category.into(), kind) }
                    *n
                }
                None => {
                    at.insert((i.namespace, i.name.clone()), all.len());
                    all.push(Entry { norm: norm(&i.name), name: i.name.clone(), ns: i.namespace, kind, category: category.into(), icon: i.icon, tier: i.map.map(|m| m.tier), bases: vec![], mods: vec![], armours: vec![] });
                    all.len() - 1
                }
            };
            let e = &mut all[n];
            e.armours.extend(i.armour);
            if let Some(base) = i.unique.map(|u| u.base).filter(|b| !b.is_empty() && !e.bases.contains(b)) {
                let list = on.entry(base.clone()).or_default();
                if !list.contains(&i.name) { list.push(i.name) }
                e.bases.push(base);
            }
            for (slots, line) in augments(i.augment.as_deref().unwrap_or_default()) {
                let one = (slot_label(slots), line);
                if !e.mods.contains(&one) { e.mods.push(one) }
            }
        }
        let mut by_name = HashMap::new();
        for ns in [Namespace::Unique, Namespace::Gem, Namespace::Item] { for (i, e) in all.iter().enumerate().filter(|e| e.1.ns == ns) { by_name.entry(e.name.clone()).or_insert(i); } }
        let lines = Wiki::of(w).uniques.iter().map(|(n, u)| (n.clone(), unique_lines(u).into_iter().map(|l| (l.to_lowercase(), l)).map(|(low, l)| (l, low)).collect())).collect();
        Index { all, by_name, on, lines }
    }
}

// ---- a rune's mods ----

/// Each line, and where it's given. The data has a mod of several stats as a row
/// for each, every row with all of their values: each takes its own.
pub fn augments(list: &[Socketed]) -> Vec<(&[String], String)> {
    let (mut out, mut i) = (vec![], 0);
    while i < list.len() {
        let a = &list[i];
        let run = list[i..].iter().take_while(|b| same(&b.categories, &a.categories) && b.values == a.values).count();
        let apart = run > 1 && run == a.values.len();
        out.extend(list[i..i + run].iter().enumerate().map(|(k, r)| (&r.categories[..], augment_line(&r.string, if apart { &a.values[k..k + 1] } else { &r.values }))));
        i += run;
    }
    out
}
fn same<S: AsRef<str>, T: AsRef<str>>(a: &[S], b: &[T]) -> bool { a.len() == b.len() && b.iter().all(|x| a.iter().any(|y| y.as_ref() == x.as_ref())) }
/// "+9 to Dexterity" of "# to Dexterity"; a negative "increased" is "reduced".
fn augment_line(text: &str, values: &[f64]) -> String {
    let mut i = 0;
    let mut line = String::new();
    for (n, part) in text.split('#').enumerate() {
        if n > 0 { line += &values.get(i.min(values.len().saturating_sub(1))).map_or("#".into(), |v| num(*v)); i += 1 }
        line += part;
    }
    if re!("^#%? to ").is_match(text) && !line.starts_with('-') { line.insert(0, '+') }
    let line = re!(r"-([0-9]+(?:\.[0-9]+)?%) increased").replace_all(&line, "$1 reduced");
    let line = re!(r"-([0-9]+(?:\.[0-9]+)?%) more").replace_all(&line, "$1 less");
    re!(r"\s*\n\s*").replace_all(&line, " ").into_owned()
}
/// "Martial weapons, armour and wands".
fn slot_label(categories: &[String]) -> String {
    let mut rest: Vec<&str> = categories.iter().map(|c| &**c).collect();
    let any: Vec<&str> = MARTIAL.into_iter().chain(["Staff", "Wand"]).chain(ARMOUR).chain(["Sceptre"]).collect();
    if same(&rest, &any) { return "Any gear".into() }
    let mut parts: Vec<String> = vec![];
    for (all, label) in [(&MARTIAL[..], "Martial weapons"), (&ARMOUR[..], "Armour")] {
        if all.iter().all(|c| rest.contains(c)) {
            parts.push(label.into());
            for c in all { if let Some(i) = rest.iter().position(|r| r == c) { rest.remove(i); } }
        }
    }
    parts.extend(rest.iter().map(|c| match *c { "Body Armour" => "Body armours".into(), "Staff" => "Staves".into(), "Warstaff" => "Warstaves".into(), "Focus" => "Foci".into(), "TrapTool" => "Traps".into(), c => format!("{c}s") }));
    for p in parts.iter_mut().skip(1) { *p = p.to_lowercase() }
    match &parts[..] { [] => "Gear".into(), [one] => one.clone(), [most @ .., last] => format!("{} and {last}", most.join(", ")) }
}
/// An essence's text runs every slot into one paragraph: a line each.
fn by_slot(text: &str) -> Vec<String> {
    const SLOTS: &str = "(?:One Handed Melee Weapon|Two Handed Melee Weapon|Martial Weapon|Caster Weapon|One Hand Sword|All Equipment|Quarterstaves|One Hand Mace|Two Hand Mace|Melee Weapon|Quarterstaff|Crest Shield|Body Armour|Equipment|Jewellery|Crossbow|Talisman|Sceptre|Buckler|Staves|Weapon|Quiver|Dagger|Armour|Gloves|Helmet|Shield|Amulet|Focus|Staff|Spear|Flail|Sword|Boots|Targe|Tower|Wand|Mace|Trap|Belt|Ring|Foci|Bow|Axe)s?";
    static RUN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(&format!(r"(^|[^\w'-])({SLOTS}(?:(?:, | or | and ){SLOTS})*: )")).expect("a fixed pattern"));
    let runs: Vec<(usize, usize)> = RUN.captures_iter(text).filter_map(|m| m.get(2)).map(|m| (m.start(), m.end())).collect();
    let Some(first) = runs.first() else { return vec![text.into()] };
    let lead = text[..first.0].trim();
    let ends = runs.iter().skip(1).map(|r| r.0).chain([text.len()]);
    (!lead.is_empty()).then(|| lead.to_string()).into_iter().chain(runs.iter().zip(ends).map(|((from, to), end)| format!("{}{}", &text[*from..*to], text[*to..end].trim()))).collect()
}

// ---- the cards ----

/// A line for each set of defences: the copies of a base may each have their own.
fn defences(copies: &[ArmourInfo]) -> Vec<(String, String)> {
    const NAMES: [&str; 3] = ["Armour", "Evasion", "Energy Shield"];
    let one = |v: [f64; 2]| if v[0] == v[1] { num(v[0]) } else { format!("{}-{}", num(v[0]), num(v[1])) };
    let mut groups: Vec<(Vec<usize>, Vec<Vec<String>>)> = vec![];
    for a in copies {
        let (keys, values): (Vec<usize>, Vec<String>) = [a.ar, a.ev, a.es].into_iter().enumerate().filter_map(|(i, v)| Some((i, one(v?)))).unzip();
        if keys.is_empty() { continue }
        match groups.iter_mut().find(|g| g.0 == keys) { Some(g) => g.1.push(values), None => groups.push((keys, vec![values])) }
    }
    let any = |list: Vec<String>| {
        let mut list = pool::once(list, |v| v.clone());
        let lead = |v: &str| v.split(|c: char| !c.is_ascii_digit() && c != '.').next().and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.);
        list.sort_by(|a, b| lead(a).total_cmp(&lead(b)));
        list.join(" or ")
    };
    if let [(keys, all)] = &groups[..] { return keys.iter().enumerate().map(|(i, k)| (NAMES[*k].into(), any(all.iter().map(|v| v[i].clone()).collect()))).collect() }
    groups.into_iter().map(|(keys, all)| (keys.iter().map(|k| NAMES[*k]).collect::<Vec<_>>().join(" / "), any(all.iter().map(|v| v.join(" / ")).collect()))).collect()
}
fn kind_line(e: &Entry, index: &Index) -> String {
    match e.kind {
        Kind::Unique => e.bases.iter().find_map(|b| Some(&index.all[*index.by_name.get(b)?].category).filter(|c| !c.is_empty())).map_or("Unique".into(), |c| format!("Unique {}", category_label(c).to_lowercase())),
        Kind::Base => format!("{} base", category_label(&e.category)),
        Kind::Waystone => format!("Waystone, tier {}", e.tier.map_or("?".into(), |t| t.to_string())),
        Kind::Rune => (if e.name.contains("Soul Core") { "Soul core" } else if e.name.contains("Rune") { "Rune" } else if e.name.ends_with("Idol") { "Idol" } else { "Socketable" }).into(),
        Kind::Omen => "Omen".into(),
        Kind::Currency => "Currency".into(),
        Kind::Gem | Kind::Other => category_label(&e.category).into(),
    }
}
/// The site's page: every tier or level has one, under the plain name.
fn page_name(name: &str) -> std::borrow::Cow<'_, str> { re!(r" \((Tier|Level) [0-9]+\)$").replace(name, "") }
pub fn wiki_page(name: &str) -> String { format!("https://www.poe2wiki.net/wiki/{}", woke_net::js::encode_uri_component(&page_name(name).replace(' ', "_"))) }

struct Read<'a> { w: &'a World, cx: &'a Cx<'a>, index: Arc<Index>, texts: Arc<Texts>, wiki: Arc<Wiki> }
impl Read<'_> {
    fn price(&self, e: &Entry) -> Option<f64> { self.cx.prices.of_ns(e.ns.as_str(), &e.name) }
    fn card(&self, e: &Entry) -> Card {
        let cx = self.cx;
        let chaos = self.price(e);
        let first = match chaos {
            Some(c) => Row { bulk: !matches!(e.kind, Kind::Unique | Kind::Base), ..Row::new("poe.ninja").chaos(c) },
            None => Row::new("poe.ninja").value(if !cx.prices.list.items.is_empty() { "Not listed" } else if cx.prices.book.updated_at.is_none() { "Prices still loading" } else { "No prices for this league" }).dim(),
        };
        let mut facts = vec![first];
        let unique = self.wiki.uniques.get(&e.name).filter(|_| e.kind == Kind::Unique);
        let gem = self.texts.gems.get(&e.name).filter(|_| e.kind == Kind::Gem);
        let stack = self.texts.stack(&e.name).filter(|_| !matches!(e.kind, Kind::Unique | Kind::Gem));
        if let Some(l) = unique.and_then(|u| u.level).filter(|l| *l != 0.) { facts.push(Row::new("Requires level").value(num(l))) }
        let rows = |copies: &[ArmourInfo]| defences(copies).into_iter();
        let base = (e.kind == Kind::Base).then(|| pool::Facts::of(self.w));
        match e.kind {
            Kind::Unique => if let Some(b) = e.bases.first().and_then(|b| self.index.by_name.get(b)) { facts.extend(rows(&self.index.all[*b].armours).map(|(l, v)| Row::new(format!("Base {}", l.to_lowercase())).value(v))) },
            Kind::Base => {
                facts.extend(rows(&e.armours).map(|(l, v)| Row::new(l).value(v)));
                facts.extend(base.as_ref().and_then(|b| b.drops.get(&e.name)).map(|l| Row::new("Drops from item level").value(num(*l))));
            }
            Kind::Waystone => facts.extend(e.tier.map(|t| Row::new("Tier").value(t.to_string()))),
            _ => {}
        }
        let mut out = vec![Section::rows(facts)];
        if !e.bases.is_empty() { out.push(Section::rows(e.bases.iter().map(|b| Row::new(b).item(b)).collect()).label(if e.bases.len() > 1 { "Bases" } else { "Base" })) }
        out.extend(base.as_ref().and_then(|b| b.implicits.get(&e.name)).filter(|l| !l.is_empty()).map(|l| Section::text(l.clone()).label("Implicit")));
        if let Some(u) = unique { out.extend(unique_facts(u)) }
        if e.kind == Kind::Gem {
            let levels = Levels::of(self.w, &e.name);
            // Its own tooltip, then its numbers by level.
            if gem.is_some() { out.push(Section::tip(Tip::of(&e.name).kind("SkillGem"))) } else { out.extend(levels.as_ref().filter(|l| !l.fixed.is_empty()).map(|l| Section::text(l.fixed.clone()))) }
            out.extend(levels.and_then(|l| gem_levels::table(&l, gem.and_then(|g| l.least(g.tier)).unwrap_or(1))));
        }
        // The item list has the trade site's older numbers: only what the game's own lack.
        let mut own = false;
        if let Some(s) = stack {
            let a = &s.augment;
            own = !a.stats.is_empty();
            if !s.stats.is_empty() { out.push(Section::text(s.stats.iter().map(|l| varies(l)).collect())) }
            if own { out.push(Section::text(a.stats.clone())) }
            if !a.bonded.is_empty() { out.push(Section::text(a.bonded.clone()).label("Bonded")) }
            if !a.limit.is_empty() { out.push(Section::line(format!("Limited to: {}", a.limit))) }
            if !s.text().is_empty() { out.push(Section::text(by_slot(&varies(s.text())))) } else if !s.help.is_empty() && s.class != "SoulCore" { out.push(Section::line(&s.help)) }
        }
        if !own {
            let mut slots: Vec<(&str, Vec<String>)> = vec![];
            for (slot, line) in &e.mods { match slots.iter_mut().find(|s| s.0 == slot) { Some(s) => s.1.push(line.clone()), None => slots.push((slot, vec![line.clone()])) } }
            out.extend(slots.into_iter().map(|(slot, lines)| Section::text(lines).label(slot)));
        }
        if e.kind == Kind::Base {
            let mods = Mods::of(self.w);
            let list = self.w.data.items_by_ref(Namespace::Item, &e.name).unwrap_or_default();
            if let Some(kind) = list.first().and_then(|b| kind_of_base(self.w, &mods, b)) { out.extend(rolled(&mods.rolls(&kind))) }
            let mut on: Vec<Row> = self.index.on.get(&e.name).into_iter().flatten().map(|u| Row::new(u).item(u).chaos(cx.prices.of_ns("UNIQUE", u))).collect();
            on.sort_by(|a, b| b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.)).then_with(|| locale_cmp(&a.label, &b.label)));
            if !on.is_empty() { out.push(Section::rows(on).label("Uniques on this base")) }
        }
        let kind = kind_line(e, &self.index);
        let icon = if gear::is_web(&e.icon) || e.icon.starts_with('/') { &e.icon } else { e.kind.icon() };
        let item = CardItem { name: e.name.clone(), namespace: e.ns.as_str().into(), trade: self.trade(e), wiki: wiki_page(&e.name), db: db_page(true, &page_name(&e.name)), db_name: "poe2db".into() };
        let can_check = self.w.data.items_by_ref(e.ns, &e.name).is_some_and(|l| l.first().is_some_and(|i| woke_net::related::made::can_make(i, true)));
        let card = Card::new(e.id(), e.kind.group(), &e.name, chaos.map_or(kind.clone(), |c| format!("{kind} · {}", cx.rates.price(c))), icon).tip(Tip::of(&e.name)).sections(out)
            .action(if can_check { Action::new("Price check", Does::CheckItem { name: e.name.clone(), namespace: e.ns.as_str().into() }) } else { Action::url("Trade site", item.trade.clone().unwrap_or_default()) });
        Card { item: Some(item), ..card }
    }
    /// The trade site's page for it; none without a league.
    fn trade(&self, e: &Entry) -> Option<String> {
        if self.cx.league.is_empty() { return None }
        let mut query = serde_json::json!({ "status": { "option": "online" } });
        query[if e.kind == Kind::Unique { "name" } else { "type" }] = e.name.as_str().into();
        Some(woke_net::trade::poe2::search_url("www.pathofexile.com", self.cx.league, &serde_json::json!({ "query": query, "sort": { "price": "asc" } }), true))
    }
}

fn unique_facts(u: &Poe2Unique) -> Vec<Section> {
    let lines = |v: &Poe2Unique| shown(&v.implicit).chain(shown(&v.explicit)).collect::<Vec<_>>();
    let (own, mods): (Vec<String>, Vec<String>) = (shown(&u.implicit).map(|l| varies(&l)).collect(), shown(&u.explicit).collect());
    let mut out = vec![];
    if !own.is_empty() { out.push(Section::text(own).label("Implicit")) }
    if !mods.is_empty() { out.push(Section::text(mods).label("Mods")) }
    let flavour: Vec<&str> = u.flavour.iter().filter_map(|l| finished(l)).collect();
    if !flavour.is_empty() { out.push(Section::line(flavour.join(" "))) }
    out.extend(u.variants.iter().map(|v| Section::text(lines(v)).label(format!("On {}", v.base.as_deref().unwrap_or("")))));
    let from = u.drop.as_deref().filter(|d| !d.is_empty());
    let drops = if u.removed { Some("Not in the game now.") } else if u.no_drop { Some(from.unwrap_or("Doesn't drop.")) } else { from.filter(|_| u.restricted) };
    out.extend(drops.map(|d| Section::line(d).label("Where it drops")));
    out
}

/// What a base can roll, by side: each mod at its best tier, the commonest first.
fn rolled(mods: &[Mod]) -> Vec<Section> {
    // "an additional Projectile" and "# additional Projectiles" are one mod.
    let key = |t: &str| re!(r"(\w)s\b").replace_all(&re!(r"\ban? ([A-Za-z])").replace_all(&template(t), "# $1"), "$1").into_owned();
    [Side::Prefix, Side::Suffix].into_iter().filter_map(|side| {
        let (mut at, mut all) = (HashMap::<(&str, String), usize>::new(), Vec::<(i64, Vec<&Mod>)>::new());
        for m in mods.iter().filter(|m| m.side == side) {
            let i = *at.entry((m.family, key(m.text))).or_insert_with(|| { all.push((0, vec![])); all.len() - 1 });
            all[i].0 += m.weight;
            all[i].1.push(m);
        }
        let mut best: Vec<(i64, &Mod, &Vec<&Mod>)> = all.iter().filter_map(|(weight, all)| Some((*weight, *all.iter().min_by_key(|m| m.tier)?, all))).collect();
        best.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| locale_cmp(a.1.text, b.1.text)));
        let rows: Vec<TableRow> = best.into_iter().map(|(_, top, all)| TableRow { ladder: ladder(all), ..TableRow::new(vec![top.text.replace('\n', " / ").into(), top.tiers.to_string().into(), top.level.to_string().into()]) }).collect();
        (!rows.is_empty()).then(|| Section::table(Table::new(&["Best tier", "Tiers", "Item level"], rows)).label(side.plural()))
    }).collect()
}
/// Every tier of a mod, the best first.
pub fn ladder(all: &[&Mod]) -> Vec<Rung> {
    let mut one: Vec<&&Mod> = pool::once(all.iter().rev(), |m| m.tier);
    one.sort_by_key(|m| m.tier);
    one.into_iter().map(|m| Rung { tier: m.tier as u32, level: Some(m.level as u32), text: Some(m.text.split('\n').map(rolls).collect::<Vec<_>>().join(" / ")), weight: (m.weight != 0 && !m.guessed).then_some(m.weight as f64), ..Rung::default() }).collect()
}
/// "3–5 to 8–10" of "Adds (3-5) to (8-10) ...".
fn rolls(line: &str) -> String {
    let parts: Vec<String> = re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|-?[0-9]+(?:\.[0-9]+)?").captures_iter(line).map(|m| match (m.get(1), m.get(2)) { (Some(a), Some(b)) => format!("{}–{}", a.as_str(), b.as_str()), _ => m[0].to_string() }).collect();
    if !parts.is_empty() { parts.join(" to ") } else if re!(r"\ban? [A-Za-z]").is_match(line) { "1".into() } else { line.into() }
}

/// Where a gem is cut from. None for one that isn't: a lineage support, or a skill an item gives.
fn source(name: &str, gem: &Gem, cx: &Cx) -> Option<Card> {
    let tier = gem.tier.filter(|t| *t > 0)?;
    let uncut = Uncut::of(gem, tier);
    let row = |level: u32, note: &str| { let name = uncut.at(level); Row::new(&name).chaos(cx.prices.of_ns("ITEM", &name)).item(name).note(note).bulk() };
    let mut rows = vec![row(tier, "lowest")];
    // A higher level's can be cheaper.
    let lowest = rows[0].chaos.unwrap_or(f64::INFINITY);
    rows.extend(uncut.cheapest(tier, cx).filter(|c| c.0 != tier && c.1 < lowest).map(|c| row(c.0, "cheapest")));
    let from = if gem.class == "support" { "Uncut gems drop anywhere." } else { "Uncut gems drop anywhere, at a level that follows the area level; the gem starts at that level." };
    Some(Card::new(format!("poe2:gem-source:{name}"), "Where to get gems", format!("Where to get {name}"), format!("{}, level {tier}+", uncut.name), "fas fa-gem").title(name).tip(Tip::of(name))
        .section(Section::text(vec![format!("Engrave it with an {} of level {tier} or higher.", uncut.name), from.into()])).section(Section::rows(rows))
        .action(Action::url("poe2wiki", wiki_page(name))))
}

// ---- the search ----

/// Rows of a group: keep typing for the rest.
const MOST: usize = 40;
pub fn look_up(w: &World, typed: &str, cx: &Cx) -> Vec<Card> {
    let q = typed.trim_matches(woke_base::text::is_space);
    let letters = q.encode_utf16().count();
    if letters < 2 { return vec![] }
    let read = Read { w, cx, index: w.kept(Index::read), texts: Texts::of(w), wiki: Wiki::of(w) };
    let (index, asked) = (read.index.clone(), Typed::new(q));
    // Two or three letters find the start of a word only.
    let mut hits: Vec<(u8, f64, &Entry)> = index.all.iter().filter_map(|e| Some((asked.rank(&e.norm).filter(|r| *r < 2 || letters >= 4)?, e))).map(|(r, e)| (r, read.price(e).unwrap_or(-1.), e)).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)).then_with(|| a.2.name.encode_utf16().count().cmp(&b.2.name.encode_utf16().count())).then_with(|| locale_cmp(&a.2.name, &b.2.name)));
    let mut count = [0; KINDS];
    let named: Vec<&Entry> = hits.iter().map(|h| h.2).filter(|e| { count[e.kind as usize] += 1; count[e.kind as usize] <= MOST }).collect();
    let mut out: Vec<Card> = named.iter().map(|e| read.card(e)).collect();
    out.extend(hits.iter().filter(|h| h.2.kind == Kind::Gem && h.0 < 2).take(3).filter_map(|h| source(&h.2.name, read.texts.gems.get(&h.2.name)?, cx)));
    if letters < 3 { return out }
    let low = q.to_lowercase();
    let words: Vec<&str> = low.split(woke_base::text::is_space).filter(|w| !w.is_empty()).collect();
    let has = |line: &str| words.iter().all(|w| line.contains(w));
    // What has a line with every word, dearest first.
    let mut with = |group: &str, hit: &dyn Fn(&Entry) -> Option<String>| {
        let mut list: Vec<(f64, &Entry, String)> = index.all.iter().filter_map(|e| Some((e, hit(e)?))).filter(|(e, _)| !named.iter().any(|n| std::ptr::eq(*n, *e))).map(|(e, line)| (read.price(e).unwrap_or(-1.), e, line)).collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
        out.extend(list.into_iter().take(MOST).map(|(_, e, line)| Card { id: format!("{}:{group}", e.id()), group: group.into(), sub: line, ..read.card(e) }));
    };
    with(MODS, &|e| if e.kind == Kind::Unique { index.lines.get(&e.name)?.iter().find(|l| has(&l.1)).map(|l| l.0.clone()) } else { None });
    with(RUNE_MODS, &|e| e.mods.iter().find(|m| has(&m.1.to_lowercase())).map(|m| format!("{} · {}", m.1, m.0)));
    out
}
