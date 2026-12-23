//! A Mercenary Warrant's skills and supports (TypeScript's mercenary.ts).

use super::properties::{Prop, prop_row};
use crate::Error;
use crate::filters::resolve::{by_ref, first_wording, group_row, ids_of};
use crate::filters::stat_filters::Env;
use crate::filters::types::*;
use std::sync::Arc;
use woke_core::data::{Mercenary, MercenaryBuild, Stat};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierType::Pseudo, StatRoll};
use woke_core::parser::stats::ParsedStat;

/// Skills that spoil a build.
fn bad_skills(build: &str) -> &'static [&'static str] {
    match build {
        "Kineticist" => &["Kinetic Bolt"],
        "Manyshot" => &["Icicle Rain"],
        "Combatant" => &["Wild Strike", "Spectral Helix"],
        _ => &[],
    }
}

fn gem(env: &Env, name: &str) -> Result<Stat, Error> {
    by_ref(env.data, name, Pseudo, Some(&ItemCategory::MercenaryWarrant))
}
fn info(stat: &Stat) -> Result<&Mercenary, Error> {
    stat.mercenary.as_ref().ok_or(Error("a mercenary's gem without its data"))
}
fn tier(stat: &Stat) -> u32 {
    stat.mercenary.as_ref().and_then(|m| m.tier).unwrap_or(0)
}
fn is_last_of_family(stat: &Stat) -> bool {
    stat.mod_family.as_ref().and_then(|f| f.last()) == Some(&stat.ref_)
}

fn skill_row(env: &Env, stat: &Stat, kind: &str, bad: &[&str]) -> Result<StatFilter, Error> {
    let tag = match kind {
        _ if bad.contains(&stat.ref_.as_str()) => FilterTag::Brick,
        "primary" => FilterTag::MercenaryPrimary,
        "secondary" => FilterTag::MercenarySecondary,
        _ => FilterTag::MercenaryUtility,
    };
    let mut row = StatFilter::new(ids_of(stat, Pseudo), stat.ref_.as_str(), first_wording(stat), tag);
    row.id = env.new_id();
    row.mercenary = Some(MercenaryRow { icon: info(stat)?.icon.clone(), tier: None, max_tier: false });
    row.disabled = true;
    Ok(row)
}

fn support_row(env: &Env, ids: Vec<String>, canon: &Stat) -> StatFilter {
    let mut row = StatFilter::new(ids, canon.ref_.as_str(), first_wording(canon), FilterTag::MercenarySupport);
    row.id = env.new_id();
    row.disabled = true;
    row
}

pub fn rows(env: &Env) -> Result<Vec<FilterOrGroup>, Error> {
    let item = env.item;
    let warrant = item.mercenary_build.as_ref().ok_or(Error("a warrant without its build"))?;
    let Some(MercenaryBuild::Skills { skills }) = &warrant.mercenary_build else {
        return Err(Error("a build without its skills"));
    };
    let groups = item.mercenary_skills.as_deref().ok_or(Error("a warrant without skills"))?;
    let bad = bad_skills(&warrant.ref_name);
    let mut out = Vec::new();
    for group in groups {
        let (skill, supports) = group.split_first().ok_or(Error("a mercenary's empty skill"))?;
        let kind = skills.iter().find(|s| s.name == skill.stat.ref_).ok_or(Error("a skill its build lacks"))?;
        let head = skill_row(env, &skill.stat, &kind.kind, bad)?;
        out.push(skill_group(env, skill, supports, &kind.kind, head)?);
    }

    let mut meta = group_row(GroupKind::Not, true);
    meta.id = env.new_id();
    let mut missing = Vec::new();
    for skill in skills {
        if groups.iter().any(|g| g.first().is_some_and(|s| s.stat.ref_ == skill.name)) {
            continue;
        }
        let mut row = skill_row(env, &gem(env, &skill.name)?, &skill.kind, bad)?;
        row.disabled = row.tag != FilterTag::Brick;
        meta.disabled &= row.disabled;
        missing.push(row);
    }
    out.push(FilterOrGroup::Group(FilterGroup { kind: GroupKind::Not, expanded: false, meta, stats: missing }));
    Ok(out)
}

fn skill_group(
    env: &Env,
    skill: &ParsedStat,
    all: &[ParsedStat],
    kind: &str,
    mut head: StatFilter,
) -> Result<FilterOrGroup, Error> {
    let mut supports: Vec<&Arc<Stat>> = Vec::new();
    for support in all {
        let gem = info(&support.stat)?;
        if gem.synthetic_family != Some(true) || gem.tier == Some(3) {
            supports.push(&support.stat);
        }
    }
    if supports.is_empty() {
        if kind == "primary" && all.is_empty() {
            head.hidden = Some("filters.mercenary_primary_no_support");
        }
        return Ok(FilterOrGroup::Row(head));
    }
    // Tier 4 goes at the very end.
    supports.sort_by_key(|s| std::cmp::Reverse(tier(s) & 3));

    let mut families: Vec<Vec<Arc<Stat>>> = Vec::new();
    for name in info(&skill.stat)?.supports.iter().flatten() {
        let stat = gem(env, name)?;
        families.push(match &stat.mod_family {
            Some(family) => family.iter().map(|n| gem(env, n).map(Arc::new)).collect::<Result<_, _>>()?,
            None => vec![Arc::new(stat)],
        });
    }
    let six_link = supports.len() == 5 && !families.is_empty();
    let mut stats = Vec::new();
    if six_link {
        let best = supports.iter().filter(|s| tier(s) >= 3 || is_last_of_family(s)).count();
        let roll = StatRoll { value: best as f64, min: 0.0, max: 5.0 };
        let mut row = prop_row(env, Prop::new("6-Link", "item.mercenary_6link", Some(roll), false), 0.0)?;
        row.families = families.clone();
        stats.push(row);
    }
    for support in supports {
        let own = tier(support);
        let mut ids = Vec::new();
        match support.mod_family.as_ref().filter(|_| own != 3) {
            None => ids = ids_of(support, Pseudo),
            // This tier or any better one.
            Some(family) => {
                for name in family {
                    let stat = gem(env, name)?;
                    if info(&stat)?.tier.is_some_and(|t| t >= own) {
                        ids.extend(ids_of(&stat, Pseudo));
                    }
                }
            }
        }
        let canon = info(support)?.canonical.as_deref().map(|name| gem(env, name)).transpose()?;
        let mut row = support_row(env, ids, canon.as_ref().unwrap_or(support));
        let max_tier = own >= 3 || is_last_of_family(support);
        row.mercenary = Some(MercenaryRow { icon: None, tier: Some(f64::from(own)), max_tier });
        // Required.
        row.option = Some(1.0);
        stats.push(row);
    }
    if six_link {
        for family in &families {
            let first = family.first().ok_or(Error("an empty support family"))?;
            let canonical = info(first)?.canonical.as_ref();
            let linked = all.iter().any(|s| match canonical {
                Some(name) => s.stat.mercenary.as_ref().and_then(|m| m.canonical.as_ref()) == Some(name),
                None => s.stat.ref_ == first.ref_,
            });
            if linked {
                continue;
            }
            let canon = match canonical {
                Some(name) => family.iter().find(|s| s.ref_ == *name).ok_or(Error("a family without its own name"))?,
                None => first,
            };
            let ids = family.iter().flat_map(|s| ids_of(s, Pseudo)).collect();
            let mut row = support_row(env, ids, canon);
            row.not = true;
            stats.push(row);
        }
    }
    Ok(FilterOrGroup::Group(FilterGroup { kind: GroupKind::Mercenary, expanded: false, meta: head, stats }))
}
