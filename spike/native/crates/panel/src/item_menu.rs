//! An item's right-click menu, in the listings and in the list beside the
//! window: its name over a strip of buttons, and "Prices in" on a price.
use woke_ui::places::Placed as _;
use super::ninja::{coin_file, price_text};
use super::ties::{self, Undo};
use super::by_name::name_tip;
use super::item_tip::inspect::with_menu;
use gpui::{AnyElement, AnyView, App, ClipboardItem, Context, Div, Entity, MouseButton, MouseDownEvent, Pixels, Point, Rgba, SharedString, Stateful, Window, anchored, deferred, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace, ParsedItem, parser::item::ItemRarity};
use woke_net::prices::book::{Query, namespace_for_type};
use woke_net::prices::units::PriceUnit;
use woke_ui::parts::{item, on, popup};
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
    /// The same as text with its unit ("6.9 div"), which may be two numbers.
    pub says: Option<String>,
    pub check: Option<Box<ParsedItem>>,
    pub trade: String,
    pub wiki: String,
    /// Its top lines, by which Item info finds its page.
    pub plate: String,
    /// The item's own text, for Path of Building.
    pub text: Option<String>,
    /// poe.ninja's word for what it is, where the row says: Market can watch it.
    pub kind: Option<String>,
    /// Which of its versions, "" for none.
    pub variant: String,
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
            kind: kind.map(String::from), variant: String::new(), name: info.name.clone(), colour, icon: info.icon.clone(), price: None, says: None, check: None,
            plate: plate(info), trade: item_url(client, data, league, info, false, everyone), wiki: wiki_url(data.is_poe2(), &info.ref_name), text: None,
        }
    }
}

/// The top of the item's own text.
fn plate(info: &BaseType) -> String {
    let rarity = match info.namespace { Namespace::Unique => "Unique", Namespace::Gem => "Gem", Namespace::DivinationCard => "Divination Card", _ => "Normal" };
    format!("Rarity: {rarity}\n{}", info.ref_name)
}
/// The menu of an item known by its name alone, wherever the name stands. A
/// name that is a unique's and a gem's is the unique's.
pub(crate) fn named(data: &Arc<GameData>, client: &woke_net::Client, league: &str, name: &str, everyone: bool) -> Option<Entry> {
    Some(of_info(data, client, league, name, &info_of(data, name, None)?, everyone))
}
fn of_info(data: &Arc<GameData>, client: &woke_net::Client, league: &str, name: &str, info: &Arc<BaseType>, everyone: bool) -> Entry {
    let mut entry = Entry::new(data, client, league, info, everyone);
    entry.name = name.into();
    // The data has no Foulborn uniques: it would price the plain one.
    entry.check = if name.starts_with("Foulborn ") { None } else { super::by_name::made(data, info).map(Box::new) };
    entry
}

/// `kind`: poe.ninja's word for what it is, which settles a name that is two things.
fn info_of(data: &GameData, name: &str, kind: Option<&str>) -> Option<Arc<BaseType>> {
    let plain = name.strip_prefix("Foulborn ").unwrap_or(name);
    let is = kind.map(namespace_for_type);
    let mut all = [Namespace::Unique, Namespace::Gem, Namespace::DivinationCard, Namespace::Item, Namespace::CapturedBeast];
    all.sort_by_key(|ns| is != Some(ns.as_str()));
    all.into_iter().find_map(|ns| data.items_by_ref(ns, plain)?.first().cloned())
}

/// A room of the Temple of Atzoatl: the Chronicle that opens it, under the room's name.
fn room(data: &Arc<GameData>, client: &woke_net::Client, league: &str, name: &str, everyone: bool) -> Option<Entry> {
    let mut entry = named(data, client, league, super::strips::CHRONICLE, everyone)?;
    (entry.name, entry.check) = (name.into(), None);
    entry.wiki = wiki_url(data.is_poe2(), name);
    entry.plate = format!("Rarity: Normal\n{name}");
    Some(entry)
}

/// What a name in the window stands for.
#[derive(Clone)]
pub(crate) enum Named { Item(String), Room(String) }

impl super::Panel {
    /// A name in the window: its item's tooltip, and its menu on a right-click.
    pub(crate) fn names_item(&self, d: Stateful<Div>, name: impl Into<String>) -> Stateful<Div> {
        let name = name.into();
        let tip = name_tip(&self.data, name.clone());
        self.with_name_menu(d, Named::Item(name)).tooltip(with_menu(tip))
    }
    /// The menu alone, under a tooltip that is already there.
    pub(crate) fn with_name_menu(&self, d: Stateful<Div>, name: Named) -> Stateful<Div> {
        let me = self.me.clone();
        d.on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| {
            cx.stop_propagation();
            let _ = me.update(cx, |p, cx| { p.menu = None; p.open_name_menu(&name, e.position, cx) });
        })
    }
    pub(crate) fn open_name_menu(&mut self, name: &Named, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(client) = self.market.as_ref().map(|m| m.client.clone()) else { return };
        let trade = &self.preset().filters.trade;
        let (league, everyone) = (trade.league.clone(), !trade.merchant_only || trade.offline);
        let entry = match name { Named::Item(n) => named(&self.data, &client, &league, n, everyone), Named::Room(n) => room(&self.data, &client, &league, n, everyone) };
        let Some(entry) = entry else { return };
        self.retire_tip();
        if let Some(t) = ties::menu(cx) { t.menu_known(cx) }
        self.item_menu = Some(ItemMenu { at, item: Some(entry), units: false });
        cx.notify();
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
            let undo = ties()?.watch(item.kind.as_ref()?, &item.name, &item.variant, on, cx);
            Some((if on { format!("Watching {} in Market", item.name) } else { format!("Stopped watching {}", item.name) }, Some(undo)))
        }
        Act::Wiki => { match ties() { Some(t) => t.wiki(&item.plate, cx), None => woke_ui::open_link(&item.wiki, cx) } None }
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

/// The item's name over its buttons.
pub(crate) fn strip<V: MenuHost>(e: &Entry, poe2: bool, cx: &mut Context<V>) -> Div {
    let act = cx.listener(|this, act: &Act, _, cx| {
        let item = this.item_menu().take().and_then(|m| m.item);
        if let Some(item) = item { this.act(*act, item, cx) }
        cx.notify();
    });
    buttons(e, poe2, Rc::new(act), cx)
}
type Acts = Rc<dyn Fn(&Act, &mut Window, &mut App)>;
fn buttons(e: &Entry, poe2: bool, acts: Acts, cx: &App) -> Div {
    let button = |act: Act, word: &'static str, help: SharedString, sign: AnyElement, on: bool| {
        let acts = acts.clone();
        div().placed(word).flex_1().min_w(px(44.)).flex().flex_col().items_center().gap(px(3.)).py(px(8.)).rounded(px(2.)).label(MD).tooltip(tip(help))
            .child(sign).child(word)
            .map(|d| if on {
                d.cursor_pointer().hover(|s| s.bg(ACCENT_SOFT)).on_click(move |_, w, cx| acts(&act, w, cx))
            } else { d.opacity(0.4) })
    };
    let solid = |sign: char| icon(sign, px(16.)).text_color(ACCENT).into_any_element();
    let mut strip = vec![
        button(Act::Price, "Price", "Price check".into(), solid('\u{f24e}'), e.check.is_some()),
        button(Act::Trade, "Trade", "Open on the trade site".into(), solid('\u{f35d}'), true),
        button(Act::Wiki, "Wiki", "Open the wiki in the overlay".into(), solid('\u{f518}'), true),
        button(Act::Copy, "Copy", "Copy the name".into(), solid('\u{f0c5}'), true),
    ];
    if e.text.is_some() { strip.push(button(Act::Text, "Text", "Copy the item text (paste into PoB or the trade site)".into(), solid('\u{f0ea}'), true)) }
    if let Some(t) = ties::menu(cx) {
        strip.push(button(Act::Stash, "Stash", "Find in your stash".into(), solid('\u{f002}'), true));
        if let Some(keys) = t.search_keys() {
            let help = "More: where it drops, recipes, your sales";
            strip.push(button(Act::More, "More", if keys.is_empty() { help.into() } else { format!("{help} ({keys})").into() }, solid('\u{f00e}'), true));
        }
        if let Some(watched) = e.kind.as_ref().and_then(|k| t.watched(k, &e.name, &e.variant)) {
            let (word, help) = if watched { ("Unwatch", "Stop watching its price in Market") } else { ("Watch", "Watch its price in Market") };
            let star = if watched { solid('\u{f005}') } else { outline_icon('\u{f005}', px(16.)).text_color(ACCENT).into_any_element() };
            strip.push(button(Act::Watch(!watched), word, help.into(), star, true));
        }
    }
    div().flex().flex_col()
        .child(div().flex().items_center().gap(px(8.)).px(px(8.)).py(px(5.)).border_b_1().border_color(LINE)
            .child(item_picture(&e.icon, 22.)).child(div().flex_1().min_w_0().truncate().label(LG).text_color(e.colour).child(e.name.clone()))
            .children(e.price.as_ref().map(|(text, coin)| div().flex().flex_none().items_center().gap(px(3.)).num(MD).text_color(DIM).child(text.clone()).child(picture(coin_file(coin, poe2), 14.))))
            .children(e.says.as_ref().map(|t| price_text(t, 13., poe2).text_color(DIM))))
        .child(div().flex().gap(px(2.)).py(px(3.)).children(strip))
}

pub(crate) fn layer<V: MenuHost>(m: &ItemMenu, unit: PriceUnit, poe2: bool, cx: &mut Context<V>) -> AnyElement {
    let item = m.item.as_ref().map(|e| strip(e, poe2, cx));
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

/// Items by name for the tools' own windows (`woke_ui::parts::item`). One is of
/// one game's data and league: the app makes another when either changes.
pub struct Names { pub data: Arc<GameData>, pub league: String }
impl Names {
    fn entry(&self, of: &item::Named, cx: &App) -> Option<Entry> {
        let t = cx.try_global::<ties::Ties>()?;
        let market = t.market.as_ref()?;
        let (kind, variant) = (of.kind.as_deref(), of.variant.as_deref());
        let everyone = t.kit.as_ref().is_some_and(|k| !k.player().merchant_only);
        let info = info_of(&self.data, &of.name, kind)?;
        let mut e = of_info(&self.data, &market.client, &self.league, &of.name, &info, everyone);
        if let Some(k) = kind { e.kind = Some(k.into()) }
        e.variant = variant.unwrap_or_default().into();
        let ns = info.namespace.as_str();
        let book = market.prices.book();
        // A unique's price by name alone would be a guess at its roll.
        let rolls = variant.is_none() && ns == "UNIQUE" && woke_net::prices::variable::is_variable(&of.name, self.data.is_poe2());
        let row = if rolls { None } else if variant.is_some() { book.find(&Query::new(ns, &of.name, variant)).map(|f| f.row) } else { book.by_name(ns, &of.name) };
        e.says = row.map(|r| book.rates(t.kit.as_ref().map(|k| k.unit()).unwrap_or_default()).unit_price(r.chaos));
        Some(e)
    }
    /// One item: its own name in its rarity's colour, and what it is by the data.
    fn whole(&self, of: &item::Whole, cx: &App) -> Option<Entry> {
        let t = cx.try_global::<ties::Ties>()?;
        let client = &t.market.as_ref()?.client;
        let everyone = t.kit.as_ref().is_some_and(|k| !k.player().merchant_only);
        let read = woke_core::parse(&self.data, &of.text).ok();
        let (name, base) = (&*of.named.name, of.item["baseType"].as_str().or(of.item["typeLine"].as_str()).unwrap_or(""));
        // The price check may not know an old unique: then it's what its name says.
        let info = read.as_ref().map(|r| r.info.clone()).or_else(|| info_of(&self.data, name, of.named.kind.as_deref())).or_else(|| info_of(&self.data, base, None))?;
        let mut e = Entry::new(&self.data, client, &self.league, &info, everyone);
        e.colour = match read.as_ref().and_then(|r| r.rarity.as_ref()) { Some(ItemRarity::Rare) => RARE, Some(ItemRarity::Magic) => MAGIC, _ => e.colour };
        e.name = name.into();
        if let Some(k) = &of.named.kind { e.kind = Some(k.to_string()) }
        if let Some(v) = &of.named.variant { e.variant = v.to_string() }
        e.text = read.is_some().then(|| of.text.to_string());
        e.check = read.map(Box::new);
        Some(e)
    }
    fn show(&self, e: Entry, more: Vec<popup::Entry>, at: Point<Pixels>, popups: &Entity<popup::Popups>, cx: &mut App) {
        if let Some(t) = ties::menu(cx) { t.menu_known(cx) }
        let (e, poe2, inner) = (Rc::new(e), self.data.is_poe2(), popups.clone());
        popups.update(cx, |p, cx| p.show("item-menu", at, cx, move |_, cx| {
            let (of, host) = (e.clone(), inner.clone());
            let acts: Acts = Rc::new(move |act, w, cx| {
                host.update(cx, |p, cx| p.close(cx));
                match act {
                    Act::Price => if let (Some(t), Some(i)) = (ties::menu(cx), &of.check) { t.check((**i).clone(), at * w.zoom(), cx) },
                    Act::Trade => match ties::menu(cx) { Some(t) => t.trade(&of.trade, cx), None => woke_ui::open_link(&of.trade, cx) },
                    _ => if let Some((words, undo)) = copy_or_wiki(*act, &of, cx) {
                        host.update(cx, |_, cx| cx.emit(popup::Did(words.into(), undo.map(|u| on(move |(), _, cx| u(cx))))));
                    },
                }
            });
            let top = buttons(&e, poe2, acts, cx).flex_none().when(!more.is_empty(), |d| d.border_b_1().border_color(LINE));
            popup::menu_under(Some(top.into_any_element()), &inner, more.clone())
        }));
    }
}
impl item::Items for Names {
    fn is(&self, what: item::Is, name: &str) -> bool {
        let (ns, name) = match what {
            item::Is::Unique => (Namespace::Unique, name.strip_prefix("Foulborn ").unwrap_or(name)),
            item::Is::Gem => (Namespace::Gem, name),
            item::Is::Card => (Namespace::DivinationCard, name),
            item::Is::Item => (Namespace::Item, name),
        };
        self.data.items_by_ref(ns, name).is_some_and(|l| !l.is_empty())
    }
    fn bases(&self, unique: &str) -> Vec<String> {
        let all = self.data.items_by_ref(Namespace::Unique, unique.strip_prefix("Foulborn ").unwrap_or(unique)).unwrap_or_default();
        all.iter().filter_map(|i| Some(i.unique.as_ref()?.base.clone())).collect()
    }
    fn picture(&self, of: &item::Named) -> Option<String> {
        info_of(&self.data, &of.name, of.kind.as_deref()).map(|i| i.icon.clone()).filter(|i| !i.is_empty()).or_else(|| {
            // A small file, read once and only for an item the data lacks.
            let of_kind = super::files::NINJA_ART.read().filter(|_| !self.data.is_poe2())?.get(of.kind.as_deref()?)?;
            Some(format!("https://web.poecdn.com/gen/image/{}", of_kind.get(&*of.name)?))
        })
    }
    fn tip(&self, of: &item::Named, w: &mut Window, cx: &mut App) -> AnyView {
        with_menu(super::by_name::kind_tip(&self.data, &of.name, of.kind.as_deref(), of.variant.as_deref(), of.note.as_deref()))(w, cx)
    }
    fn menu(&self, of: &item::Named, more: Vec<popup::Entry>, at: Point<Pixels>, popups: &Entity<popup::Popups>, _: &mut Window, cx: &mut App) {
        let Some(e) = self.entry(of, cx) else { return popup::open_menu("item-menu", more, at, popups, cx) };
        self.show(e, more, at, popups, cx)
    }
    fn whole_tip(&self, of: &item::Whole, w: &mut Window, cx: &mut App) -> AnyView {
        if !super::item_tip::has_item_tip(&self.data, &of.item) { return self.tip(&of.named, w, cx) }
        with_menu(super::by_name::whole_tip(&self.data, &of.item, of.named.note.as_deref()))(w, cx)
    }
    fn whole_menu(&self, of: &item::Whole, more: Vec<popup::Entry>, at: Point<Pixels>, popups: &Entity<popup::Popups>, _: &mut Window, cx: &mut App) {
        match self.whole(of, cx) { Some(e) => self.show(e, more, at, popups, cx), None => popup::open_menu("item-menu", more, at, popups, cx) }
    }
    fn check(&self, text: &str, at: Point<Pixels>, w: &mut Window, cx: &mut App) -> bool {
        let (Some(t), Ok(item)) = (ties::menu(cx), woke_core::parse(&self.data, text)) else { return false };
        t.check(item, at * w.zoom(), cx);
        true
    }
}
