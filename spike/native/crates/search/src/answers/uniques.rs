//! "unique crossbow", "chase weapons", "boots under 1 div", "uniques lvl 30".
use super::*;
use super::classes::{Class, asked};
use super::pool::{Bases, same_category};
use crate::text::plain;
use std::collections::HashMap;
use woke_core::data::Namespace;
use woke_net::js::num;
use woke_net::prices::list::Item;
use woke_net::related::locale_cmp;
use woke_net::related::tips::{Poe2Unique, UniqueTip};
use woke_search_rows::{Row, SortBy};

pub struct Unique { pub name: String, pub base: String, /** Of its base: "Body Armour". */ pub category: String, icon: Option<String> }
/// Each once, on its plain base.
pub struct Uniques(pub Vec<Unique>);
impl Uniques {
    pub fn of(w: &World) -> std::sync::Arc<Uniques> { w.kept(Uniques::read) }
    fn read(w: &World) -> Uniques {
        let (mut category, mut uniques) = (HashMap::new(), vec![]);
        for i in w.data.items("\"namespace\":\"", &[]) {
            match i.namespace {
                Namespace::Item => if let Some(c) = &i.craftable { category.insert(i.ref_name, same_category(c.category.as_str()).into_owned()); },
                Namespace::Unique => uniques.push(i),
                _ => {}
            }
        }
        let (mut at, mut out) = (HashMap::<String, usize>::new(), Vec::<Unique>::new());
        for i in uniques {
            // The data's placeholder for one that isn't in the game yet.
            let Some(base) = i.unique.map(|u| u.base).filter(|_| i.ref_name != "INCOMPLETE") else { continue };
            let Some(category) = category.get(&base).cloned() else { continue };
            let icon = Some(i.icon).filter(|i| super::gear::is_web(i));
            match at.get(&i.ref_name) {
                None => { at.insert(i.ref_name.clone(), out.len()); out.push(Unique { name: i.ref_name, base, category, icon }) }
                Some(n) => if re!("^(Runeforged|Runemastered) ").is_match(&out[*n].base) { let had = &mut out[*n]; *had = Unique { name: i.ref_name, base, category, icon: icon.or(had.icon.take()) } }
            }
        }
        Uniques(out)
    }
}
/// The level one can be worn at: its own, the lowest of its versions, else its base's.
fn level(w: &World, u: &Unique) -> Option<f64> {
    struct Levels(HashMap<String, f64>);
    let all = w.kept(|w| {
        #[derive(Default, serde::Deserialize)]
        struct File { uniques: HashMap<String, Poe2Unique> }
        Levels(if w.poe2 { w.json::<File>("poe2/uniques.json").uniques.into_iter().filter_map(|(n, u)| Some((n, u.level?))).collect() }
            else { w.json::<HashMap<String, UniqueTip>>("tips/uniques.json").into_iter().filter_map(|(n, u)| Some((n, u.v.iter().filter_map(|v| v.l).min_by(f64::total_cmp)?))).collect() })
    });
    all.0.get(&u.name).copied().or_else(|| Bases::of(w).worn_at(&u.base))
}

const MOST: usize = 30;
fn row(u: &Unique, cx: &Cx) -> Row { Row::new(&u.name).item(&u.name).chaos(cx.price(&u.name)).note(&u.base) }
fn picture<'a>(list: impl IntoIterator<Item = &'a &'a Unique>) -> String { list.into_iter().find_map(|u| u.icon.clone()).unwrap_or("fas fa-gem".into()) }
pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> { find(w, &plain(typed), &ask.cx).into_iter().collect() }
fn find(w: &World, q: &str, cx: &Cx) -> Option<Card> {
    if q.encode_utf16().count() < 4 { return None }
    // "leveling uniques" is up to level 30.
    if let Some(m) = re!(r"^level(?:l)?ing(?: (.+))?$").captures(q) { return by_level(w, m.get(1).map_or("", |m| m.as_str()), 30., cx) }
    if let Some(m) = re!(r"^(?:(.+?) )?(?:lvl|level|lv) ?([0-9]{1,3})(?: (.+))?$").captures(q) && m.get(1).is_some() != m.get(3).is_some() {
        let cap: f64 = m[2].parse().unwrap_or(0.);
        if (1. ..=100.).contains(&cap) { return by_level(w, m.get(1).or(m.get(3)).map_or("", |m| m.as_str()), cap, cx) }
    }
    if let Some(m) = re!(r"^(?:chase|top|priciest|most expensive|best)(?: (uniques?|weapons?|armou?rs?|jewell?ery|accessor(?:y|ies)|jewels?|flasks?|charms?))?$").captures(q) { return chase(m.get(1).map_or("", |m| m.as_str()), cx) }
    let all = Uniques::of(w);
    let of = |class: Option<&'static Class>| -> Vec<&Unique> { all.0.iter().filter(|u| class.is_none_or(|c| c.has(&u.category))).collect() };
    if let Some(m) = re!(r"^(.+?) (?:under|below|less than|for less than|for under|<|<=|max|up to) ?(.+)$").captures(q) {
        let what = asked(&m[1], cx.poe2);
        if what.class.is_none() && !what.bare { return None }
        let said = sums::amount(cx, &m[2]).filter(|a| a.to.is_none())?;
        let cap = said.n * if said.of == "Chaos Orb" { 1. } else { cx.price(&said.of).filter(|p| *p != 0.)? };
        let hits: Vec<&Unique> = of(what.class).into_iter().filter(|u| cx.price(&u.name).is_some_and(|p| p <= cap)).collect();
        return list(format!("uniques:under:{}:{}", what.class.map_or("all", |c| c.label), num(cap)), format!("{} under {}", named(what.class), m[2].trim()), hits, cx, None);
    }
    let what = asked(q, cx.poe2);
    let class = what.class.filter(|_| what.unique)?;
    list(format!("uniques:class:{}", class.label), named(Some(class)), of(Some(class)), cx, Some(format!("Add a price for the ones you can afford: \"{} under 1 div\".", class.first())))
}
fn named(class: Option<&Class>) -> String { class.map_or("Uniques".into(), |c| format!("Unique {}", c.label.to_lowercase())) }
fn list(id: String, name: String, mut hits: Vec<&Unique>, cx: &Cx, hint: Option<String>) -> Option<Card> {
    hits.sort_by(|a, b| cx.price(&b.name).unwrap_or(-1.).total_cmp(&cx.price(&a.name).unwrap_or(-1.)).then_with(|| locale_cmp(&a.name, &b.name)));
    if hits.is_empty() { return None }
    let shown = &hits[..hits.len().min(MOST)];
    Some(Card::new(id, "Uniques", name, format!("{} · priciest first", hits.len()), picture(shown))
        .section(Section::rows(shown.iter().map(|u| row(u, cx)).collect()))
        .sections((hits.len() > MOST).then(|| Section::line(format!("And {} more.", hits.len() - MOST))))
        .sections(hint.map(Section::line)))
}
fn by_level(w: &World, class: &str, cap: f64, cx: &Cx) -> Option<Card> {
    let what = asked(class, cx.poe2);
    if what.class.is_none() && !what.bare && !class.trim().is_empty() { return None }
    let all = Uniques::of(w);
    let mut hits: Vec<(f64, &Unique)> = all.0.iter().filter(|u| what.class.is_none_or(|c| c.has(&u.category))).filter_map(|u| Some((level(w, u)?, u))).filter(|h| h.0 <= cap).collect();
    if hits.is_empty() { return None }
    let price = |u: &Unique| cx.price(&u.name).unwrap_or(f64::INFINITY);
    hits.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| price(a.1).total_cmp(&price(b.1))).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
    let shown = &hits[..hits.len().min(MOST)];
    let cap = num(cap);
    Some(Card::new(format!("uniques:level:{}:{cap}", what.class.map_or("all", |c| c.label)), "Uniques", format!("{} up to level {cap}", named(what.class)), format!("{} · lowest level first", hits.len()), picture(&shown.iter().map(|h| h.1).collect::<Vec<_>>()))
        .section(Section::rows(shown.iter().map(|(l, u)| row(u, cx).note(format!("{} · lv {}", u.base, num(*l)))).collect()))
        .sections((hits.len() > MOST).then(|| Section::line(format!("And {} more: add a slot (\"boots lvl {cap}\").", hits.len() - MOST)))))
}

/// The league's dearest, by kind.
fn chase(word: &str, cx: &Cx) -> Option<Card> {
    const KINDS: [(&str, &str, &[&str]); 6] = [("uniques", "All", &[]), ("weapons", "Weapons", &["UniqueWeapon"]), ("armour", "Armour", &["UniqueArmour"]), ("jewellery", "Jewellery", &["UniqueAccessory"]), ("jewels", "Jewels", &["UniqueJewel"]), ("flasks", "Flasks", &["UniqueFlask", "UniqueCharm"])];
    let at = match word { "" | "unique" | "uniques" => 0, w if w.starts_with("weapon") => 1, w if w.starts_with("arm") => 2, w if w.starts_with("jewell") || w.starts_with("jewelery") || w.starts_with("accessor") => 3, w if w.starts_with("jewel") => 4, _ => 5 };
    let (key, label, types) = KINDS[at];
    // The plain one is the price of a name; else its cheapest.
    let (mut seen, mut best) = (HashMap::<&str, usize>::new(), Vec::<&Item>::new());
    for i in cx.prices.list.items.iter().filter(|i| i.kind.starts_with("Unique") && i.held.is_none() && i.chaos > 0. && (types.is_empty() || types.contains(&&*i.kind))) {
        match seen.get(&*i.name) {
            None => { seen.insert(&i.name, best.len()); best.push(i) }
            Some(n) => { let had = best[*n]; if (i.variant.is_empty() && !had.variant.is_empty()) || (i.variant == had.variant && i.chaos < had.chaos) { best[*n] = i } }
        }
    }
    best.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    best.truncate(15);
    if best.is_empty() { return None }
    let (name, title) = if at == 0 { ("Chase uniques".into(), "Priciest uniques".into()) } else { (format!("Chase {}", label.to_lowercase()), format!("Priciest unique {}", label.to_lowercase())) };
    Some(Card::new(format!("uniques:chase:{key}"), "Uniques", name, format!("top {} · this league", best.len()), "fas fa-crown").title(title)
        .section(Section::rows(best.iter().map(|i| Row::new(&*i.name).item(&*i.name).chaos(i.chaos)).collect()).sort(KINDS.iter().enumerate().map(|(n, k)| SortBy::new(k.1, format!("chase {}", k.0), n == at)).collect())))
}
