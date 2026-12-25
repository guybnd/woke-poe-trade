//! An item picker in place of the rows it stands in for (ItemPicker.vue): a
//! short list as chips, a long one as picks with a box to add more by typing.
//! Its list is read after the window is up, off its thread.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::item_tip::{data_file, words_tip};
use super::numbers::{End2, NumberBox};
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Div, Entity, Focusable, KeyDownEvent, MouseButton, Rgba, ScrollHandle, SharedString, Stateful, Subscription, Window, canvas, div, prelude::*, px};
use std::sync::Arc;
use woke_price::filters::pick_list::{self, PickList, PickOption, chip_label, key_label, matches};
use woke_price::*;
use woke_ui::art;
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};

/// The most lines the Add box's list shows at once.
const SHOWN: usize = 80;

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
    /// Esc closed the list; typing or coming back opens it.
    shut: bool,
    scroll: ScrollHandle,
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
        let read = cx.background_spawn(async move { pick_list::pick_list(kind, &item, &data, &data_file) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(l) = &read { this.picking.class = l.class.or(l.classes.first().copied()) }
                this.picking.list = Some(read.map(Arc::new));
                cx.notify();
            });
        }).detach();
    }

    pub(crate) fn picker_box(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.picker()?.clone();
        self.want_picks(cx);
        let (kind, on) = (f.kind, !f.disabled);
        let body = if kind.is_short() { self.pick_chips(&f, cx) } else { self.pick_rows(&f, window, cx) };
        let head = div().flex().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).border_b_1().border_color(LINE)
            .child(tick("picker-on", on, kind.title()).tooltip(tip(format!("Search by the {} below. Off, the search leaves them out.", kind.title().to_lowercase())))
                .on_click(cx.listener(|this, _, _, cx| this.change_picks(cx, |f, _| f.disabled = !f.disabled))))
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
        self.change_picks(cx, |f, p| f.toggle(key, |k| p.option(k)?.group.clone()));
    }

    // ---- a long one ----

    fn pick_rows(&mut self, f: &PickerFilter, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let desecrated = matches!(f.kind, PickerKind::Grip | PickerKind::Lich);
        let ink = if desecrated { MOD_DESECRATED } else { ACCENT };
        let mut out: Vec<AnyElement> = f.picks.iter().enumerate().map(|(i, k)| {
            let o = self.picking.option(k);
            let must = f.must.contains(k);
            let (gone, turned) = (k.clone(), k.clone());
            let name = div().placed(("picked", i)).flex_1().min_w_0().flex().items_center().gap(px(6.)).text_color(ink)
                .children(o.and_then(|o| art_of(o, self.data.is_poe2()))).child(div().min_w_0().truncate().child(self.picking.label(k)));
            div().flex().items_center().gap(px(6.)).px(px(8.)).when(i % 2 == 0, |d| d.bg(ca(0xffffff, 0.025)))
                .child(div().placed(("unpick", i)).flex_none().w(px(16.)).cursor_pointer().text_color(ACCENT).tooltip(tip(format!("Take {} out of the search", self.picking.label(k)))).child(icon('\u{f14a}', px(13.)))
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_pick(&gone, cx))))
                .child(match o { Some(o) => self.pick_tip(name, o, false), None => name })
                .children(o.and_then(|o| o.group.clone()).map(|g| small().flex_none().child(g).when(desecrated, |d| d.px(px(5.)).border_1().border_color(MOD_DESECRATED).rounded_full().text_color(MOD_DESECRATED))))
                .when(f.kind == PickerKind::Megalo, |d| d.child(div().placed(("must", i)).flex_none().px(px(6.)).border_1().rounded(px(3.)).text_size(px(12.)).cursor_pointer()
                    .border_color(if must { ACCENT } else { LINE }).text_color(if must { ACCENT } else { DIM })
                    .tooltip(tip(if must { "Must: the jewel has this notable. Click to make it a Want." }
                        else if f.has_choice() { "Want: counts towards the number below. Click to make it a Must." }
                        else { "Want: one of the Wants fills each slot the Musts leave. Click to make it a Must." }))
                    .child(if must { "Must" } else { "Want" }).on_click(cx.listener(move |this, _, _, cx| this.change_picks(cx, |f, _| f.toggle_must(&turned))))))
                .into_any_element()
        }).collect();
        out.push(self.add_pick(f, ink, window, cx));
        out
    }

    fn pick_field(&mut self, kind: PickerKind, window: &mut Window, cx: &mut Context<Self>) -> Entity<Field> {
        if self.picking.field.is_none() {
            let field = cx.new(|cx| { let mut f = Field::new(kind.add_words(), window, cx); f.hint = DIM.into(); f });
            let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| match e {
                FieldEvent::Submit => this.take_pick(cx),
                FieldEvent::Changed | FieldEvent::Focus => { (this.picking.sel, this.picking.shut) = (0, false); cx.notify() }
                FieldEvent::Blur | FieldEvent::Step(_) => cx.notify(),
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
            return bar(div().flex_1().h(look::tall(22.)).border_b_1().border_color(LINE).text_color(DIM).opacity(0.7).child(format!("{} picked: take one out to add another", f.kind.max())).into_any_element()).into_any_element();
        }
        let open = self.is_pick_list_open(f, window, cx);
        div().placed("add-pick").flex().flex_col().on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| this.pick_key(&e.keystroke.key, w, cx)))
            .child(bar(div().flex_1().min_w_0().h(look::tall(22.)).border_b_1().border_color(LINE).child(field).into_any_element()))
            .when(open, |d| d.child(self.pick_menu(f, ink, cx)))
            .into_any_element()
    }

    /// The options the typed words find, picked ones left out.
    fn found<'l>(&self, list: &'l PickList, f: &PickerFilter, cx: &gpui::App) -> Vec<pick_list::Match<'l>> {
        let query = self.picking.field.as_ref().map(|l| l.0.read(cx).text().to_owned()).unwrap_or_default();
        matches(self.picking.offered(list, Some(f)).into_iter(), &query)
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
                        (Some(_), _) => Some("By what it does".to_owned()),
                        (None, Some((b, _))) if b.group == o.group => None,
                        (None, _) => o.group.clone(),
                    };
                    if let Some(h) = head {
                        lines.push(small().px(px(8.)).pt(px(2.)).when(i > 0, |d| d.border_t_1().border_color(LINE)).when(desecrated && line.is_none(), |d| d.text_color(MOD_DESECRATED)).child(h).into_any_element());
                    }
                    let why = line.map(|l| match &o.group { Some(g) => format!("{g} \u{b7} {l}"), None => l.to_owned() });
                    let key = o.key.clone();
                    let row = div().placed(("option", i)).flex().items_center().gap(px(6.)).px(px(8.)).cursor_pointer().when(i == self.picking.sel, |d| d.bg(ca(0xffffff, 0.08))).hover(|s| s.bg(ca(0xffffff, 0.08)))
                        .children(art_of(o, self.data.is_poe2()))
                        .child(div().flex_1().min_w_0().flex().flex_col().child(div().truncate().when(desecrated, |d| d.text_color(ink)).child(one_line(&o.label)))
                            .children(why.map(|w| small().pb(px(2.)).truncate().child(w))))
                        // The mouse going down leaves the typing where it is.
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, w, cx| { w.prevent_default(); cx.stop_propagation(); this.add_picked(&key, cx) }));
                    lines.push(self.pick_tip(row, o, false).into_any_element());
                }
                if found.len() > SHOWN { lines.push(words(format!("{} more: type to narrow.", found.len() - SHOWN))) }
            }
        }
        div().id("pick-menu").shuts_with_its_box().track_scroll(&self.picking.scroll).max_h(px(224.)).overflow_y_scroll().mx(px(8.)).mt(px(2.)).flex().flex_col()
            .border_1().border_color(LINE_STRONG).rounded(px(3.)).bg(PANEL_SOLID).children(lines.into_iter().map(|l| div().flex_none().child(l))).into_any_element()
    }

    fn add_picked(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some((field, _)) = &self.picking.field { field.update(cx, |f, cx| f.set("", cx)) }
        self.picking.sel = 0;
        self.change_picks(cx, |f, p| f.add(key, |k| p.option(k)?.group.clone()));
    }
    #[cfg(test)]
    pub(crate) fn picks_asked(&self) -> bool { self.picking.asked }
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
        let of = format!("of these {}", f.picks.len());
        let mut out = Vec::new();
        if f.has_choice() {
            // PoE 2's Megalomaniac has 2 or 3 notables: how many of the picks to ask for.
            let button = |n: u32, word: &'static str, help: &'static str| {
                let on = f.need == Some(n);
                div().placed(word).h(look::tall(20.)).flex().items_center().px(px(10.)).cursor_pointer().when(n == 3, |d| d.border_l_1().border_color(c(0x2a2014)))
                    .map(|d| if on { d.bg(vertical(c(0xe8c470), c(0xa8792a))).text_color(c(0x1a1209)) } else { d.text_color(DIM).hover(|s| s.text_color(FG)) })
                    .tooltip(tip(help)).child(word).on_click(cx.listener(move |this, _, _, cx| this.change_picks(cx, |f, _| f.need = Some(n))))
            };
            let strip = div().flex().flex_none().rounded(px(2.)).border_1().border_color(c(0x3a2c18)).bg(c(0x0f0b07)).overflow_hidden()
                .child(button(2, "2", "The jewel has at least 2 of these, a Must included. Finds jewels with only two notables too."))
                .child(button(3, "3", "The jewel has 3 of these, a Must included."));
            out.push(line().child(small().child("At least")).child(strip).child(small().child(of.clone())).into_any_element());
        }
        if f.kind.counts() && f.picks.len() > 1 {
            let need = f.needed();
            let step = |id: &'static str, word: &'static str, help: &'static str, to: u32, off: bool| div().placed(id).px(px(8.)).text_color(FG).when(off, |d| d.opacity(0.35))
                .when(!off, |d| d.cursor_pointer().tooltip(tip(help)).on_click(cx.listener(move |this, _, _, cx| this.change_picks(cx, |f, _| f.need = Some(to))))).child(word);
            let stepper = div().flex().items_center().border_1().border_color(LINE_STRONG).rounded(px(3.))
                .child(step("fewer", "-", "Fewer", need.saturating_sub(1), need <= 1))
                .child(div().min_w(px(28.)).px(px(6.)).flex().justify_center().text_color(ACCENT).border_l_1().border_r_1().border_color(LINE).child(need.to_string()))
                .child(step("more", "+", "More", need + 1, need as usize >= f.picks.len()));
            out.push(line().child(small().child("At least")).child(stepper).child(small().child(of)).into_any_element());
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
            "legacies" => { self.legacies_open = !self.legacies_open; cx.notify() }
            "pick-class" => { if let Some(c) = self.picking.read().and_then(|l| l.classes.iter().find(|c| **c == text).copied()) { self.set_class(c) } cx.notify() }
            "pick-key" => self.pick_key(text, window, cx),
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
