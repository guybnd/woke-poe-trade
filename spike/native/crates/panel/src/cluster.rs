//! A cluster jewel's title: its size and type, and a list to search another
//! (ClusterTypePick.vue). Picking never searches: the Search button lights up.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use super::magic_menu::Scope;
use gpui::{AnyElement, Context, Entity, Focusable, KeyDownEvent, MouseButton, ScrollHandle, Subscription, Window, deferred, div, prelude::*, px};
use woke_core::data::Namespace;
use woke_price::actions::cluster::{self, ClusterPick, ClusterSize, cluster_types, match_types, own_type, picked_size};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

/// The open list. Its types are read when it opens.
pub(crate) struct ClusterList {
    types: [Vec<ClusterPick>; 3],
    own: Option<ClusterPick>,
    tab: ClusterSize,
    sel: usize,
    field: Entity<Field>,
    scroll: ScrollHandle,
    _events: Subscription,
}
impl ClusterList {
    fn found(&self, size: ClusterSize, cx: &gpui::App) -> Vec<&ClusterPick> { match_types(&self.types[size as usize], self.field.read(cx).text()) }
    fn turn(&mut self, tab: ClusterSize) {
        (self.tab, self.sel) = (tab, 0);
        self.scroll.scroll_to_item(0);
    }
    /// Typing that finds nothing in this size goes to a size that has some.
    fn typed(&mut self, cx: &gpui::App) {
        self.turn(self.tab);
        if !self.found(self.tab, cx).is_empty() { return }
        if let Some(s) = ClusterSize::ALL.into_iter().find(|s| !self.found(*s, cx).is_empty()) { self.tab = s }
    }
}

impl Panel {
    /// The size of the copied jewel, when its title is the picker.
    pub(crate) fn cluster_size(&self) -> Option<ClusterSize> { ClusterSize::of(&self.item) }

    pub(crate) fn cluster_title(&self, own: ClusterSize) -> String {
        let id = self.preset().id;
        format!("{} \u{b7} {}", picked_size(&self.edits, id, own).base(), cluster::type_name(&self.edits, id, self.stats(), own).unwrap_or_else(|| "any type".into()))
    }

    /// "Any size", "This size", "As a base": the steps the name has on other items.
    pub(crate) fn cluster_scope(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.cluster_size()?;
        if self.scopes().len() < 2 { return None }
        let next = if self.has_base_search() { "price it as a base to craft on" } else { "search every size" };
        let (on, word, help) = match self.scope() {
            Scope::Any => (false, "Any size", "Searching every size. Click to search this size only.".to_string()),
            Scope::Own => (true, "This size", format!("Searching this size only. Click to {next}.")),
            Scope::Base => (true, "As a base", "Searching it as a base to craft on: this size and item level. Click to search every size by its mods.".into()),
        };
        Some(woke_ui::widgets::chip("cluster-scope", on).when(on, |d| d.bg(ACCENT_SOFT)).child(word).tooltip(tip(help))
            .on_click(cx.listener(|this, _, _, cx| this.step_scope(cx))).into_any_element())
    }

    fn cluster_now(&self, own: ClusterSize) -> Option<ClusterPick> { cluster::current_type(&self.data, &self.edits, self.preset().id, self.stats(), own) }

    pub(crate) fn toggle_cluster(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if self.cluster.take().is_some() { return }
        let Some(size) = self.cluster_size() else { return };
        let id = self.preset().id;
        let own = own_type(&self.data, &self.edits, id, self.stats(), size);
        let types = ClusterSize::ALL.map(|s| {
            let mut list = cluster_types(&self.data, s);
            // The copy's own type leads its size's list when the trade site no longer lists it.
            if let Some(o) = own.as_ref().filter(|o| s == size && !list.iter().any(|t| t.stat_ref == o.stat_ref)) { list.insert(0, o.clone()) }
            list
        });
        let field = cx.new(|cx| { let mut f = Field::new("Type to filter\u{2026}", window, cx); f.hint = DIM.into(); f });
        let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| match e {
            FieldEvent::Submit => this.take_cluster(cx),
            FieldEvent::Changed => { if let Some(l) = &mut this.cluster { l.typed(cx) } cx.notify() }
            FieldEvent::Blur => { this.cluster = None; cx.notify() }
            FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => {}
        });
        let tab = picked_size(&self.edits, id, size);
        let sel = self.cluster_now(size).and_then(|n| types[tab as usize].iter().position(|t| t.stat_ref == n.stat_ref)).unwrap_or(0);
        let scroll = ScrollHandle::new();
        scroll.scroll_to_item(sel);
        window.focus(&field.focus_handle(cx), cx);
        self.cluster = Some(ClusterList { types, own, tab, sel, field, scroll, _events: events });
    }
    /// The lit line, by Enter.
    fn take_cluster(&mut self, cx: &mut Context<Self>) {
        let Some(kind) = self.cluster.as_ref().and_then(|l| l.found(l.tab, cx).get(l.sel).map(|t| (*t).clone())) else { return };
        self.pick_cluster(kind, cx);
    }
    fn pick_cluster(&mut self, kind: ClusterPick, cx: &mut Context<Self>) {
        let (Some(own), Some(list)) = (self.cluster_size(), self.cluster.take()) else { return };
        self.edit(cx, |p| p.pick_cluster(own, list.tab, &kind));
    }
    fn cluster_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(l) = &self.cluster else { return };
        let last = l.found(l.tab, cx).len().saturating_sub(1);
        let live: Vec<_> = ClusterSize::ALL.into_iter().filter(|s| !l.found(*s, cx).is_empty()).collect();
        let Some(l) = &mut self.cluster else { return };
        match e.keystroke.key.as_str() {
            "down" => l.sel = (l.sel + 1).min(last),
            "up" => l.sel = l.sel.saturating_sub(1),
            "tab" => {
                let at = live.iter().position(|s| *s == l.tab);
                let n = live.len();
                if n == 0 { return cx.stop_propagation() }
                let to = match at { None => 0, Some(i) if e.keystroke.modifiers.shift => (i + n - 1) % n, Some(i) => (i + 1) % n };
                if live[to] != l.tab { l.turn(live[to]) }
            }
            _ => return,
        }
        l.scroll.scroll_to_item(l.sel);
        cx.stop_propagation();
        cx.notify();
    }

    /// The list under the title.
    pub(crate) fn cluster_drop(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (l, own) = (self.cluster.as_ref()?, self.cluster_size()?);
        let now = self.cluster_now(own);
        let size = picked_size(&self.edits, self.preset().id, own);
        let typed = !l.field.read(cx).text().trim().is_empty();
        let tabs = ClusterSize::ALL.into_iter().enumerate().map(|(i, s)| {
            let (on, n) = (s == l.tab, l.found(s, cx).len());
            let art = self.data.items_by_ref(Namespace::Item, s.base()).and_then(|l| l.first().map(|b| b.icon.clone()));
            div().placed(("cluster-size", i)).flex_1().flex().items_center().justify_center().gap(px(4.)).pt(px(3.)).pb(px(4.)).mb(px(-1.)).border_b_1().cursor_pointer()
                .border_color(if on { GOLD } else { ca(0, 0.) }).text_color(if on { GOLD_HI } else { DIM }).when(n == 0, |d| d.opacity(0.4))
                .children(art.map(|a| self.names_item(div().placed(("cluster-art", i)), s.base()).child(item_picture(&a, 16.)))).child(s.name())
                .when(typed, |d| d.child(div().text_size(XS).text_color(FAINT).child(n.to_string())))
                .on_click(cx.listener(move |this, _, _, cx| { if let Some(l) = &mut this.cluster { l.turn(s) } cx.notify() }))
        }).collect::<Vec<_>>();
        let found = l.found(l.tab, cx);
        let rows = found.iter().enumerate().map(|(i, t)| {
            let is_now = l.tab == size && now.as_ref().is_some_and(|n| n.stat_ref == t.stat_ref);
            let is_own = l.tab == own && l.own.as_ref().is_some_and(|o| o.stat_ref == t.stat_ref);
            let kind = (*t).clone();
            div().placed(("cluster-type", i)).flex_none().flex().items_center().gap(px(8.)).px(px(8.)).py(px(2.)).cursor(woke_ui::cursors::ROW).text_color(if is_now { GOLD_HI } else { FG })
                .when(i == l.sel, |d| d.bg(ca(0xaf8c50, 0.2)))
                .child(div().flex_1().min_w_0().child(t.name.clone())).when(is_own, |d| d.child(div().placed(("cluster-own", i)).flex_none().text_color(GOLD_HI).tooltip(tip("Your jewel's type")).child("\u{2022}")))
                .on_hover(cx.listener(move |this, on: &bool, _, cx| if let (true, Some(l)) = (*on, &mut this.cluster) { l.sel = i; cx.notify() }))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_cluster(kind.clone(), cx)))
        }).collect::<Vec<_>>();
        let key = |k: &'static str| div().num(XS).px(px(4.)).h(look::tall(15.)).flex().items_center().rounded(px(2.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).child(k);
        let hint = |keys: Vec<&'static str>, words: &'static str| div().flex().items_center().gap(px(3.)).children(keys.into_iter().map(key)).child(words);
        let drop = div().placed("cluster-drop").shuts_with_its_box(&l.field).occlude().absolute().top(look::tall(28.)).left_0().w(px(300.)).flex().flex_col().label(LG).text_color(FG)
            .border_1().border_color(GOLD_FADE).bg(woke_ui::theme::POPUP).shadow(vec![shadow(0., 6., 16., 0., ca(0, 0.6), false)])
            // The mouse going down leaves the typing where it is.
            .on_mouse_down(MouseButton::Left, |_, w, cx| { w.prevent_default(); cx.stop_propagation() })
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.cluster_key(e, cx)))
            .child(div().px(px(8.)).h(look::tall(28.)).flex().items_center().bg(ca(0, 0.45)).border_b_1().border_color(LINE).child(l.field.clone()))
            .child(div().flex().border_b_1().border_color(LINE).children(tabs))
            .child(div().id("cluster-types").track_scroll(&l.scroll).max_h(px(320.)).overflow_y_scroll().py(px(2.)).flex().flex_col()
                .when(found.is_empty(), |d| d.child(div().px(px(8.)).py(px(3.)).text_color(DIM).child(format!("No {} type matches", l.tab.name())))).children(rows))
            .child(div().flex().items_center().gap(px(12.)).px(px(8.)).py(px(3.)).border_t_1().border_color(LINE).label(XS).text_color(DIM)
                .child(hint(vec!["Tab"], "size")).child(hint(vec!["\u{2191}", "\u{2193}"], "pick")).child(hint(vec!["Enter"], "choose")));
        let drop = drop.child(super::frame::felt(&self.frame.reach()));
        Some(deferred(drop).with_priority(10).into_any_element())
    }

    /// For off-screen drawing and tests: `cluster` opens it, `cluster=words` types them,
    /// `cluster-key=tab` presses a key, `cluster-take` picks the lit line.
    pub(crate) fn cluster_step(&mut self, step: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.cluster.is_none() { self.toggle_cluster(window, cx) }
        match step {
            "cluster-take" => self.take_cluster(cx),
            "cluster-key" => self.cluster_key(&KeyDownEvent { keystroke: gpui::Keystroke { key: text.trim_start_matches("shift-").into(), modifiers: gpui::Modifiers { shift: text.starts_with("shift-"), ..Default::default() }, ..Default::default() }, is_held: false, prefer_character_input: false }, cx),
            _ => if let Some(f) = self.cluster.as_ref().filter(|_| !text.is_empty()).map(|l| l.field.clone()) { f.update(cx, |f, cx| f.set(text.to_owned(), cx)) },
        }
        if let Some(l) = self.cluster.as_mut().filter(|_| step == "cluster" && !text.is_empty()) { l.typed(cx) }
        cx.notify();
    }
}
