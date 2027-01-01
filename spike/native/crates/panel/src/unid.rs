//! An unidentified unique: the pick between the uniques on its base, and the
//! line that says which one is priced.
use woke_ui::places::Placed as _;
use super::by_name::rolled;
use super::item_tip::inspect::with_menu;
use super::unid_art::{self, ArtLook, Guess};
use super::{Kit, Panel};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px, relative};
use std::sync::Arc;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory::*;
use woke_core::{BaseType, Namespace, ParsedItem, make_identified_unique};
use woke_net::prices::units::{Rates, format_amount};
use woke_net::prices::variable::is_variable;
use woke_net::related::made::virtual_unique;
use woke_price::unid::{RuledOut, Unid, resolve};
use woke_price::{Check, create_presets};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

struct Row { base: Arc<BaseType>, price: Option<SharedString> }
pub(crate) struct Picker {
    of: Unid,
    /// One was taken: by the player, or as the only one it can be.
    made: Option<bool>,
    open: bool,
    rows: Vec<Row>,
    /// Set once, so no tile moves under the mouse; none while the prices are on their way.
    order: Option<Vec<String>>,
    late: bool,
    guess: Guess,
    /// What can't drop is still being read, as right after the app starts.
    unread: bool,
    /// What was asked for meanwhile, done once the only one it can be is known.
    asked: Option<Asked>,
}
#[derive(Clone, Copy)]
pub(crate) enum Asked { Begin(/** wanted */ bool), Search }
/// How long the tiles wait for the art and the prices. An answer after that marks its tile where it is.
const HOLD: std::time::Duration = std::time::Duration::from_millis(1500);

/// How high a tile's name and the line under it stand.
const TILE_WORDS: f32 = 32.;

impl Kit {
    /// Off the drawing thread, after the first check can open. Without it nothing is ruled out.
    pub fn read_unid_rules(&self) {
        if !self.data.is_poe2() || self.ruled_out.get().is_some() { return }
        let read = std::fs::read_to_string(self.files().join("poe2/uniques.json")).ok().and_then(|t| RuledOut::read(&t));
        if let Some(r) = read { let _ = self.ruled_out.set(r); }
    }
}

fn price_text(rates: &Rates, chaos: f64) -> String {
    let p = rates.auto_currency(&[chaos]);
    format!("{}{}", format_amount(p.min), match p.currency { "div" => " div", "ex" => " ex", _ => "c" })
}

impl Panel {
    /// How to ask which unique the item's picture shows. Before `with_unid`.
    pub fn with_art(mut self, look: ArtLook) -> Panel {
        self.art = Some(look);
        self
    }
    /// Finds what an unidentified unique can be. The only one it can be is taken right away.
    pub fn with_unid(mut self, cx: &mut Context<Self>) -> Panel {
        // Once for both: the app reads it at the same time.
        let out = self.kit.ruled_out.get();
        let Some(of) = resolve(&self.data, &self.item, out) else { return self };
        let only = if of.fits.len() == 1 { Some(of.fits[0].clone()) } else { None };
        let unread = only.is_none() && self.data.is_poe2() && out.is_none();
        self.unid = Some(Picker { of, made: None, open: false, rows: vec![], order: None, late: false, guess: Guess::None, unread, asked: None });
        if unread { self.await_rules(cx) } else if only.is_none() { self.ask_art(cx) }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = this.update(cx, |this, cx| { this.unid_late(); cx.notify() });
        }).detach();
        if let Some(one) = only { self.take_unique(one, false, cx); }
        self
    }
    /// The first check can open before what can't drop is read.
    fn await_rules(&mut self, cx: &mut Context<Self>) {
        let kit = self.kit.clone();
        let read = cx.background_spawn(async move { kit.read_unid_rules() });
        cx.spawn(async move |this, cx| {
            read.await;
            let _ = this.update(cx, |this, cx| this.rules_read(cx));
        }).detach();
    }
    fn rules_read(&mut self, cx: &mut Context<Self>) {
        // Picked by the player meanwhile.
        let Some(u) = self.unid.as_mut().filter(|u| u.made.is_none()) else { return };
        u.unread = false;
        let asked = u.asked.take();
        if let Some(of) = resolve(&self.data, &u.of.item, self.kit.ruled_out.get()) { u.of = of }
        if let [one] = &u.of.fits[..] {
            let one = one.clone();
            if self.take_unique(one, false, cx) {
                match asked { Some(Asked::Begin(wanted)) => self.begin_for(wanted, cx), Some(Asked::Search) => self.search(false, false, cx), None => {} }
            }
            return;
        }
        self.ask_art(cx);
        self.unid_rows();
        cx.notify();
    }
    /// Kept while it isn't known yet whether there is anything to pick. The first one says how the check was opened.
    pub(crate) fn asked_early(&mut self, what: Asked) {
        if let Some(u) = self.unid.as_mut().filter(|u| u.unread && u.made.is_none()) { u.asked.get_or_insert(what); }
    }
    /// Asks what the picture shows, on a thread of its own: it can take a download.
    fn ask_art(&mut self, cx: &mut Context<Self>) {
        let (Some(look), Some(u)) = (self.art.clone(), self.unid.as_mut()) else { return };
        let Some(question) = unid_art::question(&u.of.item.raw_text, &u.of.fits, self.data.is_poe2()) else { return };
        u.guess = Guess::Reading;
        let (tell, heard) = futures::channel::oneshot::channel();
        let _ = std::thread::Builder::new().name("woke-art".into()).spawn(move || { let _ = tell.send(look(question)); });
        cx.spawn(async move |this, cx| {
            let gone = cx.background_executor().timer(unid_art::GIVE_UP);
            // A look that failed drops its end, which says nothing either.
            let said = match futures::future::select(heard, gone).await { futures::future::Either::Left((said, _)) => said.ok(), _ => None };
            let _ = this.update(cx, |this, cx| {
                let Some(u) = &mut this.unid else { return };
                u.guess = said.map_or(Guess::None, |said| unid_art::answer(&said, &u.of.fits));
                this.unid_rows();
                cx.notify();
            });
        }).detach();
    }
    /// The art or the prices took too long: the tiles show in the order known now.
    fn unid_late(&mut self) {
        let Some(u) = self.unid.as_mut().filter(|u| u.order.is_none()) else { return };
        u.late = true;
        self.unid_rows();
    }
    /// The check starts over as this unique.
    fn take_unique(&mut self, unique: Arc<BaseType>, by_you: bool, cx: &mut Context<Self>) -> bool {
        let Some(from) = self.unid.as_ref().map(|u| u.of.item.clone()) else { return false };
        let item = make_identified_unique(&self.data, unique, &from);
        let picker = self.unid.take().map(|u| Picker { made: Some(by_you), open: false, ..u });
        let reprice = self.listed.reprice.clone();
        if self.start_over(item, cx) { self.unid = picker; self.set_reprice(reprice); self.unid_rows(); return true }
        self.unid = picker.map(|u| Picker { made: None, ..u });
        false
    }
    /// The open window, on another item: nothing the app gave it is lost, and nothing is searched.
    fn start_over(&mut self, item: ParsedItem, cx: &mut Context<Self>) -> bool {
        // Another copy of the same unique keeps the currency picked.
        let kept = (item.info.namespace == self.item.info.namespace && item.info.ref_name == self.item.info.ref_name).then(|| self.currency());
        let mut presets = match create_presets(&self.data, &self.kit.tables, &item, &self.kit.choices.count_in(self.kit.player().options(&self.title, kept))) {
            Ok(p) => p,
            Err(e) => { self.say(e.to_string(), cx); return false }
        };
        for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
        let mut next = Panel::new(self.kit.clone(), Check { item: Arc::new(item), presets }, self.title.clone(), cx);
        std::mem::swap(&mut next.frame, &mut self.frame);
        std::mem::swap(&mut next.tour, &mut self.tour);
        (next.pinned, next.stays) = (self.pinned, self.stays);
        (next.web, next.signed_in_anyway) = (self.web.clone(), self.signed_in_anyway);
        (next.art, next.saved, next.keep_magic) = (self.art.take(), self.saved.clone(), self.keep_magic.clone());
        next.filter_chip = self.filter_chip.take();
        (next.shelf, next.lists, next.past.open) = (self.shelf.clone(), self.lists, self.past.open);
        if let Some(s) = self.saving.as_ref().map(|s| s.read(cx).searches()) { next = next.with_searches(s, cx) }
        if let Some(m) = self.market.clone() { next = next.with_market(m) }
        if let Some(s) = self.sources().cloned() { next = next.with_prices(s, cx) }
        *self = next;
        self.width_changed(cx);
        cx.notify();
        true
    }
    /// The Unidentified chip was clicked. On a rolled unique checked by name it
    /// swaps in the copy with its mods and pickers, and back. As rolled-unique-swap.ts.
    pub(crate) fn unid_clicked(&mut self, cx: &mut Context<Self>) {
        let it = self.item.clone();
        // The copy that was set aside, as it was ticked.
        if let Some(own) = self.identified.take() {
            if self.start_over((*own.0).clone(), cx) { (self.presets, self.swapped) = (own.1, own.2); self.changed(cx) }
            return;
        }
        let Some(off) = self.preset().filters.unidentified.map(|u| u.disabled) else { return };
        // Only a copy made from the data: a real one keeps its own lines.
        let swaps = if off { it.is_unidentified && it.raw_text == "VIRTUAL_ITEM" } else { it.unid_unticked };
        if it.rarity != Some(ItemRarity::Unique) || !is_variable(&it.info.ref_name, self.data.is_poe2()) || !swaps { return }
        let (data, info) = (self.data.clone(), it.info.clone());
        let made = cx.background_spawn(async move { rolled(&data, &info, off) });
        cx.spawn(async move |this, cx| {
            let other = made.await;
            let _ = this.update(cx, |this, cx| {
                // Moved on, or clicked back before the mods were read.
                if Arc::ptr_eq(&this.item, &it) && this.preset().filters.unidentified.is_some_and(|u| u.disabled == off) { this.start_over(other, cx); }
            });
        }).detach();
    }
    /// An identified unique can be searched as it drops too.
    pub(crate) fn can_be_unidentified(&self) -> bool {
        let it = &self.item;
        it.rarity == Some(ItemRarity::Unique) && it.info.namespace == Namespace::Unique && !it.is_unidentified && self.preset().filters.unidentified.is_none()
            && it.category.as_ref().is_some_and(|c| c.is_weapon() || c.is_armour() || c.is_jewellery() || matches!(c, Quiver | Jewel | AbyssJewel | ClusterJewel | Flask | Tincture | Charm | SanctumRelic))
    }
    /// The same unique unidentified: its rolls say nothing there, so none is asked for.
    pub(crate) fn as_it_drops(&mut self, cx: &mut Context<Self>) {
        self.put_runes(&Default::default());
        let own = Box::new((self.item.clone(), self.presets.clone(), self.swapped.clone()));
        let made = ParsedItem { is_unidentified: true, unid_unticked: false, ..virtual_unique(&self.data, &self.item.info, None, false) };
        if self.start_over(made, cx) { self.identified = Some(own) }
    }
    pub(crate) fn pick_unique(&mut self, unique: Arc<BaseType>, cx: &mut Context<Self>) {
        if self.take_unique(unique, true, cx) { self.begin(cx) }
    }

    /// The uniques with what each costs, worked out when the prices or the unit change.
    pub(crate) fn unid_rows(&mut self) {
        let Some(u) = &self.unid else { return };
        let poe2 = self.data.is_poe2();
        let book = self.market.as_ref().map(|m| m.prices.book());
        let rates = book.as_ref().map(|b| b.rates(self.kit.unit()));
        let mut rows: Vec<(Arc<BaseType>, f64)> = vec![];
        let mut words = std::collections::HashMap::new();
        for b in &u.of.on_base {
            let item = make_identified_unique(&self.data, b.clone(), &u.of.item);
            let ninja = book.as_ref().and_then(|k| k.for_exact_item(&item)).map(|f| f.row.chaos).filter(|c| *c > 0.);
            let quote = self.sources().and_then(|s| s.unid.get(&self.title, s.league_start, &b.ref_name)).and_then(|q| q.chaos);
            // One whose hidden roll sets its price: poe.ninja's one price for it misleads.
            let variable = is_variable(&b.ref_name, poe2);
            let (chaos, said) = if variable { (quote.or(ninja), quote) } else { (ninja, ninja) };
            if let (Some(c), Some(r)) = (said, &rates) {
                words.insert(b.ref_name.clone(), SharedString::from(format!("{}{}", price_text(r, c), if variable { " unid" } else { "" })));
            }
            rows.push((b.clone(), chaos.unwrap_or(0.)));
        }
        let order = match &u.order {
            Some(o) => o.clone(),
            None if !u.unread && (u.late || (book.is_some() && u.guess != Guess::Reading)) => { u.of.sort(&mut rows, |b| u.guess.is_best(&b.ref_name)); rows.iter().map(|r| r.0.ref_name.clone()).collect() }
            None => return,
        };
        rows.sort_by_key(|r| order.iter().position(|n| *n == r.0.ref_name));
        let rows = rows.into_iter().map(|(base, _)| {
            Row { price: words.remove(&base.ref_name), base }
        }).collect();
        if let Some(u) = &mut self.unid { (u.rows, u.order) = (rows, Some(order)) }
    }
    pub(crate) fn unid_step(&mut self, step: &str, cx: &mut Context<Self>) {
        self.unid_late();
        match step {
            "list" => if let Some(u) = &mut self.unid { u.open = true },
            _ => if let Some(b) = self.unid.as_ref().and_then(|u| u.rows.first()).map(|r| r.base.clone()) { self.pick_unique(b, cx) },
        }
    }

    fn unique_name(&self, id: (&'static str, usize), r: &Row) -> AnyElement {
        let name = self.with_name_menu(div().placed(id), super::item_menu::Named::Item(r.base.ref_name.clone())).child(r.base.name.clone());
        name.tooltip(with_menu(super::by_name::in_check::unique_tip(&self.data, &r.base))).into_any_element()
    }
    /// Over the check: the pick, or the one that was taken with a way to change it.
    pub(crate) fn unid_part(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let u = self.unid.as_ref()?;
        match u.made {
            None => (u.of.fits.len() > 1).then(|| self.unid_picker(u, cx).into_any_element()),
            Some(by_you) => (u.of.on_base.len() > 1).then(|| self.unid_strip(u, by_you, cx).into_any_element()),
        }
    }
    /// Several uniques share the base and none was picked: nothing else of the check stands yet,
    /// and nothing is searched, as the bare base's listings say nothing about any of them.
    pub(crate) fn asks_which(&self) -> bool { self.unid.as_ref().is_some_and(|u| u.made.is_none() && u.of.fits.len() > 1) }
    fn unid_picker(&self, u: &Picker, cx: &mut Context<Self>) -> Div {
        // Empty tiles while the art is read and the prices are on their way: nothing to click until the order is final.
        let waiting = if u.order.is_none() { u.of.on_base.len() } else { 0 };
        // As high as the item's own shape: a belt's is half of its width.
        let high = 48. * unid_art::tallness(&u.of.on_base);
        let tiles: Vec<_> = (0..waiting).map(|_| div().flex_1().min_w_0().p(px(8.)).h(px(high.max(TILE_WORDS) + 18.)).bg(CHIP_ON).border_1().border_color(ca(0, 0.)).rounded(px(4.)).into_any_element()).chain(u.rows.iter().enumerate().map(|(i, r)| {
            let (pick, best) = (r.base.clone(), u.guess.is_best(&r.base.ref_name));
            let words = woke_ui::places::word(|| format!("unid {i}: {}{}, {}", r.base.name, if best { ", best match" } else { "" }, r.price.as_deref().unwrap_or("no price")));
            div().children(words).placed(("unid", i)).flex_1().min_w_0().flex().items_center().gap(px(12.)).p(px(8.)).bg(CHIP_ON).border_1().border_color(if best { ACCENT } else { ca(0, 0.) }).rounded(px(4.)).cursor_pointer().hover(|s| s.border_color(if best { ACCENT } else { CHIP_LINE }))
                .min_h(px(high.max(TILE_WORDS) + 18.)).child(div().flex_none().w(px(48.)).h(px(high)).flex().items_center().justify_center().child(item_picture(&r.base.icon, high.max(48.))))
                .child(div().flex_1().min_w_0().flex().flex_col().line_height(relative(1.25)).child(self.unique_name(("unid-name", i), r))
                    // Its line is kept, so a late price moves nothing.
                    .child(div().label(SM).text_color(DIM).min_h(px(14.)).flex().gap(px(6.)).when(best, |d| d.child("best match")).child(div().flex_1()).children(r.price.clone().map(|p| div().num(SM).child(p)))))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_unique(pick.clone(), cx))).into_any_element()
        })).collect();
        let mut tiles = tiles.into_iter();
        let mut rows = vec![];
        while let Some(a) = tiles.next() {
            let b = tiles.next();
            rows.push(div().flex().gap(px(8.)).child(a).map(|d| match b { Some(b) => d.child(b), None => d.child(div().flex_1().min_w_0().p(px(8.)).border_1().border_color(ca(0, 0.))) }));
        }
        div().flex().flex_col().label(MD)
            .child(div().mx(px(16.)).mt(px(16.)).mb(px(8.)).px(px(8.)).py(px(4.)).bg(WELL).rounded(px(4.)).child(u.of.question()))
            // Always one line, empty when there's nothing to say, so the tiles never move under the mouse.
            .child(div().h(look::tall(20.)).mx(px(16.)).mb(px(8.)).line_height(px(20.)).truncate().text_size(SM).text_color(DIM).children(u.guess.note(u.rows.iter().map(|r| &*r.base))))
            .child(div().px(px(16.)).pb(px(16.)).flex().flex_col().gap(px(8.)).children(rows))
    }
    fn unid_strip(&self, u: &Picker, by_you: bool, cx: &mut Context<Self>) -> Div {
        let now = &self.item.info;
        let row = u.rows.iter().find(|r| r.base.ref_name == now.ref_name);
        let why = u.of.why(by_you, self.data.is_poe2());
        let head = div().flex().items_center().gap(px(8.)).px(px(16.)).py(px(3.)).bg(WELL).border_b_1().border_color(LINE).body(MD)
            .child(item_picture(&now.icon, 22.))
            .child(div().min_w_0().truncate().text_color(UNIQUE).map(|d| match row { Some(r) => d.child(self.unique_name(("unid-now", 0), r)), None => d.child(now.name.clone()) }))
            .child(div().placed("unid-why").flex_none().ml(px(-4.)).text_color(DIM).tooltip(tip(why)).child(icon('\u{f00c}', px(10.))))
            .child(div().flex_1())
            .child(div().placed("unid-change").flex_none().text_size(SM).text_color(DIM).underline().cursor_pointer().hover(|s| s.text_color(ACCENT)).child(if u.open { "Close" } else { "Change" })
                .on_click(cx.listener(|this, _, _, cx| { if let Some(u) = &mut this.unid { u.open = !u.open } cx.notify() })));
        let list = u.open.then(|| div().placed("unid-list").max_h(px(256.)).overflow_y_scroll().border_b_1().border_color(LINE).flex().flex_col().num(MD).font_weight(FontWeight::NORMAL)
            .children(u.rows.iter().enumerate().map(|(i, r)| {
                let (pick, on) = (r.base.clone(), r.base.ref_name == now.ref_name);
                div().placed(("unid-row", i)).flex_none().flex().items_center().gap(px(8.)).px(px(16.)).py(px(3.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
                    .when(on, |d| d.shadow(vec![shadow(3., 0., 0., 0., ACCENT, true)]))
                    .child(item_picture(&r.base.icon, 24.)).child(div().flex_1().min_w_0().truncate().child(self.unique_name(("unid-row-name", i), r))).children(r.price.clone())
                    .child(div().w(px(48.)).flex_none().flex().justify_end().text_size(SM).text_color(DIM).when(u.guess.is_best(&r.base.ref_name), |d| d.child("match")))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_unique(pick.clone(), cx)))
            }).collect::<Vec<_>>()));
        div().flex().flex_col().child(head).children(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{game_data, public};
    use gpui::{Entity, TestAppContext, VisualTestContext};
    use serde_json::{Value, json};
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};
    use woke_core::{Game, parse};
    use woke_price::tables::Tables;

    const RING: &str = "Item Class: Rings\r\nRarity: Unique\r\nTwo-Stone Ring\r\n--------\r\nItem Level: 85\r\n--------\r\nUnidentified\r\n";
    fn text(game: Game) -> String {
        if game == Game::Poe1 { return RING.into() }
        std::fs::read_to_string(public().join("../../testing/fixtures/poe2/UnidentifiedUnique.txt")).unwrap()
    }
    struct Open<'a> { panel: Entity<Panel>, cx: &'a mut VisualTestContext, names: Vec<String> }
    fn open<'a>(game: Game, look: Option<ArtLook>, cx: &'a mut TestAppContext) -> Open<'a> {
        cx.executor().allow_parking();
        let data = game_data(game);
        let folder = public().join("data");
        let kept = std::env::temp_dir().join(format!("woke-unid-{}", std::process::id()));
        let kit = Arc::new(Kit::new(data.clone(), Tables::load(&folder, game).unwrap(), &folder, &kept));
        kit.read_unid_rules();
        let item = Arc::new(parse(&data, &text(game)).unwrap());
        let presets = create_presets(&data, &kit.tables, &item, &woke_price::Options::new("Standard")).unwrap();
        let (panel, cx) = cx.add_window_view(|_, cx| {
            let p = Panel::new(kit, Check { item, presets }, "Standard".into(), cx);
            match look { Some(l) => p.with_art(l), None => p }.with_unid(cx)
        });
        let names = panel.read_with(cx, |p, _| p.unid.as_ref().unwrap().of.on_base.iter().map(|b| b.ref_name.clone()).collect());
        Open { panel, cx, names }
    }
    impl Open<'_> {
        fn guess(&self) -> Guess { self.panel.read_with(self.cx, |p, _| p.unid.as_ref().unwrap().guess.clone()) }
        fn rows(&self) -> Vec<String> { self.panel.read_with(self.cx, |p, _| p.unid.as_ref().unwrap().rows.iter().map(|r| r.base.ref_name.clone()).collect()) }
        fn note(&self) -> Option<String> { self.panel.read_with(self.cx, |p, _| { let u = p.unid.as_ref().unwrap(); u.guess.note(u.rows.iter().map(|r| &*r.base)) }) }
        fn fits(&self) -> Vec<Arc<BaseType>> { self.panel.read_with(self.cx, |p, _| p.unid.as_ref().unwrap().of.fits.clone()) }
        /// The answer comes from another thread.
        fn heard(&mut self) {
            let end = Instant::now() + Duration::from_secs(60);
            while self.guess() == Guess::Reading {
                assert!(Instant::now() < end, "no answer");
                std::thread::sleep(Duration::from_millis(2));
                self.cx.run_until_parked();
            }
        }
        fn hold(&mut self) { self.cx.executor().advance_clock(HOLD); self.cx.run_until_parked(); }
        /// Every unique of the base is there to pick, and none was picked.
        fn all_there(&self) {
            let (mut rows, mut names) = (self.rows(), self.names.clone());
            (rows.sort(), names.sort());
            assert_eq!(rows, names);
            assert!(self.panel.read_with(self.cx, |p, _| p.unid.as_ref().unwrap().made.is_none() && p.item.info.unique.is_none()));
        }
    }
    /// Ranks the candidate asked about last first.
    fn last_first(sure: bool, asked: Arc<Mutex<Vec<Value>>>) -> ArtLook {
        Arc::new(move |q| {
            let mut names: Vec<Value> = q["candidates"].as_array().unwrap().iter().map(|c| c["name"].clone()).collect();
            names.reverse();
            asked.lock().unwrap().push(q);
            json!({ "ranked": names.iter().map(|n| json!({ "name": n, "score": 0.5 })).collect::<Vec<_>>(), "sure": sure })
        })
    }

    fn a_sure_answer_goes_first(game: Game, cx: &mut TestAppContext) {
        let asked = Arc::<Mutex<Vec<Value>>>::default();
        let mut o = open(game, Some(last_first(true, asked.clone())), cx);
        o.heard();
        let last = o.fits().last().unwrap().ref_name.clone();
        assert!(o.guess().is_best(&last), "{:?}", o.guess());
        // Without a price book the tiles wait the whole while.
        o.hold();
        assert!(o.guess().is_best(&o.rows()[0]));
        assert_eq!(o.note(), None);
        o.all_there();
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0]["itemText"], text(game));
        let icon = asked[0]["candidates"][0]["icon"].as_str().unwrap();
        assert!(icon.starts_with("https://web.poecdn.com/") || icon.starts_with("http://localhost:80/images/poe2-art/"), "{icon}");
    }
    #[gpui::test]
    fn a_sure_answer_goes_first_poe2(cx: &mut TestAppContext) { a_sure_answer_goes_first(Game::Poe2, cx) }

    fn a_late_answer_marks_its_tile_where_it_is(game: Game, cx: &mut TestAppContext) {
        let (answer, wait): (_, Receiver<Value>) = channel();
        let wait = Mutex::new(wait);
        let mut o = open(game, Some(Arc::new(move |_| wait.lock().unwrap().recv().unwrap())), cx);
        assert_eq!((o.guess(), o.note().as_deref()), (Guess::Reading, Some("Reading the art…")));
        assert!(o.rows().is_empty(), "nothing to click yet");
        o.hold();
        let before = o.rows();
        assert_eq!(o.guess(), Guess::Reading);
        o.all_there();
        let last = o.fits().iter().rfind(|b| b.ref_name != before[0]).unwrap().clone();
        answer.send(json!({ "ranked": [{ "name": last.ref_name, "score": 0.9 }], "sure": true })).unwrap();
        o.heard();
        assert_eq!(o.rows(), before, "no tile moves under the mouse");
        assert!(o.note().unwrap().starts_with("Best match: ") && o.note().unwrap().contains(&last.name));
        o.all_there();
    }
    #[gpui::test]
    fn a_late_answer_marks_its_tile_where_it_is_poe2(cx: &mut TestAppContext) { a_late_answer_marks_its_tile_where_it_is(Game::Poe2, cx) }

}
