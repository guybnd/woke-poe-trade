//! One line of the tooltip look: its words in the middle, what you do with it at its left, numbers alone at its right.
use super::Panel;
use super::item_tip::text::{Face, Span, lay};
use super::tooltip::{Grab, LineId};
use gpui::{AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Rgba, Window, div, prelude::*, px, relative};
use woke_price::look::reach::Reach;
use woke_price::*;
use super::tooltip::Marked as _;
use woke_ui::theme::*;

/// A line's height, for each line of its words.
pub(crate) const LINE: f32 = 22.;
/// The same with "Lines: Tight".
pub(crate) const TIGHT: f32 = 18.;
/// What stands at a line's left: how wide it is, and it.
pub(crate) type Tag = (f32, AnyElement);
/// How wide, and what. None in it: only its place.
pub(crate) type Lead = (f32, Option<AnyElement>);
/// The room of a tier and its dot, the same on each line.
pub(crate) const TIER: f32 = 26.;

pub(crate) struct TipRow {
    pub id: Option<LineId>,
    pub words: Vec<Span>,
    pub tags: Vec<Tag>,
    /// Its roll ranges, with Alt.
    pub ranges: Option<String>,
    pub on: bool,
    pub not: bool,
    /// Asked for as one of a few.
    pub any: bool,
    /// Its min and max; none for a line without a number.
    pub nums: Option<[Option<f64>; 2]>,
    /// Just its min, and no more: "= 19".
    pub exact: bool,
    /// What stands right before its words: a legacy's flask.
    pub before: Option<Tag>,
    /// What stands right after its words: a gem's sockets.
    pub after: Option<Tag>,
    /// What stands at its right edge: how good its rolls are, what runes would make of it. Its words stay in the middle.
    pub chips: Option<Tag>,
    /// Its number comes from rolls, so its bar stays.
    pub rolled: bool,
    pub reach: Option<Reach>,
    pub value: Option<f64>,
    /// One of the mods of the total over it.
    pub part: bool,
    /// What its words show on hover: a skill's gem, or the mod's tiers.
    pub named: Option<StatFilter>,
    /// The skill it grants, by its whole line.
    pub skill: Option<String>,
    /// Else these.
    pub help: Option<String>,
    /// A group's own line: nothing to pick.
    pub head: bool,
    /// What stands first at its left edge.
    pub lead: Option<Lead>,
}
impl TipRow {
    pub fn plain(words: Vec<Span>) -> TipRow {
        TipRow { id: None, words, tags: vec![], ranges: None, on: false, not: false, any: false, nums: None, exact: false, before: None, after: None, chips: None, rolled: false, reach: None, value: None, part: false, named: None, skill: None, help: None, head: false, lead: None }
    }
    /// What its line is called.
    pub fn name(&self) -> (&'static str, usize) { match self.id { Some(LineId::Row(r)) => ("tip-row", r.0 as usize), Some(LineId::Added(i)) => ("tip-added", i), Some(LineId::Group(g)) => ("tip-group", g as usize), Some(LineId::Head(n)) => ("tip-head", n as usize), Some(LineId::Legacy(l)) => ("tip-legacy", l as usize), Some(LineId::Duplicates) => ("tip-duplicates", 0), None => ("tip-line", 0) } }
    pub fn shows_numbers(&self) -> bool { self.on && !self.not && self.nums.is_some() }
}

/// How wide a text of digits and signs is in the numbers' font.
pub(crate) fn num_width(text: &str, size: f32, w: &Window) -> f32 {
    lay(&[super::item_tip::text::span(text, Face { size, ..super::item_tip::text::BADGE_FACE }, FG)], super::item_tip::text::BADGE_FACE, f32::MAX, true, w).w
}

impl Panel {
    /// What a line's words show on hover.
    pub(crate) fn says(&self, words: gpui::Stateful<gpui::Div>, row: &TipRow) -> gpui::Stateful<gpui::Div> {
        if let Some(line) = &row.skill { return self.skill_on_hover(words, line) }
        match (&row.named, &row.help) { (Some(f), _) if super::row::named_item(f).is_some() => self.words_on_hover(words, f, None), (Some(f), _) => self.tiers_after(words, f, std::time::Duration::from_millis(500)), (None, Some(t)) => words.tooltip(woke_ui::widgets::tip(t.clone())), _ => words }
    }
    /// What the mouse does on a line. `slides`: a drag along it moves its number.
    pub(crate) fn line_acts(&self, line: gpui::Stateful<gpui::Div>, id: LineId, slides: bool, exact: bool, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let line = match id {
            LineId::Row(row) => line
                .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(row, e, cx)))
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.tip_exclude(row, cx) })),
            LineId::Added(at) => line
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.exclude_added(at, cx) })),
            LineId::Head(_) | LineId::Group(_) | LineId::Legacy(_) | LineId::Duplicates => line,
        };
        line.on_click(cx.listener(move |this, e: &ClickEvent, w, cx| this.click_line(id, e, w, cx)))
            .on_scroll(|_, _, _| woke_ui::text_input::wheel::elsewhere())
            .on_mouse_move(cx.listener(move |this, _: &gpui::MouseMoveEvent, _, cx| this.mouse_at(id, cx)))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if !on { this.mouse_left(id, cx) }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                if e.modifiers.control || e.modifiers.shift { return }
                if slides { let end = this.end_here(id, exact, e); this.grab_line(id, Grab::Line, end, e, None, cx) } else if let LineId::Row(row) = id { this.start_sweep(row) }
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| if slides { let end = this.end_here(id, exact, e); this.grab_line(id, Grab::Line, end, e, None, cx) }))
            .on_mouse_up(MouseButton::Right, cx.listener(move |this, e: &MouseUpEvent, w, cx| {
                if this.dragged() || this.rate_line(id, e.position, cx) { return }
                match id { LineId::Row(row) => this.open_menu(row, e.position, cx), LineId::Added(at) => this.open_added_menu(at, e.position, cx), _ => return }
                w.focus(&this.menu_focus, cx);
            }))
    }

    fn mouse_at(&mut self, id: LineId, cx: &mut Context<Self>) { if self.tooltip.at.replace(id) != Some(id) { cx.notify() } }
    fn mouse_left(&mut self, id: LineId, cx: &mut Context<Self>) { if self.tooltip.at == Some(id) { self.tooltip.at = None; cx.notify() } }
    /// A click on a line, or on its bar: a drag that ends there is none.
    pub(crate) fn click_line(&mut self, id: LineId, e: &ClickEvent, w: &Window, cx: &mut Context<Self>) {
        if self.dragged() || self.tooltip.slid { return }
        match id {
            // With Alt a click only keeps the tooltip of what it is on.
            LineId::Row(row) => if !(e.modifiers().alt && w.tooltip_kept()) { self.tip_click(row, e.modifiers().control, cx) },
            LineId::Head(n) => self.switch_num(n, cx),
            LineId::Added(at) => self.click_added(at, e.modifiers().control, cx),
            LineId::Group(_) => {}
            LineId::Legacy(l) => self.click_legacy(l, e.modifiers().control, cx),
            LineId::Duplicates => self.click_duplicates(cx),
        }
    }
    /// The x while the mouse is on the line, from `at` on.
    pub(crate) fn remove_mark(&self, id: LineId, lit: bool, at: f32, cx: &mut Context<Self>) -> AnyElement {
        let name = match id { LineId::Row(row) => ("tip-remove", row.0 as usize), LineId::Added(at) => ("tip-remove-added", at), LineId::Group(g) => ("tip-remove-group", g as usize), LineId::Head(_) | LineId::Legacy(_) | LineId::Duplicates => return div().into_any_element() };
        div().marked(name).absolute().left(px(at)).top(px(1.)).size(px(16.)).flex().items_center().justify_center().text_color(c(0x8f8778)).when(!lit, |d| d.opacity(0.))
            .hover(|s| s.text_color(c(0xff8a7a))).child(icon('\u{f00d}', px(10.)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); match id { LineId::Row(row) => this.tip_remove(row, cx), LineId::Added(at) => this.remove_added(at, cx), LineId::Group(g) => this.drop_group(g, cx), LineId::Head(_) | LineId::Legacy(_) | LineId::Duplicates => () } })).into_any_element()
    }
}

/// What stands on a bar `high` px high. `asked`: the stretch that is searched.
pub(crate) fn marks(r: &Reach, value: Option<f64>, high: f32, asked: AnyElement) -> Vec<AnyElement> {
    let at = |v: f64| relative(r.at(v) as f32);
    let part = |from: f64, to: f64, ink: Rgba| div().absolute().top_0().h(px(high)).left(at(from)).w(relative((r.at(to) - r.at(from)).max(0.) as f32)).bg(ink).into_any_element();
    let mut out = vec![part(r.own.0, r.own.1, ca(0xffe2a0, 0.28))];
    out.push(asked);
    if r.tiers.len() > 1 { out.extend(r.tiers.iter().filter(|t| t.min > r.lo).map(|t| div().absolute().top_0().h(px(high)).w(px(1.)).left(at(t.min)).bg(c(0x0a0807)).into_any_element())) }
    // Past the best roll there is.
    if let Some(v) = r.best { out.push(div().absolute().top(px(-1.)).h(px(high + 2.)).w(px(1.)).left(at(v)).bg(GOLD_HI).into_any_element()) }
    if let Some(v) = value { out.push(div().absolute().top(px(-2.)).h(px(high + 4.)).w(px(2.)).ml(px(-1.)).left(at(v)).bg(c(0xf4ead2)).into_any_element()) }
    out
}

/// A small word in a frame at a line's left.
pub(crate) fn tag_chip(id: impl Into<gpui::ElementId>, word: impl Into<gpui::SharedString>, ink: Rgba, edge: Rgba) -> gpui::Stateful<gpui::Div> {
    div().marked(id).flex().items_center().gap(px(3.)).h(px(16.)).px(px(4.)).num(XS).line_height(px(14.)).whitespace_nowrap().rounded(px(2.)).border_1().border_color(edge).bg(WELL).text_color(ink).cursor_pointer()
        .hover(|s| s.border_color(FRAME_LIT)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(word.into())
}
pub(crate) fn chip_width(word: &str, w: &Window) -> f32 { num_width(word, 11., w).ceil() + 10. }
