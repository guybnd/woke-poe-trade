//! The dock's pop-ups: a tool's right-click menu, and the dock's own layout.
use super::*;
use woke_ui::look;

const MENU: f32 = 220.;
const LAYOUT: f32 = 240.;
/// How wide a pop-up's frame is.
const EDGE: f32 = 6.;
const LAUNCHER: f32 = 1360.;
/// As ui/ui-size.ts.
const UI_SIZES: (i64, i64) = (70, 160);
const UI_STEP: i64 = 5;

impl Dock {
    /// The open pop-up, beside the dock or at the mouse, and what shuts it.
    pub(super) fn popup_layer(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (popup, at) = self.popup?;
        let (r, flat, size) = (self.rail.get(), self.settings.borrow().dock_flat(), self.popup_size.get());
        let want = px(match popup { Popup::Launcher => LAUNCHER, Popup::Layout => LAYOUT * gpui::text_scale().max(1.), Popup::Menu(_) => MENU * gpui::text_scale().max(1.) });
        let mut width = want.min(screen.width - px(8.));
        // Its top going down, and its foot going up when there's more room there.
        let (x, y, above) = match popup {
            Popup::Menu(_) => (at.x, at.y, at.y),
            _ if flat => (r.left(), r.bottom() + px(4.), r.top() - px(4.)),
            _ => {
                let (after, before) = (screen.width - r.right() - px(8.), r.left() - px(8.));
                let prefer = !self.on_right(screen);
                let fits = |right: bool| if right { after >= want } else { before >= want };
                // Never over the dock: the roomier side, and narrower.
                let right = if fits(prefer) { prefer } else if fits(!prefer) { !prefer } else { after >= before };
                width = width.min((if right { after } else { before }).max(px(MENU)));
                (if right { r.right() + px(4.) } else { r.left() - px(4.) - width }, r.top(), r.bottom())
            }
        };
        let x = x.min(screen.width - width - px(4.)).max(px(4.));
        let room = screen.height - y - px(4.);
        let up = size.height > room && above > room;
        let inside = match popup {
            Popup::Launcher => self.launcher(width - px(2. * EDGE), cx),
            Popup::Layout => self.layout_menu(cx),
            Popup::Menu(id) => self.tool_menu(id, cx)?,
        };
        let (known, me) = (self.popup_spot.clone(), cx.entity().downgrade());
        let spot = canvas(move |b, w, cx| if known.replace(b) != b {
            w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); });
        }, |_, _, _, _| ()).absolute().inset_0();
        let (known, me) = (self.popup_size.clone(), cx.entity().downgrade());
        let inside = div().relative().w_full().flex().flex_col().child(inside).child(canvas(move |b, w, cx| if known.replace(b.size) != b.size {
            w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); });
        }, |_, _, _, _| ()).absolute().inset_0());
        let sheet = div().id("popup").occlude().absolute().left(x).w(width).flex().flex_col().p(px(EDGE))
            .map(|d| if up { d.bottom(screen.height - above).max_h(above - px(4.)) } else { d.top(y).max_h(room) })
            .child(super::sheet(self.set(), EDGE, 1.)).child(spot)
            .child(div().id("inside").relative().min_h_0().p(px(if popup == Popup::Launcher { 10. } else { 4. })).overflow_y_scroll().child(inside));
        let shut = |button| (button, cx.listener(|this: &mut Dock, _: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.close_popup(cx) }));
        let (l, r) = (shut(MouseButton::Left), shut(MouseButton::Right));
        Some(div().id("backdrop").absolute().inset_0().occlude().on_mouse_down(l.0, l.1).on_mouse_down(r.0, r.1)
            .child(sheet.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())).into_any_element())
    }

    fn line(&self, sign: char, words: impl Into<SharedString>, on: bool, bad: bool, cx: &mut Context<Self>, act: impl Fn(&mut Dock, &mut Window, &mut Context<Dock>) + 'static) -> AnyElement {
        let words = words.into();
        let tint = if bad { DOWN } else if on { FG } else { FAINT };
        div().placed(words.clone()).flex().flex_none().items_center().gap(px(9.)).h(look::row_height()).px(px(8.)).rounded(px(2.)).whitespace_nowrap().text_color(tint)
            .when(on, |d| d.cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).on_click(cx.listener(move |this, _, w, cx| act(this, w, cx))))
            .child(div().w(px(14.)).flex().justify_center().child(icon(sign, MD).text_color(if bad { DOWN } else if on { DIM } else { FAINT }))).child(words).into_any_element()
    }

    fn tool_menu(&mut self, id: i64, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tab, pins, flat) = { let s = self.settings.borrow(); (s.tabs().into_iter().find(|t| t.id == id)?, s.rail().pins, s.dock_flat()) };
        let rule = || div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE).into_any_element();
        let mut of = vec![div().px(px(8.)).pt(px(5.)).pb(px(3.)).label(MD).text_color(DIM).child(tab.name.clone()).into_any_element()];
        let t = tab.clone();
        let shuts = tab.open && self.alone.is_none_or(|a| a == id);
        of.push(self.line(if shuts { '\u{f070}' } else { '\u{f06e}' }, if shuts { "Close window" } else { "Open" }, true, false, cx, move |this, _, cx| { this.close_popup(cx); this.toggle(&t, cx) }));
        of.push(self.line('\u{f08d}', if tab.pinned { "Unpin from the toolbar" } else { "Pin to the toolbar" }, true, false, cx, move |this, _, cx| { this.change(cx, |s| s.toggle_pin(id)); this.close_popup(cx) }));
        if tab.pinned && !tab.icon_only {
            let i = pins.iter().position(|p| p.id == id);
            let (back, on) = if flat { (('\u{f053}', "Move left"), ('\u{f054}', "Move right")) } else { (('\u{f077}', "Move up"), ('\u{f078}', "Move down")) };
            of.push(self.line(back.0, back.1, i.is_some_and(|i| i > 0), false, cx, move |this, _, cx| this.change(cx, |s| s.shift_pin(id, false))));
            of.push(self.line(on.0, on.1, i.is_some_and(|i| i + 1 < pins.len()), false, cx, move |this, _, cx| this.change(cx, |s| s.shift_pin(id, true))));
        }
        of.push(rule());
        if tab.anchored {
            let kind = tab.kind.clone();
            of.push(self.line('\u{f0e2}', "Reset window position", true, false, cx, move |this, _, cx| {
                this.change(cx, |s| { s.reset_window(id); s.set_open(id, true) });
                this.close_popup(cx);
                cx.emit(DockEvent::Open { id, kind: kind.clone() });
            }));
        }
        if self.renaming {
            of.push(div().flex().flex_none().gap(px(4.)).p(px(2.)).child(div().flex_1().min_w_0().h(look::tall(26.)).px(px(8.)).flex().items_center().bg(c(0x1d1a16)).border_1().border_color(LINE_STRONG).rounded(px(2.)).child(self.name.clone()))
                .child(div().placed("save-name").h(look::tall(26.)).px(px(8.)).flex().items_center().rounded(px(2.)).cursor_pointer().text_color(DIM).hover(|s| s.bg(PANEL_3).text_color(FG)).child(icon('\u{f00c}', MD))
                    .on_click(cx.listener(|this, _, _, cx| this.rename(cx)))).into_any_element());
        } else if !tab.icon_only {
            let name = tab.name.clone();
            of.push(self.line('\u{f304}', "Rename", true, false, cx, move |this, w, cx| {
                this.renaming = true;
                this.name.update(cx, |f, cx| { f.set(name.clone(), cx); f.select_all_text(cx) });
                let focus = this.name.focus_handle(cx);
                w.focus(&focus, cx);
                cx.notify();
            }));
        }
        if tab.removable() {
            of.push(rule());
            if tab.copies > 1 {
                let t = tab.clone();
                of.push(self.line('\u{f24d}', format!("Remove extra copies ({})", tab.copies - 1), true, true, cx, move |this, _, cx| {
                    let extra: Vec<i64> = this.settings.borrow().tabs().iter().filter(|o| o.kind == t.kind && o.id != t.id).map(|o| o.id).collect();
                    let said = if extra.len() == 1 { format!("{} copy deleted", t.name) } else { format!("{} {} copies deleted", extra.len(), t.name) };
                    this.take_off(&extra, said, cx);
                }));
            }
            let name = tab.name.clone();
            of.push(self.line('\u{f1f8}', "Remove from overlay", true, true, cx, move |this, _, cx| this.take_off(&[id], format!("{name} deleted"), cx)));
        }
        Some(div().flex().flex_col().children(of).into_any_element())
    }
    pub(super) fn rename(&mut self, cx: &mut Context<Self>) {
        let Some((Popup::Menu(id), _)) = self.popup else { return };
        let label = self.name.read(cx).text().trim().to_string();
        self.change(cx, |s| s.set_label(id, &label));
        self.close_popup(cx);
    }

    /// Every tool's look is the page's to keep: shown at once here, and told to it.
    pub(super) fn set_looks(&mut self, to: Looks, cx: &mut Context<Self>) {
        // Only what was picked: the page may still have to say its own of the other.
        let was = self.looks_now();
        self.looks = Some(to);
        if was.poe2 != to.poe2 {
            look::set_art(self.settings.borrow().poe2(), if to.poe2 { Set::Poe2 } else { Set::Poe1 }, cx);
            cx.emit(DockEvent::Page(json!({ "id": "rail", "do": "art", "arg": if to.poe2 { "poe2" } else { "poe1" } })));
        }
        if was.size != to.size { cx.emit(DockEvent::Page(json!({ "id": "rail", "do": "ui-size", "arg": to.size.to_string() }))) }
        cx.notify();
    }
    /// Until the page has said: the look kept.
    fn looks_now(&self) -> Looks { self.looks.unwrap_or_else(|| Looks { poe2: look::art(self.settings.borrow().poe2()) == Set::Poe2, size: look::now().ui_size as i64 }) }
    fn layout_menu(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (flat, size) = { let s = self.settings.borrow(); (s.dock_flat(), s.dock_size()) };
        let head = |t: &'static str| div().flex().items_center().gap(px(6.)).px(px(8.)).pt(px(5.)).pb(px(3.)).text_size(SM).text_color(DIM).child(t);
        let chip = |t: String, on: bool| div().placed(SharedString::from(t.clone())).flex_1().h(look::tall(26.)).flex().items_center().justify_center().label(MD).border_1().rounded(px(2.)).cursor_pointer()
            .map(|d| if on { d.bg(CHIP_ON).border_color(FRAME_HI).text_color(GOLD_HI) } else { d.bg(CHIP_GROUND).border_color(CHIP_LINE).text_color(DIM) })
            .hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)).child(t);
        let row = || div().flex().flex_none().gap(px(4.)).px(px(6.)).pb(px(5.));
        let rule = || div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE);
        let looks = self.looks_now();
        let me = cx.entity();
        let step = |sign: char, name: &'static str, by: i64| {
            let (to, me) = ((looks.size + by).clamp(UI_SIZES.0, UI_SIZES.1), me.clone());
            let on = to != looks.size;
            div().placed(name).flex_1().min_h(px(26.)).flex().items_center().justify_center().border_1().rounded(px(2.)).bg(CHIP_GROUND).border_color(CHIP_LINE).text_color(if on { DIM } else { FAINT }).child(icon(sign, SM)).tooltip(tip(name))
                .when(on, |d| d.cursor_pointer().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)).on_click(move |_, _, cx| me.update(cx, |this, cx| this.set_looks(Looks { size: to, ..looks }, cx))))
        };
        div().flex().flex_col().line_height(px(20.))
            .child(div().px(px(8.)).pt(px(6.)).body(MD).bold().child("Toolbar layout and size"))
            .child(head("Layout"))
            .child(row().children([("Vertical", false), ("Horizontal", true)].map(|(t, on)| chip(t.into(), flat == on).on_click(cx.listener(move |this, _, w, cx| if flat != on { this.set_flat(on, w, cx) })))))
            .child(head("Size").child(div().id("size-keys").tooltip(tip("Over the toolbar")).child(caps("Ctrl + Wheel", 1.))))
            .child(row().children(SIZES.map(|s| chip(s.to_uppercase(), s == size).on_click(cx.listener(move |this, _, w, cx| this.set_size(s, w, cx))))))
            .child(rule())
            .child(div().px(px(8.)).pt(px(6.)).body(MD).bold().child("Tools look and size"))
            .child(head("Theme"))
            .child(row().children([("PoE 1", false), ("PoE 2", true)].map(|(t, on)| chip(t.into(), looks.poe2 == on)
                .tooltip(tip(format!("{t}: The default UI theme of Path of Exile {}", if on { 2 } else { 1 })))
                .on_click(cx.listener(move |this, _, _, cx| this.set_looks(Looks { poe2: on, ..looks }, cx))))))
            .child(head("UI size"))
            .child(row().child(step('\u{f068}', "Everything smaller", -UI_STEP)).child(div().flex_1().flex().items_center().justify_center().num(MD).child(format!("{}%", looks.size))).child(step('+', "Everything bigger", UI_STEP)))
            .child(rule())
            .child(self.line('\u{f0e2}', "Reset toolbar position and size", true, false, cx, |this, _, cx| { this.change(cx, |s| s.reset_dock()); this.close_popup(cx) }))
            .into_any_element()
    }
}
