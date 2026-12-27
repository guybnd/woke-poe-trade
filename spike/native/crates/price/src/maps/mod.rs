//! The map sections of the price check, without their drawing: Map mods'
//! verdict and juice, what a map's trade search asks for, PoE 2's waystones,
//! tablets and logbooks, and Valdo maps.
pub mod board;
pub mod catalog;
pub mod check;
pub mod plan;
pub mod poe2;
pub mod settings;
pub mod shared;
pub mod strip;
pub mod tablet;
pub mod token;
pub mod valdo;
pub mod waystones;

use crate::filters::types::{FilterOrGroup, RowId};
use crate::look::order::{Layout, Line, Shown, layout};
use std::collections::HashSet;
use woke_core::parser::item::ParsedItem;
use woke_core::{GameData, js};

/// A number as JavaScript writes one.
pub fn num(x: f64) -> String {
    if x == 0. { "0".into() } else { format!("{x}") }
}
/// "1 mod", "2 mods".
pub fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
fn rounded(x: f64) -> f64 { js::round(x) }

/// Any, Has or Not: what the search does with a mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State { Any, Has, Not }
impl State {
    pub const ALL: [State; 3] = [State::Any, State::Has, State::Not];
    pub fn label(self) -> &'static str {
        match self { State::Any => "Any", State::Has => "Has", State::Not => "Not" }
    }
    pub fn next(self) -> State {
        match self { State::Any => State::Has, State::Has => State::Not, State::Not => State::Any }
    }
}

/// The list without the rows the strips above it stand for.
pub fn layout_without(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup], shown: &Shown, owned: &HashSet<RowId>) -> Layout {
    if owned.is_empty() { return layout(data, item, stats, shown) }
    let kept: Vec<usize> = (0..stats.len()).filter(|&i| !matches!(&stats[i], FilterOrGroup::Row(f) if owned.contains(&f.id))).collect();
    let rows: Vec<FilterOrGroup> = kept.iter().map(|&i| stats[i].clone()).collect();
    let mut l = layout(data, item, &rows, shown);
    for cell in l.tiles.iter_mut().flat_map(|t| &mut t.groups).flatten() { cell.row = cell.row.map(|r| kept[r]) }
    for at in &mut l.chips { *at = kept[*at] }
    l.nested = l.nested.iter().map(|&at| kept[at]).collect();
    for line in &mut l.lines {
        match line {
            Line::Row { at, .. } => *at = kept[*at],
            Line::Heading { empty, .. } => *empty = empty.map(|e| kept[e]),
            Line::Separator => {}
        }
    }
    l
}
