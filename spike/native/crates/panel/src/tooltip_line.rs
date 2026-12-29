//! One line of the tooltip look: its words in the middle, what you do with it at its left, numbers alone at its right.
use super::Panel;
use super::item_tip::text::{Face, LINE_FACE, Rich, Span, lay};
use super::numbers::End2;
use super::tooltip::{BAR_SIDE, Grab, LineId, Pop};
use gpui::{AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Rgba, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::rc::Rc;
use woke_price::look::reach::Reach;
use woke_price::look::slider::End;
use woke_price::*;
use super::tooltip::Marked as _;
use woke_ui::places;
use woke_ui::theme::*;

/// A line's height, for each line of its words.
pub(crate) const LINE: f32 = 22.;
/// How wide a number and its sign are.
const SIGN: f32 = 8.;
const BOX: f32 = 36.;
/// A number's own room.
fn room(v: f64, w: &Window) -> f32 { (num_width(&woke_ui::text_input::show_number(v), 12.5, w) + 10.).ceil() }

/// What stands at a line's left: how wide it is, and it.
pub(crate) type Tag = (f32, AnyElement);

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
    /// What stands right after its words: a gem's sockets.
    pub after: Option<Tag>,
    pub reach: Option<Reach>,
    pub value: Option<f64>,
    /// One of the mods of the total over it.
    pub part: bool,
    /// Words start no further left than this.
    pub indent: f32,
    /// What its words show on hover: a skill's gem, or the mod's tiers.
    pub named: Option<StatFilter>,
    /// The skill it grants, by its whole line.
    pub skill: Option<String>,
    /// Else these.
    pub help: Option<String>,
    /// A group's own line: nothing to pick.
    pub head: bool,
}
impl TipRow {
    pub fn plain(words: Vec<Span>) -> TipRow {
        TipRow { id: None, words, tags: vec![], ranges: None, on: false, not: false, any: false, nums: None, exact: false, after: None, reach: None, value: None, part: false, indent: 18., named: None, skill: None, help: None, head: false }
    }
    pub fn shows_numbers(&self) -> bool { self.on && !self.not && self.nums.is_some() }
    /// Picked or not: the column stays where it is as a line is clicked. One end alone stands in the first place.
    fn has_max(&self) -> bool { self.nums.is_some_and(|n| n[0].is_some() && n[1].is_some()) }
}

/// Where the numbers of all lines start, so that they stand under each other.
pub(crate) fn column(rows: &[&TipRow], wide: f32, w: &Window) -> f32 {
    let ranges = rows.iter().filter_map(|r| r.ranges.as_deref()).map(|r| range_width(r, w)).fold(0., f32::max);
    let max = rows.iter().any(|r| r.has_max());
    let most = |a: f32, b: f32| if a > b { a } else { b };
    let one = rows.iter().filter(|r| r.ranges.is_some()).filter_map(|r| r.nums?[0]).map(|v| room(v, w)).fold(BOX, f32::max);
    wide - if max { 2. * (SIGN + BOX) + if ranges > 0. { ranges + 8. } else { 3. } } else { most(86., if ranges > 0. { one + ranges + 10. } else { 0. }) } - 7.
}
fn range_width(text: &str, w: &Window) -> f32 { num_width(text, 11.5, w) }
/// How wide a text of digits and signs is in the numbers' font.
pub(crate) fn num_width(text: &str, size: f32, w: &Window) -> f32 {
    lay(&[super::item_tip::text::span(text, Face { size, ..super::item_tip::text::BADGE_FACE }, FG)], super::item_tip::text::BADGE_FACE, f32::MAX, true, w).w
}

/// The words, and how far from the left they start.
fn seat(row: &TipRow, wide: f32, at: f32, w: &Window) -> (Rc<Rich>, f32) {
    let sized = |size: f32, most: f32| {
        let strut = Face { size, lead: LINE * gpui::text_scale() / size, ..LINE_FACE };
        let spans: Vec<Span> = row.words.iter().map(|s| { let size = s.face.size * size / LINE_FACE.size; Span { face: Face { size, lead: LINE * gpui::text_scale() / size, ..s.face }, ..s.clone() } }).collect();
        lay(&spans, strut, most, false, w)
    };
    let more = row.after.as_ref().map_or(0., |a| a.0);
    let tags: f32 = row.tags.iter().map(|t| t.0 + 5.).sum();
    let left = (18. + tags).max(row.indent);
    // The same whether it is picked or not: a click doesn't move or wrap the words.
    let right = if row.nums.is_some() && !row.head { at } else { wide - row.ranges.as_ref().map_or(4., |r| range_width(r, w) + 10.) } - 6.;
    let one = LINE * gpui::text_scale() * 1.5;
    // On one line if a slightly smaller text gets it there.
    let most = wide - 108. - more;
    let mut size = 15.;
    let mut text = sized(size, most);
    if text.h > one && let Some((s, t)) = [14.5, 14., 13.5].into_iter().map(|s| (s, sized(s, most))).find(|t| t.1.h < one) { (size, text) = (s, t) }
    let high = text.h;
    loop {
        let x = (wide - text.w - more) / 2.;
        let (need, room) = (left - x, right - (x + text.w + more));
        if need <= room { return (Rc::new(text), x + need.max(room.min(0.))) }
        if size <= if high > one { 12.5 } else { 11.5 } { break }
        size -= 0.5;
        text = sized(size, most);
        if text.h > high { text = sized(size, wide - 72.) }
    }
    // It wraps between what stands at its ends.
    let text = sized(size, (right - left).max(120.));
    let x = left + (right - left - text.w - more).max(0.) / 2.;
    (Rc::new(text), x)
}

impl Panel {
    /// `at`: where the numbers start.
    pub(crate) fn drawn_line(&mut self, mut row: TipRow, wide: f32, at: f32, alt: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (text, x) = seat(&row, wide, at, window);
        let high = text.h.max(LINE);
        let tags = std::mem::take(&mut row.tags);
        let after = row.after.take().map(|(_, art)| div().absolute().left(px(x + text.w)).top(px((high - LINE) / 2.)).child(art));
        let id = row.id;
        let pointed = matches!((id, self.tooltip.hover), (Some(LineId::Row(a)), Some(b)) if a == b);
        let held = matches!(self.drag, Some(super::Drag::Along { id: d, moved: true, .. }) if Some(d) == id);
        let numbers = row.shows_numbers();
        let mark = |edge: Rgba, ends: gpui::Background| div().absolute().inset_0().bg(ends).child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(edge));
        let will = match id { Some(LineId::Row(r)) => self.will_be(r), _ => None };
        let name = match id { Some(LineId::Row(r)) => ("tip-row", r.0 as usize), Some(LineId::Added(i)) => ("tip-added", i), Some(LineId::Group(g)) => ("tip-group", g as usize), Some(LineId::Head(n)) => ("tip-head", n as usize), None => ("tip-line", 0) };
        let line = div().map(|d| if id.is_some() { d.marked(name) } else { d.id(("tip-fixed", (text.w * 64.) as usize)) }).group("tip-line").relative().w(px(wide)).h(px(high))
            .when(row.head, |d| d.bg(if row.not { ca(0x8a3a30, 0.16) } else { ca(0xd4a64a, 0.09) }))
            .when_some(id.filter(|_| !row.head), |d, _| d.cursor_pointer().hover(|s| s.bg(ca(0xd4a64a, 0.10))))
            .when(pointed || held, |d| d.bg(ca(0xd4a64a, 0.10)))
            .when(row.on && row.any, |d| d.child(mark(super::tooltip_tablet::ANY_LINE, linear_gradient(90., linear_color_stop(ca(0x3f8f88, 0.28), 0.), linear_color_stop(ca(0x3f8f88, 0.02), 0.7)))))
            .when(row.on && !row.not && !row.head && !row.any, |d| d.child(mark(ACCENT, linear_gradient(90., linear_color_stop(ca(0xd4a64a, 0.20), 0.), linear_color_stop(ca(0xd4a64a, 0.02), 0.7)))))
            .when(row.not, |d| d.child(mark(MOD_CORRUPTED, linear_gradient(90., linear_color_stop(ca(0xd23a2a, 0.20), 0.), linear_color_stop(ca(0xd23a2a, 0.), 0.7)))))
            .when(row.part && !row.on && !row.not, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(c(0x3f8f88))))
            .when_some(will, |d, to| d.opacity(if to { 1. } else { 0.6 }).when(to, |d| d.bg(ca(0xd4a64a, 0.16))));
        let words = div().absolute().left(px(x)).top(px((high - text.h) / 2.)).marked((if matches!(id, Some(LineId::Row(_))) { "words" } else { "own-words" }, name.1)).w(px(text.w)).h(px(text.h)).child(text.draw());
        let words = if let Some(line) = &row.skill { self.skill_on_hover(words, line) } else { match (&row.named, &row.help) { (Some(f), _) if super::row::named_item(f).is_some() => self.words_on_hover(words, f, None), (Some(f), _) => self.tiers_after(words, f, std::time::Duration::from_millis(500)), (None, Some(t)) => words.tooltip(woke_ui::widgets::tip(t.clone())), _ => words } };
        let mut left = 18.;
        let tags = tags.into_iter().map(|(w, tag)| { let at = left; left += w + 5.; div().absolute().left(px(at)).top_0().h(px(LINE)).flex().items_center().child(tag) }).collect::<Vec<_>>();
        let ranges = row.ranges.as_ref().map(|r| div().marked(("tip-range", name.1)).absolute().right(px(6.)).top_0().h(px(LINE)).flex().items_center().num(px(11.5)).text_color(c(0x77705f)).whitespace_nowrap().children(places::word(|| format!("range {r}"))).child(r.clone()));
        let bar = row.reach.as_ref().filter(|_| numbers).map(|r| roll_bar(r, match row.nums.unwrap_or_default() { [min, _] if row.exact => [min, min], n => n }, row.value, pointed || held));
        let nums = id.filter(|_| numbers).map(|id| {
            let top = high - (LINE + 18.) / 2.;
            // An empty max would cover the range: with Alt it is in the box the number opens.
            self.line_numbers(id, row.nums.unwrap_or_default(), row.exact, alt && row.ranges.is_some() || matches!(id, LineId::Head(super::numbers::Num::RequiredLevel | super::numbers::Num::Uses)), pointed || held, window, cx).absolute().left(px(at)).top(px(top))
        });
        let line = line.child(words).children(after).children(tags).children(ranges).children(bar).children(nums);
        let Some(id) = id else { return line.into_any_element() };
        let slides = numbers && row.reach.is_some();
        let line = match id {
            LineId::Row(row) => line
                // With Alt a click only keeps the tooltip of what it is on.
                .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| if !(e.modifiers().alt && w.tooltip_kept()) { this.tip_click(row, e.modifiers().control, cx) }))
                .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(row, e, cx)))
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.tip_exclude(row, cx) })),
            LineId::Head(n) => line.on_click(cx.listener(move |this, _, _, cx| if !this.dragged() { this.switch_num(n, cx) })),
            LineId::Added(at) => line
                .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| this.click_added(at, e.modifiers().control, cx)))
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.exclude_added(at, cx) })),
            LineId::Group(_) => line,
        };
        line.on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                if e.modifiers.control || e.modifiers.shift { return }
                if slides { this.grab_line(id, Grab::Line, End::Min, e, None, cx) } else if let LineId::Row(row) = id { this.start_sweep(row) }
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| if slides { this.grab_line(id, Grab::Line, End::Max, e, None, cx) }))
            .on_mouse_up(MouseButton::Right, cx.listener(move |this, e: &MouseUpEvent, w, cx| {
                if this.dragged() || this.rate_line(id, e.position, cx) { return }
                match id { LineId::Row(row) => this.open_menu(row, e.position, cx), LineId::Added(at) => this.open_added_menu(at, e.position, cx), _ => return }
                w.focus(&this.menu_focus, cx);
            }))
            .child(self.remove_mark(id, cx)).child(woke_ui::cursors::lens_with_ctrl()).into_any_element()
    }

    /// The x at the left end, while the mouse is on the line.
    fn remove_mark(&self, id: LineId, cx: &mut Context<Self>) -> AnyElement {
        let name = match id { LineId::Row(row) => ("tip-remove", row.0 as usize), LineId::Added(at) => ("tip-remove-added", at), LineId::Group(g) => ("tip-remove-group", g as usize), LineId::Head(_) => return div().into_any_element() };
        div().marked(name).absolute().left(px(3.)).top(px(3.)).size(px(16.)).flex().items_center().justify_center().text_color(c(0x8f8778)).opacity(0.)
            .group_hover("tip-line", |s| s.opacity(1.)).hover(|s| s.text_color(c(0xff8a7a))).child(icon('\u{f00d}', px(10.)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); match id { LineId::Row(row) => this.tip_remove(row, cx), LineId::Added(at) => this.remove_added(at, cx), LineId::Group(g) => this.drop_group(g, cx), LineId::Head(_) => () } })).into_any_element()
    }

    /// "≥ 135": plain gold text. Its boxes show while the mouse is on the line, and take no room of their own.
    fn line_numbers(&mut self, id: LineId, [min, max]: [Option<f64>; 2], exact: bool, no_empty: bool, shown: bool, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        // With a max alone that comes first.
        let ends = if min.is_none() && max.is_some() { [(End2::Max, max), (End2::Min, min)] } else { [(End2::Min, min), (End2::Max, max)] };
        let signs = match (min, max) { _ if exact => ["=", ""], (Some(_), Some(_)) => ["", "\u{2013}"], (Some(_), None) => ["\u{2265}", ""], (None, Some(_)) => ["\u{2264}", ""], _ => ["", ""] };
        let (spots, cells) = (self.tooltip.spots.clone(), self.tooltip.cells.clone());
        let ready = no_empty && (min.is_some() || max.is_some());
        let sides: Vec<AnyElement> = ends.into_iter().zip(signs).filter(|((end, v), _)| if exact { *end == End2::Min } else { v.is_some() || !ready }).map(|((end, v), sign)| {
            let field = self.number_box(id.number(end), if end == End2::Min { "min" } else { "max" }, window, cx);
            field.update(cx, |f, _| { f.set_colour(GOLD_HI); f.set_align(gpui::TextAlign::Left) });
            let to = id.number(end);
            // Of two, each is as wide as its number, so the sign stands right between them.
            let wide = v.map_or(BOX, |v| room(v, window)).max(if min.is_some() && max.is_some() { 0. } else { BOX });
            let cell = div().marked(match end { End2::Min => "tip-min", End2::Max => "tip-max" }).relative().w(px(wide)).h(px(18.)).px(px(3.)).flex().items_center().rounded(px(2.)).border_1().border_color(gpui::transparent_black()).num(px(12.5)).semibold()
                .group_hover("tip-line", |s| s.bg(WELL).border_color(FRAME)).when(shown, |d| d.bg(WELL).border_color(FRAME)).hover(|s| s.border_color(FRAME_LIT))
                .when(v.is_none(), |d| d.group_hover("tip-line", |s| s.opacity(1.)).when(!shown, |d| d.opacity(0.)))
                .child(field).child(canvas({ let cells = cells.clone(); move |b, _, _| cells.borrow_mut().push((id, b)) }, |_, _, _, _| ()).absolute().size_full())
                .child(div().absolute().inset_0().cursor(woke_ui::cursors::NUMBER)
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.grab_line(id, Grab::Number(end), end.into(), e, None, cx) })))
                .on_click(|_, _, cx| cx.stop_propagation())
                .on_scroll(cx.listener(move |this, e, _, cx| this.wheel(to, e, cx)));
            div().flex().child(div().w(px(SIGN)).num(px(12.)).semibold().line_height(px(18.)).text_center().text_color(FRAME_HI).child(sign)).child(cell).into_any_element()
        }).collect();
        div().flex().h(px(18.)).children(sides)
            .child(canvas(move |b, _, _| { spots.borrow_mut().insert(Pop::Number(id), b); }, |_, _, _, _| ()).absolute().size_full())
    }
}

/// Under a picked line the mouse is on: every tier, the item's own the lighter stretch, and what is searched.
fn roll_bar(r: &Reach, nums: [Option<f64>; 2], value: Option<f64>, shown: bool) -> AnyElement {
    div().absolute().left(px(BAR_SIDE)).right(px(BAR_SIDE)).bottom(px(1.)).h(px(3.)).bg(c(0x2a2114)).when(!shown, |d| d.opacity(0.)).group_hover("tip-line", |s| s.opacity(1.))
        .children(marks(r, nums, value, 3.)).into_any_element()
}
/// What stands on a bar `high` px high.
pub(crate) fn marks(r: &Reach, [min, max]: [Option<f64>; 2], value: Option<f64>, high: f32) -> Vec<AnyElement> {
    let at = |v: f64| relative(r.at(v) as f32);
    let part = |from: f64, to: f64, ink: Rgba| div().absolute().top_0().h(px(high)).left(at(from)).w(relative((r.at(to) - r.at(from)).max(0.) as f32)).bg(ink).into_any_element();
    let mut out = vec![part(r.own.0, r.own.1, ca(0xffe2a0, 0.28))];
    out.push(part(min.unwrap_or(r.lo), max.unwrap_or(r.hi), FRAME_HI));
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
