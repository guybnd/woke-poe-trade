//! Cluster jewels: a resistance line as a total, and where each notable sits
//! (TypeScript's cluster-res.ts and cluster-type/spots.ts).

use super::small::times;
use crate::Error;
use crate::filters::notable_order::NOTABLE_ORDER;
use crate::filters::resolve::pseudo_by_ref;
use crate::filters::stat_filters::{Ctx, all_fractured, row_of};
use crate::filters::types::*;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::Arc;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatSource};

/// Resistance lines, their trade ids and how much of the total each counts for.
const LINES: [(&str, &str, f64); 4] = [
    ("Added Small Passive Skills also grant: +#% to Fire Resistance", "explicit.stat_1790411851", 1.0),
    ("Added Small Passive Skills also grant: +#% to Cold Resistance", "explicit.stat_2709692542", 1.0),
    ("Added Small Passive Skills also grant: +#% to Lightning Resistance", "explicit.stat_2250780084", 1.0),
    ("Added Small Passive Skills also grant: +#% to all Elemental Resistances", "explicit.stat_2669029667", 3.0),
];

fn counts_for(row: &StatFilter) -> Option<f64> {
    LINES.iter().find(|l| l.0 == row.stat_ref).map(|l| l.2)
}

/// The line search id, scaled so its own number is compared with the total.
fn scaled_id(l: &(&str, &str, f64)) -> String {
    if l.2 == 1.0 { l.1.to_owned() } else { format!("{{div_by_{}}}{}", l.2, l.1) }
}
/// A row made here: "any one of these lines".
pub fn is_resistance_total(f: &StatFilter) -> bool {
    let elements = LINES.iter().filter(|l| l.2 == 1.0).map(scaled_id);
    f.is_kind(ModifierType::Pseudo) && (LINES.iter().map(scaled_id).eq(f.trade_id.iter().cloned()) || elements.eq(f.trade_id.iter().cloned()))
}

/// A Fire jewel is priced with the Cold and Lightning ones. The site's totals
/// don't count these lines, so the row searches "any one of them".
pub fn add_resistance_total(ctx: &mut Ctx) -> Result<(), Error> {
    let fractured_item = ctx.env.item.is_fractured;
    // An uncorrupted fractured mod is listed as explicit and as fractured: once
    // each, preferring the explicit copy.
    let mut lines: Vec<usize> = Vec::new();
    for (i, row) in ctx.filters.iter().enumerate() {
        let explicit = row.is_kind(ModifierType::Explicit);
        if !(explicit || row.is_kind(ModifierType::Fractured))
            || counts_for(row).is_none()
            || (fractured_item && all_fractured(&row.sources))
        {
            continue;
        }
        match lines.iter_mut().find(|at| ctx.filters[**at].stat_ref == row.stat_ref) {
            Some(at) if explicit => *at = i,
            Some(_) => {}
            None => lines.push(i),
        }
    }
    let (singles, all): (Vec<usize>, Vec<usize>) =
        lines.iter().partition(|&&i| counts_for(&ctx.filters[i]) == Some(1.0));
    let elements = LINES.iter().filter(|l| l.2 == 1.0).map(|l| l.1.to_owned());

    match (&singles[..], &all[..]) {
        // They can't be summed logged out: any one element, and the all-res line.
        (&[single], &[all]) => {
            let plain = &ctx.filters[single];
            if plain.sources.len() != 1 || plain.roll.is_none() {
                return Ok(());
            }
            let any = StatFilter {
                id: ctx.env.new_id(),
                text: "Added Small Passive Skills also grant: +#% to Fire, Cold or Lightning Resistance".into(),
                tag: FilterTag::Type(ModifierType::Pseudo),
                trade_id: elements.collect(),
                disabled: false,
                ..plain.clone()
            };
            ctx.filters[all].disabled = false;
            ctx.filters[single] = any;
        }
        (&[at], &[]) | (&[], &[at]) => {
            let plain = &ctx.filters[at];
            let (Some(n), [source]) = (counts_for(plain), &plain.sources[..]) else { return Ok(()) };
            let Some(roll) = source.contributes else { return Ok(()) };
            let stat = pseudo_by_ref(ctx.env.data, "+#% total Elemental Resistance")?;
            let sources = vec![StatSource { contributes: Some(times(roll, n)), ..source.clone() }];
            let calc = StatCalculated { stat: Arc::new(stat), kind: ModifierType::Pseudo, sources };
            let mut total = row_of(ctx.env, &calc, ctx.range)?;
            total.trade_id = LINES.iter().map(scaled_id).collect();
            total.disabled = false;
            ctx.filters[at] = total;
        }
        _ => {}
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterSize {
    Small,
    Medium,
    Large,
}

pub fn size_of(base_ref: &str) -> Option<ClusterSize> {
    match base_ref {
        "Small Cluster Jewel" => Some(ClusterSize::Small),
        "Medium Cluster Jewel" => Some(ClusterSize::Medium),
        "Large Cluster Jewel" => Some(ClusterSize::Large),
        _ => None,
    }
}

/// The places on a size's ring, in the order they fill (passive tree data).
struct Template {
    total: u32,
    small: &'static [u32],
    notable: &'static [u32],
    socket: &'static [u32],
    min: usize,
    max: usize,
}

fn template(size: ClusterSize) -> Template {
    match size {
        ClusterSize::Small => {
            Template { total: 6, small: &[0, 4, 2], notable: &[4], socket: &[4], min: 2, max: 3 }
        }
        ClusterSize::Medium => Template {
            total: 12,
            small: &[0, 6, 8, 4, 10, 2],
            notable: &[6, 10, 2, 0],
            socket: &[6],
            min: 4,
            max: 6,
        },
        ClusterSize::Large => Template {
            total: 12,
            small: &[0, 4, 6, 8, 10, 2, 7, 5, 9, 3, 11, 1],
            notable: &[6, 4, 8, 10, 2],
            socket: &[4, 8, 6],
            min: 8,
            max: 12,
        },
    }
}

/// Where a notable sits on its jewel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterSpot {
    /// Passives to allocate to reach it, the jewel's entry included.
    pub points: u32,
    /// Only when the jewel's notables differ.
    pub side: Option<Side>,
    pub index: u32,
    pub slots: u32,
}

fn rank(notable: &str) -> Option<usize> {
    NOTABLE_ORDER.iter().position(|n| *n == notable)
}

/// The jewel's ring laid out as the game does it: sockets first, then notables
/// in the game's order, then small passives.
pub fn cluster_spots<'n>(
    size: ClusterSize,
    nodes: Option<usize>,
    sockets: usize,
    names: &[&'n str],
) -> HashMap<&'n str, ClusterSpot> {
    let t = template(size);
    let mut out = HashMap::new();
    let mut notables: Vec<&str> = names.iter().copied().filter(|n| rank(n).is_some()).collect();
    notables.sort_by_key(|n| rank(n));
    if notables.is_empty() {
        return out;
    }
    let nodes = nodes.unwrap_or(sockets + notables.len()).clamp(t.min, t.max);
    // Below zero when the jewel has more than its count allows: then every place fills.
    let smalls = nodes.checked_sub(sockets + notables.len());

    let mut taken: BTreeSet<u32> = BTreeSet::new();
    if size == ClusterSize::Large && sockets == 1 {
        taken.insert(6);
    } else {
        taken.extend(t.socket.iter().take(sockets));
    }
    let medium = size == ClusterSize::Medium;
    let pair = medium && sockets == 0 && notables.len() == 2;
    let four = medium && nodes == 4;
    let mut places: Vec<u32> = Vec::new();
    for &i in t.notable {
        if places.len() == notables.len() {
            break;
        }
        let i = match i {
            6 if pair => 4,
            10 if pair => 8,
            10 if four => 9,
            2 if four && !pair => 3,
            i => i,
        };
        if !taken.contains(&i) {
            places.push(i);
        }
    }
    places.sort_unstable();
    taken.extend(&places);
    let mut placed = 0;
    for &i in t.small {
        if Some(placed) == smalls {
            break;
        }
        let i = match i {
            4 if medium && (nodes == 5 || nodes == 4) => 3,
            8 if four => 9,
            i => i,
        };
        if taken.insert(i) {
            placed += 1;
        }
    }
    if !taken.contains(&0) {
        return out;
    }

    // Each passive links to the next one there; Medium and Large close the ring.
    let ring: Vec<u32> = taken.into_iter().collect();
    let last = ring.len() - 1;
    let closed = size != ClusterSize::Small && ring.len() > 2;
    let mut steps = vec![0u32; ring.len()];
    steps[0] = 1;
    let mut queue = VecDeque::from([0usize]);
    while let Some(at) = queue.pop_front() {
        let before = if at > 0 { Some(at - 1) } else { closed.then_some(last) };
        let after = if at < last { Some(at + 1) } else { closed.then_some(0) };
        for next in [before, after].into_iter().flatten() {
            if steps[next] == 0 {
                steps[next] = steps[at] + 1;
                queue.push_back(next);
            }
        }
    }
    let points = |k: usize| {
        places.get(k).and_then(|p| ring.iter().position(|r| r == p)).map_or(0, |at| steps[at])
    };
    let all: Vec<u32> = (0..notables.len()).map(points).collect();
    let low = all.iter().copied().min().unwrap_or(0);
    let high = all.iter().copied().max().unwrap_or(0);
    for (k, name) in notables.into_iter().enumerate() {
        let (Some(&index), points) = (places.get(k), all[k]) else { continue };
        if points == 0 {
            continue;
        }
        let side = match points {
            _ if low == high => None,
            p if p == low => Some(Side::Front),
            p if p == high => Some(Side::Back),
            _ => Some(Side::Middle),
        };
        out.insert(name, ClusterSpot { points, side, index, slots: t.total });
    }
    out
}

/// Marks each notable row with where it sits, and lists the notables front
/// first in their own places.
pub fn mark_spots(rows: &mut [StatFilter], base_ref: &str) {
    const NOTABLE: &str = "1 Added Passive Skill is ";
    let Some(size) = size_of(base_ref) else { return };
    let value = |ref_: &str| {
        let row = rows.iter().find(|r| r.stat_ref == ref_)?;
        row.roll.as_ref().map(|r| r.value as usize)
    };
    let nodes = value("Adds # Passive Skills");
    let sockets = value("# Added Passive Skills are Jewel Sockets").unwrap_or(0);
    let places: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].stat_ref.starts_with(NOTABLE)).collect();
    let mut notables: Vec<StatFilter> = places.iter().map(|&i| rows[i].clone()).collect();
    let names: Vec<String> = notables.iter().map(|r| r.stat_ref[NOTABLE.len()..].to_owned()).collect();
    // A notable the tree data doesn't know shifts every slot: no marks beat wrong ones.
    if names.is_empty() || names.iter().any(|n| rank(n).is_none()) {
        return;
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let spots = cluster_spots(size, nodes, sockets, &names);
    for (row, name) in notables.iter_mut().zip(&names) {
        if let Some(spot) = spots.get(name) {
            row.cluster_spot = Some((spot.points, spot.side));
            row.cluster_ring = Some((spot.index, spot.slots));
        }
    }
    notables.sort_by_key(|r| r.cluster_spot.map_or(99, |s| s.0));
    for (at, row) in places.into_iter().zip(notables) {
        rows[at] = row;
    }
}
