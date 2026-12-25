//! What stands in a search's row: its picture, its name, when and how often it was opened.
use super::SearchesWindow;
use crate::art;
use crate::feature::{Do, Shown, Where};
use crate::saved::Search;
use gpui::{ClickEvent, Context, SharedString, div, prelude::*, px};
use woke_base::time::now_ms;
use woke_tree::{At, Change, Kind};
use woke_ui::parts::bits::{bare_icon, icon_button, keys};
use woke_ui::parts::item::{Named, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::saved_tree::{self, Host as _, Line};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{item_picture, tip, tip_acts};

/// The width of "Opened" and of "Times".
pub const COLUMN: f32 = 48.;

/// Its link, folder, tags and notes, and the league when it opens in another than it was saved in.
fn title(s: &Shown, x: &Search) -> String {
    let league = s.other_league(x).map(|l| format!("Saved in {l}. Opens in {}.", s.league));
    [Some(x.url.clone()), (!x.folder.is_empty()).then(|| format!("Folder: {}", x.folder)), x.tags(), Some(x.notes().to_string()), league].into_iter().flatten().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
}

pub fn line(this: &mut SearchesWindow, id: i64, cx: &mut Context<SearchesWindow>) -> Line {
    let Some(s) = this.state() else { return Line::default() };
    let Some(x) = s.saved.get(id) else { return Line::default() };
    const SIDE: f32 = 18.;
    let picture = match this.picture(id) { Some(p) => div().flex_none().size(px(SIDE)).when(p.faint, |d| d.opacity(0.45)).child(item_picture(&p.src, SIDE)), None => div().flex_none().size(px(SIDE)) };
    let mut inside = vec![picture.into_any_element()];
    let sign = |id: &'static str, c: char, says: &'static str| div().id(id).flex_none().text_color(ACCENT).child(icon(c, XS)).tooltip(tip(says)).into_any_element();
    if x.pinned { inside.push(sign("pinned", '\u{f08d}', "Pinned")) }
    if x.is_live() { inside.push(sign("is-live", '\u{f0e7}', "Live search")) }
    let title: SharedString = title(&s, x).into();
    let name: SharedString = x.shown().to_string().into();
    let named = div().placed("name").relative().flex_1().min_w_0().truncate().children(word(|| name.clone())).child(name);
    // A unique's own tooltip; what the link is says the rest of the row.
    inside.push(match art::item(&x.url) { Some(unique) => tipped(named, Named::new(unique)), None => named.tooltip(tip(title.clone())) }.into_any_element());
    if s.keys && let Some(k) = &x.hotkey { inside.push(keys(k).into_any_element()) }
    let opened = x.opened.map_or("–".into(), |t| woke_net::prices::units::ago(Some(t as f64), now_ms() as f64));
    let column = |text: String| div().flex_none().w(woke_ui::look::wide(COLUMN)).text_right().child(text);
    inside.push(div().id("when").flex().flex_none().gap(px(8.)).num(XS).text_color(FAINT).whitespace_nowrap().child(column(opened)).child(column(if x.times > 0 { x.times.to_string() } else { String::new() })).tooltip(tip(title)).into_any_element());

    let small = |id: &'static str, c: char, says: &'static str, key: &'static str, lit: bool| bare_icon(id, c).tooltip(tip_acts(says, vec![], Some(key.into()))).when(lit, |d| d.text_color(ACCENT));
    Line {
        inside,
        on_hover: vec![
            small("pin", '\u{f08d}', if x.pinned { "Unpin" } else { "Pin to the top" }, "P", x.pinned).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.feature.act(Do::Pin(id)) })).into_any_element(),
            small("rename", '\u{f304}', "Rename", "F2", false).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| { cx.stop_propagation(); saved_tree::act(this, w, cx, |t, l| t.edit(l, At::Item(id), Kind::Rename)) })).into_any_element(),
            small("remove", '\u{f1f8}', "Remove", "Del", false).on_click(cx.listener(move |this, _: &ClickEvent, w, cx| { cx.stop_propagation(); this.done(vec![Change::Remove(vec![id])], w, cx) })).into_any_element(),
        ],
        always: vec![icon_button("open-outside", '\u{f35d}', "Open in your browser").on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.feature.act(Do::Open(id, Where::Browser)) })).into_any_element()],
        active: s.site.as_ref().is_some_and(|o| o.id == id),
        ..Line::default()
    }
}
