//! Every look a rare can get, from your look rows and base ranks, and which
//! edge wins (RareLegend.vue).
use woke_ui::places::Placed as _;
use super::PageCx;
use super::gear_preview::{Bases, patch_of};
use super::gear_rares::swatch;
use crate::look::*;
use crate::parts::bits::game_colour;
use crate::parts::item::name_tip;
use crate::parts::label::label;
use gpui::{AnyElement, App, div, prelude::*, px};
use woke_loot::Str;
use woke_loot::weight_settings::{Channel, Look, Wk, Wk::*};
use woke_loot::weights::BaseRow;
use woke_loot::weights::score::{Corrupt, Item, look_in_game, look_of};
use woke_ui::widgets::tip;

const RANKS: [(Wk, &str); 7] = [(X1, "Exotic top"), (X2, "Exotic"), (R1, "Rank 1"), (R2, "Rank 2"), (R3, "Rank 3"), (R0, "No rank"), (Rj, "Don’t care")];
const STEPS: [&str; 4] = ["Small", "Normal", "Big, sound", "Beam"];
const COL: f32 = 100.;
/// One mark on a plain drop.
fn mark(k: Look, it: &mut Item) -> bool {
    match k {
        Look::Qual => it.quality = 30, Look::Synth => it.synthesised = true, Look::Fract => it.fractured = true, Look::Xsock => it.extra_socket = true, Look::Infl => it.influenced = true, Look::Eld => it.eldritch = true,
        Look::Abyss => it.abyssal = true, Look::Ench => it.enchanted = true, Look::L6 => it.links = 6, Look::Cruc => it.crucible = true, Look::Strand => it.strands = 80, Look::L5 => it.links = 5, Look::Fated => it.fated = true,
        Look::Mirr => it.mirrored = true, Look::Corr => it.corrupt = Corrupt::Plain, Look::Tier => it.tier = 5, Look::I86 => it.ilvl = 86,
        Look::Exotic | Look::Rarity | Look::Score | Look::Exotop => return false,
    }
    true
}

pub(super) fn legend(p: &PageCx, bases: &Bases, cx: &App) -> AnyElement {
    let f = p.filter.read(cx);
    let Some(c_) = f.ctx() else { return div().into_any_element() };
    let look = &f.cfg.presets.weights.look;
    let key = |k: Look, says: String| div().placed(k.as_str()).flex().flex_none().items_center().gap(px(3.)).px(px(4.)).rounded(px(2.)).bg(ca(0xffffff, 0.05)).child(swatch(k)).child(k.label()).tooltip(tip(says));
    let order = [(Channel::Border, "Edge", '\u{f0c8}'), (Channel::Bg, "Ground", '\u{f0c8}'), (Channel::Text, "Text", '\u{f031}')].map(|(ch, name, sign)| {
        div().placed(name).flex().flex_wrap().items_center().gap(px(4.)).body(XS).text_color(FG).child(icon(sign, XS)).child(div().bold().mr(px(4.)).child(name)).child(key(Look::Exotop, "A valuable exotic base (Tink level) beats everything else".into()))
            .children(look.get(ch).iter().filter(|k| look_in_game(&c_, **k)).flat_map(|k| [icon('\u{f105}', px(9.)).opacity(0.5).into_any_element(), key(*k, format!("{}: used when nothing before it applies", k.label())).into_any_element()]))
    });
    // One class's bases, so a row reads one kind of item; a rank it has none of borrows.
    let usable: Vec<&BaseRow> = bases.iter().filter(|b| !b.old && c_.facts.get(&b.name).is_some()).collect();
    let mut by: Vec<(&Str, Vec<Wk>)> = vec![];
    for b in &usable {
        match by.iter_mut().find(|x| *x.0 == b.class) { Some(x) => if !x.1.contains(&b.rank) { x.1.push(b.rank) }, None => by.push((&b.class, vec![b.rank])) }
    }
    let class = by.iter().rev().max_by_key(|x| x.1.len()).map(|x| x.0);
    let base = |k: Wk| usable.iter().find(|b| Some(&b.class) == class && b.rank == k).map(|b| (*b, false)).or_else(|| usable.iter().find(|b| b.rank == k).map(|b| (*b, true)));
    let cell = |id: String, row: &BaseRow, set: &dyn Fn(&mut Item), step: u8, borrowed: Option<String>| {
        let mut it = Item { ilvl: 84, ..Item::plain(row) };
        set(&mut it);
        if it.rarity == Wn { it.tier = 0 }
        let look = patch_of(&look_of(&c_, &it, look, step), it.rarity);
        let mark = look.icon.clone().flatten();
        let frame = match it.rarity { Wm => "magic", Wn => "normal", _ => "rare" };
        div().flex().flex_none().w(px(COL)).items_center().gap(px(3.)).child(div().placed(gpui::SharedString::from(id)).min_w_0().flex().child(label(row.name.to_string(), &look, 0.7, false)).tooltip(name_tip(&p.filter, row.name.to_string(), frame, None)))
            .children(mark.map(|m| div().flex_none().body(XS).text_color(game_colour(&m.color)).child("⬢"))).children(borrowed.map(|n| div().placed("borrowed").flex_none().opacity(0.6).child(icon('\u{f074}', px(9.))).tooltip(tip(n)))).into_any_element()
    };
    let none = || div().placed("none").flex_none().w(px(COL)).text_color(FAINT).child("–").tooltip(tip("No base has this rank")).into_any_element();
    let head = |sign: char, name: &'static str, cols: Vec<&'static str>| div().flex().items_center().gap(px(8.)).pt(px(6.)).child(div().flex().flex_none().w(px(112.)).items_center().gap(px(4.)).semibold().child(icon(sign, XS)).child(name)).children(cols.into_iter().map(|n| div().flex_none().w(px(COL)).truncate().text_color(FAINT).child(n)));
    let line = |name: &'static str, cells: Vec<AnyElement>| div().flex().items_center().gap(px(8.)).child(div().flex_none().w(px(112.)).truncate().text_color(DIM).child(name)).children(cells);
    let mut out = vec![];
    let Some((sample, _)) = [R2, R1, R3, R0].into_iter().find_map(base) else { return div().flex().flex_col().children(order).into_any_element() };
    out.push(head('\u{f3ed}', "Base rank", RANKS.iter().map(|r| r.1).collect()));
    for (rarity, name) in [(Wr, "Rare"), (Wm, "Magic"), (Wn, "White")] {
        out.push(line(name, RANKS.iter().map(|(k, what)| base(*k).map_or_else(none, |(b, lent)| cell(format!("rank-{name}-{what}"), b, &|it| it.rarity = rarity, 2, lent.then(|| format!("{what}: no {} has this rank, so another class", class.map_or("base", |c| c.as_str())))))).collect()));
    }
    out.push(head('\u{f012}', "Score step", STEPS.to_vec()));
    out.push(line("Rank 2", (1..=4).map(|s| cell(format!("step-{s}"), sample, &|_| (), s, None)).collect()));
    if let Some((top, _)) = base(X1) { out.push(line("Exotic top", (1..=4).map(|s| cell(format!("top-{s}"), top, &|_| (), s, None)).collect())) }
    out.push(head('\u{f5fd}', "Drop tier", vec!["T1", "T2", "T3", "T4", "T5"]));
    out.push(line("Rank 2", (1..=5).map(|t| cell(format!("tier-{t}"), sample, &|it| it.tier = t, 2, None)).collect()));
    out.push(head('\u{f005}', "Marks", vec![STEPS[2]]));
    for k in look.border.iter().chain(&look.bg).chain(&look.text).copied().filter(|k| look_in_game(&c_, *k) && mark(*k, &mut Item::plain(sample))) {
        out.push(line(k.label(), vec![cell(format!("mark-{}", k.as_str()), sample, &|it| { mark(k, it); }, 3, None)]));
    }
    div().flex().flex_col().gap(px(8.)).py(px(6.)).child(div().flex().flex_col().gap(px(4.)).children(order)).child(div().flex().flex_col().gap(px(4.)).body(XS).children(out)).into_any_element()
}
