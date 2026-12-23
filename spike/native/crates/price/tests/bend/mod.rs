//! The changes `bend` in goldens/price/price-golden.ts makes, so that bodies
//! have every chip the other way and everything a player can add.
use woke_price::*;

fn added(n: u32, group: u32, kind: &str) -> AddedMod {
    let x = f64::from(n);
    let id = format!("{kind}.stat_{n}");
    AddedMod {
        stat_ref: format!("mod {n}"),
        group,
        kind: if kind == "pseudo" { AddedModKind::Pseudo } else { AddedModKind::Explicit },
        trade_id: if n % 2 == 1 { vec![id] } else { vec![id.clone(), format!("{id}0")] },
        min: (n % 3 != 0).then_some(x),
        max: (n % 4 == 0).then_some(x * 2.),
        weight: (n % 5 == 0).then_some(2.),
        disabled: n % 6 == 5,
    }
}

pub fn bend(f: &mut ItemFilters, stats: &mut [FilterOrGroup], how: usize) {
    let flip = |d: &mut bool| *d = how != 1 && !*d;
    if let Some(r) = &mut f.search_relaxed { flip(&mut r.disabled) }
    if let Some(r) = &mut f.rarity { flip(&mut r.disabled) }
    for n in [&mut f.linked_sockets, &mut f.white_sockets, &mut f.quality, &mut f.gem_level, &mut f.map_tier, &mut f.item_level,
        &mut f.required_level, &mut f.stack_size, &mut f.area_level, &mut f.sentinel_charge].into_iter().flatten() { flip(&mut n.disabled) }
    for s in [&mut f.not_catalysed, &mut f.mirrored, &mut f.split, &mut f.foil, &mut f.unidentified, &mut f.sanctified].into_iter().flatten() {
        flip(&mut s.disabled)
    }
    // Only a chip that is there flips, and this one is only there when on.
    f.imbued_gem = false;
    if let Some(r) = f.map_completion_reward.as_mut().filter(|r| r.disabled) { flip(&mut r.disabled) }
    if let Some(v) = &mut f.veiled { flip(&mut v.disabled) }
    if let Some(m) = &mut f.mageblood { flip(&mut m.disabled) }
    if let Some(p) = &mut f.picker { flip(&mut p.disabled) }
    f.influences.iter_mut().for_each(|i| i.disabled = !i.disabled);
    f.socket_colours.iter_mut().flatten().for_each(|c| c.disabled = !c.disabled);
    if let Some(s) = &mut f.search_exact.sub { s.disabled = true }
    if let Some(c) = &mut f.corrupted { c.search = if how == 1 { CorruptedSearch::Corrupted } else { CorruptedSearch::Any } }
    if let Some(r) = &mut f.rarity { r.value = if how == 1 { "rare" } else { "magic" }.into() }
    if let Some(v) = &mut f.foulborn { v.only = how == 1 }
    let t = &mut f.trade;
    t.offline = how == 1;
    t.online_in_league = how == 2;
    t.merchant_only = how == 3;
    t.listed = (how == 2).then(|| "1week".into());
    t.currency = [None, Some("divine"), Some("chaos_divine"), None][how].map(Into::into);
    t.collapse_listings = if how == 2 { Collapse::App } else { Collapse::Api };
    t.collapse_merchant = how != 2;
    match how {
        1 => f.added_mods = vec![added(1, 0, "explicit"), added(2, 0, "pseudo")],
        2 => {
            use AddedGroupType::*;
            f.added_groups = [Not, And, If, Count, Weight, Weight2, Count].into_iter().enumerate().map(|(id, kind)| AddedGroup {
                id: id as u32, kind, min: (id != 3).then_some(id as f64), max: (id == 5).then_some(9.),
            }).collect();
            f.added_mods = (0..16).map(|n| added(n + 1, n % 8, "explicit")).collect();
        }
        _ => f.template_not = vec![
            TemplateNotMod { stat_ref: "a".into(), trade_id: vec!["explicit.stat_1".into(), "explicit.stat_2".into()] },
            TemplateNotMod { stat_ref: "b".into(), trade_id: vec!["explicit.stat_3".into()] },
        ],
    }
    for (k, s) in stats.iter_mut().enumerate() {
        match s {
            FilterOrGroup::Group(g) => {
                g.meta.disabled = !g.meta.disabled;
                if let Some(first) = g.stats.first_mut() { first.disabled = !first.disabled }
            }
            FilterOrGroup::Row(r) => {
                r.disabled = (k + how) % 3 == 0;
                if let Some(roll) = &mut r.roll {
                    if (k + how) % 4 == 1 { roll.max = Some(roll.value) }
                    if (k + how) % 4 == 2 { roll.min = None }
                }
                if k % 5 == how && r.option.is_none() { r.not = true }
            }
        }
    }
}
