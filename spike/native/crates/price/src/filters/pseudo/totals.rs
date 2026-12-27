//! Rows that total several mods, as the trade site's pseudo stats do
//! (TypeScript's pseudo/index.ts).

use super::rules::{CHAOS_TOTAL, Rule, rules};
use super::small::times;
use crate::Error;
use crate::filters::stat_filters::{Ctx, row_of};
use crate::filters::types::{RowId, StatFilter};
use std::sync::{Arc, LazyLock};
use woke_core::data::{GameData, Stat};
use woke_core::parser::item::ItemRarity;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatSource};

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(rules);

/// PoE 2's refs drop PoE 1's leading "+", so a rule's wording matches either there.
pub fn same_ref(rule: &str, ref_: &str, poe2: bool) -> bool {
    rule == ref_ || (poe2 && rule.strip_prefix('+') == Some(ref_))
}

/// What adds up to a total: each mod's ref and how many times it counts.
pub fn rule_parts(pseudo_ref: &str, poe2: bool) -> Option<Vec<(&'static str, f64)>> {
    let rule = RULES.iter().find(|r| same_ref(r.pseudo, pseudo_ref, poe2))?;
    Some(rule.parts.iter().filter(|p| !(poe2 && p.poe1)).map(|p| (p.ref_, p.multiplier)).collect())
}

fn rule_stat(data: &GameData, ref_: &str) -> Option<Stat> {
    data.pseudo_stat_by_ref(ref_).or_else(|| {
        // PoE 2's data lacks some of PoE 1's totals, and words some without the "+".
        let bare = ref_.strip_prefix('+').filter(|_| data.is_poe2())?;
        data.pseudo_stat_by_ref(bare).filter(|s| s.trade.ids.has("pseudo"))
    })
}


fn value(row: &StatFilter) -> f64 {
    row.roll.as_ref().map_or(f64::NAN, |r| r.value)
}

pub fn add_totals(ctx: &mut Ctx) -> Result<(), Error> {
    let env = ctx.env;
    let poe2 = env.data.is_poe2();
    let unique = env.item.rarity == Some(ItemRarity::Unique);
    let mut groups: Vec<(&str, RowId)> = Vec::new();
    let mut applied: Vec<&Rule> = Vec::new();

    for rule in RULES.iter() {
        let mut sources: Vec<StatSource> = Vec::new();
        for line in &ctx.lines {
            let counts = |p: &&super::rules::Part| same_ref(p.ref_, &line.stat.ref_, poe2) && !(poe2 && p.poe1);
            let Some(part) = rule.parts.iter().find(counts) else { continue };
            for source in &line.sources {
                let roll = source.contributes.ok_or(Error("a total's mod without a number"))?;
                sources.push(StatSource { contributes: Some(times(roll, part.multiplier)), ..source.clone() });
            }
        }
        if sources.is_empty() {
            continue;
        }
        let has = |ref_| sources.iter().any(|s| same_ref(ref_, &s.stat.stat.ref_, poe2));
        if rule.parts.iter().any(|p| p.required && !has(p.ref_)) {
            continue;
        }
        if unique {
            let counted = |s: &&StatSource| env.item.is_corrupted || s.modifier.info.kind == ModifierType::Explicit;
            if sources.iter().filter(counted).count() < 2 {
                continue;
            }
        }
        let Some(stat) = rule_stat(env.data, rule.pseudo) else { continue };
        let calc = StatCalculated { stat: Arc::new(stat), kind: ModifierType::Pseudo, sources };
        let mut row = row_of(env, &calc, ctx.range)?;
        row.disabled = !rule.ticked;
        if rule.pseudo == CHAOS_TOTAL {
            if let [only] = &calc.sources[..]
                && only.modifier.info.kind == ModifierType::Crafted
            {
                row.hidden = Some("filters.hide_crafted_chaos");
            } else {
                row.disabled = false;
            }
        }
        let id = row.id;
        ctx.filters.push(row);
        applied.push(rule);
        if let Some(replaces) = rule.replaces {
            ctx.filters.retain(|f| !groups.contains(&(replaces, f.id)));
        }
        if let Some(group) = rule.group {
            groups.push((group, id));
        }
    }

    ctx.lines.retain(|line| {
        !applied.iter().flat_map(|rule| &rule.parts).any(|p| {
            same_ref(p.ref_, &line.stat.ref_, poe2) && !(poe2 && p.poe1) && (!p.keep || !unique)
        })
    });

    // Highest first; equal ones keep their order.
    let sorted = |ctx: &Ctx, name: &str| -> Vec<(RowId, f64)> {
        let mut rows: Vec<_> =
            ctx.filters.iter().filter(|f| groups.contains(&(name, f.id))).map(|f| (f.id, value(f))).collect();
        rows.sort_by(|a, b| b.1.total_cmp(&a.1));
        rows
    };
    // Of the three elements only the highest has a row, and only when it stands out.
    let elements = sorted(ctx, "to_x_ele_res");
    if let Some(&(top, best)) = elements.first() {
        let stands_out = elements.get(1).is_none_or(|second| second.1 != best);
        ctx.filters.retain(|f| !groups.contains(&("to_x_ele_res", f.id)) || (stands_out && f.id == top));
        if let Some(row) = ctx.filters.iter_mut().find(|f| f.id == top) {
            row.hidden = Some("filters.hide_ele_res");
        }
    }

    if let [a, b, c] = sorted(ctx, "to_x_attr")[..] {
        let to_all = groups.iter().any(|g| g.0 == "to_all_attrs");
        if to_all && a.1 == b.1 && a.1 == c.1 {
            ctx.filters.retain(|f| !groups.contains(&("to_x_attr", f.id)));
            return Ok(());
        }
        ctx.filters.retain(|f| !groups.contains(&("to_all_attrs", f.id)));
        if c.1 / a.1 < 0.3 {
            let level = b.1 == c.1;
            let why = if level { "hide_attr_same_2nd_n_3rd" } else { "hide_attr_smallest_total" };
            for row in &mut ctx.filters {
                if row.id == c.0 || (level && row.id == b.0) {
                    row.hidden = Some(why);
                }
            }
        }
    }
    Ok(())
}
