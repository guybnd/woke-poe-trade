//! The list at the left: the groups' headings, their rows, and what is folded.
use crate::SearchBox;
use crate::draw::*;
use crate::given::Price;
use crate::model::Line;
use gpui::{AnyElement, ClickEvent, Context, Entity, SharedString, Window, div, prelude::*, px};
use woke_core::Namespace;
use woke_search::found::{Entry, What};
use woke_search::items::{LIMIT, LOADING};
use woke_search::mods::Kind;
use woke_ui::look::tall;
use woke_ui::parts::bits::keys;
use woke_ui::parts::in_sight::in_sight;
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// A row's height, and one tucked under another's.
const ROW: f32 = 40.;
const UNDER: f32 = 39.;
/// Where a row's words start: past its picture.
const WORDS: f32 = 12. + MIDDLE + 8.;

impl SearchBox {
    pub(crate) fn draw_list(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let me = cx.entity();
        let loading = self.given.as_ref().is_none_or(|g| g.prices_say().0 == Price::Loading);
        let picked = self.model.picked().map(|l| l.id().to_string());
        let mut all: Vec<AnyElement> = vec![];
        let mut at = None;
        if self.model.no_match() { all.push(div().flex_none().px(PAD).pt(px(8.)).body(SM).text_color(DIM).child("No item, tool or setting has all these words.").into_any_element()) }
        for (g, group) in self.model.groups.iter().enumerate() {
            if !group.label.is_empty() {
                let words = format!("{}{}{}", group.label, group.note.as_ref().map_or(String::new(), |n| format!(" · {n}")), if group.capped { format!(" · first {LIMIT}, keep typing") } else { String::new() });
                all.push(div().flex().flex_none().items_baseline().px(PAD).pt(px(8.)).pb(px(3.)).child(caps(words).flex_1().min_w_0())
                    .children(group.total.map(|n| div().placed(("count", g)).flex_none().pl(px(8.)).num(XS).text_color(FAINT).child(n.to_string()).tooltip(tip(format!("{n} in {}", group.label))))).into_any_element());
            }
            for (i, line) in group.lines.iter().enumerate() {
                let on = picked.as_deref() == Some(line.id());
                if on { at = Some(if g == 0 && i == 0 { 0 } else { all.len() }) }
                all.push(match line {
                    Line::Entry(e) => {
                        let me = me.clone();
                        in_sight(tall(if e.under { UNDER } else { ROW }).into(), move |_, cx| {
                            let b = me.read(cx);
                            // Made in the same draw: the row is still there.
                            match b.model.groups.get(g).and_then(|g| g.lines.get(i)) { Some(Line::Entry(e)) => row(&me, b, e, on, loading), _ => div().into_any_element() }
                        }).into_any_element()
                    }
                    Line::More { group, hidden, .. } => {
                        let says = format!("{hidden} more under {group}. The cog in the search bar sets which groups show in full, fold to the top 3, or stay off.");
                        let words: SharedString = format!("{hidden} more").into();
                        lit(div().placed(SharedString::from(format!("more {group}"))).relative().flex().flex_none().items_center().gap(px(4.)).pl(px(WORDS)).pr(PAD).pt(px(2.)).pb(px(4.)).body(SM).text_color(ACCENT).cursor_pointer(), on)
                            .children(word(|| words.clone())).child(words.clone()).child(icon('\u{f107}', XS)).tooltip(tip(says)).on_click(clicks(&me, line.id())).into_any_element()
                    }
                    Line::Off { groups, results, .. } => {
                        let n = groups.len();
                        let says = format!("Switched off in the cog: {}. {results} results there.", groups.join(", "));
                        lit(div().placed("off").relative().flex().flex_none().items_center().gap(px(4.)).px(PAD).pt(px(6.)).pb(px(3.)).cursor_pointer(), on)
                            .child(caps(format!("{n} group{} off", if n == 1 { "" } else { "s" })).flex_none()).child(div().min_w_0().truncate().body(SM).text_color(DIM).child(format!("{} · show", groups.join(", ")))).tooltip(tip(says)).on_click(clicks(&me, line.id())).into_any_element()
                    }
                });
            }
        }
        if self.model.typed().is_some() && self.model.lines().next().is_none() {
            all.push(div().flex_none().px(PAD).py(px(12.)).body(MD).text_color(DIM).child("Type an item, a tool or a setting, or ? for ideas. Your searches show here next time.").into_any_element());
        }
        if std::mem::take(&mut self.moved) && let Some(i) = at { self.list.scroll_to_item(i) }
        div().relative().flex().flex_col().flex_1().min_h_0()
            .child(div().id("list").flex().flex_col().flex_1().min_h_0().pb(px(4.)).overflow_y_scroll().track_scroll(&self.list).children(all))
            .child(scrollbar("list-bar", &self.list, w, cx)).into_any_element()
    }
}

fn clicks(me: &Entity<SearchBox>, id: &str) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    let (me, id) = (me.clone(), id.to_string());
    move |e, _, cx| me.update(cx, |b, cx| b.click(&id, e.click_count() > 1, cx))
}

/// What a row whose price is still to come is.
fn kind_of(e: &Entry) -> &'static str {
    match &e.what {
        What::Item(t) => match t.ns { Namespace::Item => "Base", Namespace::Unique => "Unique", Namespace::Gem => "Gem", Namespace::DivinationCard => "Divination card", _ => "Item" },
        _ if e.saved => "Saved",
        _ => "Item",
    }
}

fn row(me: &Entity<SearchBox>, b: &SearchBox, e: &Entry, on: bool, loading: bool) -> AnyElement {
    let (money, waits) = (b.money(), loading && e.sub == LOADING);
    let group: SharedString = format!("line {}", e.id).into();
    let name_ink = match &e.what { What::Price(p) => ink(&p.kind), What::Item(t) if e.mark.is_some() || t.ns == Namespace::Unique => UNIQUE, _ => FG };
    let price = match &e.what {
        What::Price(p) => Some(money.range(p.low(), p.high(), true).into_any_element()),
        _ if waits => Some(div().placed(SharedString::from(format!("waits {}", e.id))).flex_none().num(MD).text_color(FAINT).child("···").tooltip(tip("Prices loading")).into_any_element()),
        _ => None,
    };
    let name: SharedString = e.name.clone().into();
    let top = div().flex().items_center().gap(px(8.)).min_w_0().child(div().relative().flex_1().min_w_0().truncate().body(MD).text_color(name_ink).children(word(|| name.clone())).child(name.clone())).children(price);
    let under = match &e.mark {
        Some(m) => {
            let ink = match m.kind { Kind::Vestigial => MOD_VESTIGIAL, Kind::Foulborn => MOD_FOULBORN, _ => MAGIC };
            let mut parts = div().flex().items_center().min_w_0().overflow_hidden().body(SM).text_color(ink);
            if m.kind == Kind::Vestigial { parts = parts.child(div().flex_none().mr(px(4.)).px(px(3.)).border_1().border_color(ink).label(px(10.)).child("Vestigial")) }
            if m.pool { parts = parts.child(div().placed(SharedString::from(format!("die {}", e.id))).flex().flex_none().items_center().justify_center().size(px(13.)).mr(px(4.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).text_color(DIM).child(icon('\u{f522}', px(9.))).tooltip(tip("Can roll this mod: a jewel that may have it, not one that always does"))) }
            // One line of text, so it is cut where the room ends.
            let mut whole = String::new();
            let mut marks = vec![];
            for (text, lit) in &m.parts {
                let from = whole.len();
                whole.push_str(&text.replace('\n', " "));
                if *lit { marks.push((from..whole.len(), gpui::HighlightStyle { color: Some(FG.into()), font_weight: Some(gpui::FontWeight::SEMIBOLD), ..Default::default() })) }
            }
            parts.child(div().min_w_0().truncate().child(gpui::StyledText::new(whole).with_highlights(marks))).into_any_element()
        }
        None => { let says: SharedString = if waits { kind_of(e).to_string() } else { e.sub.clone() }.into(); div().relative().min_w_0().truncate().body(SM).text_color(DIM).children(word(|| says.clone())).child(says).into_any_element() }
    };
    // A gem card that is picked has its tooltip drawn beside the list.
    let beside = on && matches!(&e.what, What::Card(c) if c.sections.iter().any(|s| s.tip.is_some()));
    let body = lit(div().placed(SharedString::from(format!("row {}", e.id))).relative().flex().items_center().gap(px(8.)).w_full().h_full().pl(px(if e.under { WORDS } else { 12. })).pr(PAD).cursor_pointer(), on)
        .child(picture_of(e, MIDDLE)).child(div().flex().flex_col().flex_1().min_w_0().child(top).child(under))
        .children(gem_source(b, e))
        .children(match &e.what { What::Do(d) => d.keys.as_ref().filter(|k| !k.is_empty()).map(|k| keys(k)), _ => None })
        .on_click(clicks(me, &e.id));
    let own = named_of(e).filter(|_| !beside);
    let body = maybe_about(body, own.as_ref(), &b.popups);
    let body = match &e.mark { Some(_) if own.is_none() => body.tooltip(tip(e.sub.clone())), _ => body };
    let acts = e.line.as_ref().map(|_| {
        let act = |id: &str, sign: AnyElement, says: &'static str| div().placed(SharedString::from(format!("{id} {}", e.name))).flex().items_center().px(px(1.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(GOLD)).child(sign).tooltip(tip(says));
        let (mine, saved, it, gone) = (me.clone(), e.saved, e.clone(), e.clone());
        let me = me.clone();
        let mark = if saved { icon('\u{f02e}', XS) } else { woke_ui::theme::outline_icon('\u{f02e}', XS) };
        div().absolute().right(PAD).top_0().bottom_0().flex().items_center().invisible().group_hover(group.clone(), |s| s.visible()).child(
            div().flex().items_center().gap(px(8.)).px(px(7.)).py(px(4.)).rounded(px(2.)).bg(PANEL_SOLID).border_1().border_color(LINE)
                .child(act("save", mark.into_any_element(), if saved { "Stop saving: back to Recent" } else { "Save: keep it here until you remove it" })
                    // A double click's second one lands on what came in its place.
                    .on_click(move |e, _, cx| { cx.stop_propagation(); if e.click_count() == 1 { mine.update(cx, |b, cx| b.save(&it, cx)) } }))
                .child(act("remove", icon('\u{f00d}', XS).into_any_element(), "Remove (Delete)")
                    .on_click(move |e, _, cx| { cx.stop_propagation(); if e.click_count() == 1 { me.update(cx, |b, cx| b.remove_line(&gone, cx)) } })))
    });
    div().group(group).relative().w_full().h_full().child(body).children(acts).into_any_element()
}

/// The uncut gem that cuts a PoE 2 gem, with its level as the game writes it there.
fn gem_source(b: &SearchBox, e: &Entry) -> Option<AnyElement> {
    let What::Card(c) = &e.what else { return None };
    let gem = c.sections.iter().find_map(|s| s.tip.as_ref()).filter(|_| b.model.poe2)?;
    let (item, level, says) = woke_panel::item_tip::cut_from(&gem.name)?;
    let of = Named::new(item);
    Some(div().placed(SharedString::from(format!("cut {}", e.id))).relative().flex_none().ml(px(6.)).size(px(MIDDLE)).child(woke_ui::parts::item::art(&of, MIDDLE, '\u{f3a5}'))
        .child(div().absolute().right(px(-2.)).bottom(px(-3.)).label(MD).line_height(px(13.)).text_color(c_white()).child(level)).tooltip(tip(says)).into_any_element())
}
fn c_white() -> gpui::Rgba { woke_ui::theme::c(0xffffff) }
