//! The tooltip of an item known only by its name: a rune in a list, a card's
//! reward. A unique's is the item tooltip with its mods; anything else shows
//! its name and what the data says of it. Nothing is read before the mouse asks.
use super::cards::markup;
use super::files::{CARDS, POE2_TEXTS};
use super::item_tip::item_tip;
use super::item_tip::named::{self, Shop, gem_by_name};
use super::related::{read_tips, tips_ready, unique_json};
use gpui::{AnyView, App, Context, Div, Rgba, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_core::ParsedItem;
use woke_net::related::made::{make, unique_mods, virtual_unique};
use woke_ui::theme::*;
use woke_ui::widgets::tip_frame;

/// What a check of the item reads: a unique with its mods, a base as a white
/// copy. Reads the uniques' file the first time, so off the window's thread.
pub fn made(data: &GameData, info: &Arc<BaseType>) -> Option<ParsedItem> {
    let mods = (info.namespace == Namespace::Unique).then(|| read_tips(data)).flatten().and_then(|t| unique_mods(data, t, info, None));
    make(data, info, false, mods.as_ref())
}

/// The other copy of a rolled unique checked by name: with its mods, or as it drops.
pub(crate) fn rolled(data: &GameData, info: &Arc<BaseType>, identified: bool) -> ParsedItem {
    let mods = identified.then(|| read_tips(data)).flatten().and_then(|t| unique_mods(data, t, info, None));
    virtual_unique(data, info, mods.as_ref(), identified)
}

/// For `.tooltip(name_tip(data, "Iron Rune"))`.
pub fn name_tip(data: &Arc<GameData>, name: impl Into<String>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    priced_tip(data, name, None)
}
/// The same with a gem's prices.
pub(crate) fn priced_tip(data: &Arc<GameData>, name: impl Into<String>, shop: Option<Shop>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, name) = (data.clone(), name.into());
    move |_, cx| {
        let (data, name, shop) = (data.clone(), name.clone(), shop.clone());
        cx.new(|cx| NameTip::new(data, name, shop, cx)).into()
    }
}
/// An Incursion temple's room: a Chronicle of Atzoatl with it.
pub(crate) fn room_tip(room: &str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    woke_ui::widgets::tip(format!("Chronicle of Atzoatl\nRoom: {room}"))
}

struct NameTip {
    data: Arc<GameData>,
    name: String,
    info: Option<Arc<BaseType>>,
    shop: Option<Shop>,
    /// The item tooltip, once a unique's mods or a gem's text are read.
    whole: Option<AnyView>,
}
impl NameTip {
    fn new(data: Arc<GameData>, name: String, shop: Option<Shop>, cx: &mut Context<Self>) -> NameTip {
        // poe.ninja's Foulborn uniques share their unique's data.
        let plain = name.strip_prefix("Foulborn ").unwrap_or(&name);
        let info = [Namespace::Unique, Namespace::Gem, Namespace::DivinationCard, Namespace::Item].into_iter()
            .find_map(|ns| data.items_by_ref(ns, plain).and_then(|l| l.first().cloned()));
        match info.as_ref().map(|i| i.namespace) {
            Some(Namespace::Unique) => {
                let (data, read) = (data.clone(), tips_ready(&data).is_some());
                if !read {
                    let done = cx.background_spawn(async move { read_tips(&data) });
                    cx.spawn(async move |this, cx| { done.await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
                }
            }
            // PoE 2's records leave out some gems an item grants.
            kind if kind == Some(Namespace::Gem) || data.is_poe2() => {
                let poe2 = data.is_poe2();
                if poe2 { POE2_TEXTS.want(cx, |_: &mut NameTip, _| {}) }
                if !named::is_read(poe2) {
                    let done = cx.background_spawn(async move { named::read(poe2) });
                    cx.spawn(async move |this, cx| { done.await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
                }
            }
            _ => CARDS.want(cx, |_: &mut NameTip, _| {}),
        }
        NameTip { data, name, info, shop, whole: None }
    }
    fn unique(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        let info = self.info.as_ref().filter(|i| i.namespace == Namespace::Unique)?;
        let m = unique_mods(&self.data, tips_ready(&self.data)?, info, None)?;
        let base = info.unique.as_ref().map_or("", |u| &u.base);
        Some(item_tip(self.data.clone(), Arc::new(unique_json(&self.name, base, &m)))(window, cx))
    }
    fn gem(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        if !self.data.is_poe2() { self.info.as_ref().filter(|i| i.namespace == Namespace::Gem)?; }
        gem_by_name(&self.name, self.data.is_poe2(), self.shop.as_ref(), window, cx)
    }
    /// Its lines, group by group.
    fn words(&self) -> Vec<Vec<Div>> {
        let plain = |t: &str, ink: Rgba| markup(t).into_iter().map(|l| div().max_w_full().text_color(ink).child(l.into_iter().map(|p| p.0).collect::<String>())).collect::<Vec<_>>();
        let name = self.info.as_ref().map_or(self.name.as_str(), |i| i.ref_name.as_str());
        let mut out = vec![];
        if self.data.is_poe2() {
            let Some(texts) = POE2_TEXTS.get() else { return out };
            if let Some(g) = texts.gems.get(name) {
                if !g.tags.is_empty() { out.push(plain(&g.tags.join(", "), DIM)) }
                out.extend(g.text.as_ref().map(|t| plain(t, NORMAL)));
            } else if let Some(s) = texts.stackables.get(name) {
                out.extend(s.text.as_ref().map(|t| plain(t, NORMAL)));
                out.push(s.stats.iter().flat_map(|l| plain(l, MAGIC)).collect());
                if let Some(a) = &s.augment { out.push(a.stats.iter().chain(&a.bonded).flat_map(|l| plain(l, MAGIC)).collect()) }
                out.extend(s.help.as_ref().map(|t| plain(t, DIM)));
            }
        } else if let Some(t) = CARDS.get().and_then(|c| c.get(name)) {
            if let Some(n) = t.n.filter(|n| *n > 0.) { out.push(vec![div().flex().child(div().text_color(DIM).child("Stack Size:\u{a0}")).child(n.to_string())]) }
            out.extend(t.d.as_ref().map(|d| markup(d).into_iter().map(|l| div().flex().flex_wrap().justify_center().children(l.into_iter().map(|(t, ink)| div().text_color(ink).child(t)))).collect()));
            out.extend(t.u.as_ref().map(|t| plain(t, DIM)));
        }
        out.retain(|g| !g.is_empty());
        out
    }
}
impl Render for NameTip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.whole.is_none() { self.whole = self.unique(window, cx).or_else(|| self.gem(window, cx)) }
        if let Some(view) = &self.whole { return div().child(view.clone()) }
        let ink = match self.info.as_ref().map(|i| (i.namespace, i.trade_tag.is_some())) {
            Some((Namespace::Unique, _)) => UNIQUE,
            Some((Namespace::Gem, _)) => GEM,
            Some((Namespace::DivinationCard, _)) => DIVINATION,
            Some((_, true)) => CURRENCY,
            _ => NORMAL,
        };
        let base = self.info.as_ref().and_then(|i| i.unique.as_ref()).map(|u| div().text_color(DIM).child(u.base.clone()));
        tip_frame().max_w(px(360.)).flex().flex_col().items_center().text_center()
            .child(div().label(LG).text_color(ink).child(self.name.clone())).children(base)
            .children(self.words().into_iter().map(|g| div().w_full().mt(px(5.)).pt(px(5.)).border_t_1().border_color(LINE).flex().flex_col().items_center().children(g)))
    }
}
