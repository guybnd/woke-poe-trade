//! A Chronicle of Atzoatl's open rooms, each with its own search filter
//! (special-items/temple.ts). PoE 1 only.
use crate::filters::types::*;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::ModifierType;

const ROOM: &str = "Has Room: ";
/// The boss room has no tier, but it's what a Temple is run for.
const APEX: &str = "Apex of Atzoatl";
/// IncursionRoom.Open.
const OPEN: f64 = 1.;

#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// As the copy shows it: "Cradle of Creation (Tier 3)".
    pub name: String,
    /// The stat it searches by.
    pub stat_ref: String,
    pub trade_ids: Vec<String>,
    pub chaos: Option<f64>,
    /// Its search filter; none for a room the search leaves out.
    pub row: Option<RowId>,
    /// Worth listing on its own: "My temple" ticks these.
    pub important: bool,
}
impl Room {
    /// Tier 3 is the usual, so it isn't said.
    pub fn short(&self) -> &str { self.name.strip_suffix(" (Tier 3)").unwrap_or(&self.name) }
}

fn open_rooms(item: &ParsedItem) -> Vec<Room> {
    item.new_mods.iter().flat_map(|m| &m.stats)
        .filter(|s| s.stat.ref_.starts_with(ROOM) && s.roll.as_ref().is_some_and(|r| r.value == OPEN))
        .map(|s| Room {
            name: s.translation.string.clone(), stat_ref: s.stat.ref_.clone(), trade_ids: s.stat.trade.ids.get("pseudo").unwrap_or_default().to_vec(), chaos: None, row: None, important: false,
        }).collect()
}
fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.is_empty() { None } else if v.len() % 2 == 1 { Some(v[mid]) } else { Some((v[mid - 1] + v[mid]) / 2.) }
}

/// The strip's rooms, priciest first: every Tier 3 room, the Apex, a lower room
/// at twice a usual Chronicle's price or more, and each other the search shows.
/// `all`: every room's price, whose median is what any Chronicle sells for.
pub fn rooms(item: &ParsedItem, stats: &[FilterOrGroup], price: impl Fn(&str) -> Option<f64>, all: Vec<f64>) -> Vec<Room> {
    let floor = median(all);
    let filter = |stat: &str| stats.iter().find_map(|s| match s {
        FilterOrGroup::Row(f) if f.stat_ref == stat && f.option == Some(OPEN) => Some(f),
        _ => None,
    });
    let mut out: Vec<Room> = open_rooms(item).into_iter().filter_map(|mut r| {
        r.chaos = price(&r.name);
        r.important = r.name.ends_with("(Tier 3)") || r.name == APEX || floor.zip(r.chaos).is_some_and(|(floor, c)| c >= floor * 2.);
        let row = filter(&r.stat_ref);
        r.row = row.map(|f| f.id);
        (r.important || row.is_some_and(|f| f.hidden.is_none())).then_some(r)
    }).collect();
    out.sort_by(|a, b| b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.)));
    out
}

/// The rooms ticked on the strip leave the list of rows.
pub fn mark(stats: &mut [FilterOrGroup], rooms: &[Room]) {
    for s in stats {
        if let FilterOrGroup::Row(f) = s { f.room_strip = rooms.iter().any(|r| r.row == Some(f.id)) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mine { On, Off, Mixed }

fn is_on(stats: &[FilterOrGroup], r: &Room) -> bool {
    r.row.is_some_and(|id| stats.iter().any(|s| s.head().id == id && !s.head().disabled))
}
/// My temple's box. A room the search leaves out isn't counted.
pub fn my_temple(stats: &[FilterOrGroup], rooms: &[Room]) -> Option<Mine> {
    let mine: Vec<bool> = rooms.iter().filter(|r| r.important && r.row.is_some()).map(|r| is_on(stats, r)).collect();
    if mine.is_empty() { return None }
    Some(match mine.iter().filter(|on| **on).count() { 0 => Mine::Off, n if n == mine.len() => Mine::On, _ => Mine::Mixed })
}
/// Ticks or clears every important room. True when one changed.
pub fn tick_mine(stats: &mut [FilterOrGroup], rooms: &[Room], on: bool) -> bool {
    let mut changed = false;
    for s in stats {
        let f = s.head_mut();
        if f.disabled == on && rooms.iter().any(|r| r.important && r.row == Some(f.id)) { f.disabled = !on; changed = true }
    }
    changed
}
/// The rooms "Search all ticked" asks for.
pub fn ticked<'a>(stats: &[FilterOrGroup], rooms: &'a [Room]) -> Vec<&'a Room> {
    rooms.iter().filter(|r| is_on(stats, r) && !r.trade_ids.is_empty()).collect()
}
/// These rooms open, as search filters of their own.
pub fn room_stats(rooms: &[&Room]) -> Vec<FilterOrGroup> {
    rooms.iter().map(|r| FilterOrGroup::Row(StatFilter { option: Some(OPEN), disabled: false, ..StatFilter::new(r.trade_ids.clone(), &r.stat_ref, &r.name, FilterTag::Type(ModifierType::Pseudo)) })).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn my_temples_box_and_the_ticked_rooms() {
        let row = |id, name: &str, off| FilterOrGroup::Row(StatFilter { id: RowId(id), option: Some(OPEN), disabled: off, ..StatFilter::new(vec!["pseudo.x".into()], name, name, FilterTag::Type(ModifierType::Pseudo)) });
        let mut stats = vec![row(1, "a", false), row(2, "b", true), row(3, "c", true)];
        let rooms: Vec<Room> = stats.iter().map(|s| Room { name: s.head().text.clone(), stat_ref: String::new(), trade_ids: vec!["pseudo.x".into()], chaos: None, row: Some(s.head().id), important: s.head().text != "c" }).collect();
        assert_eq!(my_temple(&stats, &rooms), Some(Mine::Mixed));
        assert!(tick_mine(&mut stats, &rooms, true) && !tick_mine(&mut stats, &rooms, true));
        assert_eq!((my_temple(&stats, &rooms), ticked(&stats, &rooms).len()), (Some(Mine::On), 2));
        assert_eq!(median(vec![3., 1., 2., 10.]), Some(2.5));
    }
}
