//! PoE 1's divination cards: a full set against what it turns into, and the
//! cards that drop in a map.
use super::*;
use crate::text::{fold_accents, letters_of, one_line, rank, small, starts};
use std::collections::HashMap;
use woke_core::data::Namespace;
use woke_net::js::num;
use woke_net::prices::cards::{CardDrops, CardText, one_in_text};
use woke_search_rows::{Row, Tip};

const CARD: &str = "DivinationCard";

// ---- sets ----

/// What a set turns into.
struct Reward { name: String, count: f64, variant: Option<String>, /** False when it has rolls no price follows: an implicit, an item level. */ priced: bool, /** A real item, not "Jewel" or "Currency". */ real: bool, text: String }
struct Set { stack: f64, reward: Option<Reward> }
struct Sets(HashMap<String, Set>);
/// Uniques worth what they rolled: poe.ninja's row isn't what a card gives.
const ROLLED: [&str; 18] = ["Watcher's Eye", "Forbidden Shako", "Elegant Hubris", "Glorious Vanity", "Lethal Pride", "Brutal Restraint", "Militant Faith", "Impossible Escape", "Thread of Hope", "Forbidden Flesh", "Forbidden Flame", "Sublime Vision", "Precursor's Emblem", "Skin of the Lords", "Grand Spectrum", "Megalomaniac", "Voices", "Split Personality"];

fn unsized_line(line: &str) -> String { re!(r"^<size:[0-9]+>\{(.*)\}$").replace(line.trim(), "$1").into_owned() }
/// Without its tags.
fn plain_line(line: &str) -> String {
    let line = unsized_line(line);
    let line = re!(r"<[A-Za-z0-9_:]+>\s*\{([^}]*)\}").replace_all(&line, "$1");
    re!(r"\[[^\]|]*\|([^\]]*)\]").replace_all(&line, "$1").trim().into()
}
fn reward(w: &World, text: &str) -> Option<Reward> {
    let lines: Vec<&str> = text.split('\n').collect();
    let first = unsized_line(lines[0]);
    let first = re!(r"^<([A-Za-z0-9_]+)>\s*\{([^}]*)\}$").captures(&first)?;
    let text = lines.iter().map(|l| plain_line(l)).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(", ");
    let real = |ns, name: &str| w.data.items_by_ref(ns, name).is_some_and(|l| !l.is_empty());
    let many = re!(r"^([0-9,]+)x (.+)$").captures(&first[2]);
    let count = many.as_ref().and_then(|m| m[1].replace(',', "").parse().ok()).unwrap_or(1.);
    let name = many.as_ref().map_or(&first[2], |m| m.get(2).map_or("", |m| m.as_str())).to_string();
    let rest: Vec<String> = lines[1..].iter().map(|l| plain_line(l)).collect();
    let ns = match &first[1] {
        "gemitem" => {
            let Some(gem) = re!(r"^Level ([0-9]+) (.+)$").captures(&name) else { return Some(Reward { name, count, variant: None, priced: false, real: false, text }) };
            let quality = |l: &str| re!(r"^Quality: \+([0-9]+)%$").captures(l).and_then(|m| m[1].parse::<u32>().ok());
            let q = match rest.iter().find_map(|l| quality(l)).unwrap_or(0) { 0 => String::new(), 16..=20 => "/20".into(), q => format!("/{q}") };
            let corrupted = rest.iter().any(|l| l == "Corrupted");
            let real = real(Namespace::Gem, &gem[2]);
            return Some(Reward { name: gem[2].into(), count, variant: Some(format!("{}{q}{}", &gem[1], if corrupted { "c" } else { "" })), priced: real && rest.iter().all(|l| l.starts_with("Quality: ") || l == "Corrupted"), real, text });
        }
        "uniqueitem" => Some(Namespace::Unique), "currencyitem" => Some(Namespace::Item), "divination" => Some(Namespace::DivinationCard), _ => None,
    };
    let real = ns.is_some_and(|ns| real(ns, &name));
    Some(Reward { count, variant: None, priced: real && rest.is_empty() && !ROLLED.contains(&&*name), real, text, name })
}

pub fn sets(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let all = w.kept(|w| {
        let tips: HashMap<String, CardText> = w.json("tips/items.json");
        // The file has other items too.
        let cards = w.data.items("\"namespace\":\"DIVINATION_CARD\"", &[]).into_iter().filter(|i| i.namespace == Namespace::DivinationCard).map(|i| i.ref_name);
        Sets(cards.filter_map(|n| { let t = tips.get(&n)?; let set = Set { stack: t.n.filter(|n| *n > 0.)?, reward: reward(w, t.d.as_deref().filter(|d| !d.is_empty())?) }; Some((n, set)) }).collect())
    });
    let cx = &ask.cx;
    let mut seen = std::collections::HashSet::new();
    let cards: Vec<(&str, &Set)> = cx.prices.list.items.iter().filter(|i| *i.kind == *CARD && seen.insert(&*i.name)).filter_map(|i| Some((&*i.name, all.0.get(&*i.name)?))).collect();
    let mut hits: Vec<(u8, &str, &Set)> = cards.iter().filter_map(|c| Some((rank(c.0, typed).filter(|r| *r < 2)?, c.0, c.1))).collect();
    // Most of the reward's name, so "div" doesn't list every currency card. A reward's cards together.
    let long = letters_of(typed) as f64;
    let mut gives: Vec<(&str, Vec<(&str, &Set)>)> = vec![];
    for c in &cards {
        let Some(r) = c.1.reward.as_ref().filter(|r| r.real && long >= r.name.encode_utf16().count() as f64 * 0.6 && rank(&r.name, typed) == Some(0)) else { continue };
        if hits.iter().any(|h| h.1 == c.0) { continue }
        match gives.iter_mut().find(|g| g.0 == r.name) { Some(g) => g.1.push(*c), None => gives.push((&r.name, vec![*c])) }
    }
    hits.extend(gives.into_iter().flat_map(|g| g.1).map(|c| (2, c.0, c.1)));
    hits.sort_by_key(|h| h.0);
    hits.into_iter().filter(|h| cx.price(h.1).is_some()).take(4).map(|h| set_card(h.1, h.2, cx)).collect()
}
fn set_card(name: &str, s: &Set, cx: &Cx) -> Card {
    let tip = Tip::of(name).kind(CARD);
    let each = cx.price(name);
    let set = each.map(|c| c * s.stack);
    let mut rows = vec![Row::new(format!("1 card (set of {})", num(s.stack))).chaos(each).tip(tip.clone()).bulk(), Row::new(format!("Full set: {} cards", num(s.stack))).chaos(set)];
    let worth = s.reward.as_ref().filter(|r| r.priced).and_then(|r| Some(cx.price_of(&r.name, r.variant.as_deref())? * r.count));
    if let Some(r) = &s.reward {
        let row = Row::new(format!("Reward: {}", r.text));
        let row = match worth { Some(c) => row.chaos(c), None => row.value(if r.priced { "No poe.ninja price" } else { "No fixed price" }).dim() };
        rows.push(if r.priced { row.item(&r.name) } else { row });
    }
    let mut verdict = "No price to compare".to_string();
    if let (Some(set), Some(worth)) = (set, worth) {
        let gain = worth - set;
        verdict = if gain.abs() < (worth * 0.03).max(5.) { "About even".into() } else if gain > 0. { format!("Turning in a set gains {}", cx.rates.price(gain)) } else { format!("Buying the reward is {} cheaper", cx.rates.price(-gain)) };
        rows.push(Row::new(&verdict).chaos(gain));
    }
    let sub = s.reward.as_ref().map_or_else(|| format!("Set of {}", num(s.stack)), |r| format!("{} × card → {}", num(s.stack), r.text));
    Card::new(format!("card:{name}"), "Div card sets", format!("{name}: {}", small(&verdict)), sub, "fas fa-layer-group").title(name).tip(tip)
        .section(Section::rows(rows)).section(Section::line("Prices are poe.ninja's. Card sets sell for a little more than single cards."))
        .actions(s.reward.as_ref().filter(|r| r.priced).map(|r| Action::search(format!("Look up {}", r.name), &r.name))).action(Action::url("poedb", db_page(false, name)))
}

// ---- by map ----

const SCRYING: &str = "woke-scrying";
const GROUP: &str = "Div cards by map";
const SITE: &str = "https://divicards-site.pages.dev";

pub fn by_map(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let on = (ask.cx.on)(SCRYING);
    let mut out = vec![];
    if on && letters_of(typed) >= 4 && (starts("Scrying", typed) || starts("Scry", typed)) {
        out.push(Card::new("scrying-window", GROUP, "Scrying", "Which map to scry, by the cards a Scrying Orb adds per map", "fas fa-eye").tip(Tip::of("Scrying Orb"))
            .section(Section::line("A Scrying Orb names a map. Used on a map on your Atlas, that map's own divination cards become the named map's. The Scrying window ranks maps by what that adds per map you run, with the orb's price from trade and a Buy link."))
            .action(Action::tool("Open Scrying", SCRYING)));
    }
    let q = one_line(&fold_accents(typed).to_lowercase());
    let q = re!(" m(a(p)?)?$").replace(&q, "");
    if q.encode_utf16().count() < 3 { return out }
    let drops = w.kept(|w| w.json::<CardDrops>("card-drops.json"));
    let mut maps: Vec<(u8, &str)> = drops.with_cards().filter_map(|m| {
        let label = fold_accents(label(m)).to_lowercase();
        Some((if label == q { 0 } else if label.starts_with(&*q) { 1 } else if q.encode_utf16().count() >= 4 && label.contains(&format!(" {q}")) { 2 } else { return None }, m))
    }).collect();
    maps.sort();
    out.extend(maps.into_iter().take(3).map(|m| map_card(w, &drops, m.1, on, &ask.cx)));
    out
}
fn label(map: &str) -> &str { map.strip_suffix(" Map").unwrap_or(map) }
/// A card's page on Divcord's site.
pub fn card_page(name: &str) -> String { format!("{SITE}/card/{}", re!("[^a-z0-9]+").replace_all(&name.to_lowercase(), "-").trim_matches('-')) }
fn map_card(w: &World, drops: &CardDrops, map: &str, scry: bool, cx: &Cx) -> Card {
    let (m, label) = (drops.of_map(map, |c| cx.price(c)), label(map));
    let about = m.average.map(|c| cx.rates.price(c));
    let rows = m.cards.iter().map(|(name, chaos, one_in)| {
        let row = Row::new(name).tip(Tip::of(name).kind(CARD));
        let row = match chaos { Some(c) => row.chaos(*c).bulk(), None => row.value("No price").dim() };
        match one_in { Some(n) => row.note(one_in_text(*n)), None => row }
    }).collect();
    let best = m.cards.first();
    let sub = best.map_or("No cards listed".into(), |b| format!("Best: {}{}{}", b.0, b.1.map_or(String::new(), |c| format!(" · {}", cx.rates.price(c))), about.as_ref().map_or(String::new(), |a| format!(" · about {a} per card"))));
    // Only a map an orb can name.
    let orb = scry && m.tier.is_some() && w.data.items_by_ref(Namespace::Area, label).is_some_and(|l| l.first().is_some_and(|i| i.trade_disc.is_some()));
    let page = best.map_or(format!("{SITE}/divcord"), |b| card_page(&b.0));
    Card::new(format!("map-cards:{map}"), GROUP, format!("{label}: {}", crate::text::count(m.cards.len(), "card")), sub, "fas fa-map").title(map).tip(Tip::of(map))
        .section(Section::rows(rows).label(format!("Cards in {label}{}", m.tier.map_or(String::new(), |t| format!(" (tier {t})")))))
        .sections(about.map(|a| Section::line(format!("About {a} per card from this map's list. 1 in N: how many of this map's own cards it takes, on average, to get that one."))))
        .section(Section::line("Sources: Divcord, weights from the Prohibited Library (by drop weight; cards from bosses and league content are not counted). Prices are poe.ninja's, per card."))
        .actions(best.map(|b| Action::search(format!("Look up {}", b.0), &b.0))).actions(orb.then(|| Action::open("Scry it", SCRYING, map))).action(Action::url("Divcord", page))
}
