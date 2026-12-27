//! Stats looked up by reference text, and the rows made of them
//! (TypeScript's pseudo/utils.ts).

use super::types::*;
use crate::Error;
use woke_core::data::{GameData, Stat, StatGroupResolver, StatOrGroup};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::stats::resolve_group;

pub fn find_by_ref(data: &GameData, name: &str, kind: ModifierType, category: Option<&ItemCategory>) -> Option<Stat> {
    let stat = match data.stat_by_ref(name)? {
        StatOrGroup::Stat(stat) => *stat,
        StatOrGroup::Group(group) => match group.resolve {
            StatGroupResolver::Select { .. } | StatGroupResolver::TrivialMerge => {
                resolve_group(group, "", kind, category, None)?
            }
            _ => return None,
        },
    };
    stat.trade.ids.has(kind.as_str()).then_some(stat)
}

pub fn by_ref(data: &GameData, name: &str, kind: ModifierType, category: Option<&ItemCategory>) -> Result<Stat, Error> {
    find_by_ref(data, name, kind, category).ok_or(Error("a stat the data doesn't have"))
}

pub fn pseudo_by_ref(data: &GameData, name: &str) -> Result<Stat, Error> {
    data.pseudo_stat_by_ref(name).ok_or(Error("a pseudo stat the data doesn't have"))
}

pub fn ids_of(stat: &Stat, kind: ModifierType) -> Vec<String> {
    stat.trade.ids.get(kind.as_str()).unwrap_or_default().to_vec()
}

pub fn first_wording(stat: &Stat) -> String {
    stat.matchers.first().map(|m| m.string.clone()).unwrap_or_default()
}

/// A ticked row that asks for items without the stat.
pub fn not_row(stat: &Stat, kind: ModifierType, negated: bool) -> StatFilter {
    let text = stat.matchers.iter().find(|m| m.negates() == negated).map(|m| m.string.clone());
    let mut row = StatFilter::new(
        ids_of(stat, kind),
        stat.ref_.as_str(),
        text.unwrap_or_else(|| first_wording(stat)),
        FilterTag::Type(kind),
    );
    row.not = true;
    row
}

/// The switch row of a group ("Not", "Count (1)").
pub fn group_row(kind: GroupKind, disabled: bool) -> StatFilter {
    let (id, text) = match kind {
        GroupKind::One => ("item.count_one_group", "Count (1)"),
        _ => ("item.not_group", "Not"),
    };
    StatFilter { disabled, ..StatFilter::new(vec![id.into()], text, text, FilterTag::FilterGroup) }
}
