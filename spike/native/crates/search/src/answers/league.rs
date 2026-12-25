//! PoE 1's league answers from small tables: vendor recipes, Betrayal, Viscera,
//! the Templar Vaults and Valdo maps.
use super::*;
use crate::text::{one_line, plain, rank, small, starts};
use serde::Deserialize;
use std::collections::HashSet;
use woke_core::data::Namespace;
use woke_net::prices::trust::THIN_GAPS;
use woke_net::related::locale_cmp;
use woke_search_rows::{Row, Tip};

// ---- vendor recipes ----

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Recipe {
    get: String,
    qty: Option<f64>,
    give: Vec<String>,
    note: Option<String>,
    /// Other names it's searched by, comma separated.
    words: String,
    /// It makes a base or a gem, not the priced item of that name.
    base: bool,
}
struct Recipes(Vec<Recipe>);

pub fn recipes(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(&typed.replace(['\'', '’'], ""));
    let long = q.chars().count();
    let rank = |r: &Recipe| -> Option<u8> {
        if r.words.split(',').map(|w| w.trim().to_lowercase()).any(|w| !w.is_empty() && (w == q || (long >= 3 && w.starts_with(&q)))) { return Some(0) }
        if long < 3 { return None }
        rank(&r.get, typed).filter(|r| *r < 2)
            // What's sold, from 4 letters, so "orb" doesn't list them all.
            .or_else(|| (long >= 4 && r.give.iter().any(|g| starts(g, typed))).then_some(2))
    };
    let all = w.kept(|_| Recipes(table(false, "recipes")));
    let mut hits: Vec<(u8, usize, &Recipe)> = all.0.iter().enumerate().filter_map(|(i, r)| Some((rank(r)?, i, r))).collect();
    hits.sort_by_key(|h| h.0);
    hits.into_iter().take(5).map(|(_, i, r)| {
        let made = r.qty.map_or(r.get.clone(), |q| format!("{q} × {}", r.get));
        let mut got = Row::new(&made);
        if !r.base { got = got.item(&r.get).chaos(ask.cx.price(&r.get).map(|c| c * r.qty.unwrap_or(1.))) }
        // With what's sold: four recipes make an Orb of Chance.
        Card::new(format!("recipe:{i}"), "Vendor recipes", format!("{made} from {}", small(&r.give[0])), format!("Vendor: {}", r.give.join(" + ")), "fas fa-store").title(made)
            .section(Section::rows(r.give.iter().map(Row::new).collect()).label("Sell to a vendor")).section(Section::rows(vec![got]).label("Get"))
            .sections(r.note.as_ref().map(Section::line)).action(Action::url("Recipe list on poedb", "https://poedb.tw/us/Vendor_recipe_system"))
    }).collect()
}

// ---- Betrayal ----

pub const MECHANICS: &str = "woke-mechanics";
struct Syndicate(Vec<(String, [String; 4])>);

/// What a reward sells for: the typical one of what it can be, thin markets left out.
fn reward_price(cx: &Cx, reward: &str) -> Option<f64> {
    let ember = reward.strip_prefix("Embers of ").map(|e| format!("Allflame Ember of {e}"));
    let is = |kind: &str, name: &str| match reward {
        // A Frayed Thread opens into a random one: not one itself.
        "Threads" | "Trapped chest: Threads" => matches!(kind, "Thread" | "Fragment") && name.strip_suffix(" Thread").is_some_and(|n| n != "Frayed" && !n.contains(' ')),
        "Ancient Orbs" => kind == "Currency" && name == "Ancient Orb",
        "Fossils" => kind == "Fossil",
        "Essences" => kind == "Essence",
        "Catalysts" => kind == "Currency" && name.ends_with("Catalyst"),
        "Orb of Unmaking" => kind == "Currency" && name == reward,
        "Breach splinters" => kind == "Fragment" && name.starts_with("Splinter of "),
        "Legion splinters" => kind == "Fragment" && name.starts_with("Timeless ") && name.ends_with("Splinter"),
        "Expedition currency" => kind == "Artifact",
        "Map fragments" => kind == "Fragment",
        _ => ember.as_deref() == Some(name) && kind == "AllflameEmber",
    };
    let mut seen = HashSet::new();
    let rows: Vec<_> = cx.prices.list.items.iter().filter(|i| is(&i.kind, &i.name) && seen.insert(&i.name)).filter_map(|i| cx.prices.rows(&i.name).filter(|r| r.kind == i.kind).min_by_key(|r| !r.variant.is_empty())).collect();
    let solid: Vec<f64> = rows.iter().filter(|r| r.gaps < THIN_GAPS).map(|r| r.chaos).collect();
    let mut pool = if solid.is_empty() { rows.iter().map(|r| r.chaos).collect() } else { solid };
    pool.sort_by(f64::total_cmp);
    let mid = pool.len() / 2;
    if pool.len() % 2 == 1 { Some(pool[mid]) } else { Some((pool.get(mid.checked_sub(1)?)? + pool.get(mid)?) / 2.) }
}

/// By name, or by a reward: "veiled".
pub fn betrayal(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = typed.trim();
    if q.chars().count() < 3 { return vec![] }
    let all = w.kept(|_| Syndicate(table(false, "betrayal")));
    // The slots the player wrote over in League mechanics.
    let own = &ask.settings.widget(MECHANICS)["betrayalOverrides"];
    let reward = |m: &(String, [String; 4]), i: usize| own[format!("{}|{i}", m.0)].as_str().map(str::trim).filter(|o| !o.is_empty()).unwrap_or(&m.1[i]).to_string();
    // Not words in many members' rewards, which would list everyone.
    let by_reward = q.chars().count() >= 4 && !re!(r"(?i)^(scarabs?|embers?|crafting|bench|trapped|chest|uniques?|items?)\b").is_match(q);
    let gives = |m: &(String, [String; 4])| (0..4).any(|i| rank(&re!(r"(?i)^(Crafting bench|Trapped chest): (unique )?").replace(&reward(m, i), ""), q) == Some(0));
    let (named, rest): (Vec<_>, Vec<_>) = all.0.iter().partition(|m| starts(&m.0, q));
    named.into_iter().chain(rest.into_iter().filter(|m| by_reward && gives(m))).take(4).map(|m| {
        let rows = ["Transportation", "Fortification", "Research", "Intervention"].iter().enumerate().map(|(i, d)| { let r = reward(m, i); Row::new(format!("{d}: {r}")).chaos(reward_price(&ask.cx, &r)) }).collect();
        Card::new(format!("betrayal:{}", m.0), "Betrayal", &m.0, format!("Betrayal · Research: {}", reward(m, 2)), "fas fa-user-secret")
            .section(Section::rows(rows).label("Rewards as safehouse leader"))
            .section(Section::line("Prices are the typical item of that kind on poe.ninja. Edit a slot in League mechanics if a patch changed it."))
            .action(if (ask.cx.on)(MECHANICS) { Action::tool("Open League mechanics", MECHANICS) } else { Action::url("poedb", "https://poedb.tw/us/Immortal_Syndicate") })
    }).collect()
}

// ---- Viscera ----

#[derive(Deserialize, Default)]
struct VisceraFile { viscera: Vec<Viscera> }
#[derive(Deserialize)]
struct Viscera { name: String, slot: String, tiers: Vec<Tier>, act: Option<Act>, #[serde(default)] maps: Vec<Place> }
#[derive(Deserialize)]
struct Tier { label: String, text: String }
#[derive(Deserialize)]
struct Act { n: u32, boss: String, zone: Option<String>, #[serde(default)] unsure: bool }
#[derive(Deserialize)]
struct Place { boss: String, map: String, kind: String, #[serde(default)] unsure: bool }

fn parts(text: &str) -> Vec<String> { plain(text).split(|c: char| !(c.is_alphanumeric() || c == '%' || c == '+')).filter(|w| !w.is_empty()).map(String::from).collect() }
/// By name, by who or where drops it, or by what it does: "ignite".
pub fn viscera(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    let words = parts(&q);
    if q.chars().count() < 3 || words.is_empty() || !ask.settings.module_on("wickerman") { return vec![] }
    let all = w.kept::<VisceraFile>(|w| w.json("league/viscera.json"));
    let has = |text: &str| crate::text::all_start(&parts(text), &words);
    let mut hits: Vec<(u8, &Viscera, Option<&str>)> = all.viscera.iter().filter_map(|v| -> Option<(u8, &Viscera, Option<&str>)> {
        if plain(&v.name).starts_with(&q) { return Some((0, v, None)) }
        if has(&v.name) { return Some((1, v, None)) }
        let act = v.act.iter().flat_map(|a| std::iter::once(&a.boss).chain(&a.zone));
        if let Some(p) = act.chain(v.maps.iter().flat_map(|m| [&m.boss, &m.map])).find(|p| has(p)) { return Some((2, v, Some(p))) }
        v.tiers.iter().find(|t| has(&t.text)).map(|t| (3, v, Some(&*t.label)))
    }).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
    hits.into_iter().take(6).map(|(_, v, why)| {
        let unsure = |u: bool| if u { " (not confirmed)" } else { "" };
        let act = v.act.iter().map(|a| Row::new(format!("Act {}", a.n)).value(format!("{}{}", std::iter::once(&a.boss).chain(&a.zone).cloned().collect::<Vec<_>>().join(", "), unsure(a.unsure))));
        let drops: Vec<Row> = act.chain(v.maps.iter().map(|m| Row::new(if m.kind == "Map boss" { "Map" } else { &m.kind }).value(format!("{}, {}{}", m.boss, m.map, unsure(m.unsure))))).collect();
        let place = v.act.as_ref().map(|a| format!("Act {}", a.n)).or(v.maps.first().map(|m| m.kind.clone()));
        let sub = std::iter::once(v.slot.clone()).chain(why.map(String::from).or(place)).collect::<Vec<_>>().join(" · ");
        Card::new(format!("viscera:{}", v.name), "Viscera", &v.name, sub, "fas fa-bone")
            .section(Section::rows(vec![Row::new("Slot").value(&v.slot).chaos(ask.cx.price(&v.name))]))
            .section(Section::rows(v.tiers.iter().map(|t| Row::new(&t.label).value(t.text.replace('\n', " · "))).collect()).label("Versions"))
            .sections((!drops.is_empty()).then(|| Section::rows(drops).label("Dropped by")))
            .action(Action::copy("Copy name", &v.name))
    }).collect()
}

/// As if one of that name was copied in the game, each roll at its weakest, so a
/// search from it finds the whole range. The version is the one its Lesser or
/// Greater says, else the one that reads like `effect`, a poe.ninja row's variant.
pub fn viscera_text(w: &World, name: &str, effect: Option<&str>) -> Option<String> {
    let all = w.kept::<VisceraFile>(|w| w.json("league/viscera.json"));
    let low = name.trim().to_lowercase();
    let word = [("lesser ", "Low"), ("greater ", "High")].into_iter().find(|x| low.starts_with(x.0));
    let plain = word.map_or(&*low, |x| low[x.0.len()..].trim_start());
    let v = all.viscera.iter().find(|v| v.name.to_lowercase() == plain && !v.tiers.is_empty())?;
    let labelled = |l: &str| v.tiers.iter().find(|t| t.label == l);
    let tier = word.and_then(|x| labelled(x.1)).or_else(|| {
        // Low, Med and High often read alike: a plain name among them is Med.
        let want = effect.filter(|e| !e.is_empty()).map(shape);
        let fits: Vec<&Tier> = v.tiers.iter().filter(|t| want.as_ref().is_none_or(|s| *s == shape(&t.text))).collect();
        let pool = if fits.is_empty() { v.tiers.iter().collect() } else { fits };
        pool.iter().find(|t| t.label == "Med").or(pool.first()).copied()
    })?;
    let lines = tier.text.split('\n').map(|l| weakest(w, l)).collect::<Vec<_>>().join("\n");
    Some(format!("Item Class: Viscera\n{name}\n--------\n{}\n--------\n{{ Implicit Modifier }}\n{lines}\n--------\nTake this to the Wickerman in a town or hideout to attach it.", v.slot))
}
/// An effect's first line without its numbers.
fn shape(text: &str) -> String {
    let line = re!(r"\+([\d(#])").replace_all(text.split('\n').next().unwrap_or(""), "$1").into_owned();
    plain(&re!(r"\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|-?\d+(?:\.\d+)?").replace_all(&line, "#"))
}
/// "(10-15)%" as an advanced copy has it, "10(10-15)%". The weaker end isn't
/// always the first: "(30-20)% reduced" is written best first.
fn weakest(w: &World, line: &str) -> String {
    let range = re!(r"(-?)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)");
    let ends = |last: bool| -> f64 { range.captures_iter(line).map(|c| c[if last { 3 } else { 2 }].parse::<f64>().unwrap_or(0.) * if c[1].is_empty() { 1. } else { -1. }).sum() };
    let matched = re!(r"\d+(?:\.\d+)?").replace_all(&range.replace_all(line, "#"), "#").into_owned();
    let better = w.data.stat_by_match(&matched).or_else(|| w.data.stat_by_match(&range.replace_all(line, "#"))).map_or(0., |(s, m)| s.better as i8 as f64 * if m.negate == Some(true) { -1. } else { 1. });
    let last = better * (ends(false) - ends(true)) > 0.;
    range.replace_all(line, |c: &regex::Captures| format!("{0}{1}({0}{2}-{0}{3})", &c[1], &c[if last { 3 } else { 2 }], &c[2], &c[3])).into_owned()
}

// ---- Templar Vaults ----

#[derive(Deserialize, Default)]
struct Vaults { source: String, read: String, vaults: Vec<Vault> }
#[derive(Deserialize)]
struct Vault { name: String, quadrant: String, bosses: Vec<String>, wiki: String, rewards: Vec<Reward> }
#[derive(Deserialize)]
struct Reward { text: String, #[serde(default)] rare: bool, #[serde(default)] items: Vec<Named>, qty: Option<f64>, note: Option<String> }
#[derive(Deserialize)]
struct Named { name: String, variant: Option<String> }
impl Vault {
    fn short(&self) -> &str { self.name.trim_end_matches(" Vault") }
    /// What a visit is worth, guessed: the best of four, a rare reward a tenth as
    /// likely, one without a price worth nothing.
    fn typical(&self, cx: &Cx) -> Option<f64> {
        let pool: Vec<(f64, f64)> = self.rewards.iter().map(|r| (r.price(cx).unwrap_or(0.), if r.rare { 0.1 } else { 1. })).collect();
        let total: f64 = pool.iter().map(|p| p.1).sum();
        if total == 0. || pool.iter().all(|p| p.0 == 0.) { return None }
        let mut values: Vec<f64> = pool.iter().map(|p| p.0).collect();
        values.sort_by(f64::total_cmp);
        values.dedup();
        let (mut worth, mut before) = (0., 0.);
        for x in values {
            let at_most = (pool.iter().filter(|p| p.0 <= x).map(|p| p.1).sum::<f64>() / total).powi(4);
            worth += x * (at_most - before);
            before = at_most;
        }
        Some(worth)
    }
}
impl Reward {
    /// One of several is their average.
    fn price(&self, cx: &Cx) -> Option<f64> {
        let each: Vec<f64> = self.items.iter().filter_map(|i| cx.price_of(&i.name, i.variant.as_deref())).collect();
        (!each.is_empty()).then(|| each.iter().sum::<f64>() / each.len() as f64 * self.qty.unwrap_or(1.))
    }
}
/// "Uber Sirus", "Sirus, Awakener of Worlds": "sirus".
fn boss_key(name: &str) -> String {
    let n = name.strip_prefix("Uber ").filter(|n| *n != "Elder").unwrap_or(name);
    n.strip_prefix("The ").unwrap_or(n).split(',').next().unwrap_or("").trim().to_lowercase()
}

pub fn vaults(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = plain(typed);
    let long = q.chars().count();
    if long < 3 { return vec![] }
    let all = w.kept::<Vaults>(|w| w.json("league/vaults.json"));
    if all.vaults.is_empty() { return vec![] }
    // A display case in a vault is labelled "Forbidden Reliquary", which is no item.
    let case = long >= 6 && ["forbidden reliquary", "forbidden reliquaries", "reliquary", "reliquaries"].iter().any(|r| r.starts_with(&q));
    let hit = if case || re!(r"^(?:(?:templar|memory) vaults?|vaul|vaults?)$").is_match(&q) { None } else {
        let named = |v: &&Vault| [&*v.name, v.short(), v.short().trim_end_matches("'s")].iter().any(|n| starts(n, typed));
        match all.vaults.iter().find(named).filter(|_| long >= 4) { None => return vec![], hit => hit }
    };
    let cx = &ask.cx;
    let mut order: Vec<(&Vault, Option<f64>)> = all.vaults.iter().map(|v| (v, v.typical(cx))).collect();
    order.sort_by(|a, b| b.1.unwrap_or(-1.).total_cmp(&a.1.unwrap_or(-1.)));
    let best = order[0].0.short();
    // The one searched for leads.
    order.sort_by_key(|v| hit.is_some_and(|h| !std::ptr::eq(h, v.0)));
    // A Nightmare map opens the vault of its bosses' quadrant.
    let maps: Vec<(String, Vec<String>)> = table(false, "nightmare");
    let opens = |v: &Vault| -> Vec<&str> {
        maps.iter().filter(|m| m.1.iter().find_map(|b| all.vaults.iter().find(|x| x.bosses.iter().any(|y| boss_key(y) == boss_key(b)))).is_some_and(|x| std::ptr::eq(x, v))).map(|m| &*m.0).collect()
    };
    let part = |(v, typical): &(&Vault, Option<f64>)| {
        let maps = opens(v);
        let from = format!("From {}{}", v.bosses.join(", "), if maps.is_empty() { String::new() } else { format!("; {} Nightmare maps", maps.join(" and ")) });
        let mut rewards: Vec<(&Reward, Option<f64>)> = v.rewards.iter().map(|r| (r, r.price(cx))).collect();
        rewards.sort_by(|a, b| b.1.unwrap_or(-1.).total_cmp(&a.1.unwrap_or(-1.)));
        let row = |(r, chaos): (&Reward, Option<f64>)| {
            let row = Row::new(format!("{}{}", r.text, if r.rare { " · rare" } else { "" }));
            let row = match chaos { Some(c) => row.chaos(c), None => row.value(r.note.as_deref().unwrap_or("varies")).dim() };
            match &r.items[..] { [one] => row.item(&one.name), _ => row }
        };
        let label = format!("{} · {}{}", v.name, v.quadrant, typical.map_or(String::new(), |t| format!(" · ~{} c typical", (t + 0.5).floor())));
        Section::rows(std::iter::once(Row::new(from).dim()).chain(rewards.into_iter().map(row)).collect()).label(label)
    };
    let sub = match hit { _ if case => "Forbidden Reliquary = a vault display case. Search the item on its label for its price.".into(), Some(v) => format!("{} · all four vaults' rewards", v.quadrant), None => format!("Best: {best} · take 1 of 4") };
    vec![Card::new("vaults", "Atlas", hit.map_or("Templar Vaults", |v| &v.name), sub, "fas fa-dungeon").title("Templar Vaults")
        .sections(order.iter().map(part))
        .section(Section::text(vec![
            "~ = estimated typical pick. GGG publishes no reward weights. You see 4 rewards and take 1; typical = the best of 4, \"rare\" rewards a tenth as likely, rewards poe.ninja can't price (uniques, most gems, Facetor's Lens) counted as nothing, so it's a floor. Gems priced at level 1.".into(),
            format!("Rewards from {}, read {}.", all.source, all.read),
        ]))
        .action(Action::url("poewiki", hit.map_or("https://www.poewiki.net/wiki/Templar_Vault", |v| &v.wiki)))]
}

// ---- Valdo maps ----

/// The text of a Valdo map with this reward and nothing else, as if copied.
pub fn valdo_text(reward: &str) -> String {
    format!("Item Class: Maps\nRarity: Rare\nValdo Map\nValdo Map\n--------\nReward: Foil {reward}\n--------\nItem Level: 83\n--------\nUnmodifiable\n--------\nFoil (Celestial Emerald)")
}
/// "valdo headhunter": a price check for maps that reward it, without owning one.
pub fn valdo(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let typed = one_line(typed);
    let Some(m) = re!(r"(?i)^valdo(?:'s)?(?:\s+maps?)?(?:\s+(.*))?$").captures(&typed) else { return vec![] };
    let rest = m.get(1).map_or("", |m| m.as_str().trim());
    let (group, icon) = ("Valdo map", "fas fa-map");
    if rest.chars().count() < 2 {
        return vec![Card::new("valdo-help", group, "Valdo map price check", "Type the reward: valdo headhunter", icon)
            .section(Section::line("Type a unique after \"valdo\" to price check Valdo maps that reward it. Your Map mods template hides listings with mods you set Not."))
            .action(Action::search("Type a reward", "valdo "))];
    }
    let mut seen = HashSet::new();
    let rewards = ask.cx.prices.list.items.iter().filter(|i| matches!(&*i.kind, "UniqueWeapon" | "UniqueArmour" | "UniqueAccessory" | "UniqueFlask" | "UniqueJewel") && seen.insert(&i.name));
    // The price check reads only what the game's data has.
    let mut hits: Vec<(u8, &str)> = rewards.filter_map(|i| Some((rank(&i.name, rest)?, &*i.name))).filter(|h| w.data.items_by_ref(Namespace::Unique, h.1).is_some_and(|l| !l.is_empty())).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| locale_cmp(a.1, b.1)));
    hits.into_iter().take(5).map(|(_, name)| {
        Card::new(format!("valdo:{name}"), group, format!("Valdo map: {name}"), "Price check Valdo maps with this reward", icon).tip(Tip::of(name))
            .section(Section::rows(vec![Row::new(name).chaos(ask.cx.price(name)).item(name)]))
            .section(Section::line("Opens a price check for Valdo maps that reward it. Your Map mods template hides listings with mods you set Not."))
            .action(Action::new("Price check", woke_search_rows::Does::PriceCheck(valdo_text(name))))
    }).collect()
}
