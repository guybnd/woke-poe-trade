//! All tools: every tool by group, one box to find one or paste an item.
use super::*;

/// An item as the game copies it.
fn is_item(text: &str) -> bool { text.starts_with("Item Class: ") || text.starts_with("Rarity: ") }

impl Dock {
    fn query(&self, cx: &App) -> String { self.find.read(cx).text().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }
    fn found(&self, cx: &App) -> Vec<(String, Vec<Entry>)> {
        let q = self.query(cx);
        let mut all = self.settings.borrow().launcher();
        for (_, items) in &mut all { items.retain(|e| e.name.to_lowercase().contains(&q)) }
        all
    }
    pub(super) fn typed(&mut self, cx: &mut Context<Self>) {
        self.lit = None;
        // The box keeps one line; the item itself is still on the clipboard.
        if is_item(self.find.read(cx).text()) && let Some(item) = cx.read_from_clipboard().and_then(|c| c.text()).filter(|t| is_item(t.trim_start())) {
            self.close_popup(cx);
            cx.emit(DockEvent::Paste(item));
        }
        cx.notify();
    }
    pub(super) fn open_first(&mut self, cx: &mut Context<Self>) {
        if self.query(cx).is_empty() { return }
        let Some(first) = self.found(cx).into_iter().flat_map(|g| g.1).next() else { return };
        // Enter opens; it never shuts one that's open.
        match first.tab.clone().filter(|t| t.open) {
            Some(t) => { self.close_popup(cx); cx.emit(DockEvent::Open { id: t.id, kind: t.kind }) }
            None => self.activate(&first, cx),
        }
    }
    fn activate(&mut self, e: &Entry, cx: &mut Context<Self>) {
        self.dragged = false;
        if let Some(t) = &e.tab {
            // Shutting one leaves the list up for the next.
            if !t.open { self.close_popup(cx) }
            return self.toggle(t, cx);
        }
        self.close_popup(cx);
        match e.state {
            _ if e.kind == "woke-net-worth" => cx.emit(DockEvent::Settings(e.kind.clone())),
            State::Dock => cx.emit(DockEvent::Settings(e.kind.clone())),
            State::Off => {
                let kind = e.kind.clone();
                self.change(cx, |s| {
                    let of: Vec<String> = s.book().modules.iter().filter(|m| m.widgets.contains(&kind)).map(|m| m.id.clone()).collect();
                    for id in of { s.set_module(&id, true) }
                });
                self.place(&e.kind, cx);
            }
            _ => self.place(&e.kind, cx),
        }
    }

    fn tool_row(&self, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let id: SharedString = e.tab.as_ref().map_or(e.kind.clone(), |t| format!("w{}", t.id)).into();
        let (open, pinned, copies) = e.tab.as_ref().map_or((false, false, 1), |t| (t.open, t.pinned, t.copies));
        let off = e.state == State::Off;
        let (clicked, over, tab) = (e.clone(), e.clone(), e.tab.as_ref().map(|t| t.id));
        let tag = |t: &'static str| div().flex_none().px(px(4.)).text_size(SM).text_color(DIM).child(t);
        let group = id.clone();
        div().id(id.clone()).group(id).relative().flex().flex_none().items_center().gap(px(9.)).h(px(42.)).pl(px(7.)).pr(px(4.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if *on { this.lit = Some(over.clone()); cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| this.activate(&clicked, cx)))
            .when_some(tab, |d, id| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { cx.stop_propagation(); this.open_popup(Popup::Menu(id), e.position, w, cx) })))
            .child(div().flex_none().text_color(DIM).when(off, |d| d.opacity(0.55)).child(tool_icon(e.art.as_deref(), &e.icon, 28.)))
            .child(div().min_w_0().truncate().body(XL).text_color(if pinned { ACCENT } else { FG }).when(off, |d| d.opacity(0.55)).child(e.name.clone()))
            .when(open, |d| d.child(div().flex_none().size(px(6.)).rounded_full().bg(INFO)))
            .when(copies > 1, |d| d.child(div().flex_none().num(XS).px(px(3.)).border_1().border_color(ca(0xe0675a, 0.45)).rounded(px(2.)).text_color(DOWN).child(format!("×{copies}"))))
            .child(div().flex_1())
            .when(off, |d| d.child(tag("Off"))).when(e.state == State::Dock, |d| d.child(tag("Icon row")))
            .when_some(tab, |d, id| d.child(div().id("pin").flex_none().size(px(22.)).flex().items_center().justify_center().rounded(px(2.)).hover(|s| s.bg(PANEL_3).text_color(FG))
                .map(|d| if pinned { d.text_color(ACCENT) } else { d.absolute().right(px(4.)).bg(PANEL_SOLID).text_color(DIM).invisible().group_hover(group, |s| s.visible()) })
                .child(icon('\u{f08d}', XS)).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.change(cx, |s| s.toggle_pin(id)) }))))
            .into_any_element()
    }

    pub(super) fn launcher(&mut self, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let (groups, set) = (self.found(cx), self.set());
        let none = groups.iter().all(|g| g.1.is_empty());
        // Five columns with 14 px between, inside the box's own edge.
        let column = (width - px(22. + 4. * 14.)) / 5.;
        let columns: Vec<AnyElement> = groups.iter().map(|(label, items)| {
            let head = (!items.is_empty()).then(|| div().relative().h(px(32.)).mb(px(4.)).flex().items_center().justify_center()
                .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., 22.) }).absolute().inset_0())
                .child(div().relative().label(XL).text_color(c(0xe3c48d)).whitespace_nowrap().child(label.clone())));
            div().w(column).flex_none().flex().flex_col().children(head).children(items.iter().map(|e| self.tool_row(e, cx))).into_any_element()
        }).collect();
        let find = div().flex().flex_none().items_center().gap(px(9.)).h(px(40.)).px(px(10.)).mb(px(10.)).rounded(px(2.)).border_1().border_color(LINE_STRONG).bg(c(0x1d1a16)).text_color(DIM)
            .child(icon('\u{f002}', LG)).child(div().flex_1().min_w_0().body(LG).child(self.find.clone()));
        let foot = if none {
            let q = self.find.read(cx).text().trim().to_string();
            div().flex().flex_col().items_center().gap(px(8.)).py(px(24.)).text_color(DIM).child(format!("Nothing matches \"{q}\""))
                .child(woke_ui::widgets::button("clear").child("Clear search").on_click(cx.listener(|this, _, w, cx| {
                    this.find.update(cx, |f, cx| f.set("", cx));
                    let focus = this.find.focus_handle(cx);
                    w.focus(&focus, cx);
                    cx.notify();
                })))
        } else {
            let said = self.lit.as_ref().map(|e| {
                let s = self.settings.borrow();
                let about = s.book().tool(&e.kind).map_or("", |t| t.about.as_str());
                let hint = match e.state {
                    _ if e.kind == "woke-net-worth" => "Off. Click for its switch in Settings (it asks first)",
                    State::Off => "Switched off. Click to turn it on and open it.",
                    State::Dock => "Lives in the icon row. Click for its settings.",
                    _ => "",
                };
                (e.name.clone(), [about, hint].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(". "))
            });
            div().flex().flex_none().items_baseline().gap(px(8.)).min_h(px(38.)).mt(px(8.)).px(px(8.)).pt(px(8.)).border_t_1().border_color(LINE)
                .when_some(said, |d, (name, about)| d.child(div().flex_none().label(XL).text_color(ACCENT).child(name)).child(div().min_w_0().truncate().body(LG).text_color(DIM).child(about)))
        };
        div().flex().flex_col().child(find).child(div().flex().items_start().gap(px(14.)).children(columns)).child(foot).into_any_element()
    }
}
