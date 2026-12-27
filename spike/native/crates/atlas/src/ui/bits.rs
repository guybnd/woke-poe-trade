//! Small things the window's parts and the dock's card share.
use crate::feature::{Atlas, Do, Shown};
use crate::loadout::{Thread, costs, priced, thread_art, thread_item};
use crate::model::Model;
use gpui::{AnyElement, App, Div, IntoElement, Pixels, RenderImage, SharedString, div, prelude::*, px};
use std::collections::HashMap;
use std::sync::Arc;
use woke_builds::passives::{Kind, Node};
use woke_feature::Handle;
use woke_net::prices::list::Item;
use woke_net::prices::units::Rates;
use woke_ui::parts::item::{self, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::passive::{Frame, Passive};
use woke_ui::parts::price::window_price;
use woke_ui::widgets::picture_or;

pub fn plural(n: usize, word: &str) -> String { format!("{n} {word}{}", if n == 1 { "" } else { "s" }) }
/// "3 maps · 1 fight".
pub fn counted(maps: u64, fights: u64) -> String {
    let of = |n, word| plural(n as usize, word);
    match (maps, fights) { (_, 0) => of(maps, "map"), (0, _) => of(fights, "fight"), _ => format!("{} · {}", of(maps, "map"), of(fights, "fight")) }
}
/// What one run is.
pub fn unit(maps: u64, fights: u64) -> &'static str { match (maps, fights) { (_, 0) => "map", (0, _) => "fight", _ => "run" } }
/// Without the "The" most mechanics start with.
pub fn short(mechanic: &str) -> &str { mechanic.strip_prefix("The ").unwrap_or(mechanic) }

/// As big as the words it is among.
pub fn price(chaos: f64, r: &Rates, size: Pixels) -> Div { window_price(&r.price(chaos), f32::from(size), false).num(size) }

/// A type's picture alone, or in its mechanic's colour (`edged`).
pub fn thread_picture(kind: &str, size: f32) -> AnyElement {
    let a = thread_art(kind);
    let sign = move || icon(a.sign, px(size * 0.7)).into_any_element();
    if a.item.starts_with('/') { picture_or(a.item, size, sign) } else if a.item.is_empty() { sign() } else { item::art(&Named::new(a.item), size, a.sign) }
}
pub fn edged(kind: &str, size: f32) -> Div {
    let edge = gpui::rgb(thread_art(kind).edge);
    div().flex().flex_none().items_center().justify_center().size(px(size)).rounded(px(2.)).border_1().border_color(edge).bg(PANEL_SOLID).shadow(vec![shadow(0., 0., 6., -1., edge, false)]).child(thread_picture(kind, size - 4.))
}
fn items(s: &Shown) -> &[Item] { s.prices.as_ref().map_or(&[], |p| &p.items) }
/// A row of poe.ninja as the tooltip and the menus know it.
pub fn named(i: &Item) -> Named { Named::new(i.name.to_string()).kind(Some(i.kind.to_string())).variant(Some(i.variant.to_string()).filter(|v| !v.is_empty())) }

/// What a Thread costs, for as many as it takes, and what its tooltip shows.
pub fn thread_tip(t: &Thread, s: &Shown) -> (Option<f64>, Named) {
    match thread_item(&t.kind, items(s)) {
        Some(i) => { let all = i.chaos * f64::from(t.count); (Some(all), named(i).count(f64::from(t.count)).note(format!("{} × {} = {}", t.count, s.rates.price(i.chaos), s.rates.price(all)))) }
        None => (None, Named::new(format!("{} Thread", t.kind)).note(format!("{} per map · no poe.ninja price yet", t.count))),
    }
}
/// What else a map takes: how many, its name, its price for all of them, what its tooltip shows.
pub struct Line { pub count: u32, pub name: SharedString, pub chaos: Option<f64>, pub named: Named, pub known: bool }
pub fn cost_lines(text: &str, s: &Shown) -> Vec<Line> {
    let all = costs(text);
    let found = priced(&all, items(s));
    all.iter().zip(found).map(|(c, i)| Line {
        count: c.count, name: i.map_or(c.name.clone(), |i| i.name.to_string()).into(), chaos: i.map(|i| i.chaos * f64::from(c.count)), named: i.map_or_else(|| Named::new(c.name.clone()), named).count(f64::from(c.count)), known: i.is_some(),
    }).collect()
}
pub fn map_cost(st: &crate::strategies::Strategy, s: &Shown) -> Option<f64> { crate::loadout::map_cost(&st.costs, &st.threads, items(s)) }

/// `type_`: the picked one's text, for a notable that has types.
pub fn node_tip(n: &Node, picked: Option<&str>, note: String) -> Passive {
    let frame = match n.kind { Kind::Key => Frame::Keystone, Kind::Notable => Frame::Notable, _ => Frame::Small };
    let stats = match picked { Some(p) if n.stats.is_empty() => vec![p.to_string()], Some(p) => n.stats.iter().map(|s| format!("{s}: {p}")).collect(), None => n.stats.clone() };
    Passive { name: if n.name.is_empty() { "Atlas passive".into() } else { n.name.clone().into() }, stats, frame, note }
}

/// Pictures cut from the tree's own sheets, on another thread. None: it's being made, or has none.
pub struct Cut<K> { of: Option<Arc<Model>>, made: HashMap<K, Option<Arc<RenderImage>>> }
impl<K> Default for Cut<K> { fn default() -> Self { Cut { of: None, made: HashMap::new() } } }
impl<K: Clone + Eq + std::hash::Hash + Send + 'static> Cut<K> {
    pub fn get<Q: ?Sized + Eq + std::hash::Hash>(&self, k: &Q) -> Option<Arc<RenderImage>> where K: std::borrow::Borrow<Q> { self.made.get(k).cloned().flatten() }
    /// Has those made that aren't there. `at`: where this is kept.
    pub fn ask<T: 'static>(&mut self, m: &Arc<Model>, all: impl IntoIterator<Item = K>, cx: &mut gpui::Context<T>, at: fn(&mut T) -> &mut Cut<K>, make: impl FnOnce(&Model, Vec<K>) -> Vec<(K, image::RgbaImage)> + Send + 'static) {
        if self.of.as_ref().is_none_or(|o| !Arc::ptr_eq(o, m)) { self.let_go(cx); self.of = Some(m.clone()) }
        let new: Vec<K> = all.into_iter().filter(|k| !self.made.contains_key(k)).collect();
        if new.is_empty() { return }
        self.made.extend(new.iter().map(|k| (k.clone(), None)));
        let of = m.clone();
        let made = cx.background_executor().spawn({ let m = m.clone(); async move { make(&m, new) } });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                let cut = at(this);
                if cut.of.as_ref().is_some_and(|o| Arc::ptr_eq(o, &of)) { cut.made.extend(made.into_iter().map(|(k, i)| (k, Some(shown(i))))); cx.notify() }
            });
        }).detach();
    }
    pub fn let_go(&mut self, cx: &mut App) { for i in std::mem::take(&mut self.made).into_values().flatten() { cx.drop_image(i, None) } }
}
pub fn shown(i: image::RgbaImage) -> Arc<RenderImage> { Arc::new(RenderImage::new(vec![image::Frame::new(i)])) }

/// Each search of a strategy by a name to show, one from before the library first.
pub fn searches(s: &Shown, id: i64) -> impl Iterator<Item = (SharedString, SharedString)> + '_ { s.regexes_of(id).iter().map(|r| (if r.name.is_empty() { "Regex".into() } else { r.name.clone().into() }, r.text.clone().into())) }
pub fn act(h: &Handle<Atlas>, what: Do) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static { let h = h.clone(); move |_, _, cx| { cx.stop_propagation(); h.act(what.clone()) } }
