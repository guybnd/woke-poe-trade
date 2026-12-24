//! An item's right-click menu, in the listings and in the list beside the
//! window: its name over a strip of buttons, and "Prices in" on a price.
use woke_ui::places::Placed as _;
use super::ninja::coin_file;
use super::ties::{self, Undo};
use gpui::{AnyElement, App, ClipboardItem, Context, Div, Pixels, Point, Rgba, SharedString, anchored, deferred, div, prelude::*, px};
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace, ParsedItem};
use woke_net::prices::units::PriceUnit;
use woke_net::related::{item_url, wiki_url};
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};

/// The item a menu is for.
pub(crate) struct Entry {
    pub name: String,
    pub colour: Rgba,
    pub icon: String,
    /// The number and its coin.
    pub price: Option<(String, &'static str)>,
    pub check: Option<Box<ParsedItem>>,
    pub trade: String,
    pub wiki: String,
    /// The item's own text, for Path of Building.
    pub text: Option<String>,
    /// poe.ninja's word for what it is, where the row says: Market can watch it.
    pub kind: Option<&'static str>,
}
impl Entry {
    /// By name alone: no text, no price and nothing to check yet.
    pub fn new(data: &Arc<GameData>, client: &woke_net::Client, league: &str, info: &BaseType, everyone: bool) -> Entry {
        let colour = match info.namespace {
            Namespace::Unique => UNIQUE,
            Namespace::Gem => GEM,
            Namespace::DivinationCard => DIVINATION,
            _ if info.trade_tag.as_ref().is_some_and(|t| !t.is_empty()) => CURRENCY,
            _ => NORMAL,
        };
        let kind = match info.namespace {
            Namespace::DivinationCard => Some("DivinationCard"),
            Namespace::Gem => Some("SkillGem"),
            Namespace::CapturedBeast => Some("Beast"),
            _ => None,
        };
        Entry {
            kind, name: info.name.clone(), colour, icon: info.icon.clone(), price: None, check: None,
            trade: item_url(client, data, league, info, false, everyone), wiki: wiki_url(data.is_poe2(), &info.ref_name), text: None,
        }
    }
}

pub(crate) struct ItemMenu {
    pub at: Point<Pixels>,
    pub item: Option<Entry>,
    /// Opened on a price: what prices are shown in.
    pub units: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Act { Price, Trade, Wiki, Copy, Text, Stash, More, Watch(bool) }

pub(crate) trait MenuHost: Sized + 'static {
    fn item_menu(&mut self) -> &mut Option<ItemMenu>;
    fn act(&mut self, act: Act, item: Entry, cx: &mut Context<Self>);
    fn show_in(&mut self, unit: PriceUnit, cx: &mut Context<Self>);
}

/// The clicks that need no window: what to say of it, and its way back.
pub(crate) fn copy_or_wiki(act: Act, item: &Entry, cx: &mut App) -> Option<(String, Option<Undo>)> {
    let said = |words: String| Some((words, None));
    let ties = || ties::menu(cx);
    match act {
        Act::Stash => { ties()?.stash(&item.name); None }
        Act::More => { ties()?.search(&item.name, cx); None }
        Act::Watch(on) => {
            let undo = ties()?.watch(item.kind?, &item.name, on, cx);
            Some((if on { format!("Watching {} in Market", item.name) } else { format!("Stopped watching {}", item.name) }, Some(undo)))
        }
        Act::Wiki => { cx.open_url(&item.wiki); None }
        Act::Copy => { cx.write_to_clipboard(ClipboardItem::new_string(item.name.clone())); said(format!("Copied \"{}\"", item.name)) }
        Act::Text => { cx.write_to_clipboard(ClipboardItem::new_string(item.text.clone()?)); said("Copied the item text".into()) }
        Act::Price | Act::Trade => None,
    }
}

/// "Prices in", and a button for each unit the game has.
pub(crate) fn unit_switch<V: 'static>(unit: PriceUnit, poe2: bool, pick: fn(&mut V, PriceUnit, &mut Context<V>), cx: &mut Context<V>) -> Div {
    let now = if !poe2 && unit == PriceUnit::Exalt { PriceUnit::Chaos } else { unit };
    let units = [(PriceUnit::Exalt, "Exalted", "ex"), (PriceUnit::Chaos, "Chaos", "c"), (PriceUnit::Divine, "Divines", "div")];
    let line = ca(0x6b5636, 0.8);
    let switch = div().flex().mx(px(6.)).mt(px(2.)).mb(px(6.)).border_1().border_color(line).rounded(px(2.)).overflow_hidden()
        .children(units.into_iter().filter(|u| poe2 || u.0 != PriceUnit::Exalt).enumerate().map(|(i, (unit, word, coin))| {
            div().placed(word).flex_1().flex().items_center().justify_center().gap(px(5.)).py(px(3.)).px(px(8.)).cursor_pointer().text_color(DIM)
                .when(i > 0, |d| d.border_l_1().border_color(line)).hover(|s| s.text_color(FG).bg(ACCENT_SOFT))
                .when(now == unit, |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI).shadow(vec![shadow(0., -2., 0., 0., GOLD, true)]))
                .tooltip(tip(SharedString::from(format!("Show prices in {}, in every window", word.to_lowercase()))))
                .child(picture(coin_file(coin, poe2), 14.)).child(word)
                .on_click(cx.listener(move |this, _, _, cx| pick(this, unit, cx)))
        }).collect::<Vec<_>>());
    div().flex().flex_col()
        .child(div().flex().items_center().gap(px(7.)).px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD)
            .child(icon('\u{f51e}', px(10.)).text_color(FRAME_HI)).child("Prices in"))
        .child(switch)
}

pub(crate) fn layer<V: MenuHost>(m: &ItemMenu, unit: PriceUnit, poe2: bool, cx: &mut Context<V>) -> AnyElement {
    let button = |act: Act, word: &'static str, help: SharedString, sign: AnyElement, on: bool, cx: &mut Context<V>| {
        div().placed(word).flex_1().min_w(px(44.)).flex().flex_col().items_center().gap(px(3.)).py(px(8.)).rounded(px(2.)).label(MD).tooltip(tip(help))
            .child(sign).child(word)
            .map(|d| if on {
                d.cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).on_click(cx.listener(move |this, _, _, cx| {
                    let item = this.item_menu().take().and_then(|m| m.item);
                    if let Some(item) = item { this.act(act, item, cx) }
                    cx.notify();
                }))
            } else { d.opacity(0.4) })
    };
    let item = m.item.as_ref().map(|e| {
        let solid = |sign: char| icon(sign, px(16.)).text_color(ACCENT).into_any_element();
        let mut strip = vec![
            button(Act::Price, "Price", "Price check".into(), solid('\u{f24e}'), e.check.is_some(), cx),
            button(Act::Trade, "Trade", "Open on the trade site".into(), solid('\u{f35d}'), true, cx),
            button(Act::Wiki, "Wiki", "Open the wiki in your browser".into(), solid('\u{f518}'), true, cx),
            button(Act::Copy, "Copy", "Copy the name".into(), solid('\u{f0c5}'), true, cx),
        ];
        if e.text.is_some() { strip.push(button(Act::Text, "Text", "Copy the item text (paste into PoB or the trade site)".into(), solid('\u{f0ea}'), true, cx)) }
        if let Some(t) = ties::menu(cx) {
            strip.push(button(Act::Stash, "Stash", "Find in your stash".into(), solid('\u{f002}'), true, cx));
            if let Some(keys) = t.search_keys() {
                let help = "More: where it drops, recipes, your sales";
                strip.push(button(Act::More, "More", if keys.is_empty() { help.into() } else { format!("{help} ({keys})").into() }, solid('\u{f00e}'), true, cx));
            }
            if let Some(watched) = e.kind.and_then(|k| t.watched(k, &e.name)) {
                let (word, help) = if watched { ("Unwatch", "Stop watching its price in Market") } else { ("Watch", "Watch its price in Market") };
                let star = if watched { solid('\u{f005}') } else { outline_icon('\u{f005}', px(16.)).text_color(ACCENT).into_any_element() };
                strip.push(button(Act::Watch(!watched), word, help.into(), star, true, cx));
            }
        }
        div().flex().flex_col()
            .child(div().flex().items_center().gap(px(8.)).px(px(8.)).py(px(5.)).border_b_1().border_color(LINE)
                .child(item_picture(&e.icon, 22.)).child(div().flex_1().min_w_0().truncate().label(LG).text_color(e.colour).child(e.name.clone()))
                .children(e.price.as_ref().map(|(text, coin)| div().flex().flex_none().items_center().gap(px(3.)).num(MD).text_color(DIM).child(text.clone()).child(picture(coin_file(coin, poe2), 14.)))))
            .child(div().flex().gap(px(2.)).py(px(3.)).children(strip))
    });
    let units = m.units.then(|| unit_switch::<V>(unit, poe2, |this, unit, cx| this.show_in(unit, cx), cx)
        .when(item.is_some(), |d| d.border_t_1().border_color(LINE)));
    let wide = item.is_some();
    deferred(anchored().position(m.at).snap_to_window_with_margin(px(8.)).child(
        div().placed("item-menu").occlude().min_w(px(if wide { 320. } else { 200. })).max_w(px(420.)).p(px(4.)).flex().flex_col()
            .bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .body(MD).text_color(FG)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| { *this.item_menu() = None; cx.notify() }))
            .children(item).children(units))).with_priority(10).into_any_element()
}
