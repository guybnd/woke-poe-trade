//! PoE 1's special items in the window: a Viscera's versions, an Inscribed
//! Ultimatum's deal and a Chronicle of Atzoatl's rooms.
use woke_ui::places::Placed as _;
use super::item_menu::Named;
use super::item_tip::inspect::with_menu;
use super::{Panel, WICKERMAN, tool_on};
use super::by_name::room_tip;
use super::chips::coined;
use super::files::VISCERA;
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Task, div, prelude::*, px};
use std::sync::Arc;
use std::time::Duration;
use woke_core::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_net::prices::book::Query;
use woke_net::prices::special::{Deal, DealValue, Part, Viscera, copied_name, held_tier, other_tier_text, read_deal, value_deal};
use woke_price::actions::Edits;
use woke_price::filters::create_presets;
use woke_price::temple::{self, Mine, Room};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

/// Ticks in a row are one search.
const TICK_SEARCH: Duration = Duration::from_millis(600);

struct Versions {
    /// The copy itself, while the window prices another version of it.
    own: Arc<ParsedItem>,
    all: &'static Viscera,
    held: Option<usize>,
    shown: Option<usize>,
}

#[derive(Default)]
pub(crate) struct Strips {
    viscera: Option<Versions>,
    deal: Option<(Deal, Option<DealValue>)>,
    rooms: Vec<Room>,
    /// "My temple" keeps every important room ticked as the set grows.
    mine_on: bool,
    tick_search: Option<Task<()>>,
}

fn strip() -> Div {
    div().mb(px(8.)).px(px(8.)).py(px(6.)).flex().flex_col().border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(PANEL_SOLID).num(SM).text_color(FG)
}
/// A round badge with a number (controls.css .w-count).
pub(crate) fn count(n: usize) -> Div {
    div().flex_none().min_w(px(16.)).h(look::tall(16.)).px(px(4.)).flex().items_center().justify_center().rounded(px(8.)).num(XS).bold().line_height(px(14.))
        .bg(GOLD).text_color(c(0x1a1206)).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)]).child(n.to_string())
}
fn dotted(id: impl Into<gpui::ElementId>, text: String, unsure: bool) -> Stateful<Div> {
    div().placed(id).min_w_0().child(text).when(unsure, |d| d.underline().text_decoration_1().tooltip(tip("Not confirmed")))
}

/// What a temple's rooms are read from.
pub(crate) const CHRONICLE: &str = "Chronicle of Atzoatl";

impl Panel {
    /// The item, the prices or the preset changed.
    pub(crate) fn price_strips(&mut self) {
        if self.data.is_poe2() { return }
        let book = self.market.as_ref().map(|m| m.prices.book()).filter(|b| b.updated_at.is_some());
        if self.item.category == Some(ItemCategory::Viscera) && self.extras.strips.viscera.is_none() && let Some(all) = VISCERA.get().and_then(|t| t.get(&self.item.info.ref_name)) {
            let lines: Vec<&str> = self.item.raw_text.lines().map(str::trim).filter(|l| !l.is_empty() && *l != "--------").collect();
            let held = held_tier(&self.data, all, copied_name(&lines), &lines);
            self.extras.strips.viscera = Some(Versions { own: self.item.clone(), all, held, shown: held });
        }
        match self.item.info.ref_name.as_str() {
            "Inscribed Ultimatum" => self.extras.strips.deal = read_deal(&self.item.raw_text).map(|d| { let v = book.map(|b| value_deal(&b, &d)); (d, v) }),
            CHRONICLE => {
                let price = |name: &str| book.as_ref()?.find(&Query::new("ITEM", name, Some("Temple"))).map(|f| f.row.chaos);
                let all = book.as_ref().map(|b| b.blocks.iter().filter(|k| k.kind == "IncursionTemple").flat_map(|k| b.rows(k)).filter(|r| r.variant.as_deref() == Some("Temple")).map(|r| r.chaos).collect());
                let rooms = temple::rooms(&self.item, self.stats(), price, all.unwrap_or_default());
                temple::mark(&mut self.preset_mut().stats, &rooms);
                self.extras.strips.rooms = rooms;
                self.lay_out();
            }
            _ => {}
        }
    }
    /// The files a strip needs, and a room My temple should tick by now.
    pub(crate) fn load_strips(&mut self, cx: &mut Context<Self>) {
        if self.item.category == Some(ItemCategory::Viscera) && !self.data.is_poe2() { VISCERA.want(cx, |this: &mut Panel, _| this.price_strips()) }
        if self.extras.strips.mine_on {
            let rooms = self.extras.strips.rooms.clone();
            if temple::tick_mine(&mut self.preset_mut().stats, &rooms, true) { self.changed(cx); self.search_soon(cx) }
        }
    }

    /// Where a card drops.
    pub(crate) fn drops_strip(&self) -> Option<AnyElement> {
        Some(self.extras.special.drops_line(&self.parts.as_ref()?.about, false)?.mb(px(8.)).into_any_element())
    }

    // ---- Viscera ----

    /// Another version needs your version's lines to swap; one with the same
    /// text as yours would search the same thing.
    fn can_price(v: &Versions, i: usize) -> bool {
        v.held.is_some_and(|held| Some(i) != v.shown && (i == held || v.all.tiers[i].text != v.all.tiers[held].text))
    }
    pub(crate) fn price_version(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(v) = self.extras.strips.viscera.as_ref().filter(|v| i < v.all.tiers.len() && Self::can_price(v, i)) else { return };
        let (own, all, held) = (v.own.clone(), v.all, v.held);
        let item = if Some(i) == held { own.clone() } else {
            let made = held.and_then(|h| other_tier_text(&self.data, all, &own.raw_text, h, i)).and_then(|t| woke_core::parse(&self.data, &t).ok());
            let Some(item) = made else { return };
            Arc::new(item)
        };
        if !self.put_item(item, cx) { return }
        self.extras.strips.viscera = Some(Versions { own, all, held, shown: Some(i) });
        self.begin(cx);
        cx.notify();
    }
    /// Checks another item in this same window.
    fn put_item(&mut self, item: Arc<ParsedItem>, cx: &mut Context<Self>) -> bool {
        let league = self.preset().filters.trade.league.clone();
        let Ok(mut presets) = create_presets(&self.data, &self.kit.tables, &item, &self.kit.player().options(&league, None)) else { return false };
        for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
        self.edits = Edits::default();
        (self.item, self.presets) = (item, presets);
        (self.listings, self.menu, self.by_value, self.drag) = (None, None, None, None);
        self.boxes.clear();
        self.extras = Default::default();
        self.ceilings = self.start_ceilings();
        self.changed(cx);
        self.renew_prices(cx);
        true
    }
    pub(crate) fn viscera_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let v = self.extras.strips.viscera.as_ref().filter(|_| tool_on(WICKERMAN))?;
        let tag = |t: &'static str| div().flex_none().ml_auto().text_size(XS).px(px(5.)).rounded(px(2.)).border_1().border_color(ACCENT).child(t);
        let tiers = v.all.tiers.iter().enumerate().map(|(i, t)| {
            let (on, can) = (Some(i) == v.shown, Self::can_price(v, i));
            let title = if Some(i) == v.held { "Back to your version".to_string() } else { format!("Price the {} version", t.label) };
            div().placed(("viscera", i)).flex().items_baseline().gap(px(8.)).px(px(4.)).py(px(1.)).mx(px(-4.)).rounded(px(2.)).when(on, |d| d.bg(ACCENT_SOFT))
                .when(can, |d| d.cursor_pointer().hover(|s| s.bg(CHIP_GROUND)).tooltip(tip(title)).on_click(cx.listener(move |this, _, _, cx| this.price_version(i, cx))))
                .child(div().flex_none().min_w(px(40.)).label(SM).text_color(GOLD).child(t.label.clone()))
                .child(div().min_w_0().text_color(if on { MAGIC } else { DIM }).children(t.text.split('\n').map(|l| div().child(l.to_string()))))
                .map(|d| if Some(i) == v.held { d.child(tag("yours").bg(ACCENT).text_color(c(0x1a1206))) } else if on { d.child(tag("searched").text_color(ACCENT)) } else { d })
        }).collect::<Vec<_>>();
        let act = v.all.act.iter().map(|a| (format!("Act {}", a.n), std::iter::once(a.boss.as_str()).chain(a.zone.as_deref()).collect::<Vec<_>>().join(", "), a.unsure));
        let maps = v.all.maps.iter().map(|m| (if m.kind == "Map boss" { "Map".into() } else { m.kind.clone() }, format!("{}, {}", m.boss, m.map), m.unsure));
        let drops: Vec<_> = act.chain(maps).collect();
        // Today's grid: the first column as wide as its longest word.
        let first = drops.iter().map(|d| d.0.chars().count()).max().unwrap_or(0) as f32 * 6.;
        Some(strip().gap(px(2.)).children(tiers)
            .child(div().mt(px(3.)).pt(px(4.)).border_t_1().border_color(LINE).flex().flex_col().gap(px(1.)).children(drops.into_iter().enumerate().map(|(i, (what, at, unsure))| {
                div().flex().gap(px(10.)).child(div().flex_none().w(px(first)).text_color(DIM).child(what)).child(dotted(("drops", i), at, unsure))
            }))).into_any_element())
    }

    // ---- Inscribed Ultimatum ----

    pub(crate) fn deal_strip(&self) -> Option<AnyElement> {
        let (deal, value) = self.extras.strips.deal.as_ref()?;
        let rates = self.rates();
        let money = |c: f64| coined(&rates, c, 11.5, 16., false);
        let row = || div().flex().items_center().gap(px(8.)).py(px(1.)).border_b_1().border_color(LINE);
        let part = |label: &'static str, p: &Part, chaos: Option<f64>| {
            let price = match (p.unpriced, value, chaos) {
                (true, ..) => None,
                (_, None, _) => Some(div().placed(label).text_color(FAINT).child("…").tooltip(tip("Loading poe.ninja prices"))),
                (_, _, None) => Some(div().placed(label).text_color(FAINT).child("—").tooltip(tip(format!("No poe.ninja price for {}", p.name)))),
                (_, _, Some(c)) => Some(div().placed(label).child(money(c))),
            };
            row().child(div().flex_none().min_w(px(63.)).label(SM).text_color(DIM).child(label))
                .child(div().flex_1().min_w_0().flex().gap(px(3.)).when(p.count > 1., |d| d.child(div().num(SM).child(format!("{}×", p.count)))).child(self.names_item(div().placed(SharedString::from(format!("{label}-name"))), p.name.clone()).min_w_0().child(p.name.clone()))).children(price)
        };
        let net = value.as_ref().and_then(|v| Some((v.profit?, v.runs()?, v.own))).map(|(profit, runs, own)| {
            let against = if own.is_some() { "selling this Ultimatum" } else { "nothing (poe.ninja has no price for the Ultimatum itself)" };
            row().border_b_0().placed("deal").text_size(MD).child(div().bold().text_color(if runs { UP } else { DOWN }).child(if runs { "Worth running" } else { "Not worth it" }))
                .child(div().flex_1().min_w_0().flex().items_center().gap(px(3.)).text_color(DIM).when_some(own, |d, c| d.child("sells for").child(coined(&rates, c, 13., 16., false))))
                .child(div().bold().text_color(if profit >= 0. { UP } else { DOWN }).child(super::ninja::price_text(&super::chips::signed(&rates, profit), 13., false)))
                .tooltip(tip(format!("Reward less sacrifice, against {against}. The trial's risk isn't counted.")))
        });
        let last = net.is_none();
        Some(strip().gap(px(1.)).child(part("Reward", &deal.reward, value.as_ref().and_then(|v| v.reward)))
            .child(part("Sacrifice", &deal.sacrifice, value.as_ref().and_then(|v| v.sacrifice)).when(last, |d| d.border_b_0())).children(net).into_any_element())
    }

    // ---- Chronicle of Atzoatl ----

    fn search_soon(&mut self, cx: &mut Context<Self>) {
        self.extras.strips.tick_search = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TICK_SEARCH).await;
            let _ = this.update(cx, |this, cx| this.search(false, false, cx));
        }));
    }
    fn tick_room(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(room) = self.extras.strips.rooms.get(i).cloned() else { return };
        let Some(id) = room.row else { return };
        let Some(row) = self.row_mut(id) else { return };
        row.disabled = !row.disabled;
        if row.disabled && room.important { self.extras.strips.mine_on = false }
        self.changed(cx);
        self.search_soon(cx);
    }
    pub(crate) fn tick_my_temple(&mut self, cx: &mut Context<Self>) {
        let rooms = self.extras.strips.rooms.clone();
        let on = temple::my_temple(self.stats(), &rooms) != Some(Mine::On);
        temple::tick_mine(&mut self.preset_mut().stats, &rooms, on);
        self.extras.strips.mine_on = on;
        self.changed(cx);
        self.search_soon(cx);
    }
    /// The trade site with this Chronicle's search by these rooms.
    fn open_rooms(&self, rooms: &[&Room], cx: &mut Context<Self>) {
        let Some(market) = &self.market else { return };
        let f = &self.preset().filters;
        let Ok(body) = woke_price::trade::search_body(&self.data, f, &temple::room_stats(rooms)) else { return };
        self.open_link(&woke_net::client::trade_link(&market.client.options(), &f.trade.league, &body, None), cx);
    }
    pub(crate) fn temple_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rooms = &self.extras.strips.rooms;
        if rooms.is_empty() { return None }
        let (rates, stats) = (self.rates(), self.stats());
        let loaded = self.market.as_ref().is_some_and(|m| m.prices.book().updated_at.is_some());
        let row = || div().flex().items_center().gap(px(10.)).py(px(1.)).border_t_1().border_color(LINE);
        let tick = |state: Mine| div().flex_none().size(px(13.)).flex().items_center().justify_center().rounded(px(2.)).border_1()
            .map(|d| if state == Mine::Off { d.border_color(WELL_LINE).bg(WELL) } else { d.border_color(ACCENT).bg(ACCENT).text_color(c(0x1a1206)) })
            .map(|d| match state { Mine::On => d.child(icon('\u{f00c}', px(9.))), Mine::Mixed => d.child(div().w(px(7.)).h(px(2.)).bg(c(0x1a1206))), Mine::Off => d });
        let important = rooms.iter().filter(|r| r.important && r.row.is_some()).count();
        let mine = temple::my_temple(stats, rooms).map(|state| row().border_t_0().placed("my-temple").cursor_pointer().child(tick(state)).child(div().flex_1().bold().child("My temple")).child(count(important))
            .tooltip(tip(format!("My temple ticks Tier 3 rooms, the Apex and any room poe.ninja prices at twice a usual Chronicle or more ({important} here). Untick to clear them.")))
            .on_click(cx.listener(|this, _, _, cx| this.tick_my_temple(cx))));
        let first = mine.is_none();
        let lines: Vec<AnyElement> = rooms.iter().enumerate().map(|(i, r)| {
            let on = r.row.and_then(|id| self.row(id)).map(|f| !f.disabled);
            let price = match (loaded, r.chaos) {
                (false, _) => div().placed(("room-price", i)).w(px(34.)).h(px(9.)).rounded(px(2.)).bg(BEVEL).tooltip(tip("Loading poe.ninja prices")),
                (_, None) => div().placed(("room-price", i)).text_color(FAINT).child("—").tooltip(tip("No poe.ninja price for this room")),
                (_, Some(c)) => div().placed(("room-price", i)).child(coined(&rates, c, 11.5, 16., false)),
            };
            let box_ = match on {
                Some(on) => div().placed(("room-tick", i)).cursor_pointer().child(tick(if on { Mine::On } else { Mine::Off })).on_click(cx.listener(move |this, _, _, cx| this.tick_room(i, cx))),
                None => div().placed(("room-tick", i)).w(px(13.)).flex_none().text_center().text_color(FAINT).child("–")
                    .tooltip(tip("Left out of the price check's search: it hardly changes a Chronicle's price. The search icon looks for it alone.")),
            };
            row().when(first && i == 0, |d| d.border_t_0()).child(box_).child(div().flex_1().min_w_0().when(on == Some(false), |d| d.text_color(DIM)).flex().child(self.with_name_menu(div().placed(("room-name", i)), Named::Room(r.name.clone())).min_w_0().tooltip(with_menu(room_tip(&r.name))).child(r.short().to_string()))).child(price)
                .when(!r.trade_ids.is_empty(), |d| d.child(div().placed(("room-trade", i)).flex_none().w(px(22.)).h(look::tall(20.)).flex().items_center().justify_center().text_color(GOLD).cursor_pointer()
                    .hover(|s| s.text_color(GOLD_HI)).child(icon('\u{f002}', px(10.))).tooltip(tip(format!("Trade search: a Chronicle with {} open", r.short())))
                    .on_click(cx.listener(move |this, _, _, cx| if let Some(r) = this.extras.strips.rooms.get(i) { this.open_rooms(&[r], cx) })))).into_any_element()
        }).collect();
        let ticked = temple::ticked(stats, rooms);
        let (title, sum) = match &ticked[..] {
            [] => ("Tick rooms to search a Chronicle with all of them".to_string(), "No room ticked: the search asks for any Chronicle at this area level.".to_string()),
            [one] => (format!("Trade search: a Chronicle with {} open", one.short()), "Ticked: the search asks for a Chronicle with this room.".into()),
            all => (format!("Trade search: a Chronicle with all {} ticked rooms open", all.len()), format!("Ticked rooms are searched together: the search asks for a Chronicle with all {}.", all.len())),
        };
        let none = ticked.is_empty();
        let foot = rooms.iter().any(|r| r.row.is_some()).then(|| div().mt(px(3.)).pt(px(5.)).border_t_1().border_color(LINE_STRONG).flex().items_center().gap(px(6.))
            .child(button("search-ticked").h(look::tall(20.)).px(px(8.)).label(SM).gap(px(5.)).child(icon('\u{f5fd}', px(10.))).child("Search all ticked").tooltip(tip(title)).when(none, |d| d.opacity(0.45))
                .when(!none, |d| d.on_click(cx.listener(|this, _, _, cx| { let t = temple::ticked(this.stats(), &this.extras.strips.rooms); this.open_rooms(&t, cx) }))))
            .child(div().placed("ticked-count").child(count(ticked.len())).tooltip(tip(sum))));
        let title: SharedString = "Open rooms: poe.ninja's price for a Chronicle with the room. Tick the rooms to search a Chronicle with all of them.".into();
        Some(strip().gap(px(1.)).placed("temple").tooltip(tip(title)).children(mine).children(lines).children(foot).into_any_element())
    }
}
