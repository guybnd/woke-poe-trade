//! One line of the tooltip look: its words in the middle, what you do with it at its left, numbers alone at its right.
use super::Panel;
use super::item_tip::text::{Face, LINE_FACE, Rich, Span, brighter, lay};
use super::motion::Fill;
use super::numbers::End2;
use super::tooltip::{BAR_SIDE, Grab, LineId, Pop};
use gpui::{AnyElement, Bounds, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Rgba, Window, canvas, div, prelude::*, px, relative};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::look::reach::Reach;
use woke_price::look::slider::End;
use woke_price::*;
use super::tooltip::Marked as _;
use woke_ui::parts::moves;
use woke_ui::places;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;

/// A line's height, for each line of its words.
pub(crate) const LINE: f32 = 22.;
/// How wide a number and its sign are.
const SIGN: f32 = 8.;
/// Half of what can be grabbed of a line's bar: about as much of it is over the next line as in its own.
const HANGS: f32 = 6.;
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
    // On one line if a slightly smaller text gets it there, and no wider than it can still shrink to beside Alt's ranges.
    let most = wide - 130. - more;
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
        // Picked words are brighter, each in its own colour, on a soft glow.
        let glow = (row.on && !row.not && !row.head).then(|| {
            let own = row.words.clone();
            let ink = if row.any { ca(0x3f8f88, 0.05) } else { ca(0xffc85a, 0.035) };
            for s in &mut row.words { s.color = ink.into(); s.under = None; s.say = None }
            let glow = seat(&row, wide, at, window).0;
            row.words = own.into_iter().map(|s| Span { color: brighter(s.color), ..s }).collect();
            glow
        });
        let (text, x) = seat(&row, wide, at, window);
        let high = text.h.max(LINE);
        let tags = std::mem::take(&mut row.tags);
        let after = row.after.take().map(|(_, art)| div().absolute().left(px(x + text.w)).top(px((high - LINE) / 2.)).child(art));
        let id = row.id;
        let pointed = matches!((id, self.tooltip.hover), (Some(LineId::Row(a)), Some(b)) if a == b);
        let held = matches!(self.drag, Some(super::Drag::Along { id: d, moved: true, .. }) if Some(d) == id);
        // Another line passed while one is dragged isn't it.
        let lit = pointed || held || !self.dragged() && id.is_some() && self.tooltip.at.map(|(at, _)| at) == id;
        let numbers = row.shows_numbers();
        let fill = if row.not { Some(Fill::Not) } else if row.on && row.any { Some(Fill::Any) } else if row.on && !row.head { Some(Fill::Wanted) } else { None };
        let will = match id { Some(LineId::Row(r)) => self.will_be(r), _ => None };
        let name = match id { Some(LineId::Row(r)) => ("tip-row", r.0 as usize), Some(LineId::Added(i)) => ("tip-added", i), Some(LineId::Group(g)) => ("tip-group", g as usize), Some(LineId::Head(n)) => ("tip-head", n as usize), None => ("tip-line", 0) };
        let line = div().map(|d| if id.is_some() { d.marked(name) } else { d.id(("tip-fixed", (text.w * 64.) as usize)) }).relative().w(px(wide)).h(px(high))
            .when(row.head, |d| d.bg(if row.not { ca(0x8a3a30, 0.16) } else { ca(0xd4a64a, 0.09) }))
            // No gold line round it: the bar of its number lies over the lower edge and would cut it.
            .when_some(id.filter(|_| !row.head), |d, id| d.cursor(woke_ui::cursors::ROW).child(self.tooltip.motion.points(id, ca(0xd4a64a, 0.10), lit)))
            .child(self.tooltip.motion.fill(id, fill))
            .when(row.part && !row.on && !row.not, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(c(0x3f8f88))))
            .when_some(will, |d, to| d.opacity(if to { 1. } else { 0.6 }).when(to, |d| d.bg(ca(0xd4a64a, 0.16))));
        let words = div().absolute().left(px(x)).top(px((high - text.h) / 2.)).marked((if matches!(id, Some(LineId::Row(_))) { "words" } else { "own-words" }, name.1)).w(px(text.w)).h(px(text.h)).children(glow.map(|g| div().absolute().top_0().left_0().child(g.draw_glow()))).child(text.draw());
        let words = if let Some(line) = &row.skill { self.skill_on_hover(words, line) } else { match (&row.named, &row.help) { (Some(f), _) if super::row::named_item(f).is_some() => self.words_on_hover(words, f, None), (Some(f), _) => self.tiers_after(words, f, std::time::Duration::from_millis(500)), (None, Some(t)) => words.tooltip(woke_ui::widgets::tip(t.clone())), _ => words } };
        let mut left = 18.;
        let tags = tags.into_iter().map(|(w, tag)| { let at = left; left += w + 5.; div().absolute().left(px(at)).top_0().h(px(LINE)).flex().items_center().child(tag) }).collect::<Vec<_>>();
        let ranges = row.ranges.as_ref().map(|r| div().marked(("tip-range", name.1)).absolute().right(px(6.)).top_0().h(px(LINE)).flex().items_center().num(px(11.5)).text_color(c(0x77705f)).whitespace_nowrap().children(places::word(|| format!("range {r}"))).child(r.clone()));
        // Between what stands at the left and the numbers, which would cover its handles. Rings are a slider of their own.
        let sides = (BAR_SIDE.max(left + 7.), wide - at + 10.);
        let bar = id.zip(row.reach.as_ref()).filter(|_| numbers && after.is_none()).map(|(id, r)| self.line_bar(id, sides, r, row.nums.unwrap_or_default(), row.exact, row.value, lit || self.tooltip.widening && matches!(id, LineId::Row(_)), cx));
        let nums = id.filter(|_| numbers).map(|id| {
            let top = high - (LINE + 18.) / 2.;
            // An empty max would cover the range: with Alt it is in the box the number opens.
            self.line_numbers(id, row.nums.unwrap_or_default(), row.exact, alt && row.ranges.is_some() || matches!(id, LineId::Head(super::numbers::Num::RequiredLevel | super::numbers::Num::Uses)), lit, window, cx).absolute().left(px(at)).top(px(top))
        });
        // They come and go with Alt.
        let ranges = ranges.map(|r| self.tooltip.motion.came(("range comes", name.1), moves::popover_comes, r));
        let line = line.child(words).children(after).children(tags).children(ranges).children(bar).children(nums);
        let Some(id) = id else { return line.into_any_element() };
        let (slides, exact) = (numbers && row.reach.is_some(), row.exact);
        let line = match id {
            LineId::Row(row) => line
                .on_mouse_move(cx.listener(move |this, e, _, cx| this.sweep(row, e, cx)))
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, e: &MouseDownEvent, _, cx| if !this.under_bar(id, e.position) { cx.stop_propagation(); this.tip_exclude(row, cx) })),
            LineId::Added(at) => line
                .on_mouse_down(MouseButton::Middle, cx.listener(move |this, e: &MouseDownEvent, _, cx| if !this.under_bar(id, e.position) { cx.stop_propagation(); this.exclude_added(at, cx) })),
            LineId::Head(_) | LineId::Group(_) => line,
        };
        line.on_click(cx.listener(move |this, e: &ClickEvent, w, cx| if !this.under_bar(id, e.position()) { this.click_line(id, e, w, cx) }))
            .on_mouse_move(cx.listener(move |this, e: &gpui::MouseMoveEvent, _, cx| if !this.under_bar(id, e.position) { this.mouse_at(id, false, cx) }))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if !on { this.mouse_left(id, false, cx) }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                if std::mem::take(&mut this.tooltip.on_bar) || this.under_bar(id, e.position) || e.modifiers.control || e.modifiers.shift { return }
                if slides { let end = this.end_here(id, exact, e); this.grab_line(id, Grab::Line, end, e, None, cx) } else if let LineId::Row(row) = id { this.start_sweep(row) }
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| if !std::mem::take(&mut this.tooltip.on_bar) && !this.under_bar(id, e.position) && slides { let end = this.end_here(id, exact, e); this.grab_line(id, Grab::Line, end, e, None, cx) }))
            .on_mouse_up(MouseButton::Right, cx.listener(move |this, e: &MouseUpEvent, w, cx| {
                if this.dragged() || this.under_bar(id, e.position) || this.rate_line(id, e.position, cx) { return }
                match id { LineId::Row(row) => this.open_menu(row, e.position, cx), LineId::Added(at) => this.open_added_menu(at, e.position, cx), _ => return }
                w.focus(&this.menu_focus, cx);
            }))
            .child(self.remove_mark(id, lit, cx)).child(woke_ui::cursors::lens_with_ctrl()).into_any_element()
    }

    /// The mouse is on a line, or on the part of its bar that `hangs` over the next one.
    fn mouse_at(&mut self, id: LineId, hangs: bool, cx: &mut Context<Self>) { if self.tooltip.at.replace((id, hangs)) != Some((id, hangs)) { cx.notify() } }
    fn mouse_left(&mut self, id: LineId, hangs: bool, cx: &mut Context<Self>) { if self.tooltip.at == Some((id, hangs)) { self.tooltip.at = None; cx.notify() } }
    /// A click on a line, or on its bar: a drag that ends there is none.
    fn click_line(&mut self, id: LineId, e: &ClickEvent, w: &Window, cx: &mut Context<Self>) {
        if self.dragged() || self.tooltip.slid { return }
        match id {
            // With Alt a click only keeps the tooltip of what it is on.
            LineId::Row(row) => if !(e.modifiers().alt && w.tooltip_kept()) { self.tip_click(row, e.modifiers().control, cx) },
            LineId::Head(n) => self.switch_num(n, cx),
            LineId::Added(at) => self.click_added(at, e.modifiers().control, cx),
            LineId::Group(_) => {}
        }
    }
    /// There the bar of the line above is over this one.
    fn under_bar(&self, id: LineId, at: gpui::Point<Pixels>) -> bool { self.tooltip.low.get().is_some_and(|(of, b)| of != id && b.contains(&at)) }

    /// The x at the left end, while the mouse is on the line.
    fn remove_mark(&self, id: LineId, lit: bool, cx: &mut Context<Self>) -> AnyElement {
        let name = match id { LineId::Row(row) => ("tip-remove", row.0 as usize), LineId::Added(at) => ("tip-remove-added", at), LineId::Group(g) => ("tip-remove-group", g as usize), LineId::Head(_) => return div().into_any_element() };
        div().marked(name).absolute().left(px(3.)).top(px(3.)).size(px(16.)).flex().items_center().justify_center().text_color(c(0x8f8778)).when(!lit, |d| d.opacity(0.))
            .hover(|s| s.text_color(c(0xff8a7a))).child(icon('\u{f00d}', px(10.)))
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
            let tick = self.tooltip.motion.number(to, v, self.drag.is_some() || field.read(cx).is_focused(window), window, cx);
            let text = |v: f64| div().absolute().inset_0().px(px(3.)).flex().items_center().text_color(GOLD_HI).child(show_number(v));
            // Of two, each is as wide as its number, so the sign stands right between them.
            // An empty one gives up what the other takes more.
            let over = min.or(max).map_or(0., |v| room(v, window) - BOX).max(0.);
            let wide = v.map_or(BOX - over, |v| room(v, window)).max(if min.is_some() && max.is_some() { 0. } else if v.is_none() { 30. } else { BOX });
            let cell = div().marked(match end { End2::Min => "tip-min", End2::Max => "tip-max" }).relative().w(px(wide)).h(px(18.)).px(px(if v.is_none() && over > 0. { 1. } else { 3. })).flex().items_center().rounded(px(2.)).border_1().border_color(gpui::transparent_black()).num(px(12.5)).semibold()
                .when(shown, |d| d.bg(WELL).border_color(FRAME)).hover(|s| s.border_color(FRAME_LIT))
                .when(v.is_none(), |d| d.when(!shown, |d| d.opacity(0.)))
                .map(|d| match tick {
                    None => d.child(field),
                    Some(v) => { field.update(cx, |f, _| f.set_colour(gpui::transparent_black())); d.child(field).child(text(v)) }
                })
                .child(canvas({ let cells = cells.clone(); move |b, _, _| cells.borrow_mut().push((id, b)) }, |_, _, _, _| ()).absolute().size_full())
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

impl Panel {
    /// Between a picked line the mouse is on and the next one, clear of the words of both: every tier, the item's own the lighter stretch, and what is searched between
    /// its two handles. A handle is taken from well beside it; elsewhere on the bar a drag brings one to the pointer, and
    /// a click is one on the line.
    #[allow(clippy::too_many_arguments)]
    fn line_bar(&self, id: LineId, sides: (f32, f32), r: &Reach, [min, max]: [Option<f64>; 2], exact: bool, value: Option<f64>, shown: bool, cx: &mut Context<Self>) -> AnyElement {
        let (motion, held) = (self.tooltip.motion.clone(), self.drag.is_some());
        let track: Rc<Cell<Bounds<Pixels>>> = Rc::default();
        let name = gpui::SharedString::from(format!("{id:?} bar"));
        let (lo, hi) = (min.map_or(0., |v| r.at(v)), if exact { min } else { max }.map_or(1., |v| r.at(v)));
        let ends = [(End::Min, lo, min), (End::Max, hi, max)].into_iter().filter(|(end, ..)| !exact || *end == End::Min);
        let handles: Vec<AnyElement> = ends.map(|(end, k, v)| {
            let (track, rail) = (track.clone(), track.clone());
            let take = move |this: &mut Panel, e: &MouseDownEvent, _: &mut Window, cx: &mut Context<Panel>| { cx.stop_propagation(); this.grab_line(id, Grab::Bar, end, e, Some(track.get()), cx) };
            let (ink, edge) = if v.is_some() { (FRAME_HI, GOLD_HI) } else { (c(0x2a2114), FRAME_HI) };
            let el = div().marked(gpui::SharedString::from(format!("{name} {end:?}"))).absolute().left(relative(k as f32)).ml(px(-8.)).top(px(-HANGS + 1.)).w(px(16.)).h(px(2. * HANGS)).pt(px(2.)).flex().justify_center().cursor(woke_ui::cursors::NUMBER).group("tip-handle")
                .child(div().w(px(6.)).h(px(9.)).rounded(px(2.)).border_1().border_color(edge).bg(ink).group_hover("tip-handle", |s| s.bg(GOLD_HI)))
                .on_mouse_down(MouseButton::Left, cx.listener(take.clone())).on_mouse_down(MouseButton::Right, cx.listener(take))
                .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| this.click_line(id, e, w, cx)));
            motion.shifts((name.clone(), end as usize), rail, held, el).into_any_element()
        }).collect();
        let bar = track.clone();
        let along = move |this: &mut Panel, e: &MouseDownEvent, _: &mut Window, cx: &mut Context<Panel>| {
            let t = bar.get();
            let k = f64::from(f32::from(e.position.x - t.left()) / f32::from(t.size.width).max(1.));
            // Of two, the nearer one. An end that asks for nothing is taken from its own half.
            let end = if exact { End::Min } else if e.button == MouseButton::Right { End::Max } else {
                let half = if this.on_right(e.position) { End::Max } else { End::Min };
                match (min, max) { (Some(_), Some(_)) => if (k - hi).abs() < (k - lo).abs() { End::Max } else { End::Min }, (None, Some(_)) if k >= hi => End::Max, (Some(_), None) if k <= lo => End::Min, _ => half }
            };
            this.grab_line(id, Grab::Bar, end, e, Some(t), cx);
            this.tooltip.on_bar = true;
        };
        let rail = div().absolute().left_0().right_0().top(px(HANGS - 1.)).h(px(3.)).bg(c(0x2a2114))
            .child(canvas({ let bars = self.tooltip.bars.clone(); move |b, _, _| { track.set(b); bars.borrow_mut().insert(id, b); } }, |_, _, _, _| ()).absolute().size_full())
            .children(marks(r, value, 3., motion.stretch((name.clone(), 2usize), lo, if exact { lo } else { hi }, held)))
            .child(div().marked(gpui::SharedString::from(format!("{name} all"))).absolute().left(px(-8.)).right(px(-8.)).top(px(-HANGS + 1.)).h(px(2. * HANGS)).cursor(woke_ui::cursors::NUMBER).on_mouse_down(MouseButton::Left, cx.listener(along.clone())).on_mouse_down(MouseButton::Right, cx.listener(along)))
            .children(handles);
        let place = |d: gpui::Div| d.absolute().left(px(sides.0)).right(px(sides.1)).h(px(2. * HANGS));
        // Nobody sees it: it stays inside its line, so it takes no press from the next one.
        if !shown { return place(div()).bottom_0().opacity(0.).child(rail).into_any_element() }
        let low = self.tooltip.low.clone();
        let below = div().marked(gpui::SharedString::from(format!("{name} below"))).absolute().left(px(-8.)).right(px(-8.)).top(px(HANGS + 1.)).bottom_0()
            .child(canvas(move |b, _, _| low.set(Some((id, b))), |_, _, _, _| ()).absolute().size_full())
            .on_mouse_move(cx.listener(move |this, _, _, cx| this.mouse_at(id, true, cx))).on_hover(cx.listener(move |this, on: &bool, _, cx| if !on { this.mouse_left(id, true, cx) }))
            // Neither line hears a press here, but a click is on the bar's own.
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| this.click_line(id, e, w, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, _| this.tooltip.on_bar = false)).on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, _| this.tooltip.on_bar = false));
        let whole = div().relative().size_full().child(below).child(rail).into_any_element();
        // Over the next line, but no further than the window's own list goes.
        place(div()).bottom(px(1. - HANGS)).child(canvas(move |b, w, cx| {
            let mut whole = whole;
            whole.layout_as_root(b.size.map(gpui::AvailableSpace::Definite), w, cx);
            let within = w.content_mask();
            w.defer_draw(whole, b.origin, 0, Some(within));
        }, |_, _, _, _| ()).size_full()).into_any_element()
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
