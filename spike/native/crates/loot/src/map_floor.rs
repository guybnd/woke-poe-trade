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

/// A map's box by rarity, and its outline while nothing else colours it.
const TINT: [(&str, [f64; 3], [f64; 3]); 2] = [("Rare", [255., 238., 110.], [190., 140., 0.]), ("Magic", [168., 172., 255.], [70., 70., 210.])];
/// Every map rule still in its own white box gets a copy per rarity above it, and a plain one a red outline while
/// corrupted. It runs after your own changes, so a map in colours of your own stays as you set it.
pub fn tint(doc: &mut Doc, colour_blind: bool) {
    let old = std::mem::take(&mut doc.chunks);
    for chunk in old {
        if let Some(b) = chunk.block().filter(|b| b.shows() && is_map(b)) {
            for x in tinted(b, colour_blind) {
                doc.chunks.push(crate::doc::Chunk::Block(Box::new(x)));
            }
        }
        doc.chunks.push(chunk);
    }
}
fn is_map(b: &Block) -> bool {
    let named = |v: &Str| v.starts_with("Map (Tier ") || v.ends_with(" Map");
    (b.kind == TYPE || b.kind == own_base::REST)
        && (b.cond("Class").is_some_and(|c| c.values.len() == 1 && c.first() == "Maps") || b.bases().is_some_and(|c| !c.values.is_empty() && c.values.iter().all(named)))
}
fn tinted(b: &Block, colour_blind: bool) -> Vec<Block> {
    let p = style::read(&b.actions);
    let alpha = p.background.as_ref().and_then(|c| c.values().get(3)).copied().unwrap_or(255.0);
    let (Some(text), Some(bg)) = (p.text.as_ref().map(|c| c.rgb()), p.background.as_ref().map(|c| c.rgb())) else { return vec![] };
    if text != [0.0; 3] || ![255.0, 214.0, 168.0].iter().any(|g| bg == [*g; 3]) {
        return vec![];
    }
    let taken = |r: &str| b.cond("Rarity").is_none_or(|c| c.op.is_empty() && c.values.iter().any(|v| v == r));
    let plain = p.border.as_ref().and_then(|c| c.as_ref()).is_some_and(|c| c.rgb() == [150.0; 3]);
    let mut out = vec![];
    for corrupt in [true, false] {
        if corrupt && (!plain || b.cond("Corrupted").is_some()) {
            continue;
        }
        for (rarity, rgb, edge) in TINT.iter().map(|t| (Some(t.0), t.1, t.2)).chain(corrupt.then_some((None, [255.0; 3], [0.0; 3]))) {
            if rarity.is_some_and(|r| !taken(r)) {
                continue;
            }
            let mut x = b.clone();
            if let Some(r) = rarity {
                x.conditions.retain(|c| c.key != "Rarity");
                x.conditions.push(cond!("Rarity", "", r));
            }
            let mut look = Patch { background: Some(style::Colour::new(rgb.map(|v| crate::js::round(v * bg[0] / 255.0)), alpha)), ..Patch::default() };
            if corrupt {
                x.conditions.push(cond!("Corrupted", "", "True"));
                look.border = Some(Some(style::Colour::new([215., 0., 0.], 255.0)));
                look.icon = p.icon.clone().filter(|i| i.as_ref().is_some_and(|i| i.color == "White")).map(|i| i.map(|i| style::Icon { color: if colour_blind { l!("Orange") } else { l!("Red") }, ..i }));
            } else if plain {
                look.border = Some(Some(style::Colour::new(edge, 255.0)));
            }
            style::apply(&mut x, &look);
            x.added = true;
            out.push(x);
        }
    }
    out
}
