//! What Strictness and prices don't decide, in one list by page (always-on.ts).
use crate::{edit, names};
use std::collections::HashMap;
use woke_loot::Str;
use woke_loot::cats::{Cat, Kind, Mode};
use woke_loot::currency::{Currency, STEP_NAMES};
use woke_loot::js;
use woke_loot::rows::Row;

/// Why a row is here: a section's own default, something you set, the least a
/// row shows at, or a page or section with steps of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason { Default, Mine, Floor, Steps }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reset { Mode, Step, Min, Supply, OffBy, Rulers }
#[derive(Debug, Clone, PartialEq)]
pub enum Is { Section, Step, Other }
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub is: Is,
    /// Of the settings: an item, a section or a page.
    pub key: Str,
    pub name: Str,
    pub item: bool,
    pub cat: Option<Cat>,
    pub kind: Kind,
    pub why: String,
    pub step: Option<u8>,
    pub reset: Option<Reset>,
    /// Its page can be opened from here.
    pub open: bool,
    pub reason: Reason,
    pub art: Str,
    pub count: Option<usize>,
}
impl Line {
    /// Yours to reset.
    pub fn mine(&self) -> bool { self.reset.is_some() }
    pub fn id(&self) -> String { format!("{:?}-{:?}-{}", self.is, self.reset, self.key) }
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lists { pub shown: Vec<Line>, pub hidden: Vec<Line>, pub steps: Vec<Line> }
impl Lists {
    pub fn count(&self, hidden: bool) -> usize { if hidden { self.hidden.len() } else { self.shown.len() + self.steps.len() } }
    pub fn mine(&self, hidden: bool) -> usize { let n = |l: &[Line]| l.iter().filter(|r| r.mine()).count(); if hidden { n(&self.hidden) } else { n(&self.shown) + n(&self.steps) } }
}

const REST: [(Cat, &str, &str); 8] = [
    (Cat::Sgveil, "Veiled mods", "Vermillion Ring"), (Cat::Sgmods, "League mods", "Two-Toned Boots"), (Cat::Sgvar, "Fractured, corrupted and enchanted", "Onyx Amulet"),
    (Cat::Sginfl, "Influenced gear", "Hubris Circlet"), (Cat::Sgclass, "Rare item kinds", "Fishing Rod"), (Cat::Sgshroud, "Enshrouded items", "Enshrouded Quiver"), (Cat::Sgidol, "Idols", "Minor Idol"),
    (Cat::Flasklife, "Life and mana flasks", "Divine Life Flask"),
];
/// A section's name and art, those without a page of their own too.
pub fn section(cat: Cat) -> (&'static str, &'static str) {
    names::section(cat).map(|s| (s.name, s.art)).or_else(|| REST.iter().find(|r| r.0 == cat).map(|r| (r.1, r.2))).unwrap_or((cat.as_str(), cat.as_str()))
}
/// What a row's section is called: Special gear and flask rows have one too.
pub fn section_name(cat: Cat, poe2: bool) -> &'static str {
    names::sections(cat.kind(), poe2).and_then(|s| s.iter().find(|s| s.cat == cat)).map(|s| s.name).or_else(|| REST.iter().find(|r| r.0 == cat).map(|r| r.1)).unwrap_or("Other")
}
/// The pages in the rail's order, and the art of each.
pub const PAGES: [(Kind, &str); 11] = [
    (Kind::Currency, "Chaos Orb"), (Kind::Gold, "Gold"), (Kind::Fragments, "Fragment of the Phoenix"), (Kind::Cards, "The Doctor"), (Kind::League, "Expedition Logbook"), (Kind::Uniques, "Headhunter"),
    (Kind::Gems, "Enlighten Support"), (Kind::Maps, "Map"), (Kind::Jewels, "Large Cluster Jewel"), (Kind::Flasks, "Divine Life Flask"), (Kind::Special, ""),
];
pub fn page_label(kind: Kind) -> &'static str { if kind == Kind::Special { "Special gear" } else { names::short_name(kind) } }
/// A section this game shows (sectionInGame). Today's Always on page doesn't
/// ask, and lists both games' sections in each.
pub fn in_game(cat: Cat, poe2: bool) -> bool {
    let two = cat.as_str().ends_with('2');
    if poe2 { two || matches!(cat.kind(), Kind::Uniques | Kind::Gold) } else { !two }
}
fn some(n: usize, w: &str) -> String { format!("{n} {w}{}", if n == 1 { "" } else { "s" }) }
fn art_of(r: Option<&Row>, name: &Str) -> Str { r.and_then(|r| r.bt.clone().or_else(|| r.bts.as_ref()?.first().cloned())).unwrap_or_else(|| name.clone()) }

pub fn lists(c: &Currency, rows: &[Row], poe2: bool) -> Lists {
    let by: HashMap<&str, &Row> = rows.iter().map(|r| (r.name.as_str(), r)).collect();
    let mut count: HashMap<Cat, usize> = HashMap::new();
    for r in rows { *count.entry(r.cat).or_default() += 1 }
    let sections = |mode: Mode| -> Vec<Line> {
        Cat::ALL.iter().copied().filter(|x| c.mode(*x) == mode && x.kind() != Kind::Special && (in_game(*x, poe2) || count.contains_key(x) || c.cat_mode.contains_key(x.as_str()))).map(|x| {
            let mine = c.cat_mode.contains_key(x.as_str());
            let n = count.get(&x).copied();
            let what = if mode == Mode::Always { "Always" } else { "Hide" };
            let (name, art) = section(x);
            let why = format!("{}{}", if mine { format!("You set this section {what}") } else { format!("{what} by default") }, n.map(|n| format!(" · {}", some(n, "item"))).unwrap_or_default());
            Line { is: Is::Section, key: x.as_str().into(), name: name.into(), item: false, cat: Some(x), kind: x.kind(), why, step: None, reset: mine.then_some(Reset::Mode), open: true, reason: if mine { Reason::Mine } else { Reason::Default }, art: art.into(), count: n }
        }).collect()
    };
    let (mut own, mut hid) = (vec![], vec![]);
    for (name, e) in &c.items {
        let row = by.get(name.as_str()).copied();
        let cat = row.map(|r| r.cat);
        let kind = cat.map_or(Kind::Currency, Cat::kind);
        let add = |list: &mut Vec<Line>, is: Is, why: String, step: Option<u8>, reset: Reset| list.push(Line {
            is, key: name.clone(), name: name.clone(), item: true, cat, kind, why, step, reset: Some(reset), open: cat.is_some() && kind != Kind::Special, reason: Reason::Mine, art: art_of(row, name), count: None,
        });
        // A step of its own wins over everything else on the row.
        match e.step {
            Some(0) => { add(&mut hid, Is::Step, "You hid it: its step is Hidden".into(), None, Reset::Step); continue }
            Some(s) => { add(&mut own, Is::Step, format!("You set its step: {}", STEP_NAMES[s as usize]), Some(s), Reset::Step); continue }
            None => {}
        }
        let off = cat.is_some_and(|x| c.mode(x) == Mode::Off);
        if let Some(m) = e.min { add(&mut own, Is::Other, "Collecting: every stack".into(), Some(m), Reset::Min) }
        // Under a hidden section a supply only shows at 1, every stack.
        if let Some(s) = e.supply.filter(|s| !off || *s == 1.) { add(&mut own, Is::Other, if s == 1. { "Always show (pinned): every stack".into() } else { format!("Supply: from {}", js::num(s)) }, Some(1), Reset::Supply) }
    }
    // The least a row shows at, one line a section.
    let mut floors: Vec<(Cat, u8, Vec<&Row>)> = vec![];
    for r in rows {
        let e = c.items.get(&r.name);
        let Some(f) = r.floor.filter(|f| *f > 0) else { continue };
        if e.is_some_and(|e| e.price.is_some() || e.step.is_some() || e.min.is_some()) || c.mode(r.cat) == Mode::Off { continue }
        match floors.iter_mut().find(|x| x.0 == r.cat) { Some(x) => x.2.push(r), None => floors.push((r.cat, f, vec![r])) }
    }
    let mut always = sections(Mode::Always);
    let floors = floors.into_iter().filter_map(|(cat, step, rows)| {
        let one = (rows.len() == 1).then(|| rows[0]);
        // A section that's Always has its row already: the floor goes on that one.
        if let Some(s) = always.iter_mut().find(|s| one.is_none() && s.cat == Some(cat)) {
            let all = count.get(&cat) == Some(&rows.len());
            s.why += &format!(" · {}at least {}", if all { String::new() } else { format!("{} ", some(rows.len(), "row")) }, STEP_NAMES[step as usize]);
            if all { s.step = Some(step) }
            return None;
        }
        let (name, art) = section(cat);
        let why = format!("Shows at least {}{}, even with that step turned off{}", STEP_NAMES[step as usize], if rows.iter().all(|r| r.floor_to == Some(4)) { " up to Very strict" } else { "" }, if one.is_some() { String::new() } else { format!(" · {}", some(rows.len(), "row")) });
        Some(Line { is: Is::Other, key: cat.as_str().into(), name: one.map_or(name.into(), |r| r.name.clone()), item: one.is_some(), cat: Some(cat), kind: cat.kind(), why, step: Some(step), reset: None, open: cat.kind() != Kind::Special, reason: Reason::Floor, art: one.map_or(art.into(), |r| art_of(Some(r), &r.name)), count: one.is_none().then_some(rows.len()) })
    }).collect::<Vec<_>>();
    // Pages and sections with steps or a ruler of their own.
    let steps_line = |key: &Str, why: String, reset: Reset| -> Option<Line> {
        // Gold is a page and a section: today's app names it as the section.
        let cat = Cat::parse(key);
        let kind = match cat { Some(x) => x.kind(), None => Kind::parse(key)? };
        let (name, art) = cat.map_or_else(|| (format!("{} page", page_label(kind)), PAGES.iter().find(|p| p.0 == kind).map_or("", |p| p.1)), |x| (section(x).0.to_string(), section(x).1));
        Some(Line { is: Is::Other, key: key.clone(), name: name.into(), item: false, cat, kind, why, step: None, reset: Some(reset), open: kind != Kind::Special, reason: Reason::Steps, art: art.into(), count: None })
    };
    let word = |s: &u8| ["", "Small", "Normal", "Decent", "Big"].get(*s as usize).copied().unwrap_or_default();
    let mut steps: Vec<Line> = c.off_by.iter().filter(|(k, _)| k.as_str() != "all").filter_map(|(k, l)| {
        steps_line(k, if l.is_empty() { "Custom steps: all on".into() } else { format!("Custom steps: {} off", l.iter().map(word).collect::<Vec<_>>().join(", ")) }, Reset::OffBy)
    }).chain(c.rulers.keys().filter_map(|k| steps_line(k, "Custom step prices".into(), Reset::Rulers))).collect();
    let sorted = |mut l: Vec<Line>| { l.sort_by(|a, b| js::locale_cmp(&a.name, &b.name)); l };
    steps = sorted(steps);
    Lists { shown: [sorted(always), sorted(floors), sorted(own)].concat(), hidden: [sorted(sections(Mode::Off)), sorted(hid)].concat(), steps }
}
/// By the page they live on, in the rail's order; only yours, and with `q` in the name.
pub fn by_page<'a>(lines: &'a [Line], only: bool, q: &str) -> Vec<(Kind, &'static str, Vec<&'a Line>)> {
    let q = q.trim().to_lowercase();
    PAGES.iter().map(|(kind, art)| (*kind, *art, lines.iter().filter(|l| l.kind == *kind && (!only || l.mine()) && (q.is_empty() || l.name.to_lowercase().contains(&q))).collect::<Vec<_>>())).filter(|p| !p.2.is_empty()).collect()
}
/// Back to what Strictness and prices decide.
pub fn reset(c: &mut Currency, l: &Line) {
    let Some(what) = l.reset else { return };
    match what {
        Reset::OffBy => edit::set_off(c, &l.key, None),
        Reset::Rulers => edit::set_ruler(c, &l.key, None),
        Reset::Mode => { c.cat_mode.shift_remove(&l.key); }
        Reset::Step | Reset::Min | Reset::Supply => {
            let mut e = c.items.get(&l.key).cloned().unwrap_or_default();
            match what { Reset::Step => e.step = None, Reset::Min => e.min = None, _ => e.supply = None }
            edit::set_item(&mut c.items, &l.key, Some(e));
        }
    }
}
pub fn set_step(c: &mut Currency, item: &str, step: u8) {
    let e = woke_loot::currency::ItemEdit { step: Some(step), ..c.items.get(item).cloned().unwrap_or_default() };
    edit::set_item(&mut c.items, item, Some(e));
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::currency::ItemEdit;
    use woke_loot::tuning::Game;
    #[test]
    fn what_you_set_is_yours() {
        let mut c = Currency::defaults(Game::Poe1);
        let start = lists(&c, &[], false);
        assert!(start.shown.iter().all(|l| l.reason == Reason::Default && !l.mine()) && start.hidden.is_empty());
        assert!(start.shown.iter().any(|l| l.key == "uniqchase") && !start.shown.iter().any(|l| l.key == "gemsup2"));
        edit::set_mode(&mut c, Cat::Oils, Mode::Always);
        edit::set_mode(&mut c, Cat::Orbs, Mode::Off);
        set_step(&mut c, "Chaos Orb", 0);
        set_step(&mut c, "Exalted Orb", 4);
        edit::set_item(&mut c.items, "Orb of Chance", Some(ItemEdit { min: Some(2), supply: Some(5.), ..ItemEdit::default() }));
        edit::set_off(&mut c, "currency", Some(vec![1, 2]));
        let l = lists(&c, &[], false);
        assert_eq!((l.mine(false), l.mine(true)), (5, 2));
        assert_eq!(l.steps[0].why, "Custom steps: Small, Normal off");
        assert_eq!(l.steps[0].name, "Currency page");
        assert_eq!(l.shown.iter().filter(|x| x.item).map(|x| x.why.as_str()).collect::<Vec<_>>(), ["You set its step: Big", "Collecting: every stack", "Supply: from 5"]);
        assert_eq!(by_page(&l.shown, true, "")[0].2.len(), 4);
        assert_eq!(by_page(&l.shown, false, "chance")[0].2.len(), 2);
        for x in l.shown.iter().chain(&l.hidden).chain(&l.steps) { reset(&mut c, x) }
        assert_eq!(lists(&c, &[], false), start);
    }
}
