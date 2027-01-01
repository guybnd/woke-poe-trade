//! A Valdo map's strip: Void and the Reward for the trade search, and the map's
//! mods, whose Has and Not filter the listings already loaded.
use woke_ui::beside::Beside as _;
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::Panel;
use super::maps::*;
use gpui::{AnyElement, ClickEvent, Context, Focusable, FontWeight, MouseButton, MouseDownEvent, Window, div, prelude::*, px};
use std::time::Duration;
use woke_core::BaseType;
use woke_price::maps::settings::Rating;
use woke_price::maps::valdo::{self, Row};
use woke_price::maps::State;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const HELP: &str = "**Void** and **Reward** go into this price check's search. Nothing is searched until you press **Search**.\n- The trade site can't search a Valdo map's other mods, so their **Has** and **Not** filter the listings already loaded.\n- **Not** is remembered on your Map Mods profile.\n- **Red dots** are the mods that profile says you can't run.";

impl Panel {
    pub(crate) fn valdo_strip(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.maps.valdo_facts.clone()?;
        let open = self.kit.maps.is_open(VALDO, true);
        let hidden = self.hidden_by_valdo().filter(|(n, _)| *n > 0).map(|(n, all)| format!("{n} of {all} listings hidden"));
        let headline = [(f.not > 0).then(|| format!("{} Not", f.not)), (f.has > 0).then(|| format!("{} Has", f.has)), hidden].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
        let head = div().placed("valdo-head").folds(open).flex().items_center().gap(px(8.)).cursor_pointer()
            .child(div().flex_none().label(SM).text_color(GOLD).child("Trade Search")).child(div().flex_1())
            .when(!headline.is_empty(), |d| d.child(div().min_w_0().truncate().text_size(SM).font_weight(FontWeight::MEDIUM).child(headline)))
            .child(help("valdo-help", HELP)).child(chevron(open))
            .on_click(cx.listener(move |this, _, _, cx| { this.kit.maps.fold(VALDO, !open); cx.notify() }));
        let label = |s: &'static str| div().flex_none().w(look::wide(52.)).text_size(XS).text_color(DIM).child(s);
        let mut zone = zone().child(head);
        if let Some(r) = &f.reward {
            let own = self.item.map_completion_reward.as_ref().map(|o| o.name.clone()).unwrap_or_default();
            let line = div().flex().items_center().gap(px(8.)).child(label("Reward"))
                .child(tool("reward", false).text_size(SM).px(px(8.)).gap(px(6.)).when(r.on, |d| d.text_color(FG).border_color(ACCENT)).tooltip(tip("Search Valdo maps with another reward"))
                    .child(r.text.clone()).child(icon('\u{f078}', px(10.)).text_color(DIM))
                    .on_click(cx.listener(|this, _: &ClickEvent, w, cx| if this.maps.reward.is_some() { this.maps.reward = None; cx.notify() } else { this.open_rewards("", w, cx) })))
                .when(!r.is_own, |d| d.child(div().placed("own-reward").text_size(XS).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG).underline())
                    .tooltip(tip(format!("Back to this map's reward, Foil {own}"))).child("This Map's")
                    .on_click(cx.listener(|this, _, _, cx| {
                        let own = this.item.map_completion_reward.as_ref().and_then(|o| this.data.items_by_name(woke_core::Namespace::Unique, &o.name)).and_then(|u| u.first().cloned());
                        if let Some(u) = own { this.pick_reward(Some(&u), cx) }
                    }))));
            let list = self.reward_list(window, cx);
            let open = list.is_some();
            zone = zone.child(div().flex().flex_col().when(open, |d| d.shuts_beside(cx, |this, _| this.maps.reward.take().is_some())).child(line).children(list));
        }
        let on = self.kit.maps.set().on;
        let (name, several) = { let set = self.kit.maps.set(); (set.profile().name.clone(), set.profiles.len()) };
        if on { zone = zone.child(div().flex().items_center().gap(px(8.)).child(label("Profile"))
            .child(tool("valdo-profile", false).text_size(SM).px(px(8.)).gap(px(6.)).text_color(FG)
                .tooltip(tip("Your Not mods are kept on this Map Mods profile and apply to every Valdo map. Switching it switches Map Mods too.")).child(name.clone()).child(icon('\u{f078}', px(10.)).text_color(DIM))
                .when(several > 0, |d| d.shuts_again(cx, |this| matches!(this.maps.menu, Some(MapMenu::Profiles(_)))).on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| if !woke_ui::beside::was_open() { this.maps.menu = Some(MapMenu::Profiles(e.position)); cx.notify() }))))
            .when(self.maps.saved, |d| d.child(div().min_w_0().truncate().text_size(XS).text_color(DIM).child(format!("Saved to {name}"))))) }

        let shown: Vec<(usize, &Row)> = f.rows.iter().enumerate().filter(|(_, r)| open || r.is_void).collect();
        if !shown.is_empty() {
            let mut list = div().flex().flex_col().gap(px(2.)).pt(px(4.)).border_t_1().border_color(LINE);
            for (i, r) in shown { list = list.child(self.valdo_mod(i, r, &name, cx)) }
            if open && on { list = list.child(self.valdo_add(&f, window, cx)) }
            zone = zone.child(list);
        }
        Some(zone.into_any_element())
    }

    fn valdo_mod(&self, i: usize, r: &Row, profile: &str, cx: &mut Context<Self>) -> AnyElement {
        let mut notes = vec![];
        if !r.is_void && r.rating != Rating::Ok { notes.push(if r.rating == Rating::Deadly { "Bad: your build can't run it, so it is set Not" } else { r.rating.title() }) }
        if r.can_cycle { notes.push("[[Click]] Has, Not, Any") }
        let colour = match r.state { State::Has => UP, State::Not => DOWN, State::Any => FG };
        let over = self.maps.over == Some(i);
        let (state, text, next) = (r.state, r.text.clone(), r.text.clone());
        div().placed(("valdo-mod", i)).flex().items_center().gap(px(6.)).px(px(2.)).py(px(1.)).text_size(SM).line_height(px(16.)).rounded(px(2.))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                if *on { this.maps.over = Some(i) } else if this.maps.over == Some(i) { this.maps.over = None }
                cx.notify();
            }))
            .when(r.can_cycle, |d| d.cursor(woke_ui::cursors::ROW).hover(|s| s.bg(CHIP_GROUND)).on_click(cx.listener(move |this, _, _, cx| this.set_valdo(&next, state.next(), cx))))
            .child(if r.is_void || !self.kit.maps.set().on { div().flex_none().w(px(37.4)).into_any_element() } else { self.rate_chip_for(("valdo-rate", i), Rated::Valdo(r.text.clone()), r.rating, Some(profile), cx) })
            .child(div().placed(("valdo-text", i)).flex_1().min_w_0().truncate().text_color(colour).when(state == State::Not, |d| d.line_through()).tooltip(mod_tip("Valdo map mod", &r.text, notes))
                .child(r.text.split('\n').next().unwrap_or("").to_owned()))
            .children(r.tag.map(|(word, why)| div().placed(("valdo-tag", i)).flex_none().px(px(4.)).text_size(XS).text_color(DIM).border_1().border_color(LINE).rounded(px(2.)).tooltip(tip(why)).child(word)))
            // The switch shows on the row under the mouse; its place is always held.
            .when(r.can_cycle, |d| d.child(div().flex_none().relative()
                .when(!over && state != State::Any, |d| d.child(div().absolute().size_full().flex().items_center().justify_end().pr(px(4.)).text_size(XS).text_color(colour).child(state.label())))
                .child(div().when(!over, |d| d.opacity(0.)).child(self.states(("valdo-state", i), state, if r.is_void { |s| valdo::state_title(true, s) } else { |s| valdo::state_title(false, s) }, cx,
                    move |this, to, cx| this.set_valdo(&text, to, cx))))))
            .into_any_element()
    }

    pub(crate) fn set_valdo(&mut self, m: &str, to: State, cx: &mut Context<Self>) {
        let (kit, at) = (self.kit.clone(), self.at());
        let saved = kit.maps.change(|set| self.maps.valdo.set_state(&self.maps.valdo_mods, &mut self.presets.presets[at].stats, set, m, to));
        if saved {
            self.maps.saved = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(2500)).await;
                let _ = this.update(cx, |this, cx| { this.maps.saved = false; cx.notify() });
            }).detach();
        }
        self.changed(cx);
        if self.listings.is_some() { self.recount(cx) }
    }
    pub(crate) fn pick_profile(&mut self, id: u32, cx: &mut Context<Self>) {
        self.maps.menu = None;
        self.kit.maps.change(|set| set.active_profile = id);
        self.changed(cx);
        if self.listings.is_some() { self.recount(cx) }
    }

    // ---- the reward ----

    pub(crate) fn open_rewards(&mut self, typed: &str, window: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| Field::new("Unique name\u{2026}", window, cx));
        let events = cx.subscribe(&field, |this: &mut Panel, field, e: &FieldEvent, cx| match e {
            FieldEvent::Changed => { this.maps.rewards = valdo::rewards(&this.data, field.read(cx).text()); cx.notify() }
            FieldEvent::Submit => if let Some(u) = this.maps.rewards.first().cloned() { this.pick_reward(Some(&u), cx) },
            _ => cx.notify(),
        });
        window.focus(&field.focus_handle(cx), cx);
        if !typed.is_empty() { field.update(cx, |f, cx| f.set(typed.to_owned(), cx)) }
        self.maps.rewards = valdo::rewards(&self.data, typed);
        self.maps.reward = Some((field, events));
        cx.notify();
    }
    fn pick_reward(&mut self, to: Option<&BaseType>, cx: &mut Context<Self>) {
        valdo::set_reward(&mut self.preset_mut().filters, to);
        self.maps.reward = None;
        self.changed(cx);
    }
    fn reward_list(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (field, _) = self.maps.reward.as_ref()?;
        let query = field.read(cx).text().trim().to_owned();
        let lit = field.read(cx).is_focused(window);
        let option = |i: usize, words: String| div().placed(("reward-option", i)).px(px(6.)).py(px(1.)).text_size(SM).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).child(words);
        Some(div().flex().flex_col().gap(px(2.)).pl(px(60.)).py(px(4.))
            .child(div().h(look::tall(22.)).px(px(6.)).num(SM).border_1().border_color(if lit { ACCENT } else { LINE_STRONG }).rounded(px(2.)).bg(RAISED).child(field.clone()))
            .child(option(0, "Any Reward".into()).on_click(cx.listener(|this, _, _, cx| this.pick_reward(None, cx))))
            .children(self.maps.rewards.iter().enumerate().map(|(i, u)| {
                let to = u.clone();
                self.names_item(option(i + 1, format!("Foil {}", u.name)), u.ref_name.clone()).on_click(cx.listener(move |this, _, _, cx| this.pick_reward(Some(&to), cx)))
            }))
            .when(!query.is_empty() && self.maps.rewards.is_empty(), |d| d.child(div().text_size(XS).text_color(DIM).child(format!("No unique matches \"{query}\""))))
            .into_any_element())
    }

    // ---- any other Valdo mod ----

    fn valdo_add(&mut self, f: &valdo::Facts, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.maps.adding.is_none() {
            let field = cx.new(|cx| Field::new("+ Add a mod\u{2026}", window, cx));
            let events = cx.subscribe(&field, |this: &mut Panel, field, e: &FieldEvent, cx| {
                if matches!(e, FieldEvent::Submit) {
                    let typed = field.read(cx).text().trim().to_owned();
                    let first = this.maps.valdo_facts.as_ref().and_then(|f| valdo::Strip::matches(&this.kit.maps.set(), f, &typed).into_iter().next());
                    if !typed.is_empty() { this.add_valdo(&first.unwrap_or(typed), cx) }
                }
                cx.notify();
            });
            self.maps.adding = Some((field, events));
        }
        let Some((field, _)) = &self.maps.adding else { return div().into_any_element() };
        let field = field.clone();
        let query = field.read(cx).text().trim().to_owned();
        let hits = valdo::Strip::matches(&self.kit.maps.set(), f, &query);
        let lit = field.read(cx).is_focused(window);
        div().flex().flex_col().gap(px(2.)).pt(px(2.)).pl(px(13.))
            .child(div().h(look::tall(21.)).px(px(6.)).num(SM).when(!lit, |d| d.italic().border_dashed()).border_1().border_color(LINE_STRONG).rounded(px(2.)).child(field))
            .when(!query.is_empty() && hits.is_empty(), |d| d.child(div().text_size(XS).text_color(DIM).child(format!("No match: Enter adds \"{query}\""))))
            .children(hits.into_iter().enumerate().map(|(i, m)| div().placed(("valdo-hit", i)).px(px(6.)).py(px(1.)).text_size(SM).rounded(px(2.)).cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).child(m.clone())
                .on_click(cx.listener(move |this, _, _, cx| this.add_valdo(&m, cx)))))
            .into_any_element()
    }
    fn add_valdo(&mut self, m: &str, cx: &mut Context<Self>) {
        if let Some(f) = self.maps.valdo_facts.clone() { self.maps.valdo.add(&f, m) }
        if let Some((field, _)) = &self.maps.adding { field.update(cx, |f, cx| f.set("", cx)) }
        self.changed(cx);
    }
}
