//! Under a row of Map history: each death there, then the map's mods, which can be rated here.
use super::words;
use super::{PAD, SessionsWindow};
use crate::death_mods::Rated;
use crate::deaths::{Death, Match, ordinal, short_time};
use crate::feature::Do;
use gpui::{AnyElement, App, Context, Div, IntoElement, MouseButton, MouseDownEvent, Rgba, SharedString, Window, div, prelude::*, px, relative};
use woke_panel::{mod_tip, rating_box};
use woke_price::maps::settings::Rating;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{item, open_menu};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{bits, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

impl SessionsWindow {
    /// `map`: the instance whose mods are wanted; none where there are none to show.
    /// `char`: whose row it is, so that only another one's death is named.
    pub(super) fn fate(&self, deaths: &[Death], map: Option<&str>, char: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        div().placed("fate").flex().flex_none().flex_col().pt(px(4.)).pb(px(8.)).bg(PANEL_2)
            .children(deaths.iter().enumerate().map(|(i, d)| div().flex().flex_wrap().items_center().gap_x(px(10.)).gap_y(px(2.)).px(PAD).py(px(3.)).num(MD)
                .child(icon('\u{f54c}', px(10.)).text_color(DOWN)).child(div().semibold().children(word(|| format!("{} death", ordinal(d.nth)))).child(format!("{} death", ordinal(d.nth))))
                .child(div().text_color(DIM).child(words::time(d.at))).child(words::since_entering(d))
                .children(d.voice.as_ref().map(|v| div().placed(("voice", i)).child(format!("{}, {} before", v.name, short_time(v.ms_before))).tooltip(tip("The last one to speak before you died"))))
                .when(Some(d.character.as_str()) != char, |x| x.child(div().text_color(DIM).child(d.character.clone())))))
            .children(map.map(|m| self.mods(m, cx))).into_any_element()
    }
    fn mods(&self, map: &str, cx: &mut Context<Self>) -> Div {
        let s = &self.now;
        // Those of the one before, until this one's are worked out.
        let Some(mods) = s.desk.mods.as_ref().filter(|m| m.run.as_ref().is_none_or(|r| r.key == map)) else { return div() };
        let run = mods.run.as_ref();
        let (word, says) = words::sure(run);
        let by_tier = run.is_some_and(|r| r.by_tier);
        let ink = match run.map(|r| (r.matched, r.by_tier)) { Some((Some(Match::Screen | Match::Exact), _)) => Some(UP), Some((Some(Match::Likely), false)) => Some(WARN), _ => None };
        let tag = div().placed("sure").flex_none().body(XS).when(!by_tier, |d| d.px(px(6.)).rounded(px(2.)).semibold()).text_color(ink.unwrap_or(DIM)).when_some(ink, |d, ink| d.bg(Rgba { a: 0.14, ..ink })).when(run.is_none(), |d| d.bg(PANEL_3))
            .child(word).when(!says.is_empty(), |d| d.tooltip(tip(says)));
        let head = div().flex().items_center().gap(px(8.)).px(PAD).pt(px(8.)).pb(px(3.)).child(div().flex_1().label(MD).text_color(ACCENT).child("Mods")).child(tag);
        let note = |d: Div| d.px(PAD).py(px(4.)).body(SM).line_height(relative(1.45)).text_color(DIM);
        let Some(run) = run else { return div().child(head).child(note(div()).child(self.cues())) };
        div().flex().flex_col().child(head).children(mods.rated.iter().enumerate().map(|(i, r)| self.rated(i, r, mods.can_rate, mods.profile.as_deref(), cx)))
            .children(words::likely(run, s.poe2).map(|t| note(div()).child(t)))
    }
    fn rated(&self, i: usize, r: &Rated, can: bool, profile: Option<&str>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let known = r.key.is_some();
        let chip = r.key.as_ref().map(|(key, _)| {
            let (now, next, menu) = (r.rating, key.clone(), key.clone());
            let chip = rating_box(div().placed(("rate", i)), now).w(px(37.4)).flex().justify_center().child(now.word());
            if !can { return chip }
            chip.cursor_pointer().reach().when(now == Rating::Ok, |d| d.hover(|s| s.border_color(LINE_STRONG).text_color(FG)))
                .tooltip(tip(format!("{}. Click for the next: Bad, Care, Want, none; right-click to pick{}.", now.title(), profile.map_or(String::new(), |p| format!(". Saved to {p}")))))
                .on_click(cx.listener(move |this, _, _, _| this.of.act(Do::Rate { key: next.clone(), rating: now.next() })))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let all = Rating::ALL.into_iter().map(|to| {
                        let (of, key) = (this.of.clone(), menu.clone());
                        item(if to == Rating::Ok { "Not rated" } else { to.word() }, on(move |(), _: &mut Window, _: &mut App| of.act(Do::Rate { key: key.clone(), rating: to }))).checked(to == now).into()
                    }).collect();
                    open_menu("rate-menu", all, e.position, &this.at.popups, cx);
                }))
        });
        let says = if known { r.rating.title() } else { "Not a mod this list knows, so it has no rating" };
        let words: SharedString = r.text.clone().into();
        div().flex().items_start().gap(px(8.)).px(PAD).py(px(3.)).body(MD).when(r.rating == Rating::Ok, |d| d.text_color(DIM))
            .child(chip.map_or_else(|| div().flex_none().w(px(37.4)).into_any_element(), |c| c.into_any_element()))
            .child(div().placed(("mod", i)).flex_1().min_w_0().tooltip(mod_tip(if self.now.poe2 { "Waystone mod" } else { "Map mod" }, &r.text, vec![says])).child(words).when(!known, |d| d.child(div().text_color(FAINT).body(XS).child("(not recognised)"))))
    }
    /// How to have them next time, with the player's own key.
    fn cues(&self) -> Div {
        let key = self.now.desk.mods_key.as_deref();
        let cue = |id: &'static str, says: &'static str| div().placed(id).flex().items_center().gap(px(5.)).whitespace_nowrap().text_color(FG).tooltip(tip(says));
        let row = div().flex().flex_wrap().items_center().gap(px(8.));
        let press = |sign: char| key.map_or_else(|| icon(sign, XS), bits::keys);
        if self.now.poe2 { return row.child(cue("cue-key", "The game doesn't log a waystone's mods. Price check a waystone before opening it to have them kept.").child(press('\u{f02b}')).child("on the waystone")) }
        row.child(cue("cue-list", "The game doesn't log a map's mods. Keep its mod list open at the top right to have them read off the screen.").child(icon('\u{f03a}', XS)).child("Mod list open"))
            .child(div().text_color(FAINT).child("or")).child(cue("cue-key", "Press it on a map before opening it to have its mods kept.").child(press('\u{f279}')).child("on the map"))
    }
}
