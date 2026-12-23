//! A row's right-click menu, over everything else in the window.
use super::Panel;
use gpui::{AnyElement, Context, KeyDownEvent, Pixels, Point, anchored, deferred, div, prelude::*, px};
use woke_price::RowId;
use woke_price::actions::rolls::RollPreset;
use woke_price::actions::{Action, Entry, Keys, MenuItem};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

pub(crate) struct Menu {
    pub row: RowId,
    pub at: Point<Pixels>,
    items: Vec<MenuItem>,
    /// The line the arrow keys or the mouse are on.
    lit: Option<usize>,
}
impl Menu {
    pub fn new(row: RowId, at: Point<Pixels>, items: Vec<MenuItem>) -> Menu {
        Menu { row, at, items, lit: None }
    }
    fn step(&mut self, by: isize) {
        let n = self.items.len() as isize;
        let from = self.lit.map_or(if by > 0 { -1 } else { n }, |l| l as isize);
        self.lit = (1..=n).map(|k| (from + by * k).rem_euclid(n) as usize).find(|i| matches!(self.items[*i], MenuItem::Entry(_)));
    }
}

/// A line's picture, from the first words of its label.
fn glyph(label: &str) -> char {
    const BY_WORD: [(&str, char); 18] = [
        ("Stash search", '\u{f187}'), ("Search", '\u{f002}'), ("Remove", '\u{f1f8}'), ("Clear", '\u{f00d}'),
        ("Put back", '\u{f2ea}'), ("Back to", '\u{f2ea}'), ("Fractured", '\u{f3a5}'), ("Change to", '\u{f362}'),
        ("Exclude", '\u{f05e}'), ("Split", '\u{f126}'), ("Show the mod", '\u{f126}'), ("Fold", '\u{f066}'),
        ("My roll", '\u{f05b}'), ("Next tier", '\u{f062}'), ("Top of", '\u{f062}'), ("Bottom of", '\u{f063}'),
        ("All tiers", '\u{f5fd}'), ("Mod text", '\u{f0c5}'),
    ];
    if label.ends_with("under") { return '\u{f063}' }
    if label.ends_with("over") { return '\u{f062}' }
    BY_WORD.iter().find(|w| label.starts_with(w.0)).map_or('\u{f111}', |w| w.1)
}
fn heading_glyph(words: &str) -> char {
    match words { "Search" => '\u{f002}', "Min" | "Max" => '\u{f1de}', "Copy" => '\u{f0c5}', "Price as" => '\u{f362}', _ => '\u{f2f9}' }
}

impl Panel {
    pub(crate) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.menu.as_ref()?;
        let lines: Vec<AnyElement> = m.items.iter().enumerate().map(|(i, item)| match item {
            MenuItem::Heading(words) => div().flex().items_center().gap(px(7.)).px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD)
                .when(i > 0, |d| d.mt(px(3.)).border_t_1().border_color(LINE))
                .child(icon(heading_glyph(words), px(10.)).text_color(FRAME_HI)).child(*words).into_any_element(),
            MenuItem::TickPref => self.tick_switch(m.row, cx),
            MenuItem::Entry(e) => self.menu_line(m, i, e, cx),
        }).collect();
        let shut = |this: &mut Panel, cx: &mut Context<Panel>| { this.menu = None; cx.notify() };
        Some(deferred(anchored().position(m.at).snap_to_window_with_margin(px(8.)).child(
            div().id("menu").occlude().track_focus(&self.menu_focus).min_w(px(200.)).max_w(px(320.)).max_h(px(620.)).overflow_y_scroll().p(px(4.)).flex().flex_col()
                .bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
                .body(MD).text_color(FG)
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.menu_key(e, cx)))
                .on_mouse_down_out(cx.listener(move |this, _, _, cx| shut(this, cx)))
                .children(lines))).with_priority(10).into_any_element())
    }

    fn menu_line(&self, m: &Menu, i: usize, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let (id, action, lit) = (m.row, e.action.clone(), m.lit == Some(i));
        let after_line = i > 0 && matches!(m.items[i - 1], MenuItem::Entry(_));
        let square = div().flex_none().size(px(22.)).flex().items_center().justify_center().rounded(px(2.)).border_1()
            .bg(if e.checked { ACCENT_SOFT } else { c(0x120e09) })
            .border_color(if e.checked || lit { FRAME_HI } else { ca(0x6b5636, 0.55) })
            .text_color(if e.checked || lit { GOLD_HI } else { GOLD });
        let mark = if e.checked { '\u{f00c}' } else { glyph(&e.label) };
        let mark = icon(mark, px(if mark == '\u{f111}' { 4. } else { 11. })).when(mark == '\u{f111}', |d| d.opacity(0.6));
        div().id(("line", i)).flex().flex_none().items_center().gap(px(9.)).h(px(28.)).pl(px(6.)).pr(px(8.)).rounded(px(2.)).border_1().cursor_pointer()
            .border_color(gpui::transparent_black())
            .when(after_line && !lit, |d| d.border_t_1().border_color(LINE_SOFT))
            .when(lit, |d| d.bg(ACCENT_SOFT).border_color(ca(0xd9c08a, 0.6)))
            .on_hover(cx.listener(move |this, over, _, cx| if let (true, Some(m)) = (*over, &mut this.menu) { m.lit = Some(i); cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| this.pick(id, &action, cx)))
            .child(square.child(mark))
            .child(div().flex_1().min_w_0().flex().items_baseline().gap(px(5.)).whitespace_nowrap().child(div().truncate().child(e.label.clone()))
                .when(!e.note.is_empty(), |d| d.child(div().flex_none().text_size(SM).text_color(DIM).child(e.note.clone()))))
            .when(!e.value.is_empty(), |d| d.child(div().flex_none().min_w(px(34.)).px(px(6.)).num(MD).semibold().line_height(px(18.)).text_center().rounded(px(2.))
                .border_1().border_color(ca(0x6b5636, 0.7)).bg(WELL).text_color(GOLD_HI).child(e.value.clone())))
            .when(!e.keys.is_empty(), |d| d.child(div().flex_none().ml(px(12.)).num(XS).px(px(5.)).line_height(px(16.)).rounded(px(2.)).border_1().border_color(LINE).text_color(DIM).child(e.keys)))
            .into_any_element()
    }

    /// Auto, Always, Never: stays open, so the lit one follows the choice.
    fn tick_switch(&self, id: RowId, cx: &mut Context<Self>) -> AnyElement {
        let now = self.row(id).and_then(|r| self.kit.choices.get(r));
        let line = ca(0x6b5636, 0.8);
        let options = [
            ("Auto", None, None, "Ticked or not as the price check decides"),
            ("Always", Some(true), Some('\u{f00c}'), "Always tick this mod on new price checks"),
            ("Never", Some(false), Some('\u{f05e}'), "Never tick this mod on new price checks"),
        ];
        div().flex().flex_none().mx(px(6.)).mt(px(2.)).mb(px(6.)).border_1().border_color(line).rounded(px(2.)).overflow_hidden()
            .children(options.into_iter().enumerate().map(|(i, (word, choice, mark, help))| {
                div().id(word).flex_1().flex().items_center().justify_center().gap(px(5.)).py(px(3.)).px(px(4.)).cursor_pointer().text_color(DIM)
                    .when(i > 0, |d| d.border_l_1().border_color(line))
                    .hover(|s| s.text_color(FG).bg(ACCENT_SOFT))
                    .when(now == choice, |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI).shadow(vec![shadow(0., -2., 0., 0., GOLD, true)]))
                    .tooltip(tip(help)).children(mark.map(|m| icon(m, px(10.)))).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_tick(id, choice, cx)))
            })).into_any_element()
    }

    fn menu_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(m) = &mut self.menu else { return };
        match e.keystroke.key.as_str() {
            "down" => m.step(1),
            "up" => m.step(-1),
            "escape" => self.menu = None,
            "enter" | "space" => {
                let picked = m.lit.and_then(|i| match &m.items[i] { MenuItem::Entry(e) => Some(e.action.clone()), _ => None });
                let row = m.row;
                if let Some(a) = picked { self.pick(row, &a, cx) }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Panel {
    /// Does one thing a mouse would, for drawing it off screen: `click=text`,
    /// `only=text`, `not=text`, `split=text`, `menu=text`, `tiers`, `details`,
    /// `hidden`, `base`, `value`, `any`, `near`, `top`, `search`, `exchange`, `chart`, `unit`, `online`.
    pub fn show(&mut self, step: &str, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let (what, text) = step.split_once('=').unwrap_or((step, ""));
        let id = woke_price::actions::rows(self.stats()).find(|r| r.text.contains(text)).map(|r| r.id);
        let keys = Keys { ctrl: what == "only", alt: what == "not" };
        match (what, id) {
            ("click" | "only" | "not", Some(id)) => self.click(id, keys, cx),
            ("split", Some(id)) => self.split(id, cx),
            ("menu", Some(id)) => self.open_menu(id, gpui::point(px(150.), px(230.)), cx),
            ("tiers", _) => if let Some(id) = self.menu.as_ref().map(|m| m.row) { self.pick(id, &Action::AllTiers, cx) },
            ("type", _) => self.type_added(text, false, window, cx),
            ("add", _) => self.type_added(text, true, window, cx),
            ("group", _) => self.group_step(text, cx),
            ("chart" | "exchange" | "unit" | "online", _) => self.price_step(what, cx),
            ("map", _) => self.map_step(text, window, cx),
            ("search", _) => self.search(false, false, cx),
            ("item-menu", _) => self.open_item_menu(text.parse().unwrap_or(0), gpui::point(px(150.), px(300.)), cx),
            ("keep", _) => self.toggle_keep(cx),
            ("colours", _) => self.toggle_colour_tiles(cx),
            // The mouse on this row of the listings.
            ("over", _) => if let Some(l) = self.listings.as_mut() { l.over = text.parse().ok() },
            ("look" | "league" | "allowance" | "wide" | "moved" | "loading" | "failed" | "stale" | "offer", _) => { self.frame.step(what); self.width_changed(cx) }
            ("list" | "take", _) => self.unid_step(what, cx),
            ("tour", _) => { self.start_tour(); cx.notify() }
            ("next", _) => self.tour_next(cx),
            ("details", _) => { self.details = !self.details; cx.notify() }
            ("hidden", _) => { self.hidden_too = !self.hidden_too; self.changed(cx) }
            ("base", _) => self.price_as_base(cx),
            ("value", _) => self.roll_by_value(cx),
            ("any", _) => self.roll_all(RollPreset::Any, cx),
            ("near", _) => self.roll_all(RollPreset::Near, cx),
            ("top", _) => self.roll_all(RollPreset::Top, cx),
            _ if self.chip_step(what, text, cx) => {}
            _ => self.say(format!("no such step: {step}"), cx),
        }
    }
}
