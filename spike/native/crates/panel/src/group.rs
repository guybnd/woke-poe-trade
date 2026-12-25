//! A group of rows under one switch: a mercenary's skill with its support gems,
//! "None of" the skills it lacks, "One of" a timeless jewel's leaders. These are
//! plain rows on the left, not the game's centred lines.
use woke_ui::places::Placed as _;
use super::numbers::{End2, NumberBox};
use super::row::gem_icon;
use super::Panel;
use gpui::{AnimationExt, AnyElement, Bounds, Context, Div, Path, PathBuilder, Pixels, Rgba, SharedString, Window, canvas, div, point, prelude::*, px, relative};
use woke_price::*;
use woke_ui::look::tall;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const GREY: Rgba = c(0xa0aec0);
const DARK_GREY: Rgba = c(0x718096);
const SLATE: Rgba = c(0x4a5568);
const YELLOW: Rgba = c(0xecc94b);
const GILDED: Rgba = c(0xb7791f);

impl Panel {
    pub(crate) fn stat_group(&mut self, g: &FilterGroup, faded: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut rows = vec![cx.part(self, window, |t, w, cx| t.group_row(&g.meta, Some(g), w, cx))];
        if g.expanded {
            for f in &g.stats { rows.push(cx.part(self, window, |t, w, cx| t.group_row(f, None, w, cx))) }
        }
        div().flex().flex_col().when(faded, |d| d.opacity(0.5)).children(rows).into_any_element()
    }

    /// `head`: the group, on its own row.
    fn group_row(&mut self, f: &StatFilter, head: Option<&FilterGroup>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, on) = (f.id, !f.disabled);
        let key = |what: &'static str| (what, id.0 as usize);
        let text = match head {
            Some(g) if g.kind == GroupKind::Not => "None of".into_any_element(),
            Some(g) if g.kind == GroupKind::One => "One of".into_any_element(),
            _ => self.mod_line(f),
        };
        // Cut to one line; the whole of it on hover.
        let whole = Some(woke_price::look::text::row_text(f)).filter(|t| t.contains('\n') || t.chars().count() > 36).map(SharedString::from);
        let words = self.words_on_hover(div().placed(key("words")), f, whole).flex().items_center().gap(px(4.)).min_w_0().cursor_pointer()
            .on_click(cx.listener(move |this, e, _, cx| this.click_row(id, e, cx)))
            .children(gem_icon(f))
            .when(f.not, |d| d.child(tag("not", SLATE, c(0))))
            .child(div().min_w_0().child(text));
        let arrow = head.map(|g| div().placed(key("arrow")).flex_none().pl(px(6.)).pr(px(4.)).cursor_pointer().text_color(GREY)
            .child(icon(if g.expanded { '\u{f078}' } else { '\u{f054}' }, px(13.)))
            .on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |p| p.fold_group(id)))));
        let boxes = (f.roll.is_some() && f.option.is_none()).then(|| {
            let mut ends = div().group("boxes").relative().flex().flex_none().gap(px(1.));
            for (end, hint) in [(End2::Min, "min"), (End2::Max, "max")] {
                let b = self.box_of(NumberBox::Row(id, end), hint, GOLD_HI, window, cx);
                ends = ends.child(woke_ui::text_input::well(false).placed(key(hint)).tooltip(tip(Self::box_help(f, end == End2::Min))).w(woke_ui::look::wide(48.)).h(tall(24.)).flex().items_center().num(MD).semibold().child(b.w_full()));
            }
            ends.children(self.empty_boxes(f, cx))
        });
        let right = match head {
            Some(g) if g.kind == GroupKind::Mercenary => Some(links(g).into_any_element()),
            _ => boxes.map(|b| b.into_any_element()).or_else(|| self.support_choice(f, cx)),
        };
        // A skill's part in the build, or the kind of mod. A support gem and the 6-Link have none.
        let under = kind_word(f).map(|word| if f.tag == FilterTag::Brick { tag(word, c(0xc53030), c(0xfff5f5)) } else if word == "pseudo" { tag(word, SLATE, c(0)) } else { div().label(XS).line_height(relative(1.1)).text_color(if word == "variant" { FG } else { DARK_GREY }).child(word) });
        let bar = under.is_some().then(|| self.roll_bar(f, cx)).flatten();
        let pick = under.is_some().then(|| self.roll_pick(f, cx)).flatten();
        div().placed(key("group-row")).flex().flex_col().py(px(7.)).pr(px(4.)).pl(px(if head.is_some() { 4. } else { 24. })).border_b_1().border_color(SLATE)
            .child(div().flex().items_center().min_h(px(18.)).label(LG).line_height(relative(1.2)).text_color(FG)
                .child(div().placed(key("tick")).flex_none().w(tall(20.)).cursor_pointer().text_color(if on { FG } else { GREY })
                    .map(|d| if !on && head.is_some_and(|g| g.expanded) {
                        // Open but not ticked: its rows do nothing until it is.
                        let mix = |t: f32| Rgba { r: SLATE.r + (GREY.r - SLATE.r) * t, g: SLATE.g + (GREY.g - SLATE.g) * t, b: SLATE.b + (GREY.b - SLATE.b) * t, a: 1. };
                        d.child(div().child(tick_box(false, px(14.))).with_animation("unticked", gpui::Animation::new(std::time::Duration::from_secs(1)).repeat(),
                            move |d, t| d.text_color(mix(gpui::ease_out_quint()(1. - (2. * t - 1.).abs())))))
                    } else { d.child(tick_box(on, px(14.))) })
                    .on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |p| p.tick(id)))))
                .child(words).children(arrow).children(support_tier(f).map(|t| t.ml(px(8.))))
                .child(div().flex_1().min_w(px(8.))).children(right))
            .children(under.map(|t| div().pl(tall(20.)).flex().items_center().gap(px(8.)).child(t.flex_none()).children(bar).when(pick.is_some(), |d| d.child(div().flex_1())).children(pick)))
            .into_any_element()
    }
}

fn tag(word: &'static str, ground: Rgba, ink: Rgba) -> Div {
    div().flex_none().px(px(4.)).rounded(px(4.)).bg(ground).text_color(ink).label(XS).line_height(relative(1.1)).child(word)
}

/// The small word under a row. A brick is a skill that makes the mercenary worthless.
fn kind_word(f: &StatFilter) -> Option<&'static str> {
    use woke_core::parser::modifiers::ModifierType as M;
    Some(match f.tag {
        FilterTag::Brick => "brick",
        FilterTag::MercenaryPrimary => "primary",
        FilterTag::MercenarySecondary => "secondary",
        FilterTag::MercenaryUtility => "utility",
        FilterTag::FilterGroup => "Stat Group",
        FilterTag::Variant => "variant",
        FilterTag::Type(M::Explicit) => "explicit",
        FilterTag::Type(M::Pseudo) => "pseudo",
        _ => return None,
    })
}

/// "Tier 3" after a support gem's name.
fn support_tier(f: &StatFilter) -> Option<Div> {
    let m = f.mercenary.as_ref()?;
    let tier = m.tier? as u32;
    let chip = |word: String| div().flex_none().px(px(4.)).rounded(px(4.)).border_1().label(XS).line_height(relative(1.1)).child(SharedString::from(word));
    Some(match tier {
        4 => chip("Unique".into()).bg(GILDED).border_color(GILDED).text_color(c(0xfffff0)),
        3 => chip("Tier 3".into()).bg(YELLOW).border_color(YELLOW).text_color(c(0)),
        n if m.max_tier => chip(format!("Tier {n}")).border_color(YELLOW).text_color(YELLOW),
        n => chip(format!("Tier {n}")).bg(SLATE).border_color(SLATE).text_color(c(0)),
    })
}

/// One sign on a skill's line of links.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Gem { pub ground: Rgba, /** Ringed: the search asks for it. */ pub asked: bool }

/// The skill, then each of its support gems; and whether it is a 6-link.
pub(crate) fn gems(g: &FilterGroup) -> (Vec<Gem>, bool) {
    let supports: Vec<_> = g.stats.iter().filter(|s| s.mercenary.is_some()).collect();
    let (on, six) = (!g.meta.disabled, supports.len() == 5);
    // Leaving a support gem out of a 6-link asks for the 6-link too.
    let asks_six = g.stats.iter().any(|s| !s.disabled && ((s.not && six) || s.trade_id.first().is_some_and(|t| t == "item.mercenary_6link")));
    let mut out = vec![Gem { ground: if six { YELLOW } else { DARK_GREY }, asked: on && asks_six }];
    out.extend(supports.iter().map(|s| Gem {
        ground: match s.mercenary.as_ref().and_then(|m| m.tier) { Some(3.) => YELLOW, Some(4.) => GILDED, _ => SLATE },
        asked: on && !s.disabled,
    }));
    (out, six)
}

/// The skill's diamond and a dot for each support gem, on one line.
fn links(g: &FilterGroup) -> Div {
    let (all, six) = gems(g);
    let dots = all.iter().enumerate().map(|(i, gem)| {
        let (gem, first) = (*gem, i == 0);
        div().relative().flex_none().size(px(10.))
            .when(gem.asked && !first, |d| d.child(div().absolute().inset(px(-3.)).rounded_full().border_1().border_color(FG)))
            .map(|d| if !first { d.child(div().size_full().rounded_full().bg(gem.ground).shadow(vec![shadow(0., 0., 1., 1., ca(0, 0.5), false)])) } else {
                d.child(canvas(|_, _, _| (), move |b, _, w, _| {
                    if let Some(p) = diamond(b, 0.5f32.sqrt() * 10., None) { w.paint_path(p, gpui::Hsla::from(gem.ground)) }
                    if gem.asked && let Some(p) = diamond(b, 0.5f32.sqrt() * 15., Some(px(1.))) { w.paint_path(p, gpui::Hsla::from(FG)) }
                }).size_full())
                .when(six, |d| d.child(div().absolute().inset_0().flex().items_center().justify_center().num(XS).bold().line_height(px(10.)).text_color(c(0)).child("6")))
            })
    }).collect::<Vec<_>>();
    div().relative().flex().flex_none().items_center().gap(px(10.)).mr(px(4.))
        .child(div().absolute().left(px(4.)).right(px(4.)).top(px(4.)).h(px(2.)).bg(SLATE))
        .children(dots)
}

/// `reach`: from the middle to a corner. `line`: its outline alone, this wide.
fn diamond(b: Bounds<Pixels>, reach: f32, line: Option<Pixels>) -> Option<Path> {
    let (m, r) = (b.center(), px(reach));
    let mut p = match line { Some(w) => PathBuilder::stroke(w), None => PathBuilder::fill() };
    p.move_to(point(m.x, m.y - r));
    for (x, y) in [(m.x + r, m.y), (m.x, m.y + r), (m.x - r, m.y)] { p.line_to(point(x, y)) }
    p.close();
    p.build().ok()
}
