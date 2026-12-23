//! The card of an item a rule decides: whether it shows and why, the one-key
//! fixes, its base's rank, and a look of its own (SampleCard.vue).
use super::{ItemCard, is_own, net_price};
use crate::altf::{Found, Rule, cond_words, tri};
use crate::look::*;
use crate::pages::item_card::card;
use crate::parts::bits::ghost;
use crate::parts::can_be::can_be_list;
use crate::parts::item::picture;
use crate::parts::label::{extras, label};
use crate::parts::look_box::{LookBox, look_box};
use crate::parts::number::number;
use crate::parts::on;
use crate::score_card::{self, rank_step};
use gpui::{AnyElement, Context, Rgba, SharedString, Window, div, prelude::*, px, relative};
use woke_loot::doc::Visibility;
use woke_loot::edits::{Edit, What};
use woke_loot::l;
use woke_loot::matcher::eval;
use woke_loot::style::{Colour, Effect, Icon, Patch, Sound};
use woke_loot::weight_settings::{RANKS, Wk, pts};
use woke_loot::weights::STEP_NAMES;
use woke_loot::weights::score::points_text;
use woke_ui::widgets::tip;

/// What a hidden item gets when you pin it (safety.ts SAFETY_LOOK).
fn pin_look() -> Patch {
    let white = Colour::new([255., 255., 255.], 255.);
    Patch {
        font_size: Some(42.), text: Some(white), border: Some(Some(white)), background: Some(Colour::new([140., 20., 20.], 255.)),
        sound: Some(Some(Sound { id: l!("6"), volume: 200. })), effect: Some(Some(Effect { color: l!("Red"), temp: true })), icon: Some(Some(Icon { size: 1., color: l!("Red"), shape: l!("UpsideDownHouse") })),
    }
}
struct Quick { label: &'static str, title: String, arrow: Option<char>, off: bool }
/// A row of the card the player can click like a chip.
pub(super) fn lane(id: impl Into<SharedString>, name: &str, dot: Option<Rgba>, on: bool) -> gpui::Stateful<gpui::Div> {
    div().id(id.into()).flex().flex_none().items_center().gap(px(5.)).h(px(22.)).px(px(7.)).border_1().rounded(px(2.)).num(XS).cursor_pointer()
        .map(|d| if on { d.border_color(c(0xe0b860)).bg(ca(0xe0b860, 0.16)).text_color(c(0xf3d48a)) } else { d.border_color(LINE).bg(ca(0, 0.2)).text_color(DIM).hover(|s| s.text_color(FG)) })
        .children(dot.map(|k| div().size(px(6.)).rounded_full().bg(k))).child(name.to_string())
}
fn ink(rarity: Option<&str>) -> Rgba { match rarity { Some("Unique") => UNIQUE, Some("Rare") => RARE, Some("Magic") => MAGIC, _ => FG } }

impl ItemCard {
    fn name(&self) -> String { self.facts().map_or(String::new(), |f| f.base_type.as_ref().unwrap_or(&f.name).to_string()) }
    fn quicks(&self, x: &Found, cx: &gpui::App) -> [Quick; 5] {
        let (name, can) = (self.name(), self.can_own(cx));
        let pinned = matches!(self.own_edit(cx), Some(Edit { what: What::Item { visibility: Visibility::Show, .. }, .. }));
        [
            Quick { label: if x.hidden { "Hidden" } else { "Hide" }, title: format!("Hide {name} from now on (own rule, just this item)"), arrow: None, off: !can || x.hidden },
            Quick { label: "Lower", title: "Already in the lowest tier, or this rule doesn't list items by name".into(), arrow: Some('\u{f063}'), off: true },
            Quick { label: "Raise", title: "Already in the top tier, or this rule doesn't list items by name".into(), arrow: Some('\u{f062}'), off: true },
            Quick { label: "Own look", title: "Change the look of just this item below".into(), arrow: None, off: !can },
            Quick { label: "Always show", title: "Own rule that shows this item at every strictness and after NeverSink updates".into(), arrow: None, off: !can || pinned },
        ]
    }
    pub(super) fn quick(&mut self, key: u8, window: &mut Window, cx: &mut Context<Self>) {
        let Some(x) = self.found.clone().filter(|x| x.rule.is_some()) else { return };
        if self.quicks(&x, cx)[key as usize - 1].off { return }
        let name = self.name();
        match key {
            1 => { self.own(Visibility::Hide, Patch::default(), None, cx); self.fixed(format!("Hid {name}"), window, cx) }
            4 => self.own(if x.hidden { Visibility::Hide } else { Visibility::Show }, Patch::default(), None, cx),
            5 => { self.own(Visibility::Show, if x.hidden { pin_look() } else { Patch::default() }, Some(true), cx); self.fixed(format!("{name} always shows"), window, cx) }
            _ => {}
        }
    }
    fn key_bar(&self, x: &Found, live: bool, cx: &mut Context<Self>) -> AnyElement {
        let all = self.quicks(x, cx);
        div().flex().flex_none().gap(px(4.)).children(all.into_iter().enumerate().map(|(i, q)| {
            let cap = div().px(px(5.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).semibold().when(!live, |d| d.opacity(0.55)).child((i + 1).to_string());
            let b = div().id(("key", i)).flex().flex_col().items_center().gap(px(2.)).px(px(2.)).py(px(4.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).num(XS).child(cap).tooltip(tip(q.title));
            let b = match q.arrow { Some(a) if q.off => b.child(icon(a, XS)), _ => b.child(q.label) };
            if q.off { b.flex_none().w(px(48.)).opacity(0.4) } else { b.flex_1().min_w_0().cursor_pointer().hover(|s| s.border_color(ACCENT)).on_click(cx.listener(move |this, _, w, cx| this.quick(i as u8 + 1, w, cx))) }
        })).into_any_element()
    }
    /// The item: its art, its name in its rarity's colour, its base under it.
    fn head(&self, x: &Found, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.facts() else { return div().into_any_element() };
        let rarity = f.rarity.as_deref();
        let base = f.base_type.as_deref().unwrap_or_default();
        let named = matches!(rarity, Some("Unique" | "Rare")).then(|| f.name.strip_suffix(base)?.strip_suffix(' ')).flatten().filter(|n| !base.is_empty() && !n.is_empty());
        let (title, sub) = match named { Some(n) => (n.to_string(), Some(base.to_string())), None => (f.name.to_string(), None) };
        let filter = self.p.filter.read(cx);
        let own_art = rarity == Some("Unique") && f.identified == Some(true) && filter.icon(&title).is_some();
        let art = picture(filter, if own_art { &title } else { base }, 40.);
        let area = self.area;
        let level = (!x.priced).then(|| {
            let me = cx.entity().downgrade();
            let set = on(move |n: f64, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| { this.area = n.round().clamp(1., 86.); this.stamp = None; this.work(cx); cx.notify() }); });
            div().id("area").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(DIM).child("AL").child(div().w(px(52.)).px(px(4.)).py(px(1.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).text_color(FG).child(number("area-level", area, set, window, cx)))
                .tooltip(tip("Area level: AreaLevel conditions use it. It follows the last map or zone you entered."))
        });
        let go = self.go_button(cx);
        div().flex().flex_none().items_center().gap(px(8.)).child(art)
            .child(div().flex_1().min_w_0().flex().flex_col().child(div().truncate().label(LG).text_color(ink(rarity)).child(title)).children(sub.map(|s| div().truncate().num(XS).text_color(DIM).child(s))))
            .children(level).children(go).into_any_element()
    }
    pub(super) fn tabs(&self, hidden: bool, cx: &mut Context<Self>) -> AnyElement {
        let trying = self.trying();
        let tab = |id: &'static str, lit: bool, words: String| div().id(id).flex_1().h(px(30.)).flex().items_center().justify_center().border_b_2().border_color(if lit { ACCENT } else { LINE }).label(MD).text_color(if lit { GOLD_HI } else { DIM }).cursor_pointer().hover(|s| s.text_color(FG)).child(words);
        div().flex().flex_none()
            .child(tab("this", !trying, format!("This item · {}", if hidden { "Hidden" } else { "Shows" })).on_click(cx.listener(|this, _, _, cx| { this.trying = false; cx.notify() })))
            .child(tab("unid", trying, "As unidentified".into()).on_click(cx.listener(|this, _, _, cx| { this.trying = true; cx.notify() }))).into_any_element()
    }
    fn verdict(&self, x: &Found, cx: &mut Context<Self>) -> AnyElement {
        let filter = self.p.filter.read(cx);
        let why = x.why(&net_price(filter));
        let (word, tone, says) = if x.maybe_shown { ("? Probably shows", WARN, Some("A rule above may show it, but the copy doesn't say enough to be sure")) } else if x.hidden { ("✗ Hidden", DOWN, None) } else { ("✓ Shows", UP, None) };
        let open = self.rule_open;
        let rule = x.rule.as_ref().map(|r| div().id("rule").flex().min_w_0().items_center().gap(px(4.)).px(px(6.)).py(px(2.)).border_1().border_color(LINE).rounded(px(2.)).num(XS).cursor_pointer().hover(|s| s.border_color(LINE_STRONG))
            .child(div().flex_none().text_color(FAINT).child(x.who())).child(div().min_w_0().truncate().child(r.place.clone())).child(div().flex_none().text_color(FAINT).child(if r.added { "added".into() } else { format!("l.{}", r.line) }))
            .child(icon(if open { '\u{f077}' } else { '\u{f078}' }, px(9.))).tooltip(tip(why.clone())).on_click(cx.listener(|this, _, _, cx| { this.rule_open = !this.rule_open; cx.notify() })));
        let mut all = div().flex().flex_none().flex_col().gap(px(4.)).px(px(10.)).py(px(8.)).bg(PANEL_2).border_1().border_color(LINE_STRONG).rounded(px(2.))
            .child(div().flex().items_center().gap(px(8.)).child(div().id("word").flex_none().text_size(LG).text_color(tone).child(word).when_some(says, |d, s| d.tooltip(tip(s))))
                .child(label(self.name(), &x.look, 1.15, x.hidden)).child(extras(&x.look)).child(div().flex_1()).children(rule));
        if matches!(x.source, crate::altf::Source::None | crate::altf::Source::Net) { all = all.child(div().num(XS).text_color(DIM).child(why)) }
        if let Some(r) = x.rule.as_ref().filter(|_| open) {
            all = all.child(self.conditions(r, cx));
            if !x.layers.is_empty() { all = all.child(div().num(XS).text_color(DIM).child(format!("Also styled by: {}", x.layers.join(", ")))) }
            if r.goes() { all = all.child(div().flex().child(ghost("show-rule").child(icon('\u{f35d}', XS)).child("Show this rule in the editor").on_click(cx.listener(|this, _, _, cx| this.go(cx))))) }
            if !x.also.is_empty() {
                all = all.child(div().flex().flex_wrap().items_center().gap(px(4.)).num(XS).child(div().text_color(DIM).child("Also lists this base")).children(x.also.iter().enumerate().map(|(i, a)| self.rule_chip(("also", i), a, cx))));
            }
        }
        all.into_any_element()
    }
    fn rule_chip(&self, id: impl Into<gpui::ElementId>, r: &Rule, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let to = r.clone();
        div().id(id).px(px(6.)).py(px(1.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).num(XS).cursor_pointer().hover(|s| s.border_color(ACCENT)).child(r.place.clone())
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(super::CardEvent::Open(Some((to.clone(), None))))))
    }
    /// What the rule asks, each met or not (CondList.vue).
    fn conditions(&self, r: &Rule, cx: &gpui::App) -> AnyElement {
        let (Some(f), game) = (self.facts(), self.p.filter.read(cx).game) else { return div().into_any_element() };
        let base = f.base_type.as_deref().unwrap_or_default();
        div().flex().flex_col().num(XS).line_height(relative(1.6)).text_color(DIM).children(r.conds.iter().enumerate().map(|(i, k)| {
            let met = eval(game, k, f);
            let (sign, says) = tri(met);
            div().id(("cond", i)).flex().gap(px(6.)).child(div().flex_none().w(px(10.)).text_color(match met { Some(true) => UP, Some(false) => DOWN, None => FAINT }).child(sign)).child(div().min_w_0().child(cond_words(k, base))).tooltip(tip(says))
        })).into_any_element()
    }
    /// Rules above that may catch it first, where the copy doesn't say.
    fn maybe(&self, x: &Found, cx: &mut Context<Self>) -> Option<AnyElement> {
        if x.maybe.is_empty() { return None }
        let pill = div().id("maybe").flex().items_center().gap(px(5.)).px(px(9.)).py(px(2.)).rounded_full().border_1().border_color(ca(0xe3b341, 0.55)).bg(ca(0xe3b341, 0.12)).text_color(WARN).num(XS).semibold().cursor_pointer()
            .child(icon('\u{f071}', XS)).child(x.maybe_label()).tooltip(tip(x.maybe_tip())).on_click(cx.listener(|this, _, _, cx| { this.maybe_open = !this.maybe_open; cx.notify() }));
        let rules = if self.maybe_open { x.maybe.iter().enumerate().map(|(i, m)| self.rule_chip(("maybe", i), &m.0, cx).tooltip(tip(format!("Open {}", m.0.place)))).collect() } else { vec![] };
        Some(div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).mt(px(-4.)).child(pill).children(rules).into_any_element())
    }
    /// Its base's rank in Rare weights (WeightRankStrip.vue).
    fn rank_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (row, it) = self.row.as_ref()?;
        let f = self.p.filter.read(cx);
        let (ctx, w) = (f.ctx()?, &f.cfg.presets.weights);
        let got = score_card::try_drop(&ctx, w, f.level(), it);
        let mult = w.mult;
        let ident = self.can_try();
        let sum = if ident { div().id("sum").text_color(DIM).child("not scored · identified").tooltip(tip("An identified rare isn't scored by its base: the rank sets its base for the unidentified drops")) }
            else { div().id("sum").flex().text_color(DIM).child("Score ").child(div().semibold().text_color(FG).child(points_text(got.pts))).child(format!(" · line {} → ", points_text(got.line))).child(div().semibold().text_color(FG).child(STEP_NAMES[got.step as usize])) };
        let arrow = |id: &'static str, sign: &'static str, to: Option<Wk>, words: &str, end: &str, cx: &mut Context<Self>| div().id(id).px(px(6.)).border_1().border_color(LINE).rounded(px(2.)).num(XS).text_color(GOLD).child(sign)
            .tooltip(tip(to.map_or(format!("Already at the {end}"), |k| format!("{words} to {}", k.label())))).when(to.is_none(), |d| d.opacity(0.3)).when_some(to, |d, k| d.cursor_pointer().hover(|s| s.border_color(ACCENT)).on_click(cx.listener(move |this, _, _, cx| this.set_rank(k, cx))));
        let name = row.name.to_string();
        let lanes = RANKS.iter().map(|k| {
            let (k, on) = (*k, *k == row.rank);
            lane(format!("lane-{}", k.as_str()), k.label(), None, on).tooltip(tip(if on { format!("{name} is here now") } else { format!("{name}: {} ({})", k.label(), points_text(pts(mult[k]))) })).on_click(cx.listener(move |this, _, _, cx| this.set_rank(k, cx)))
        }).collect::<Vec<_>>();
        let back = row.was.map(|k| div().flex().num(XS).text_color(FAINT).child(format!("Your rank. The filter says {}. ", k.label())).child(div().id("back").text_color(c(0xf3d48a)).cursor_pointer().child("Back to it").on_click(cx.listener(move |this, _, _, cx| this.set_rank(k, cx)))));
        Some(div().flex().flex_none().flex_col().gap(px(6.)).px(px(10.)).py(px(8.)).bg(PANEL_2).rounded(px(2.)).num(SM)
            .child(div().flex().items_center().gap(px(8.)).child(div().flex_1().semibold().text_color(ACCENT).child("Rare weights")).child(sum))
            .child(div().flex().items_center().gap(px(8.)).child(div().id("words").flex_1().num(XS).text_color(DIM).child("Base rank").tooltip(tip(format!("Lower it to care less about {name}"))))
                .child(arrow("up", "▲", rank_step(row.rank, -1), "Up", "top", cx)).child(arrow("down", "▼", rank_step(row.rank, 1), "Down", "bottom", cx)))
            .child(div().flex().flex_wrap().gap(px(4.)).children(lanes)).children(back).into_any_element())
    }
    fn look(&self, x: &Found, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.can_own(cx) { return None }
        let own = match self.own_edit(cx) { Some(Edit { what: What::Item { patch, .. }, .. }) => Some(patch.clone()), _ => None };
        let me = cx.entity().downgrade();
        let hidden = x.hidden;
        let set = on(move |to: Option<Patch>, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| match to {
            Some(p) => this.own(if hidden { Visibility::Hide } else { Visibility::Show }, p, None, cx),
            None => this.drop_own(cx),
        }); });
        let name = self.name();
        let look = LookBox { id: "altf-look".into(), text: name.clone().into(), base: x.own_look.clone(), own, after: Some(x.look.clone()), scope: format!("{name} only").into(), back_to: "its rule's look".into() };
        let remove = is_own(x).then(|| div().flex().child(ghost("remove-own").child(icon('\u{f0e2}', XS)).child("Remove my own rule for this item").on_click(cx.listener(|this, _, _, cx| this.drop_own(cx)))));
        Some(div().flex().flex_none().flex_col().gap(px(5.)).child(div().label(MD).text_color(GOLD).child("Look")).child(look_box(look, &self.p.popups, set, window, cx)).children(remove).into_any_element())
    }
    pub(super) fn rule_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(x) = self.found.clone() else { return div().into_any_element() };
        let mut all = div().flex().flex_none().flex_col().gap(px(12.)).p(px(10.)).child(self.head(&x, window, cx));
        if self.can_try() { all = all.child(self.tabs(x.hidden, cx)) }
        if self.trying() { return all.child(self.try_body(window, cx)).into_any_element() }
        let row = x.row.as_ref().filter(|_| x.priced);
        if row.is_none() { all = all.child(self.verdict(&x, cx)) }
        all = all.children(self.maybe(&x, cx));
        let live = self.focus.contains_focused(window, cx) && window.is_window_active();
        if let Some(r) = row {
            all = all.child(div().ml(px(-26.)).child(card(&self.p, r, window, cx)));
        } else if x.priced {
            all = all.child(div().num(SM).text_color(DIM).child("The Loot tab writes this rule; open it to see its items."));
        } else if x.rule.is_some() {
            all = all.child(self.key_bar(&x, live, cx));
            if !live { all = all.child(div().mt(px(-8.)).num(XS).text_color(FAINT).child("Move the mouse onto this card, then press 1-5.")) }
        }
        all = all.children(self.rank_strip(cx));
        if !self.drops.is_empty() { all = all.child(can_be_list(&self.p.filter, &self.drops, cx)) }
        if x.rule.is_some() && !x.priced { all = all.children(self.look(&x, window, cx)) }
        all.into_any_element()
    }
}
