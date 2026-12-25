//! PoE 1: what pays to flip, and what a map mod gives.
use super::*;
use crate::text::{letters_of, plain, rank, starts};
use crate::world::Ordered;
use serde::Deserialize;
use std::collections::HashSet;
use woke_net::js::num;
use woke_net::prices::flips::{FAMILIES, Family, Flip, RANGE_NOTE, Settings, TATTOOS, TRIBES, Tribe, best, flip, short, tribe_of};
use woke_net::related::locale_cmp;
use woke_search_rows::{Cell, Row, Table, TableRow, Tip};

// ---- flips ----

const FLIPS: &str = "woke-scarab-flip";
fn signed(chaos: f64, cx: &Cx) -> String {
    match chaos { 0. => cx.rates.price(0.), c => format!("{}{}", if c > 0. { "+" } else { "−" }, cx.rates.price(c.abs())) }
}
fn open_flips(card: Card, cx: &Cx) -> Card { card.actions((cx.on)(FLIPS).then(|| Action::tool("Open Flips", FLIPS))) }

/// "flips", a Tattoo tribe, or something that can be flipped.
pub fn flips(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let cx = &ask.cx;
    let q = typed.trim().to_lowercase();
    let items = &cx.prices.list.items;
    if letters_of(&q) < 3 || items.is_empty() { return vec![] }
    let Some(widget) = (cx.tool)(FLIPS) else { return vec![] };
    let s = Settings::read(&widget);
    if matches!(&*q, "flip" | "flips" | "best flip" | "flipping") { return vec![best_card(&s, cx)] }
    if matches!(&*q, "tattoo" | "tattoos" | "tattoo flip" | "tattoo tribes") { return tribe_card(&s, None, cx).into_iter().collect() }
    let name = q.strip_suffix(" tattoos").or(q.strip_suffix(" tattoo")).unwrap_or(&q);
    let tribe = TRIBES.iter().map(|t| t.0).find(|t| t.to_lowercase() == name).and_then(|t| tribe_card(&s, Some(t), cx));
    let mut seen = HashSet::new();
    let mut hits: Vec<(u8, &str, &Family)> = items.iter().filter_map(|i| {
        let r = rank(&i.name, typed).filter(|r| *r < 2)?;
        let f = Family::of(i)?;
        seen.insert(&*i.name).then_some((r, &*i.name, f))
    }).collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| locale_cmp(a.1, b.1)));
    tribe.into_iter().chain(hits.into_iter().take(3).filter_map(|h| item_card(h.2, h.1, &s, cx))).collect()
}
fn doubt(f: &Family, s: &Settings) -> Option<&'static str> { f.doubt.filter(|_| f.id != TATTOOS || !s.has_own(f)) }

fn item_card(f: &Family, name: &str, s: &Settings, cx: &Cx) -> Option<Card> {
    let mut lines: Vec<(Row, Option<f64>)> = vec![];
    for way in f.ways {
        let made = |label: String, each: f64| (Row::new(label).value(format!("{} each{}", signed(each, cx), if each > 0. { "" } else { ", not worth it" })), Some(each));
        let line = match flip(f, *way, &cx.prices.list.items, s) {
            Some(Flip::Made(rows)) => rows.into_iter().find(|r| r.name == name).map(|r| made(r.into.map_or(way.label().into(), |to| format!("{} to {}", way.label(), short(&to))), r.each)),
            Some(Flip::Range(rows)) => rows.into_iter().find(|r| r.name == name).map(|r| (Row::new(way.label()).value(format!("costs {}, gives back {} to {}", cx.rates.price(r.cost), cx.rates.price(r.low), cx.rates.price(r.high))), None)),
            Some(Flip::Tribes(rows)) => rows.iter().find(|t| Some(t.name) == tribe_of(name)).and_then(|t| Some(made(way.label().into(), t.makes(t.tattoos.iter().find(|t| t.name == name)?.chaos)))),
            Some(Flip::NoCost) => { let woke_net::prices::flips::Way::Harvest(colour) = way else { continue }; Some((Row::new(way.label()).value(format!("no {colour} lifeforce price yet")).dim(), None)) }
            None => None,
        };
        lines.extend(line);
    }
    let first = lines.first()?;
    let said = |r: &Row| format!("{} {}", r.label.to_lowercase(), r.value.as_deref().unwrap_or(""));
    let range = s.only_range(f);
    let pays = lines.iter().filter(|l| l.1.is_some_and(|e| e > 0.)).fold(None, |top: Option<&(Row, Option<f64>)>, l| if top.is_none_or(|t| l.1 > t.1) { Some(l) } else { top });
    let sub = pays.map_or_else(|| if range { said(&first.0) } else { "not worth flipping now".into() }, |l| said(&l.0));
    let tip = Tip::of(name).kind(f.kind);
    let card = Card::new(format!("flip:{name}"), "Flips", format!("Flip {name}"), format!("{}: {sub}", f.label), "fas fa-recycle").title(name).tip(tip.clone())
        .section(Section::rows(vec![Row::new("Price").tip(tip).chaos(cx.price(name)).bulk()]))
        .section(Section::rows(lines.into_iter().map(|l| l.0).collect()).label(if range { "One recipe" } else { "Profit per item put in" }))
        .sections(if range { Some(RANGE_NOTE) } else { doubt(f, s) }.map(Section::line));
    Some(open_flips(card, cx))
}
fn best_card(s: &Settings, cx: &Cx) -> Card {
    let card = |sub: String| Card::new("flip:best", "Flips", "Best flip right now", sub, "fas fa-recycle");
    let card = match best(&cx.prices.list.items, s) {
        None => card("Nothing is worth flipping right now".into()).section(Section::line("No flip makes a profit at today's prices.")),
        Some(b) => {
            let tip = Tip::of(&b.name).kind(b.family.kind);
            card(format!("{}: {}, {} each", b.name, b.way.label().to_lowercase(), signed(b.each, cx))).tip(tip.clone())
                .section(Section::rows(vec![Row::new(b.family.label).value(b.way.label()), Row::new("Buy").tip(tip).chaos(cx.price(&b.name)).bulk(), Row::new("Profit per item").value(signed(b.each, cx))]))
                .section(Section::line("By profit per item. The Flips panel also weighs how much trades a day."))
        }
    };
    open_flips(card, cx)
}
/// Every tribe, the best first, or one with its Tattoos.
fn tribe_card(s: &Settings, only: Option<&str>, cx: &Cx) -> Option<Card> {
    let f = FAMILIES.iter().find(|f| f.id == TATTOOS)?;
    let Flip::Tribes(rows) = flip(f, f.ways[0], &cx.prices.list.items, s)? else { return None };
    let line = |t: &Tribe| {
        let flip = t.each.map_or("no traded Tattoo to put in".into(), |e| format!("3 for 1 {} each", signed(e, cx)));
        format!("average {}, {flip}{}", cx.rates.price(t.average), match t.unpriced() { 0 => String::new(), n => format!(", {n} unpriced") })
    };
    let one = only.map(|o| rows.iter().find(|t| t.name == o));
    let top = match one { Some(one) => one?, None => rows.first()? };
    let (name, sub, list) = if one.is_some() {
        let rows = top.tattoos.iter().map(|t| { let r = Row::new(short(&t.name)).tip(Tip::of(&t.name).kind(f.kind)); if t.priced { r.chaos(t.chaos).bulk() } else { r.value("no price").dim() } }).collect();
        (format!("{} Tattoos", top.name), line(top), Section::rows(rows).label(format!("{} Tattoos", top.name)))
    } else { ("Tattoo tribes".into(), format!("Top: {}, {}", top.name, line(top)), Section::rows(rows.iter().map(|t| Row::new(t.name).value(line(t))).collect()).label("Average Tattoo and 3 for 1, per tribe")) };
    let notes = std::iter::once("3 Tattoos of one tribe vendor for 1 random Tattoo of that tribe.").chain(doubt(f, s)).map(String::from).collect();
    Some(open_flips(Card::new(format!("flip:tattoos:{}", only.unwrap_or("all")), "Flips", name, sub, "fas fa-recycle").section(list).section(Section::text(notes)), cx))
}

// ---- what map mods give ----

const MAP_MODS: &str = "woke-map-mods";
/// `t`: the tiers it's on. `d`, `r`, `p`: Atlas Drops, rarity, pack size. `m`: a T17 mod's more currency, maps and so on.
#[derive(Clone, Deserialize)]
struct Mod { n: String, t: Vec<String>, lines: Vec<String>, d: f64, r: f64, p: f64, #[serde(default)] m: Ordered<f64> }
#[derive(Default, Deserialize)]
struct Bonuses { mods: Vec<Mod> }
fn more(kind: &str) -> &str { match kind { "currency" => "Currency", "maps" => "Maps", "threads" => "Threads", "divCards" => "Div Cards", "scarabs" => "Scarabs", k => k } }
impl Mod {
    fn gives(&self) -> String { [format!("{}% Atlas Drops", num(self.d)), format!("{}% rarity", num(self.r)), format!("{}% pack size", num(self.p))].into_iter().chain(self.m.iter().map(|(k, p)| format!("{}% more {}", num(*p), more(k)))).collect::<Vec<_>>().join(" · ") }
    fn tiers(&self) -> String { self.t.iter().map(|t| match &**t { "low" => "low tier", "mid" => "mid tier", "top" => "top tier", "t17" => "T17", t => t }).collect::<Vec<_>>().join(", ") }
}

pub fn map_bonus(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    const CARDS: usize = 3;
    let q = plain(typed);
    if letters_of(&q) < 4 { return vec![] }
    let card = |id: String, name: String, sub: String| Card::new(id, "Atlas", name, sub, "fas fa-map").actions((ask.cx.on)(MAP_MODS).then(|| Action::tool("Open Map mods", MAP_MODS))).action(Action::url("poedb: T17 map mods", "https://poedb.tw/us/Maps_uber_tier"));
    if re!(r"^(?:map goal|(?:map )?(?:farming goal|farm goal|farm(?:ing)? (?:currency|maps?|threads?)|atlas drops?|what does atlas drops? do\??))$").is_match(&q) {
        let rows = |l: &[(&str, &str)]| Section::rows(l.iter().map(|(l, v)| Row::new(*l).value(*v)).collect());
        return vec![card("map-goal".into(), "Map farming goal".into(), "Currency: Rarity, Pack size, More Currency · Maps & Threads: Atlas Drops, More Maps, More Threads".into())
            .section(rows(&[("Item Rarity", "better currency drops"), ("Pack size", "more of everything"), ("More Currency (T17)", "more currency items")]).label("Farming currency"))
            .section(rows(&[("Atlas Drops", "more Maps, Threads, league resources"), ("More Maps, More Threads (T17)", "more of each"), ("Pack size", "more of everything")]).label("Farming maps and Threads"))
            .section(Section::text(vec!["In 3.30 Atlas Drops replaced Item Quantity on map mods. It raises Maps, Threads and league resources found (Splinters, Hiveblood, Lifeforce), not currency, and also counts as Item Rarity.".into(),
                "Pick your goal with Farming on any map's Trade search in the price check: the numbers that matter start on. It also sets the Planner's goal.".into()]))
            .action(Action::url("Patch notes: poedb", "https://poedb.tw/us/Version_3.30.0"))];
    }
    let all = w.kept(|w| w.json::<Bonuses>("map-bonuses.json"));
    let asked = re!(r"^(?:map mods? (?:with |for )?)?more (currency|maps?|threads?|div(?:ination)? cards|scarabs)(?: map)?(?: mods?)?$").captures(&q).or_else(|| re!(r"^(currency|maps?|threads?|div(?:ination)? cards|scarabs) map mods?$").captures(&q));
    if let Some(m) = asked {
        const MOST: usize = 24;
        let kind = match &m[1] { "map" => "maps", "thread" => "threads", "div cards" | "divination cards" => "divCards", k => k };
        let mut mods: Vec<(f64, &Mod)> = all.mods.iter().filter_map(|m| Some((*m.m.get(kind).filter(|p| **p > 0.)?, m))).collect();
        mods.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| locale_cmp(&a.1.n, &b.1.n)));
        let Some(top) = mods.first() else { return vec![] };
        let of = more(kind);
        let rows = mods.iter().take(MOST).map(|(p, m)| TableRow::new(vec![Cell::sub(format!("{} ({})", m.n, m.tiers()), Some(m.lines.join(" · "))), format!("+{}%", num(*p)).into()])).collect();
        return vec![card(format!("map-bonus:{kind}"), format!("Map mods with more {of}"), format!("{} mods, best {} +{}%", mods.len(), top.1.n, num(top.0)))
            .section(Section::table(Table::new(&["Mod", &format!("More {of}")], rows))).section(Section::line("Only T17 mods give a more-X bonus. Every map mod also adds Atlas Drops, rarity and pack size."))];
    }
    // "map mod" asks for them; without it only an affix's whole name does.
    let of_mods = re!(r"\b(?:map )?mods?\b");
    let asked = of_mods.is_match(&q);
    let rest = crate::text::one_line(&of_mods.replace_all(&q, " "));
    if letters_of(&rest) < 3 { return vec![] }
    let mod_card = |id: String, name: String, mods: &[&Mod]| {
        const MOST: usize = 12;
        let sub = if let [one] = mods { one.gives() } else { format!("{} versions", mods.len()) };
        card(id, name, sub).sections(mods.iter().take(MOST).map(|m| Section::text(m.lines.iter().cloned().chain([m.gives()]).collect()).label(format!("{} · {}", m.n, m.tiers()))))
    };
    let mut names: Vec<(&str, Vec<&Mod>)> = vec![];
    for m in all.mods.iter().filter(|m| if asked { starts(&m.n, &rest) } else { m.n.to_lowercase() == rest }) {
        match names.iter_mut().find(|n| n.0 == m.n) { Some(n) => n.1.push(m), None => names.push((&m.n, vec![m])) }
    }
    if !names.is_empty() { return names.into_iter().take(CARDS).map(|(n, m)| mod_card(format!("map-bonus:name:{n}"), format!("Map mod: {n}"), &m)).collect() }
    if !asked { return vec![] }
    let hits: Vec<&Mod> = all.mods.iter().filter(|m| m.lines.iter().any(|l| l.to_lowercase().contains(&rest))).collect();
    if hits.is_empty() { vec![] } else { vec![mod_card(format!("map-bonus:text:{rest}"), format!("Map mods with \"{rest}\""), &hits)] }
}
