//! The signs at the end of the row while the overlay is open: the plus with every icon in a list, the bell, and the
//! gear with the row's usual switches.
use super::*;
use woke_ui::parts::bits;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum What { Icons, Switches }
/// One of the two lists, by the sign it came out of: where that was, so it stays when the row turns or goes.
#[derive(Clone, Copy)]
pub(super) struct Sheet { pub what: What, pub by: Bounds<Pixels> }

/// How long a sign is along the row; across it, it's as the grip.
const SIGN: f32 = 16.;
const BELL: f32 = 22.;

impl Play {
    /// How much bigger than M the row is drawn.
    pub(super) fn row_zoom(&self) -> f32 { Row::of(&self.core.world.settings.borrow()).zoom() }
    /// Hears Ctrl and the wheel over all of the row, between its icons too.
    pub(super) fn sizer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (me, row, rz) = (cx.entity().downgrade(), self.row.clone(), self.row_zoom());
        canvas(|_, _, _| (), move |_, _, w, _| {
            w.on_mouse_event(move |e: &ScrollEvent, phase, _, cx| {
                let _ = w;
                if !phase.capture() || !e.modifiers.control || !row.get().contains(&(e.position * rz)) { return }
                cx.stop_propagation();
                let y = e.delta.pixel_delta(px(NOTCH)).y;
                if y != px(0.) { let _ = me.update(cx, |p, cx| p.resize_row(y > px(0.), cx)); }
            });
        }).absolute().size_0()
    }
    fn sign(id: &'static str, sign: &str, long: f32, vertical: bool) -> Stateful<Div> {
        div().placed(id).relative().flex_none().flex().items_center().justify_center().map(|d| if vertical { d.w(px(30.)).h(px(long)) } else { d.w(px(long)).h(px(30.)) })
            .rounded(px(2.)).text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG).bg(PANEL)).child(icon(glyph(sign), MD))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
    fn opens(&self, sign: Stateful<Div>, what: What, cx: &mut Context<Self>) -> Stateful<Div> {
        let (at, rz) = (Rc::new(Cell::new(Bounds::default())), self.row_zoom());
        let seen = at.clone();
        sign.child(canvas(move |b, _, _| seen.set(outside(b, rz)), |_, _, _, _| ()).absolute().inset_0())
            .on_click(cx.listener(move |this, _, _, cx| { this.sheet = Some(Sheet { what, by: at.get() }); this.with(cx, Core::close) }))
    }
    /// The plus always takes its room, as wide as the grip at the other end: the icons stay in the middle, and where
    /// they were as the overlay opens. The bell and the gear stand outside the row, on the side with room.
    pub(super) fn signs(&self, vertical: bool, at: (f32, f32), screen: Size<Pixels>, cx: &mut Context<Self>) -> (AnyElement, Option<Div>) {
        if !self.core.active { return (div().flex_none().map(|d| if vertical { d.w(px(30.)).h(px(SIGN)) } else { d.w(px(SIGN)).h(px(30.)) }).into_any_element(), None) }
        let plus = self.opens(Self::sign("row-plus", "fa-plus", SIGN, vertical).tooltip(tip("Add and remove icons")), What::Icons, cx);
        let gear = self.opens(Self::sign("row-gear", "fa-cog", SIGN, vertical).tooltip(tip("Icon row settings")), What::Switches, cx);
        let silent = self.core.silent();
        let says = match silent { Some(t) => format!("Messages are quiet, {}. Click for messages again", row::time_left(t, self.core.world.now)), None => "No messages for 30 minutes".into() };
        // Nothing to silence with the messages off in Settings.
        let bell = Row::of(&self.core.world.settings.borrow()).all_peeks().then(|| Self::sign("row-bell", if silent.is_some() { "fa-bell-slash" } else { "fa-bell" }, BELL, vertical).when(silent.is_some(), |d| d.text_color(GOLD_HI)).tooltip(tip(says))
            .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.hush(silent.is_none())))));
        let (size, need) = (self.row.get().size, (SIGN + GAP * 2. + if bell.is_some() { BELL + GAP } else { 0. }) * self.row_zoom());
        let room = if vertical { at.1 + f32::from(size.height) + need <= f32::from(screen.height) } else { at.0 + f32::from(size.width) + need <= f32::from(screen.width) };
        let out = div().absolute().flex().gap(px(GAP)).map(|d| match (vertical, room) {
            (false, true) => d.top_0().left(relative(1.)).pl(px(GAP)), (false, false) => d.top_0().right(relative(1.)).pr(px(GAP)),
            (true, true) => d.flex_col().left_0().top(relative(1.)).pt(px(GAP)), (true, false) => d.flex_col().left_0().bottom(relative(1.)).pb(px(GAP)),
        }).children(bell).child(gear);
        (plus.into_any_element(), Some(out))
    }
    /// What such a sign opened, over everything. A press beside it shuts it.
    pub(super) fn sheet_layer(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let Sheet { what, by } = self.sheet?;
        let (inside, wide) = match what { What::Icons => (self.every_icon(cx), 380.), What::Switches => (self.switches(cx), 250.) };
        let up = by.top() > screen.height / 2.;
        let left = (by.center().x - px(wide / 2.)).min(screen.width - px(wide + EDGE)).max(px(EDGE));
        Some(deferred(div().absolute().inset_0().child(div().id("sheet-away").absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.sheet = None; cx.notify() })))
            .child(div().absolute().left(left).w(px(wide)).map(|d| if up { d.bottom(screen.height - by.top() + px(GAP)) } else { d.top(by.bottom() + px(GAP)) })
                .child(moves::menu(("sheet comes", what as usize), card_window(self.set()).id("sheet").on_any_mouse_down(|_, _, cx| cx.stop_propagation()).child(self.lifts(0.)).child(div().px(px(10.)).py(px(8.)).child(inside)))))).with_priority(3).into_any_element())
    }
    fn switches(&self, cx: &mut Context<Self>) -> AnyElement {
        let (on, hover, peeks, side) = { let s = self.core.world.settings.borrow(); let r = Row::of(&s); (r.on(), r.hover_opens(), r.all_peeks(), r.place().vertical) };
        let me = cx.entity().downgrade();
        let line = |id: &'static str, key: &'static str, is: bool, words: &'static str| {
            let me = me.clone();
            bits::toggle(id, is, words, woke_ui::parts::on(move |to: bool, _, cx| { let _ = me.update(cx, |p, cx| p.with(cx, |c| c.set_row(|s| row::set(s, key, to.into())))); })).w_full()
        };
        div().flex().flex_col().gap(px(2.))
            .child(line("quick-shown", "shown", on, "Show the icon row"))
            .when(!on, |d| d.child(div().text_size(SM).text_color(DIM).pb(px(4.)).child("To bring it back later: Settings, Icon row.")))
            .child(line("quick-hover", "hoverOpens", hover, "Open cards on hover"))
            .child(line("quick-messages", "peeks", peeks, "Messages"))
            .child(line("quick-side", "vertical", side, "Stand the row on its side"))
            .child(div().h(px(1.)).my(px(4.)).bg(LINE))
            .child(choice("quick-all", &Choice::new("All settings", "fas fa-cog", "")).on_click(cx.listener(|this, _, _, cx| { this.sheet = None; this.with(cx, |c| c.world.say(PlayEvent::Settings("Icon row".into()))) })))
            .into_any_element()
    }
    /// Every icon with a tick. Many come only when they have something to say: those not in the row now say why.
    fn every_icon(&self, cx: &mut Context<Self>) -> AnyElement {
        let away: HashMap<Id, String> = self.core.away().into_iter().collect();
        let here: HashSet<Id> = self.core.groups().iter().flat_map(|g| std::iter::once(g.host.id).chain(g.extras.iter().map(|e| e.id))).collect();
        let home = self.core.world.zone.at_home();
        let line = |id: Id, cx: &mut Context<Self>| {
            let (on, look) = (!away.contains_key(id), self.core.look(id));
            let of = self.core.world.facts.icons.get(id);
            let art = look.and_then(|l| l.art.clone()).or_else(|| of.and_then(|i| i.art.clone()));
            let fa = look.map(|l| l.icon.clone()).or_else(|| of.map(|i| i.fa.clone())).unwrap_or_else(|| if id == super::super::tools::update::ID { "fas fa-download" } else { "fas fa-clock-rotate-left" }.into());
            let elsewhere = !Row::of(&self.core.world.settings.borrow()).wanted_in(id, &self.core.world.zone);
            let says = match away.get(id) {
                Some(how) if how == "always" => "Click to add it".to_string(),
                Some(how) => format!("Put away: {how}. Click to bring it back"),
                None if elsewhere => if home { "Not in town, by your settings".into() } else { "Not in maps, by your settings".into() },
                None if here.contains(id) => "Click to remove it".into(),
                None => "Comes up when it has something for you".into(),
            };
            div().placed(("row-icon", row::order(id))).w(relative(0.5)).flex().items_center().gap(px(6.)).pr(px(6.)).min_h(woke_ui::look::row_height()).rounded(px(2.)).text_color(if here.contains(id) { FG } else { DIM }).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
                .child(bits::coin_of(if on { "checkbox-on" } else { "checkbox-off" }, 24.)).child(div().w(px(22.)).flex_none().flex().justify_center().text_color(ACCENT).child(tool_icon(art.as_deref(), sign(&fa), 18., 12.)))
                .child(whole("name", Some(self.core.name(id)).filter(|n| !n.is_empty()).or_else(|| of.map(|i| i.name.clone())).unwrap_or_default()).flex_1().min_w_0()).tooltip(tip(says))
                .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.put_in_row(id, !on))))
        };
        let all: Vec<_> = self.core.every().into_iter().map(|id| line(id, cx)).collect();
        div().flex().flex_wrap().children(all).into_any_element()
    }
}
