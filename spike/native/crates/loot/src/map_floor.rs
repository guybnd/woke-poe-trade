//! Normal maps show by tier, not by price: a rule hides those under the tier
//! you picked, with your own tiers above it (map-floor.ts).

use crate::cats::Mode;
use crate::currency::{Currency, TYPE};
use crate::doc::{Block, Cond, Doc, Visibility};
use crate::style::{self, Patch};
use crate::{Str, act, cond, l, look, own_base};

/// Where the skeleton's plain map rules start.
pub fn plain_maps(doc: &Doc) -> Option<usize> {
    doc.at(|b| b.kind == own_base::REST && b.tier.strip_prefix("maps").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())))
}

/// `c`: the settings as saved, without the special cases' own steps.
pub fn apply(doc: &mut Doc, c: &Currency) {
    let Some(at) = plain_maps(doc).filter(|_| c.on) else { return };
    let Some(anchor) = doc.chunks[at].block() else { return };
    let (line, section, subsection) = (anchor.line, anchor.section.clone(), anchor.subsection.clone());
    let make = |tier: &str, note: String, conds: Vec<Cond>, look: Option<&Patch>| {
        let comment = format!("$type->{TYPE} $tier->{tier} woke: {note}");
        let (visibility, actions) = match look {
            Some(_) => (Visibility::Show, vec![]),
            None => (Visibility::Hide, vec![act!("SetFontSize", "18"), act!("DisableDropSound", "True")]),
        };
        let conditions = std::iter::once(cond!("Class", "==", "Maps")).chain(conds).collect();
        let mut b = Block::made(visibility, comment.into(), l!("woke->currency"), Str::from(tier), conditions, actions);
        (b.line, b.section, b.subsection) = (line, section.clone(), subsection.clone());
        if let Some(p) = look {
            style::apply(&mut b, p);
        }
        b
    };
    let by_price = c.map_normal == Some(Mode::Auto);
    let from = match c.map_normal {
        Some(Mode::Always | Mode::Auto) => 1,
        Some(Mode::Off) => 17,
        None => c.map_from.max(1),
    };
    let mut out = vec![];
    for t in (1..=16i64).rev() {
        let name = format!("Map (Tier {t})");
        let Some(e) = c.items.get(name.as_str()) else { continue };
        let always = e.supply == Some(1.0);
        if by_price && e.step.is_none() && !always {
            continue;
        }
        let in_range = t >= from && from <= 16;
        let shown = match e.step {
            Some(0) => false,
            Some(_) => true,
            None => always || in_range,
        };
        let tier = format!("map{t}");
        let conds = vec![cond!("MapTier", "==", t)];
        if !shown && in_range {
            out.push(make(&tier, format!("tier {t} maps, hidden by you"), conds, None));
        } else if shown && (by_price || !in_range || e.look.is_some()) {
            let base = Patch { font_size: Some(35.0), icon: Some(Some(look::map_icon())), ..look::map_band(t) };
            let p = match &e.look {
                Some(own) => base.under(own),
                None => base,
            };
            out.push(make(&tier, format!("tier {t} maps, {}", if e.look.is_some() { "your look" } else { "shown by you" }), conds, Some(&p)));
        }
    }
    if from > 1 {
        out.push(make("mapfloor", format!("maps under tier {from}"), vec![cond!("MapTier", "<", from)], None));
    }
    doc.splice(at, out);
}
