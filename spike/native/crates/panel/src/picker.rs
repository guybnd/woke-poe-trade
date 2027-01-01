//! An item picker in place of the rows it stands in for (ItemPicker.vue): a
//! short list as chips, a long one as picks with a box to add more by typing.
//! Its list is read after the window is up, off its thread.
use woke_ui::beside::Beside as _;
use woke_ui::places::{self, Placed as _};
use super::add::cross;
use super::item_tip::words_tip;
use super::list::{lord_tones, under_name};
use super::numbers::{End2, NumberBox};
use super::row::coloured;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Div, Entity, Focusable, KeyDownEvent, MouseButton, Rgba, ScrollHandle, SharedString, Stateful, Subscription, Window, canvas, div, prelude::*, px, relative};
use std::sync::Arc;
use woke_price::filters::pick_list::{self, LineNumber, PickList, PickOption, by_group, chip_label, key_label, matches};
use woke_price::filters::pickers::own_rolls;
use woke_price::look::text;
use woke_price::*;
use woke_ui::art;
use woke_ui::text_input::{Field, FieldEvent, show_number, well, wheel};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};

/// The most lines the Add box's list shows at once.
const SHOWN: usize = 80;
/// More lines than a mod has: each line of each pick gets a place of its own.
const LINES: usize = 10;

#[derive(Default)]
pub(crate) struct Picking {
    list: Option<Result<Arc<PickList>, String>>,
    asked: bool,
    /// Forbidden: whose notables are listed.
    class: Option<&'static str>,
    pub(crate) class_open: bool,
    /// Open as the mouse went down.
    class_was: bool,
    field: Option<(Entity<Field>, Subscription)>,
    sel: usize,
    /// Esc closed the list; typing, a press or coming back opens it.
    shut: bool,
    pub(crate) scroll: ScrollHandle,
    /// A cluster jewel's list of types was open as the mouse went down on the title.
    pub(crate) cluster_was: bool,
}
impl Picking {
    fn read(&self) -> Option<&Arc<PickList>> { self.list.as_ref()?.as_ref().ok() }
    fn option(&self, key: &str) -> Option<&PickOption> { self.read()?.options.iter().find(|o| o.key == key) }
    fn label(&self, key: &str) -> String { self.option(key).map_or_else(|| key_label(key), |o| one_line(&o.label)) }
    /// What there is to pick from: one class's, and not what's picked already.
    fn offered<'l>(&self, list: &'l PickList, f: Option<&PickerFilter>) -> Vec<&'l PickOption> {
        list.options.iter().filter(|o| (self.class.is_none() || o.class.is_none() || o.class == self.class) && !f.is_some_and(|f| f.has(&o.key))).collect()
    }
}
fn one_line(label: &str) -> String { label.replace('\n', " \u{b7} ") }
/// One stat's line, without the breaks the trade site has in long ones.
fn unbroken(line: &str) -> String { line.split_whitespace().collect::<Vec<_>>().join(" ") }
/// The item's number before the line's range, as the game shows it: "35(30-40)% increased Armour".
fn with_roll(line: &str, roll: Option<f64>) -> String {
    match (roll, line.find('(')) { (Some(v), Some(at)) => format!("{}{}{}", &line[..at], show_number(v), &line[at..]), _ => line.to_owned() }
}

/// What a tag's picture is called; the Affinities have no others.
fn tag_art(tag: &str) -> String { tag.to_lowercase().replace(' ', "-") }

/// An option's art: a keystone's from the tree, an Affinity's tag, a gem's own.
fn art_of(o: &PickOption, poe2: bool) -> Option<AnyElement> {
    let round = |edge: Rgba, size: f32| div().flex_none().size(px(size)).rounded_full().overflow_hidden().border_1().border_color(edge).bg(c(0x14110d));
    if o.passive.is_some() {
        let sprite = o.sprite.clone();
        return Some(round(c(0xd8b867), 18.).child(canvas(|_, _, _| (), move |b, _, w, cx| {
            let Some((s, img)) = sprite.as_ref().and_then(|s| Some((s, art::web(&s.url, w, cx)?))) else { return };
            let ([x, y, sw, sh], size) = (s.at, f32::from(b.size.width));
            let k = size / sw.max(sh);
            art::part(w, &img, (x, y, sw, sh), art::rect(f32::from(b.center().x) - sw * k / 2., f32::from(b.center().y) - sh * k / 2., sw * k, sh * k));
        }).size_full()).into_any_element());
    }
    if let Some(tag) = &o.tag {
        return Some(round(c(if poe2 { 0x77705f } else { 0x8a6d3e }), 17.).child(picture(&format!("tag-icons/{}/{}.webp", if poe2 { "poe2" } else { "poe1" }, tag_art(tag)), 15.)).into_any_element());
    }
    o.icon.as_deref().map(|i| item_picture(i, 16.))
}

pub(super) fn tick(id: &'static str, on: bool, word: &'static str) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(6.)).cursor_pointer().text_color(if on { FG } else { DIM }).hover(|s| s.text_color(FG))
        .child(tick_box(on, px(13.))).child(word)
}
pub(super) fn frame() -> Div { div().mx(px(6.)).mb(px(8.)).flex().flex_col().border_1().border_color(LINE).rounded(px(3.)).bg(WELL).label(LG) }
/// "35(30-40)% increased Armour" is "increasedarmour".
pub(crate) fn only_words(line: &str) -> String { line.chars().filter(|c| c.is_alphabetic()).collect::<String>().to_lowercase() }
fn small() -> Div { div().text_size(px(12.)).text_color(DIM) }

impl Panel {
    #[cfg(test)]
    pub(crate) fn has_classes(&self) -> bool { self.picking.read().is_some_and(|l| !l.classes.is_empty()) }
    /// A box stands where the item's rows would.
    pub(crate) fn has_lookup(&self) -> bool {
        let f = &self.preset().filters;
        f.mageblood.is_some() || f.picker.is_some()
    }
    fn picker(&self) -> Option<&PickerFilter> { self.preset().filters.picker.as_ref() }
    fn change_picks(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut PickerFilter, &Picking)) {
        let at = self.at();
        if let Some(f) = &mut self.presets.presets[at].filters.picker { change(f, &self.picking) }
        self.changed(cx);
    }

    /// Reads the picker's list once, off the window's thread.
    fn want_picks(&mut self, cx: &mut Context<Self>) {
        let Some(kind) = self.picker().map(|p| p.kind) else { return };
        if std::mem::replace(&mut self.picking.asked, true) { return }
        let (item, data) = (self.item.clone(), self.data.clone());
        let read = cx.background_spawn(async move { pick_list::pick_list(kind, &item, &data, &super::tables::file) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(l) = &read { this.picking.class = l.class.or(l.classes.first().copied()) }
                this.picking.list = Some(read.map(Arc::new));
                cx.notify();
            });
        }).detach();
    }
    /// For the pictures: read at once, so that what is ticked in them is there.
    #[cfg(test)]
    pub(crate) fn picks_now(&mut self) {
        let Some(kind) = self.picker().map(|p| p.kind) else { return };
        let read = pick_list::pick_list(kind, &self.item, &self.data, &super::tables::file);
        if let Ok(l) = &read { self.picking.class = l.class.or(l.classes.first().copied()) }
        (self.picking.asked, self.picking.list) = (true, Some(read.map(Arc::new)));
    }

    pub(crate) fn picker_box(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.picker()?.clone();
        self.want_picks(cx);
        let (kind, on) = (f.kind, !f.disabled);
        if kind.is_mods() {
            let failed = matches!(self.picking.list, Some(Err(_))).then(|| small().px(px(8.)).py(px(2.)).child("Couldn't read this item's list."));
            return Some(div().relative().flex().flex_col().children(super::flash::mark("item-picker")).children(self.pick_mods(&f, window, cx)).children(failed).into_any_element())
        }
        let body = if kind.is_short() { self.pick_chips(&f, cx) } else { self.pick_rows(&f, window, cx) };
        let head = div().flex().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).border_b_1().border_color(LINE)
            .child(tick("picker-on", on, kind.title()).tooltip(tip(format!("Search by the {} below. Off, the search leaves them out.", kind.title().to_lowercase())))
                .on_click(cx.listener(|this, _, _, cx| this.change_picks(cx, |f, _| f.turn(f.disabled)))))
            .children(self.class_chip(cx))
            .child(div().flex_1())
            .when(kind.max() > 1, |d| d.child(small().child(format!("{}/{}", f.picks.len(), kind.max()))));
        let failed = matches!(self.picking.list, Some(Err(_))).then(|| small().px(px(8.)).py(px(2.)).child(if kind == PickerKind::Forbidden {
            "Couldn't read the notables: the passive tree isn't here yet."
        } else { "Couldn't read this item's list." }));
        Some(frame().relative().children(super::flash::mark("item-picker")).child(head).children(self.class_list(cx))
            .child(div().py(px(4.)).flex().flex_col().when(!on, |d| d.opacity(0.5)).children(body).children(self.pick_foot(&f, window, cx)).children(failed))
            .into_any_element())
    }

    /// The lines of the picked mods, by their words alone: the list says these, so the item doesn't as well.
    pub(crate) fn picked_lines(&self) -> std::collections::HashSet<String> {
        let Some(f) = self.picker().filter(|f| f.kind.is_mods()) else { return Default::default() };
        f.picks.iter().filter_map(|k| self.picking.option(k)).flat_map(|o| &o.lines).map(|l| only_words(l)).collect()
    }

    /// A line of the item that the box says as one of its picks. One taken out of the box is the item's again.
    pub(crate) fn is_picked_line(&self, tip: &woke_price::look::tooltip::Tip, words: &str) -> bool {
        // Without its list the box has no names for them.
        !matches!(self.picking.list, Some(Err(_))) && self.picker().is_some_and(|f| tip.picks.iter().any(|(k, w)| w == words && f.has(k)))
    }

    // ---- whose notables ----

    fn class_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.picking.read().filter(|l| !l.classes.is_empty())?;
        Some(div().placed("picker-class").flex().items_center().gap(px(5.)).px(px(6.)).border_1().border_color(LINE).rounded(px(3.)).bg(ca(0, 0.3)).cursor_pointer().hover(|s| s.border_color(FRAME_HI))
            .tooltip(tip("Whose notables to list"))
            // Before the list hears of the press and shuts.
            .capture_any_mouse_down(cx.listener(|this, _, _, _| this.picking.class_was = this.picking.class_open)).child(self.picking.class.unwrap_or_default()).child(icon('\u{f0d7}', px(9.)).text_color(DIM))
            .on_click(cx.listener(|this, _, _, cx| { this.picking.class_open = !std::mem::take(&mut this.picking.class_was); cx.notify() })).into_any_element())
    }
    fn class_list(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.picking.read().filter(|_| self.picking.class_open)?;
        let rows = l.classes.iter().map(|&class| {
            div().placed(class).px(px(8.)).cursor_pointer().when(self.picking.class == Some(class), |d| d.text_color(ACCENT)).hover(|s| s.bg(ca(0xffffff, 0.08))).child(class)
                .on_click(cx.listener(move |this, _, _, cx| { this.set_class(class); cx.notify() })).into_any_element()
        }).collect::<Vec<_>>();
        Some(div().mx(px(8.)).mt(px(2.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).bg(PANEL_SOLID)
            .shuts_beside(cx, |this, _| std::mem::take(&mut this.picking.class_open)).children(rows).into_any_element())
    }
    fn set_class(&mut self, class: &'static str) {
        self.picking.class = Some(class);
        (self.picking.class_open, self.picking.sel) = (false, 0);
    }

    // ---- a short list ----

    fn pick_chips(&self, f: &PickerFilter, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(list) = self.picking.read() else {
            // Its place is kept, so the list moves nothing.
            return if self.picking.list.is_none() { vec![div().px(px(8.)).h(look::tall(26.)).child(small().child("Loading the list\u{2026}")).into_any_element()] } else { vec![] };
        };
        let full = f.is_full() && f.kind.max() > 1;
        let chips = self.picking.offered(list, None).into_iter().enumerate().map(|(i, o)| {
            let (on, key) = (f.has(&o.key), o.key.clone());
            let off = full && !on;
            let chip = div().placed(("pick", i)).flex().items_center().gap(px(4.)).px(px(8.)).border_1().rounded_full()
                .border_color(if on { ACCENT } else { LINE }).text_color(if on { ACCENT } else { DIM }).when(off, |d| d.opacity(0.4))
                .when(!off, |d| d.cursor_pointer().hover(move |s| if on { s } else { s.text_color(FG).border_color(LINE_STRONG) })
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_pick(&key, cx))))
                .children(art_of(o, self.data.is_poe2())).child(chip_label(&o.label).to_owned());
            self.pick_tip(chip, o, true).into_any_element()
        }).collect::<Vec<_>>();
        vec![div().flex().flex_wrap().gap(px(4.)).px(px(8.)).children(chips).into_any_element()]
    }

    /// What an option is, on hover: a gem's own tooltip, or its lines on a card.
    fn pick_tip(&self, d: Stateful<Div>, o: &PickOption, always: bool) -> Stateful<Div> {
        if let Some(gem) = &o.gem { return self.names_item(d, gem.clone()) }
        if o.lines.is_empty() { return if always { d.tooltip(tip(o.label.clone())) } else { d } }
        let head = match (&o.group, o.class) { (Some(g), Some(_)) => format!("{} \u{b7} {g}", o.label), _ => one_line(&o.label) };
        d.tooltip(words_tip(self.data.is_poe2(), "normal", head, vec![o.lines.iter().map(|l| (l.clone(), MAGIC)).collect()]))
    }
    pub(crate) fn toggle_pick(&mut self, key: &str, cx: &mut Context<Self>) {
        // The picks after it move up a place: their boxes are made anew.
        self.boxes.retain(|b, _| !matches!(b, NumberBox::PickLine(..)));
        self.change_picks(cx, |f, p| {
            let mods = f.kind.is_mods();
            if mods { f.wake() }
            f.toggle(key, |k| p.option(k)?.group.clone());
            if mods { f.settle() } else { f.rest() }
        });
    }

    // ---- a long one ----

    /// In the search or out of it; it stays in the list either way.
    pub(crate) fn tick_pick(&mut self, key: &str, cx: &mut Context<Self>) { self.change_picks(cx, |f, _| if f.kind.is_mods() { f.click(key) } else { f.tick(key); f.rest() }) }
    /// A pick, and the number one of its lines rolls.
    pub(crate) fn pick_line(&self, pick: usize, line: usize) -> Option<(String, LineNumber)> {
        let key = self.picker()?.picks.get(pick)?;
        Some((key.clone(), self.picking.option(key)?.numbers.get(line)?.clone()?))
    }

    fn pick_rows(&mut self, f: &PickerFilter, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = f.three.map(|on| self.three_row(f.kind, on, cx)).into_iter().collect();
        for (i, k) in f.picks.iter().enumerate() {
            let o = self.picking.option(k).cloned();
            let (must, on) = (f.must.contains(k), f.is_ticked(k));
            let key = k.clone();
            let name = div().placed(("picked", i)).flex_1().min_w_0().flex().items_center().gap(px(6.)).text_color(ACCENT).cursor_pointer().when(!on, |d| d.opacity(0.5))
                .children(o.as_ref().and_then(|o| art_of(o, self.data.is_poe2()))).child(div().min_w_0().truncate().child(self.picking.label(k)))
                .on_click(cx.listener(move |this, _, _, cx| this.tick_pick(&key, cx)));
            let name = match &o { Some(o) => self.pick_tip(name, o, false), None => name };
            let (ticked, gone, turned) = (k.clone(), k.clone(), k.clone());
            out.push(div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(2.)).when(i % 2 == 0, |d| d.bg(ca(0xffffff, 0.025)))
                .child(div().placed(("unpick", i)).debug_selector(|| format!("unpick-{i}")).flex_none().cursor_pointer().tooltip(tip(if on { "Leave it out of the search" } else { "Search with It" })).child(tick_box(on, px(13.)))
                    .on_click(cx.listener(move |this, _, _, cx| this.tick_pick(&ticked, cx))))
                .child(name)
                .children(o.and_then(|o| o.group).map(|g| small().flex_none().child(g)))
                .when(f.kind == PickerKind::Megalo, |d| d.child(div().placed(("must", i)).flex_none().px(px(6.)).border_1().rounded(px(3.)).text_size(px(12.)).cursor_pointer()
                    .border_color(if must { ACCENT } else { LINE }).text_color(if must { ACCENT } else { DIM })
                    .tooltip(tip(if must { "Must: the jewel has this notable\n[[Click]] to make it a Want" }
                        else { "Want: counts towards the number below\n[[Click]] to make it a Must" }))
                    .child(if must { "Must" } else { "Want" }).on_click(cx.listener(move |this, _, _, cx| this.change_picks(cx, |f, _| f.toggle_must(&turned))))))
                .child(cross(("remove-pick", i)).tooltip(tip("Remove")).on_click(cx.listener(move |this, _, _, cx| this.toggle_pick(&gone, cx))))
                .into_any_element());
        }
        out.push(self.add_pick(f, ACCENT, window, cx));
        out
    }

    /// Any copy with three of them, whichever they are.
    fn three_row(&self, kind: PickerKind, on: bool, cx: &mut Context<Self>) -> AnyElement {
        div().placed("three").debug_selector(|| "three".into()).flex().items_center().gap(px(6.)).px(px(8.)).py(px(2.)).cursor_pointer()
            .child(tick_box(on, px(13.))).child(div().text_color(ACCENT).when(!on, |d| d.opacity(0.5)).child(kind.three_words()))
            .on_click(cx.listener(|this, _, _, cx| this.change_picks(cx, |f, _| f.toggle_three()))).into_any_element()
    }

    // ---- whole mods, as the item's other lines ----

    /// Each under its lord's heading, where it has one.
    fn pick_mods(&mut self, f: &PickerFilter, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let ink = if f.kind == PickerKind::Cane { MAGIC } else { MOD_DESECRATED };
        let mut groups: Vec<(Option<String>, Vec<AnyElement>)> = Vec::new();
        for (i, key) in f.picks.iter().enumerate() {
            let group = self.picking.option(key).and_then(|o| o.group.clone());
            let row = self.pick_mod(f, i, key, ink, window, cx);
            match groups.iter_mut().find(|g| g.0 == group) { Some(g) => g.1.push(row), None => groups.push((group, vec![row])) }
        }
        let mut out: Vec<AnyElement> = Vec::new();
        for (group, rows) in groups {
            match group { Some(g) => out.push(under_name(&g, lord_tones(&g), rows)), None => out.extend(rows) }
        }
        out.push(div().pt(px(2.)).label(LG).child(self.add_pick(f, ink, window, cx)).into_any_element());
        out
    }
    /// One mod: a line for each of its stats, as in the game's tooltip. Ticked, it's framed and
    /// each line has its min and max, as any ticked row has.
    fn pick_mod(&mut self, f: &PickerFilter, i: usize, key: &str, ink: Rgba, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let on = !f.disabled && f.is_ticked(key);
        let o = self.picking.option(key).cloned();
        let rolls = own_rolls(&self.item, f.kind, key);
        let lines: Vec<(String, Option<LineNumber>)> = match &o {
            Some(o) if !o.numbers.is_empty() => o.lines.iter().zip(&o.numbers).map(|(l, n)| {
                let own = n.as_ref().and_then(|n| rolls.iter().find(|r| r.0 == n.id).map(|r| if n.low < 0. { r.1 } else { r.1.abs() }));
                (with_roll(&unbroken(l), own), n.clone())
            }).collect(),
            _ => vec![(self.picking.label(key), None)],
        };
        let mut out: Vec<AnyElement> = Vec::new();
        for (n, (line, number)) in lines.into_iter().enumerate() {
            let place = i * LINES + n;
            let mut parts = Vec::new();
            text::words(&line, &mut parts);
            let words = div().placed(("picked", place)).when(n == 0, |d| d.debug_selector(|| format!("unpick-{i}"))).min_w_0().px(px(4.)).label(LG).line_height(relative(if on { 1.3 } else { 1.35 })).text_center().text_color(ink).cursor_pointer()
                .child(coloured(&parts, false)).children(places::word(|| line.clone()));
            let words = match &o { Some(o) => self.pick_tip(words, o, false), None => words };
            let gone = key.to_owned();
            // Beside the words, and only while the mouse is on the mod.
            let left = div().flex_1().flex().when(n == 0, |d| d.child(div().invisible().group_hover("pick", |s| s.visible())
                .child(cross(("remove-pick", i)).tooltip(tip("Take it off this list")).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.toggle_pick(&gone, cx) })))));
            let mut ends = div().flex().flex_none().gap(px(1.));
            if on && number.is_some() {
                for (end, hint) in [(End2::Min, "min"), (End2::Max, "max")] {
                    let b = self.box_of(NumberBox::PickLine(i, n, end), hint, GOLD_HI, window, cx);
                    let help = if end == End2::Min { "Search minimum: listings need at least this. Empty, any value matches." } else { "Search maximum: listings need at most this. Empty, no upper limit." };
                    ends = ends.child(well(false).cursor(woke_ui::cursors::NUMBER).placed((if end == End2::Min { "pick-min" } else { "pick-max" }, place)).tooltip(tip(help))
                        // A click in a box is not one on the mod.
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .w(look::tall(48.)).h(look::tall(24.)).flex().items_center().num(MD).semibold().child(b.w_full()));
                }
            }
            out.push(div().flex().when(on, |d| d.items_start()).when(!on, |d| d.items_center()).child(left).child(words).child(div().flex_1().flex().justify_end().child(ends)).into_any_element());
        }
        let clicked = key.to_owned();
        div().placed(("pick-mod", i)).group("pick").mx(px(6.)).flex().flex_col().rounded(px(2.)).cursor_pointer()
            .map(|d| if on {
                d.my(px(2.)).pl(px(4.)).pr(px(8.)).py(px(6.)).gap(px(3.)).border_1().border_color(FRAME).bg(vertical(ca(0xd4a64a, 0.10), ca(0xd4a64a, 0.04))).shadow(bevel_shadow())
            } else { d.py(px(3.)).px(px(2.)).hover(|s| s.bg(ACCENT_SOFT)) })
            .on_click(cx.listener(move |this, _, _, cx| this.tick_pick(&clicked, cx)))
            .children(out).into_any_element()
    }

    fn pick_field(&mut self, kind: PickerKind, window: &mut Window, cx: &mut Context<Self>) -> Entity<Field> {
        if self.picking.field.is_none() {
            let field = cx.new(|cx| { let mut f = Field::new(kind.add_words(), window, cx); f.hint = DIM.into(); f });
            let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| match e {
                FieldEvent::Submit => this.take_pick(cx),
                FieldEvent::Changed | FieldEvent::Focus => { (this.picking.sel, this.picking.shut) = (0, false); cx.notify() }
                FieldEvent::Blur | FieldEvent::Step(_) | FieldEvent::Rest => cx.notify(),
            });
            self.picking.field = Some((field, events));
        }
        self.picking.field.as_ref().unwrap().0.clone()
    }
    fn is_pick_list_open(&self, f: &PickerFilter, window: &Window, cx: &gpui::App) -> bool {
        !self.picking.shut && !(f.is_full() && f.kind.max() > 1) && self.picking.field.as_ref().is_some_and(|l| l.0.read(cx).is_focused(window))
    }

    fn add_pick(&mut self, f: &PickerFilter, ink: Rgba, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let field = self.pick_field(f.kind, window, cx);
        let bar = |d: AnyElement| div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(2.)).child(icon('\u{2b}', px(10.)).text_color(DIM)).child(d);
        if f.is_full() && f.kind.max() > 1 {
            // The box's head says so already.
            if !f.kind.is_mods() { return div().into_any_element() }
            return bar(div().flex_1().h(look::tall(22.)).border_b_1().border_color(LINE).text_color(DIM).opacity(0.7).child(format!("{0} of {0} selected", f.kind.max())).into_any_element()).into_any_element();
        }
        let open = self.is_pick_list_open(f, window, cx);
        div().placed("add-pick").flex().flex_col().on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| this.pick_key(&e.keystroke.key, w, cx)))
            // All of the line opens it, the plus too. A press on that while it's open shuts it.
            .when(!open, |d| d.on_mouse_down(MouseButton::Left, cx.listener(|this, _, w, cx| {
                let Some(to) = this.picking.field.as_ref().map(|l| l.0.focus_handle(cx)) else { return };
                w.prevent_default();
                w.focus(&to, cx);
                (this.picking.sel, this.picking.shut) = (0, false);
                cx.notify();
            })))
            .child(bar(div().flex_1().min_w_0().h(look::tall(22.)).border_b_1().border_color(LINE).child(field).into_any_element()))
            .when(open, |d| d.child(self.pick_menu(f, ink, cx)))
            .into_any_element()
    }

    /// The options the typed words find, picked ones left out.
    fn found<'l>(&self, list: &'l PickList, f: &PickerFilter, cx: &gpui::App) -> Vec<pick_list::Match<'l>> {
        let query = self.picking.field.as_ref().map(|l| l.0.read(cx).text().to_owned()).unwrap_or_default();
        let mut found = matches(self.picking.offered(list, Some(f)).into_iter(), &query);
        by_group(&mut found);
        found
    }

    fn pick_menu(&self, f: &PickerFilter, ink: Rgba, cx: &mut Context<Self>) -> AnyElement {
        let desecrated = ink == MOD_DESECRATED;
        let words = |t: String| small().px(px(8.)).py(px(2.)).child(t).into_any_element();
        let mut lines: Vec<AnyElement> = Vec::new();
        match self.picking.read() {
            None => lines.push(words("Loading the list\u{2026}".into())),
            Some(list) => {
                let found = self.found(list, f, cx);
                if found.is_empty() { lines.push(words(format!("Nothing matches \"{}\".", self.picking.field.as_ref().map(|l| l.0.read(cx).text().to_owned()).unwrap_or_default()))) }
                for (i, (o, line)) in found.iter().take(SHOWN).enumerate() {
                    let before = i.checked_sub(1).map(|b| found[b]);
                    // Name matches under their groups; effect matches after, under one head.
                    let head = match (line, before) {
                        (Some(_), Some((_, Some(_)))) => None,
                        (Some(_), _) => Some("By What It Does".to_owned()),
                        (None, Some((b, _))) if b.group == o.group => None,
                        (None, _) => o.group.clone(),
                    };
                    if let Some(h) = head {
                        lines.push(small().px(px(8.)).pt(px(2.)).when(i > 0, |d| d.border_t_1().border_color(LINE)).when(desecrated && line.is_none(), |d| d.text_color(MOD_DESECRATED)).child(h).into_any_element());
                    }
                    let why = line.map(|l| match &o.group { Some(g) => format!("{g} \u{b7} {l}"), None => l.to_owned() });
                    let key = o.key.clone();
                    let name = |t: String| div().when(desecrated, |d| d.text_color(ink)).line_height(gpui::relative(1.3)).child(t);
                    let names: Vec<Div> = if o.numbers.is_empty() { vec![name(one_line(&o.label)).truncate()] } else { o.lines.iter().map(|l| name(unbroken(l))).collect() };
                    let row = div().placed(("option", i)).flex().items_center().gap(px(6.)).px(px(8.)).py(px(2.)).cursor_pointer().when(i == self.picking.sel, |d| d.bg(ca(0xffffff, 0.08))).hover(|s| s.bg(ca(0xffffff, 0.08)))
                        .children(art_of(o, self.data.is_poe2()))
                        .child(div().flex_1().min_w_0().flex().flex_col().children(names)
                            .children(why.map(|w| small().pb(px(2.)).truncate().child(w))))
                        // The mouse going down leaves the typing where it is.
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, w, cx| { w.prevent_default(); cx.stop_propagation(); this.add_picked(&key, cx) }));
                    lines.push(self.pick_tip(row, o, false).into_any_element());
                }
                if found.len() > SHOWN { lines.push(words(format!("{} more: type to narrow.", found.len() - SHOWN))) }
            }
        }
        // The wheel over the list is the list's, at its ends too: the check under it stays put.
        let scroll = self.picking.scroll.clone();
        let Some((field, _)) = &self.picking.field else { return div().into_any_element() };
        let held = div().placed("pick-list").debug_selector(|| "pick-list".into()).on_scroll_wheel(move |_, _, cx| if scroll.max_offset().y > px(0.) { wheel::elsewhere(); cx.stop_propagation() });
        held.child(div().id("pick-menu").shuts_with_its_box(field).track_scroll(&self.picking.scroll).max_h(px(224.)).overflow_y_scroll().mx(px(8.)).mt(px(2.)).flex().flex_col()
            .border_1().border_color(LINE_STRONG).rounded(px(3.)).bg(PANEL_SOLID).children(lines.into_iter().map(|l| div().flex_none().child(l)))).into_any_element()
    }

    fn add_picked(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some((field, _)) = &self.picking.field { field.update(cx, |f, cx| f.set("", cx)) }
        self.picking.sel = 0;
        self.change_picks(cx, |f, p| { if f.kind.is_mods() { f.wake() } f.add(key, |k| p.option(k)?.group.clone()) });
    }
    #[cfg(test)]
    pub(crate) fn picks_read(&self) -> bool { self.picking.read().is_some() }
    pub(crate) fn take_pick(&mut self, cx: &mut Context<Self>) {
        let key = self.picking.read().zip(self.picker()).and_then(|(l, f)| self.found(l, f, cx).into_iter().take(SHOWN).nth(self.picking.sel).map(|m| m.0.key.clone()));
        if let Some(key) = key.filter(|_| !self.picking.shut) { self.add_picked(&key, cx) }
    }
    fn pick_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((list, f)) = self.picking.read().zip(self.picker()).filter(|(_, f)| self.is_pick_list_open(f, window, cx)) else { return };
        let found = self.found(list, f, cx);
        let last = found.len().min(SHOWN).saturating_sub(1);
        let sel = match key { "down" => (self.picking.sel + 1).min(last), "up" => self.picking.sel.saturating_sub(1), _ => return };
        // The heads above it count as lines too.
        let heads = found.iter().take(sel + 1).enumerate().filter(|(i, (o, line))| match i.checked_sub(1).map(|b| found[b]) {
            Some((b, was)) => if line.is_some() { was.is_none() } else { b.group != o.group && o.group.is_some() },
            None => line.is_some() || o.group.is_some(),
        }).count();
        self.picking.sel = sel;
        self.picking.scroll.scroll_to_item(sel + heads);
        cx.stop_propagation();
        cx.notify();
    }
    /// Esc closes an open list before anything else.
    pub(crate) fn shut_picker(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        if std::mem::take(&mut self.picking.class_open) { return true }
        let open = self.picker().is_some_and(|f| self.is_pick_list_open(f, window, cx));
        self.picking.shut |= open;
        open
    }

    // ---- under the picks ----

    fn pick_foot(&mut self, f: &PickerFilter, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let line = || div().flex().flex_wrap().items_center().gap(px(6.)).px(px(8.)).pt(px(4.));
        let mut out = Vec::new();
        if f.has_choice() {
            let need = f.needed();
            let step = |id: &'static str, word: &'static str, help: String, to: u32, off: bool| div().placed(id).debug_selector(|| id.into()).px(px(8.)).text_color(FG).when(off, |d| d.opacity(0.35))
                .when(!off, |d| d.cursor_pointer().tooltip(tip(help)).on_click(cx.listener(move |this, _, _, cx| this.change_picks(cx, |f, _| f.set_need(to))))).child(word);
            let stepper = div().flex().items_center().border_1().border_color(LINE_STRONG).rounded(px(3.))
                .child(step("fewer", "-", format!("Search for any {} of these", need.saturating_sub(1)), need.saturating_sub(1), need <= 1))
                .child(div().min_w(px(28.)).px(px(6.)).flex().justify_center().text_color(ACCENT).border_l_1().border_r_1().border_color(LINE).child(need.to_string()))
                .child(step("more", "+", format!("Search for at least {} of these", need + 1), need + 1, need >= f.most()));
            out.push(line().child(small().child("At Least")).child(stepper).child(small().child(format!("of these {}", f.searched().len()))).into_any_element());
        }
        if f.num.is_some() {
            let mut number = |end, hint, w: &mut Window, cx: &mut Context<Self>| {
                let field = self.number_box(NumberBox::Pick(end), hint, w, cx);
                field.update(cx, |f, _| f.set_colour(ACCENT));
                well(field.read(cx).is_focused(w)).flex_none().w(look::tall(56.)).h(look::tall(22.)).child(field)
            };
            let (min, max) = (number(End2::Min, "min", window, cx), number(End2::Max, "any", window, cx));
            out.push(line().child(small().child("Level")).child(min).child(small().child("to")).child(max).into_any_element());
        }
        if f.kind == PickerKind::Forbidden && let Some(o) = f.picks.first().and_then(|k| self.picking.option(k)) {
            // The other jewel of the pair, with the same notable.
            let (jewel, text) = pick_list::other_jewel(&self.item, &o.label);
            out.push(line().child(div().placed("pair").flex().items_center().gap(px(6.)).text_size(px(12.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
                .tooltip(tip(format!("Price check a {jewel} that allocates {}", o.label))).child(icon('\u{f0c1}', px(11.))).child(format!("Price the {jewel} for it"))
                .on_click(cx.listener(move |this, _, _, cx| match woke_core::parse(&this.data, &text) {
                    Ok(item) => cx.emit(PanelEvent::Check(Box::new(item))),
                    Err(e) => this.say(e.as_str().to_owned(), cx),
                }))).into_any_element());
        }
        out
    }

    /// For off-screen drawing and tests: `pick=words` toggles the first option those
    /// words find, `pick-type=words` leaves them typed.
    pub(crate) fn pick_step(&mut self, step: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        match step {
            "legacy" => if let Some(l) = woke_price::filters::poe2::LEGACIES.iter().find(|l| l.1 == text) { self.click_legacy(l.0, false, cx) },
            "duplicates" => self.click_duplicates(cx),
            "legacies" => { self.legacies_open = !self.legacies_open; cx.notify() }
            "pick-class" => { if let Some(c) = self.picking.read().and_then(|l| l.classes.iter().find(|c| **c == text).copied()) { self.set_class(c) } cx.notify() }
            "pick-key" => self.pick_key(text, window, cx),
            "pick-tick" => {
                let key = self.picker().and_then(|f| f.picks.iter().find(|k| self.picking.label(k).contains(text)).cloned());
                match key { Some(k) => self.tick_pick(&k, cx), None => self.say(format!("no pick for {text}"), cx) }
            }
            "pick" => {
                let key = self.picking.read().and_then(|l| Some(matches(self.picking.offered(l, None).into_iter(), text).first()?.0.key.clone()));
                match key { Some(k) => self.toggle_pick(&k, cx), None => self.say(format!("no option for {text}"), cx) }
            }
            _ => {
                let Some(kind) = self.picker().map(|f| f.kind) else { return };
                let field = self.pick_field(kind, window, cx);
                field.update(cx, |f, cx| f.set(SharedString::from(text.to_owned()), cx));
                (self.picking.sel, self.picking.shut) = (0, false);
                window.focus(&field.focus_handle(cx), cx);
                cx.notify();
            }
        }
    }
}
