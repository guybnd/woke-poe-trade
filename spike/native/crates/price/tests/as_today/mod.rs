//! What differs from today's app on purpose, taken out before a list is compared with it.
use woke_core::GameData;
use woke_core::parser::item::ParsedItem;
use woke_price::look::order::{Layout, Line, Shown, layout};
use woke_price::*;

fn rows(l: &Layout) -> Vec<usize> { l.lines.iter().filter_map(|x| match x { Line::Row { at, .. } => Some(*at), _ => None }).collect() }

/// Today's app folds a ticked line away with the hidden ones; here it stays, as it is searched.
/// Gives the lines with those unticked, for today's list, and how many they are. Each has to be
/// listed, unfaded, and the rest in the order it has without them.
pub fn fold_ticked(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup], shown: &Shown) -> (Vec<FilterOrGroup>, usize) {
    let real = layout(data, item, stats, shown);
    let tiles: Vec<usize> = real.tiles.iter().flat_map(|t| t.cells()).filter_map(|c| c.row).collect();
    let mut folded = stats.to_vec();
    let mut kept = vec![];
    for (i, s) in folded.iter_mut().enumerate() {
        let row = match s { FilterOrGroup::Row(f) => f, FilterOrGroup::Group(g) => &mut g.meta };
        if row.disabled || row.hidden.is_none() || tiles.contains(&i) || look::order::is_header_box(row) { continue }
        assert!(real.lines.contains(&Line::Row { at: i, faded: false }), "a ticked line is out of sight: {}", row.text);
        row.disabled = true;
        kept.push(i);
    }
    let rest: Vec<usize> = rows(&real).into_iter().filter(|i| !kept.contains(i)).collect();
    assert_eq!(rest, rows(&layout(data, item, &folded, shown)), "the other lines moved");
    (folded, kept.len())
}
