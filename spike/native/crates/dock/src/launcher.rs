//! All tools: every tool by group, one box to find one or paste an item.
use super::*;
use woke_ui::look::tall;
use woke_ui::text_input::Paste;
use woke_ui::widgets::whole;
use play::facts::{Facts, News};
use play::tools::whatsnew;

/// More prices than this and it's no longer a glance.
const PRICES: usize = 5;

impl Dock {
    fn query(&self, cx: &App) -> String { self.find.read(cx).text().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() }
    pub(super) fn found(&self, cx: &App) -> Vec<(String, Vec<Entry>)> {
        let q = self.query(cx);
        let mut all = self.settings.borrow().launcher();
        for (_, items) in &mut all { items.retain(|e| e.name.to_lowercase().contains(&q)) }
        all
    }
    pub(super) fn typed(&mut self, cx: &mut Context<Self>) {
        (self.lit, self.lit_news) = (None, None);
        self.find_prices(cx);
        cx.notify();
    }
    /// An item pasted into the box is price checked; other text is a search.
    fn pasted(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.item_copied(cx) else { return };
        cx.stop_propagation();
        self.close_popup(cx);
        cx.emit(DockEvent::Paste(item));
    }
    /// The clipboard's item as the game copies it, whichever program it is from.
    pub fn item_copied(&self, cx: &App) -> Option<String> { self.reads.as_ref()?(&cx.read_from_clipboard()?.text()?) }
    pub(super) fn open_first(&mut self, cx: &mut Context<Self>) {
        if self.query(cx).is_empty() { return }
        // A tool that's placed beats a price. Typing "essence" to price one
        // shouldn't switch on and place the Essence scan.
        let price = self.priced.first().map(|p| p.name.clone());
        let mut rows = self.found(cx).into_iter().flat_map(|g| g.1);
        let Some(first) = rows.find(|e| price.is_none() || e.tab.is_some()) else {
            if let Some(name) = price { self.search(&name, cx) }
            return
        };
        // Enter opens; it never shuts one that's open.
        match first.tab.clone().filter(|t| t.open) {
            Some(t) if t.kind != OLD_SEARCH => { self.close_popup(cx); cx.emit(DockEvent::Open { id: t.id, kind: t.kind }) }
            // The hands are on the keys already: its own key isn't said.
            _ => { self.quiet = true; self.activate(&first, cx); self.quiet = false }
        }
    }

    // ---- prices ----

    pub(super) fn read_names(&mut self, cx: &mut Context<Self>) {
        let Some(book) = self.book.clone().filter(|_| self.names.is_none() && self.settings.borrow().module_on("market")) else { return };
        let read = cx.background_spawn(async move { Names::of(&book) });
        self._names = Some(cx.spawn(async move |this, cx| {
            let names = read.await;
            let _ = this.update(cx, |this, cx| { this.names = Some(names); this.find_prices(cx); cx.notify() });
        }));
    }
    fn find_prices(&mut self, cx: &App) {
        self.priced = self.names.as_ref().map_or(vec![], |n| n.find(self.find.read(cx).text(), PRICES));
    }
    fn price_rows(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.priced.is_empty() { return None }
        let (poe2, rates) = {
            let s = self.settings.borrow();
            let pick = price_unit(&s);
            (s.poe2(), self.book.as_ref().map_or(Rates { pick, ..Default::default() }, |b| b.rates(pick)))
        };
        let rows: Vec<AnyElement> = self.priced.iter().enumerate().map(|(i, g)| {
            let (look, name) = (self.items.as_ref().and_then(|f| f(g)), g.name.clone());
            // "How many a divine buys" only where both ends are that cheap.
            let price = |v| price(&if g.high() < 1. { rates.unit_price(v) } else { rates.price(v) }, poe2, 1.);
            let ink = match g.kind.as_str() { "DivinationCard" => DIVINATION, k if k.starts_with("Unique") => UNIQUE, k if k.contains("Gem") => GEM, _ => CURRENCY };
            let sub = match &g.prices[..] { [(v, _)] => v.clone().unwrap_or_default(), all => format!("{} prices", all.len()) };
            div().placed(("price", i)).flex().flex_none().items_center().gap(px(9.)).min_h(tall(32.)).px(px(7.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
                .child(look.as_ref().map_or_else(|| div().size(px(20.)).flex_none().into_any_element(), |l| woke_ui::widgets::item_picture(&l.icon, 20.)))
                .child(line(g.name.clone(), look.is_none()).text_color(ink))
                .child(div().flex_none().text_size(SM).text_color(DIM).whitespace_nowrap().child(sub))
                .child(div().flex_1())
                .child(div().flex().flex_none().items_center().gap(px(4.)).when(g.low() != g.high(), |d| d.child(price(g.low())).child("to")).child(price(g.high())))
                .when_some(look, |d, l| d.tooltip(move |w, cx| (l.tip)(w, cx)))
                .on_click(cx.listener(move |this, _, _, cx| this.search(&name, cx))).into_any_element()
        }).collect();
        Some(div().flex().flex_col().flex_none().mb(px(8.)).pb(px(6.)).border_b_1().border_color(LINE)
            .child(div().px(px(8.)).pt(px(5.)).pb(px(3.)).label(MD).text_color(DIM).child("Prices")).children(rows).into_any_element())
    }

    // ---- what's new ----

    pub(super) fn news(&self) -> Vec<&'static News> {
        let s = self.settings.borrow();
        whatsnew::unseen(&s, Facts::of(s.game))
    }
    /// Tools in the list with something new, a switched-off one too.
    pub(super) fn news_count(&self) -> usize {
        let news = self.news();
        if news.is_empty() { return 0 }
        let s = self.settings.borrow();
        let tabs = s.tabs();
        let mut kinds: Vec<&str> = news.iter().map(|n| n.wm_type.as_str())
            .filter(|k| *k == "woke-net-worth" || s.book().tool(k).is_some_and(|t| t.offered) || tabs.iter().any(|t| t.kind == *k)).collect();
        kinds.sort_unstable();
        kinds.dedup();
        kinds.len()
    }
    /// The tool under the mouse is explained at the foot. What's new in it shows there first, and then counts as read.
    pub(super) fn point_at(&mut self, e: &Entry, cx: &mut Context<Self>) {
        if self.lit.as_ref() == Some(e) { return }
        self.lit = Some(e.clone());
        let news = self.news().into_iter().find(|n| n.wm_type == e.kind);
        self.lit_news = news.map(|n| n.note.as_str());
        if let Some(n) = news { self.change(cx, |s| whatsnew::mark_seen(s, &n.id)) }
        cx.notify();
    }

    /// The mouse left the list: its foot goes empty, and a tool pointed at again says its next news.
    fn point_away(&mut self, cx: &mut Context<Self>) {
        if self.lit.is_some() { (self.lit, self.lit_news) = (None, None); cx.notify() }
    }

    pub(super) fn activate(&mut self, e: &Entry, cx: &mut Context<Self>) {
        self.dragged = false;
        if let Some(t) = &e.tab {
            // Shutting one leaves the list up for the next.
            if !t.open { self.close_popup(cx) }
            return self.toggle(t, cx);
        }
        self.close_popup(cx);
        match e.state {
            State::Off if e.kind == "woke-net-worth" => cx.emit(DockEvent::Settings(e.kind.clone())),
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

    fn tool_row(&self, e: &Entry, new: bool, cx: &mut Context<Self>) -> AnyElement {
        let id: SharedString = e.tab.as_ref().map_or(e.kind.clone(), |t| format!("w{}", t.id)).into();
        let (open, pinned, copies) = e.tab.as_ref().map_or((false, false, 1), |t| (t.open, t.pinned, t.copies));
        let off = e.state == State::Off;
        let (clicked, over, tab) = (e.clone(), e.clone(), e.tab.as_ref().map(|t| t.id));
        let tag = |t: &'static str| div().flex_none().px(px(4.)).text_size(SM).text_color(DIM).child(t);
        let group = id.clone();
        let hint = hint(e);
        div().placed(id.clone()).group(id).relative().flex().flex_none().items_center().gap(px(9.)).h(tall(42.)).pl(px(7.)).pr(px(4.)).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if *on { this.point_at(&over, cx) }))
            .on_click(cx.listener(move |this, _, _, cx| this.activate(&clicked, cx)))
            .when(!hint.is_empty(), |d| d.tooltip(tip(hint)))
            .when_some(tab, |d, id| d.on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { cx.stop_propagation(); this.open_popup(Popup::Menu(id), e.position, w, cx) })))
            .child(div().flex_none().text_color(DIM).when(off, |d| d.opacity(0.55)).child(tool_icon(e.art.as_deref(), &e.icon, 28., 15.)))
            .child(line(e.name.clone(), hint.is_empty()).body(XL).text_color(if pinned { ACCENT } else { FG }).when(off, |d| d.opacity(0.55)))
            .when(new, |d| d.child(div().flex_none().px(px(5.)).label(SM).text_color(GOLD_HI).bg(ca(0xe3b75f, 0.14)).border_1().border_color(FRAME_HI).rounded(px(2.)).child("New")))
            .when(open, |d| d.child(div().id("window-open").flex_none().size(px(6.)).rounded_full().bg(INFO).tooltip(tip("Window open"))))
            .when(copies > 1, |d| d.child(div().id("copies").tooltip(tip("Several copies of this tool")).flex_none().num(XS).px(px(3.)).border_1().border_color(ca(0xe0675a, 0.45)).rounded(px(2.)).text_color(DOWN).child(format!("×{copies}"))))
            .child(div().flex_1())
            .when(off, |d| d.child(tag("Off"))).when(e.state == State::Dock, |d| d.child(tag("Icon row")))
            .when_some(tab, |d, id| d.child(div().placed("pin").flex_none().size(px(22.)).flex().items_center().justify_center().rounded(px(2.)).hover(|s| s.bg(PANEL_3).text_color(FG))
                .map(|d| if pinned { d.text_color(ACCENT) } else { d.absolute().right(px(4.)).bg(PANEL_SOLID).text_color(DIM).invisible().group_hover(group, |s| s.visible()) })
                .tooltip(tip(if pinned { "Unpin from the toolbar" } else { "Pin to the toolbar" })).child(icon('\u{f08d}', XS)).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.change(cx, |s| s.toggle_pin(id)) }))))
            .into_any_element()
    }

    pub(super) fn launcher(&mut self, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let (groups, set) = (self.found(cx), self.set());
        let no_tools = groups.iter().all(|g| g.1.is_empty());
        let news = self.news();
        let fresh = |e: &Entry| news.iter().any(|n| n.wm_type == e.kind);
        // Five columns with 14 px between, inside the box's own edge.
        let column = (width - px(20. + 4. * 14.)) / 5.;
        let columns: Vec<AnyElement> = groups.iter().map(|(label, items)| {
            let head = (!items.is_empty()).then(|| div().relative().h(tall(32.)).mb(px(4.)).flex().items_center().justify_center()
                .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., 22.) }).absolute().inset_0())
                .child(div().relative().label(XL).text_color(c(0xe3c48d)).whitespace_nowrap().child(label.clone())));
            div().w(column).flex_none().flex().flex_col().children(head).children(items.iter().map(|e| self.tool_row(e, fresh(e), cx))).into_any_element()
        }).collect();
        let find = div().flex().flex_none().items_center().gap(px(9.)).h(tall(40.)).px(px(10.)).mb(px(10.)).rounded(px(2.)).border_1().border_color(LINE_STRONG).text_color(DIM)
            .capture_action(cx.listener(|this, _: &Paste, _, cx| this.pasted(cx)))
            .child(icon('\u{f002}', LG)).child(div().flex_1().min_w_0().body(LG).child(self.find.clone()));
        // With only prices found there is no tool to describe, so no line for one.
        let foot = if no_tools && !self.priced.is_empty() {
            div()
        } else if no_tools {
            let q = self.find.read(cx).text().trim().to_string();
            div().flex().flex_col().items_center().gap(px(8.)).py(px(24.)).line_height(px(20.)).text_color(DIM).child(icon('\u{f002}', px(18.)).text_color(FAINT)).child(format!("Nothing matches \"{q}\""))
                .child(plate(self.set(), "clear", "Clear search").on_click(cx.listener(|this, _, w, cx| {
                    this.find.update(cx, |f, cx| f.set("", cx));
                    let focus = this.find.focus_handle(cx);
                    w.focus(&focus, cx);
                    cx.notify();
                })))
        } else {
            let said = self.lit.as_ref().map(|e| {
                let s = self.settings.borrow();
                let about = self.lit_news.unwrap_or_else(|| s.book().tool(&e.kind).map_or("", |t| t.about.as_str()));
                (e.name.clone(), [about, hint(e)].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(". "))
            });
            div().flex().flex_none().items_baseline().gap(px(8.)).min_h(tall(38.)).mt(px(8.)).px(px(8.)).pt(px(8.)).border_t_1().border_color(LINE)
                .when_some(said, |d, (name, about)| d.child(div().flex_none().label(XL).text_color(ACCENT).child(name)).child(whole("about", about).body(LG).text_color(DIM)))
        };
        div().flex().flex_col().child(find).children(self.price_rows(cx)).child(div().id("columns").flex().items_start().gap(px(14.)).on_hover(cx.listener(|this, on: &bool, _, cx| if !*on { this.point_away(cx) })).children(columns)).child(foot).into_any_element()
    }
}

/// What a click on a tool that isn't placed does.
/// A row's name. `alone`: the row has no tooltip of its own, so a cut name shows whole.
fn line(name: String, alone: bool) -> Stateful<Div> {
    if alone { whole("name", name) } else { div().id("name").min_w_0().truncate().child(name) }
}
fn hint(e: &Entry) -> &'static str {
    match e.state {
        State::Off if e.kind == "woke-net-worth" => "Off. Click for its switch in Settings (it asks first)",
        State::Off => "Switched off. Click to turn it on and open it.",
        State::Dock => "Lives in the icon row. Click for its settings.",
        _ => "",
    }
}
