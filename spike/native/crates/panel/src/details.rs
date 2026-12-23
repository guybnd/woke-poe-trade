//! "Mod details": the mods a total adds up, under its row.
use gpui::{AnyElement, div, prelude::*, px};
use woke_core::parser::mods::{Generation, ModifierInfo, apply_incr};
use woke_core::parser::modifiers::{ModifierType, StatSource};
use woke_price::StatFilter;
use woke_price::filters::round::round_roll;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;

/// Prefix "Rotund" (Tier: 3)
fn heading(info: &ModifierInfo) -> String {
    let kind = info.kind.as_str();
    let kind = kind[..1].to_uppercase() + &kind[1..];
    let side = match info.generation { Some(Generation::Prefix) => "Prefix", Some(Generation::Suffix) => "Suffix", _ => "" };
    let mut out = match (side, info.kind) { ("", _) => kind, (s, ModifierType::Explicit) => s.into(), (s, _) => format!("{kind} {s}") };
    if let Some(n) = &info.name { out += &format!(" \"{n}\"") }
    if let Some(t) = info.tier { out += &format!(" (Tier: {t})") }
    if let Some(r) = info.rank { out += &format!(" (Rank: {r})") }
    out
}

pub fn sources(f: &StatFilter, list: &[StatSource], faded: bool) -> AnyElement {
    let mods = list.iter().map(|s| {
        let share = s.contributes.as_ref().map(|c| {
            let negated = f.roll.as_ref().is_some_and(|r| r.is_negated);
            let v = if negated { -c.value } else { c.value };
            let one = s.stat.roll.as_ref().map(|r| r.dp);
            one.map_or(v, |dp| round_roll(v, dp))
        });
        let lines = s.modifier.stats.iter().map(|p| {
            let p = apply_incr(&s.modifier.info, p).unwrap_or_else(|| p.clone());
            let feeds = p.stat.ref_ == s.stat.stat.ref_;
            let sign = if p.translation.negate == Some(true) { -1. } else { 1. };
            let text = match &p.roll {
                Some(r) => p.translation.string.replacen('#', &show_number(round_roll(r.value * sign, r.dp)), 1),
                None => p.translation.string.clone(),
            };
            div().flex().items_baseline().gap(px(6.)).line_height(px(20.)).when(!feeds, |d| d.opacity(0.55))
                .child(div().min_w_0().child(text))
                .children(share.filter(|_| feeds).map(|v| div().flex_none().num(XS).px(px(4.)).rounded(px(2.)).bg(CHIP_ON).text_color(GOLD_HI).child(show_number(v))))
        });
        div().flex().flex_col().child(div().line_height(px(20.)).text_color(DIM).italic().child(heading(&s.modifier.info))).children(lines)
    });
    div().ml(px(28.)).mr(px(6.)).mb(px(4.)).px(px(8.)).py(px(2.)).border_l_2().border_color(CHIP_LINE).flex().flex_col().gap(px(2.)).body(px(13.5)).text_color(FG)
        .when(faded, |d| d.opacity(0.5)).children(mods).into_any_element()
}
