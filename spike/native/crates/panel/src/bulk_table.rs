//! The bulk exchange: offers for one kind of item as a ladder of prices, what
//! the amount wanted costs from the cheapest up, and a whisper to each seller.
use super::ninja::{About, coin_file, headline, price_text, verdict_box};
use gpui::{
    AnyElement, AnyView, ClickEvent, Context, Div, Entity, EventEmitter, MouseButton, MouseDownEvent, Pixels, Point, Rgba, SharedString, Stateful, Subscription,
    Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative,
};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use woke_core::parser::meta::ItemCategory;
use woke_net::client::number_text;
use woke_net::js::date_parse;
use woke_net::table::bulk::{
    BulkInsight, JUNK_OVER_NINJA, Market, Other, Plan, Side, Step, amount, buyable, cheapest_side, drop_junk, insight, ladder, lots_for, ninja_place,
    ninja_ratio, other_line, plan, snap_amount,
};
use woke_net::table::insight::Confidence;
use woke_net::table::rows::{AgeTone, age_tone, short_age};
use woke_net::trade::bulk::{BulkQuery, BulkSearch, Offer, STALE, thin_note, whisper_text};
use woke_net::trade::listing::AccountStatus;
use woke_net::trade::poe2::exchange_url;
use woke_net::trade::ratelimit::wait_named;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip, tip_frame};

/// From here on the cheapest seller is named, not only counted.
const WIDE: f32 = 420.;
const EACH: f32 = 84.;
const NEWEST: f32 = 58.;
const WAITING_ROWS: usize = 8;
const PANEL_2: Rgba = c(0x1a1713);
const RAISED: Rgba = c(0x27221b);

/// The last amount typed for a map, kept for the next one.
static MAP_BUY: AtomicU32 = AtomicU32::new(1);

/// What the search asks the exchange for.
#[derive(Clone, Debug, Default)]
pub struct Ask {
    /// The item's trade tag, or its map entry's (`map_exchange`).
    pub tag: String,
    pub offline: bool,
    pub online_in_league: bool,
    /// The stack size filter's number while it is on.
    pub minimum: Option<f64>,
}

pub enum BulkEvent {
    /// Paste this into the game's chat and send it. Not sent: call `not_sent`.
    Whisper { text: String },
    /// The word for who is searched was clicked here: open its menu.
    OnlineMenu(Point<Pixels>),
    /// A map's Exchange chip or "Back to listings".
    Back,
    /// This trade site page, in the app or the browser as the player set it.
    Browse(String),
}

#[derive(Default)]
struct SideState {
    found: Option<BulkSearch>,
    failed: bool,
    loading: bool,
}

/// The shown side, worked out once per change.
#[derive(Default)]
struct Shown {
    offers: Vec<Offer>,
    junk: usize,
    steps: Vec<Step>,
    plan: Option<Plan>,
    /// poe.ninja's price, and which step it stands before.
    ninja: Option<(f64, usize)>,
}

pub struct BulkTable {
    about: About,
    ask: Ask,
    /// Sellers by account name instead of the character's.
    by_account: bool,
    /// What the first search asked for.
    asked: Vec<Side>,
    sides: HashMap<Side, SideState>,
    side: Side,
    /// A side picked by hand stays.
    picked: bool,
    searched: bool,
    error: Option<String>,
    retry_at: Option<Instant>,
    shown: Shown,
    open: HashSet<String>,
    buy: Option<(Entity<Field>, Subscription)>,
    want: f64,
    typed: HashMap<String, f64>,
    boxes: HashMap<String, (Entity<Field>, Subscription)>,
    /// How many of the plan's sellers were whispered.
    next: usize,
    note: Option<SharedString>,
    verdict: Entity<BulkVerdict>,
    /// Bumped by each search, so an older one's answer is dropped.
    run: u32,
    /// "Trade" can open in the app too.
    pub(crate) builtin: bool,
    /// How wide it stands.
    table: f32,
}
impl EventEmitter<BulkEvent> for BulkTable {}

impl BulkTable {
    /// Searches at once. `by_account`: the setting for seller names.
    pub fn new(about: About, ask: Ask, by_account: bool, cx: &mut Context<Self>) -> Self {
        let verdict = cx.new(|_| BulkVerdict { about: about.clone(), read: None, need: 1., loading: true, failed: false, junk: 0, flipped: false });
        let map = about.item.category == Some(ItemCategory::Map);
        let want = if map { f64::from(MAP_BUY.load(Ordering::Relaxed)) } else { about.item.stack_size.as_ref().map_or(1., |s| s.value) };
        let mut table = BulkTable {
            side: Side::all(about.poe2())[0], about, ask, by_account, asked: vec![], sides: HashMap::new(), picked: false, searched: false, error: None,
            retry_at: None, shown: Shown::default(), open: HashSet::new(), buy: None, want: want.max(1.), typed: HashMap::new(), boxes: HashMap::new(), next: 0, note: None,
            verdict, run: 0, builtin: false, table: super::WIDTH - super::frame::SIDES,
        };
        table.search(cx);
        table
    }
    pub fn set_width(&mut self, window: f32, cx: &mut Context<Self>) {
        self.table = window - super::frame::SIDES;
        cx.notify();
    }
    /// The card for the top of the window, which reads this table's offers.
    pub fn verdict(&self) -> Entity<BulkVerdict> {
        self.verdict.clone()
    }
    fn is_map(&self) -> bool {
        self.about.item.category == Some(ItemCategory::Map)
    }
    fn need(&self) -> f64 {
        self.about.item.stack_size.as_ref().map_or(1., |s| s.value)
    }
    fn query(&self, have: &[Side]) -> BulkQuery {
        BulkQuery {
            want: self.ask.tag.clone(), have: have.iter().map(|s| s.tag().to_string()).collect(), league: self.about.league.clone(),
            offline: self.ask.offline, online_in_league: self.ask.online_in_league, minimum: self.ask.minimum,
        }
    }
    pub fn set_ask(&mut self, ask: Ask, cx: &mut Context<Self>) {
        self.ask = ask;
        self.search(cx);
    }

    /// The first search: every side but the item's own currency, in one request.
    pub fn search(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        let run = self.run;
        self.asked = Side::first_search(self.about.name(), self.about.poe2());
        (self.searched, self.error, self.retry_at, self.picked) = (false, None, None, false);
        self.sides.clear();
        let job = self.about.market.client.bulk(self.query(&self.asked), false);
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.run != run { return }
                match answer {
                    Ok(found) => {
                        for (side, found) in this.asked.clone().into_iter().zip(found) {
                            this.sides.insert(side, SideState { found, ..Default::default() });
                        }
                        this.searched = true;
                        this.lead();
                    }
                    Err(e) if e == STALE => return,
                    Err(e) => this.fail(e, cx),
                }
                this.work(true, cx);
            });
        }).detach();
        self.work(true, cx);
    }
    fn fail(&mut self, error: String, cx: &mut Context<Self>) {
        self.retry_at = wait_named(&error).map(|s| Instant::now() + Duration::from_secs_f64(s));
        self.error = Some(error);
        let run = self.run;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let going = this.update(cx, |this, cx| {
                cx.notify();
                this.run == run && this.retry_at.is_some_and(|t| t > Instant::now())
            });
            if !going.unwrap_or(false) { break }
        }).detach();
    }

    /// Searches a side the first search held back. Only from a click: it costs a search.
    fn load(&mut self, side: Side, cx: &mut Context<Self>) {
        let state = self.sides.entry(side).or_default();
        if state.loading || state.found.is_some() { return }
        (state.loading, state.failed) = (true, false);
        let (run, job) = (self.run, self.about.market.client.bulk(self.query(&[side]), false));
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.run != run { return }
                let found = answer.ok().and_then(|list| list.into_iter().flatten().next());
                if let Some(found) = &found
                    && let [other] = this.asked.iter().filter(|s| **s != side).copied().collect::<Vec<_>>()[..]
                    && let Some(rest) = this.sides.get_mut(&other).and_then(|s| s.found.as_mut())
                {
                    // Its count was a guess: it is all that search found less this side.
                    rest.total = (rest.query_total - found.total).max(0.);
                }
                this.sides.insert(side, SideState { failed: found.is_none(), found, loading: false });
                this.lead();
                this.work(true, cx);
            });
        }).detach();
    }
    fn pick(&mut self, side: Side, cx: &mut Context<Self>) {
        (self.picked, self.side) = (true, side);
        if self.asked.contains(&side) { self.load(side, cx) }
        self.work(true, cx);
    }
    pub fn pick_side(&mut self, side: Side, cx: &mut Context<Self>) {
        self.pick(side, cx);
    }

    /// poe.ninja's price of one in a side's currency.
    fn ninja_each(&self, side: Side) -> Option<f64> {
        Some(self.about.found()?.row.chaos / side.in_chaos(&self.about.rates())?)
    }
    fn side_insight(&self, side: Side) -> Option<BulkInsight> {
        let found = self.sides.get(&side)?.found.as_ref()?;
        insight(&drop_junk(&found.listed, self.ninja_each(side)).0, self.need())
    }
    /// Shows the cheaper side, until the player picks one.
    fn lead(&mut self) {
        if self.picked { return }
        let markets: Vec<Market> = Side::all(self.about.poe2()).iter().filter(|s| self.asked.contains(s)).map(|s| Market {
            side: *s, insight: self.side_insight(*s), total: self.sides.get(s).and_then(|s| s.found.as_ref()).map(|f| f.total),
        }).collect();
        if let Some(side) = cheapest_side(&markets, &self.about.rates()) { self.side = side }
    }
    pub fn set_unit(&mut self, unit: woke_net::prices::units::PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        self.verdict.update(cx, |v, _| v.about.unit = unit);
        self.work(false, cx);
    }
    /// The price book changed.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.work(false, cx);
    }

    pub(crate) fn league(&self) -> &str { &self.about.league }
    pub(crate) fn loading(&self) -> bool {
        self.error.is_none() && (!self.searched || self.sides.get(&self.side).is_some_and(|s| s.loading))
    }

    /// Works the shown side out again. `fresh`: other offers, so the cheapest price opens.
    fn work(&mut self, fresh: bool, cx: &mut Context<Self>) {
        let listed = self.sides.get(&self.side).and_then(|s| s.found.as_ref()).map(|f| f.listed.clone()).unwrap_or_default();
        let (offers, junk) = drop_junk(&listed, self.ninja_each(self.side));
        let steps = ladder(&offers);
        let rates = self.about.rates();
        // Chaos and exalts only for what is under about a divine.
        let ninja = self.about.near().filter(|f| self.side == Side::Divine || f.row.chaos < rates.divine.unwrap_or(9999.) * 1.06)
            .and_then(|f| Some(f.row.chaos / self.side.in_chaos(&rates)?))
            .map(|each| { let (price, items) = ninja_ratio(each, self.side); price / items }).map(|each| (each, ninja_place(&steps, each)));
        if fresh {
            self.open = steps.first().map(|s| s.key.clone()).into_iter().collect();
            self.boxes.clear();
        }
        self.typed.clear();
        self.next = 0;
        let read = insight(&offers, self.need()).map(|insight| Read {
            side: self.side, ninja: self.ninja_each(self.side), others: self.others(), insight,
        });
        let (need, loading, failed) = (self.need(), self.loading(), self.error.is_some());
        self.verdict.update(cx, |v, cx| {
            if fresh { v.flipped = false }
            (v.read, v.need, v.loading, v.failed, v.junk) = (read, need, loading, failed, junk);
            cx.notify();
        });
        self.shown = Shown { plan: Some(plan(&offers, self.want)).filter(|p| !p.picks.is_empty()), offers, junk, steps, ninja };
        cx.notify();
    }
    fn others(&self) -> Vec<(Side, Other)> {
        Side::all(self.about.poe2()).iter().copied().filter(|s| *s != self.side && self.asked.contains(s)).filter_map(|s| {
            let state = self.sides.get(&s)?;
            Some((s, match self.side_insight(s) {
                _ if state.failed => Other::Failed,
                Some(i) => Other::Loaded { fair: i.fair, sellers: i.sellers },
                None if state.found.is_none() && !state.loading => Other::Unsearched,
                None => return None,
            }))
        }).collect()
    }

    // ---- amounts and whispers ----

    pub fn set_buy(&mut self, n: f64, cx: &mut Context<Self>) {
        self.want = n.floor().max(1.);
        if self.is_map() { MAP_BUY.store(self.want as u32, Ordering::Relaxed) }
        self.work(false, cx);
    }
    fn items(&self, i: usize) -> f64 {
        let o = &self.shown.offers[i];
        let planned = || self.shown.plan.as_ref().and_then(|p| p.picks.iter().find(|p| p.offer == i)).map(|p| p.items);
        self.typed.get(&o.id).copied().or_else(planned).unwrap_or(o.item_amount)
    }
    fn seller(&self, o: &Offer) -> String {
        if self.by_account { o.account_name.clone() } else { o.ign.clone() }
    }
    fn can_whisper(&self, i: usize) -> bool {
        let o = &self.shown.offers[i];
        buyable(o) && o.whisper.is_some()
    }
    fn text_for(&self, i: usize) -> Option<String> {
        let o = &self.shown.offers[i];
        whisper_text(o, lots_for(o, self.items(i)))
    }
    fn whisper(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(text) = self.text_for(i) else { return };
        cx.emit(BulkEvent::Whisper { text });
        self.say(format!("Whispered {}", self.shown.offers[i].ign), cx);
    }
    /// The game wasn't in front, so the last whisper never went out.
    pub fn not_sent(&mut self, cx: &mut Context<Self>) {
        self.say("Not sent: the game wasn't in front. Click again".into(), cx);
    }
    fn say(&mut self, note: String, cx: &mut Context<Self>) {
        let note: SharedString = note.into();
        self.note = Some(note.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |this, cx| if this.note.as_ref() == Some(&note) { this.note = None; cx.notify() });
        }).detach();
    }
    /// The plan's sellers that can be whispered, cheapest first.
    fn to_whisper(&self) -> Vec<usize> {
        self.shown.plan.iter().flat_map(|p| &p.picks).map(|p| p.offer).filter(|i| self.can_whisper(*i)).collect()
    }
    fn whisper_next(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.to_whisper().get(self.next).copied() {
            self.next += 1;
            self.whisper(i, cx);
        }
    }

    pub fn trade_link(&self) -> String {
        let (client, poe2) = (&self.about.market.client, self.about.poe2());
        exchange_url(client.options().host(), &self.about.league, &self.query(&[self.side]).body(), poe2)
    }
    pub fn toggle_step(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.open.remove(key) { self.open.insert(key.into()); }
        cx.notify();
    }

    /// Boxes need the window, so they are made while drawing.
    fn make_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.want;
        let buy = self.buy.get_or_insert_with(|| {
            let field = cx.new(|cx| Field::number("", window, cx));
            let heard = cx.subscribe(&field, |this: &mut Self, field, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) {
                if let Some(n) = field.read(cx).value().filter(|n| *n >= 1.) { this.set_buy(n, cx) }
            });
            (field, heard)
        }).0.clone();
        if !buy.read(cx).is_focused(window) { buy.update(cx, |f, cx| f.set_value(Some(want), cx)) }
        let rows: Vec<usize> = self.shown.steps.iter().filter(|s| self.open.contains(&s.key)).flat_map(|s| s.offers.clone()).collect();
        for i in rows.into_iter().filter(|i| self.can_whisper(*i)).collect::<Vec<_>>() {
            let (id, items) = (self.shown.offers[i].id.clone(), self.items(i));
            let field = self.boxes.entry(id.clone()).or_insert_with(|| {
                let field = cx.new(|cx| Field::number("", window, cx));
                let heard = cx.subscribe(&field, move |this: &mut Self, field, e: &FieldEvent, cx| {
                    if !matches!(e, FieldEvent::Submit | FieldEvent::Blur) { return }
                    let Some(i) = this.shown.offers.iter().position(|o| o.id == id) else { return };
                    // Shown as snapped: the box says what Whisper asks for.
                    if let Some(n) = field.read(cx).value().filter(|n| *n >= 1.) {
                        this.typed.insert(id.clone(), snap_amount(&this.shown.offers[i], n));
                    }
                    let n = this.items(i);
                    field.update(cx, |f, cx| f.set_value(Some(n), cx));
                    cx.notify();
                });
                (field, heard)
            }).0.clone();
            if !field.read(cx).is_focused(window) { field.update(cx, |f, cx| f.set_value(Some(items), cx)) }
        }
    }

    // ---- drawing ----

    fn coin(&self) -> &'static str {
        side_coin(self.side, self.about.poe2())
    }
    /// A number with the side's coin.
    fn paid(&self, n: f64, size: f32) -> Div {
        div().flex().flex_none().items_center().gap(px(size * 0.125)).child(amount(n)).child(picture(self.coin(), size * 1.125))
    }
    fn small(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
        div().id(id).flex().flex_none().items_center().px(px(6.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).num(XS).line_height(px(16.))
            .text_color(GOLD_HI).cursor_pointer().hover(|s| s.border_color(GOLD))
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let poe2 = self.about.poe2();
        let bar = div().flex().items_start().gap(px(5.)).min_h(px(24.)).mb(px(4.)).pl(px(8.)).label(SM).text_color(DIM).whitespace_nowrap();
        // Three sides and a map's chip take two lines; the link stays on the first.
        let left = div().flex().flex_1().min_w_0().flex_wrap().items_center().gap_x(px(5.)).gap_y(px(4.));
        let map = self.is_map().then(|| div().id("exchange-chip").flex().items_center().h(px(19.)).px(px(6.)).border_1().border_color(GOLD).rounded(px(3.)).label(XS).text_color(GOLD_HI)
            .cursor_pointer().child("Exchange").tooltip(tip("Back to listings")).on_click(cx.listener(|_, _, _, cx| cx.emit(BulkEvent::Back))));
        if !self.searched { return bar.child(left.child(div().text_color(FAINT).child("...")).children(map)) }
        let sides = Side::all(poe2).iter().enumerate().map(|(i, side)| {
            let side = *side;
            let total = self.sides.get(&side).and_then(|s| s.found.as_ref()).map(|f| f.total);
            let (on, off) = (self.side == side, !self.asked.contains(&side));
            let hint = format!("Offers asking {}: {}", side.what(), total.map_or("not searched yet, click to search".into(), number_text));
            div().id(side.label()).flex().items_center().gap(px(3.)).h(px(20.)).px(px(7.)).when(i > 0, |d| d.border_l_1().border_color(LINE_SOFT))
                .when(on, |d| d.bg(CHIP_GROUND).text_color(GOLD_HI))
                .map(|d| if off { d.opacity(0.5) } else { d.cursor_pointer().when(!on, |d| d.hover(|s| s.text_color(FG))).on_click(cx.listener(move |this, _, _, cx| this.pick(side, cx))) })
                .child(picture(side_coin(side, poe2), 18.)).child(side.label())
                .child(div().num(SM).semibold().child(total.map_or("?".into(), number_text))).tooltip(tip(hint))
        });
        let who = if self.ask.offline { "Offline" } else if self.ask.online_in_league { "In League" } else { "Online" };
        let link = self.trade_link();
        bar.child(left.child(div().flex().flex_none().border_1().border_color(LINE).rounded(px(2.)).overflow_hidden().children(sides))
            .child(div().id("bulk-online").flex().items_center().gap(px(3.)).px(px(4.)).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f1da}', px(10.))).child(who)
                .on_mouse_down(MouseButton::Left, cx.listener(|_, e: &MouseDownEvent, _, cx| cx.emit(BulkEvent::OnlineMenu(e.position)))))
            .children(map)
            .child(div().id("bulk-buy").flex().items_center().gap(px(4.)).child("Buy").tooltip(tip("How many you want: the line below adds up what they cost from the cheapest sellers"))
                .children(self.buy.as_ref().map(|(f, _)| amount_box(SM).child(f.clone())))))
            .child({
                let (this, inside) = (cx.weak_entity(), link.clone());
                super::travel::trade_links(22., self.builtin, move |cx| { let _ = this.update(cx, |_, cx| cx.emit(BulkEvent::Browse(inside.clone()))); }, move |cx| cx.open_url(&link))
            })
    }

    /// What the amount costs, and whispering its sellers in turn.
    fn total(&self, cx: &mut Context<Self>) -> Option<Div> {
        let plan = self.shown.plan.as_ref()?;
        let all = self.to_whisper();
        let more = self.sides.get(&self.side).and_then(|s| s.found.as_ref()).is_some_and(|f| f.total > (self.shown.offers.len() + self.shown.junk) as f64);
        let sellers = plan.picks.len();
        let short = match () {
            _ if !plan.short => String::new(),
            _ if more => format!(" · as many as the {} cheapest offers hold", self.shown.offers.len()),
            _ => format!(" · only {} on offer", number_text(plan.items)),
        };
        let next = all.get(self.next).copied();
        let end: AnyElement = match (&self.note, next) {
            (Some(n), _) => div().text_color(DIM).child(n.clone()).into_any_element(),
            (None, None) if !all.is_empty() => div().text_color(FAINT).child(format!("All {} whispered", all.len())).into_any_element(),
            _ => div().into_any_element(),
        };
        Some(div().px(px(8.)).mb(px(4.)).flex().items_center().gap(px(6.)).num(SM).text_color(FG)
            .child(div().flex().flex_wrap().flex_1().min_w_0().items_center().child(format!("Buy {} →\u{a0}", number_text(plan.items)))
                .child(self.paid(plan.cost, 11.5).semibold().text_color(GOLD_HI)).child("\u{a0}total")
                .when(plan.items > 1., |d| d.child("\u{a0}·\u{a0}").child(self.paid(plan.cost / plan.items, 11.5)).child("\u{a0}each"))
                .child(format!("\u{a0}· {sellers} {}", if sellers == 1 { "seller" } else { "sellers" })).children((!short.is_empty()).then_some(short)))
            .child(div().flex_none().whitespace_nowrap().child(end))
            .children(next.map(|i| {
                let hint = format!("Whisper {} for {}: the next cheapest seller for your amount", self.seller(&self.shown.offers[i]), number_text(self.items(i)));
                let count = if all.len() > 1 { format!(" ({}/{})", self.next + 1, all.len()) } else { String::new() };
                Self::small("bulk-next").px(px(8.)).whitespace_nowrap().child(format!("Whisper next{count}")).tooltip(tip(hint)).on_click(cx.listener(|this, _, _, cx| this.whisper_next(cx)))
            })))
    }

    fn row(&self, each: impl IntoElement, offer: impl IntoElement, sellers: impl IntoElement, newest: impl IntoElement) -> Div {
        div().flex().w_full().items_center().child(div().w(px(EACH)).flex_none().px(px(8.)).child(each)).child(div().flex_1().min_w_0().px(px(8.)).child(offer))
            .child(div().flex_none().when(self.table < WIDE, |d| d.w(px(72.))).px(px(8.)).flex().justify_end().child(sellers))
            .child(div().w(px(NEWEST)).flex_none().px(px(8.)).flex().justify_end().child(newest))
    }
    fn head(&self) -> Div {
        let sellers = if self.table >= WIDE { "SELLER" } else { "SELLERS" };
        let newest = div().id("newest").child("NEWEST").tooltip(tip("When the newest offer at this price was listed. Green: under an hour. Yellow: over a day. Red: over a week."));
        self.row("EACH", "ON OFFER", sellers, newest).h(px(21.)).border_b_1().border_color(LINE_STRONG).num(XS).font_weight(gpui::FontWeight::MEDIUM).text_color(FAINT)
    }

    fn age(&self, o: &Offer) -> Option<f64> {
        let at = o.indexed_at.as_deref().and_then(date_parse)?;
        Some((self.about.market.client.now() - at).max(0.))
    }
    fn age_cell(age: Option<f64>) -> Div {
        let colour = match age_tone(age) { Some(AgeTone::New) => UP, Some(AgeTone::Week) => WARN, Some(AgeTone::Old) => DOWN, _ => DIM };
        div().num(SM).whitespace_nowrap().text_color(colour).child(age.map(short_age).unwrap_or_default())
    }

    fn step(&self, step: &Step, most: f64, cx: &mut Context<Self>) -> AnyElement {
        let open = self.open.contains(&step.key);
        let filled = self.shown.plan.iter().flat_map(|p| &p.picks).any(|p| step.offers.contains(&p.offer));
        let newest = step.offers.iter().filter_map(|i| self.age(&self.shown.offers[*i])).reduce(f64::min);
        // Square root, so a step of 1 still shows beside one of 1400.
        let part = ((step.stock / most).sqrt() * 100.).round().max(2.) as f32 / 100.;
        let key = step.key.clone();
        let each = div().flex().items_center().whitespace_nowrap().child(div().w(px(10.)).flex_none().text_size(px(10.4)).text_color(DIM).child(if open { "▾" } else { "▸" }))
            .child(div().child(step.key.clone())).child(div().ml(px(1.6)).child(picture(self.coin(), 14.6)));
        let depth = div().flex().items_center().gap(px(6.)).child(div().min_w(px(32.5)).flex_none().flex().justify_end().child(number_text(step.stock)))
            .child(div().flex_1().min_w_0().max_w(px(128.)).child(div().h(px(5.)).w(relative(part)).rounded(px(1.)).bg(LINE_STRONG)));
        let first = &self.shown.offers[step.offers[0]];
        let sellers = if self.table >= WIDE {
            div().flex().whitespace_nowrap().child(div().max_w(px(144.)).truncate().child(if first.is_mine { "You".into() } else { self.seller(first) }))
                .when(step.sellers > 1, |d| d.child(div().text_color(FAINT).child(format!("\u{a0}+{}", step.sellers - 1))))
        } else { div().child(step.sellers.to_string()) };
        let row = self.row(each, depth, sellers, Self::age_cell(newest)).id(SharedString::from(format!("step-{key}"))).relative().h(px(25.)).border_b_1().border_color(LINE_SOFT).cursor_pointer()
            .hover(|s| s.bg(CHIP_GROUND)).when(filled, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .when(!open, |d| d.tooltip(tip("Click to see the sellers")))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_step(&key, cx)));
        div().child(row).when(open, |d| d.children(step.offers.iter().map(|i| self.seller_row(*i, cx)).collect::<Vec<_>>())).into_any_element()
    }

    fn seller_row(&self, i: usize, cx: &mut Context<Self>) -> Div {
        let o = &self.shown.offers[i];
        let status = match o.account_status {
            AccountStatus::Afk => Some(("AFK", WARN)),
            AccountStatus::Offline => Some(("offline", DOWN)),
            AccountStatus::Online => None,
        };
        let name = if o.is_mine {
            div().flex_none().px(px(4.)).rounded(px(2.)).bg(ACCENT_SOFT).text_color(ACCENT).text_size(XS).child("You")
        } else { div().flex_none().max_w(px(144.)).truncate().child(self.seller(o)) };
        let field = self.boxes.get(&o.id).filter(|_| self.can_whisper(i)).map(|b| b.0.clone());
        let age = self.age(o);
        let listed = o.relative_date.clone();
        div().flex().w_full().items_center().h(px(25.)).border_b_1().border_color(LINE_SOFT).bg(PANEL_2).num(SM)
            .child(div().flex().flex_1().min_w_0().items_center().pl(px(17.)).whitespace_nowrap().overflow_hidden().child(name)
                .children(status.map(|(t, colour)| div().flex_none().ml(px(4.)).text_size(XS).text_color(colour).child(t)))
                .child(div().min_w_0().overflow_hidden().flex().items_center().text_color(FAINT).child(format!("\u{a0}· {} in stock", number_text(o.stock)))
                    .when(o.item_amount != 1., |d| d.child("\u{a0}·\u{a0}").child(self.paid(o.exchange_amount, 11.5)).child(format!("\u{a0}per {}", amount(o.item_amount))))))
            .children(field.map(|field| {
                let most = number_text((o.stock / o.item_amount).floor() * o.item_amount);
                let cost = lots_for(o, self.items(i)) * o.exchange_amount;
                div().flex().flex_none().items_center().px(px(8.)).whitespace_nowrap()
                    .child(div().id(("bulk-amount", i)).child(amount_box(SM).child(field)).tooltip(tip(format!("How many from {}: up to {most}", self.seller(o)))))
                    .child(div().min_w(px(34.5)).mx(px(4.)).flex().justify_end().text_color(DIM).child(self.paid(cost, 11.5)))
                    .child(Self::small(("bulk-whisper", i)).child("Whisper").tooltip(tip(format!("Whisper: {}", self.text_for(i).unwrap_or_default())))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.whisper(i, cx))))
            }))
            .child(div().id(("bulk-age", i)).w(px(NEWEST)).flex_none().px(px(8.)).flex().justify_end().child(Self::age_cell(age)).tooltip(tip(listed)))
    }

    fn error_box(&self, error: &str, cx: &mut Context<Self>) -> Div {
        let wait = self.retry_at.map_or(0., |t| t.saturating_duration_since(Instant::now()).as_secs_f64().ceil());
        let limited = wait_named(error).is_some();
        let text = match () {
            _ if limited => "The trade site is limiting requests. Searching again too soon makes the wait longer.".into(),
            _ if error.contains("JSON") => "Make sure the realm is not under maintenance. Also try clicking on the Browser button, you may need to complete a CAPTCHA there.".into(),
            _ => format!("Error: {error}"),
        };
        let link = self.trade_link();
        let retry = Self::small("bulk-retry").child(if wait > 0. { format!("Retry ({wait}s)") } else { "Retry".into() });
        div().mt(px(8.)).mb(px(8.)).p(px(12.)).border_1().border_color(BAD_LINE).bg(WELL).num(SM).flex().flex_col().gap(px(8.))
            .child(div().label(LG).text_color(BAD_FG).child("Trade site request failed")).child(text)
            .child(div().flex().gap(px(6.))
                .child(if wait > 0. { retry.opacity(0.5) } else { retry.on_click(cx.listener(|this, _, _, cx| this.search(cx))) })
                .child(Self::small("bulk-browser").child("Browser").on_click(cx.listener(move |_, _, _, cx| cx.emit(BulkEvent::Browse(link.clone())))))
                .when(self.is_map(), |d| d.child(Self::small("bulk-back").child("Back to listings").on_click(cx.listener(|_, _, _, cx| cx.emit(BulkEvent::Back))))))
    }
}

fn side_coin(side: Side, poe2: bool) -> &'static str {
    coin_file(match side { Side::Chaos => "c", Side::Divine => "div", Side::Exalt => "ex" }, poe2)
}
fn amount_box(size: Pixels) -> Div {
    div().w(px(40.)).h(px(18.)).flex_none().flex().items_center().px(px(3.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).num(size).text_color(FG)
}

impl Render for BulkTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(e) = self.error.clone() { return self.error_box(&e, cx) }
        self.make_boxes(window, cx);
        let failed = self.sides.get(&self.side).is_some_and(|s| s.failed && s.found.is_none());
        let loading = self.loading();
        let thin = (!loading && !failed).then(|| thin_note(&self.shown.offers, self.about.poe2(), self.ask.offline)).flatten();
        let most = self.shown.steps.iter().map(|s| s.stock).fold(1., f64::max);
        let mut rows: Vec<AnyElement> = vec![];
        if loading {
            rows.extend((1..=WAITING_ROWS).map(|i| div().h(px(25.)).px(px(8.)).flex().items_center().border_b_1().border_color(LINE_SOFT)
                .child(div().h(px(9.)).rounded(px(2.)).w(relative((30. + (i * 17 % 45) as f32) / 100.)).bg(linear_gradient(90., linear_color_stop(BEVEL, 0.), linear_color_stop(PRESSED, 1.)))).into_any_element()));
        } else if failed {
            let side = self.side;
            rows.push(div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(4.)).num(MD).child("These offers didn't load.")
                .child(Self::small("bulk-again").child("Try again").on_click(cx.listener(move |this, _, _, cx| { this.load(side, cx); this.work(true, cx) }))).into_any_element());
        } else {
            for (i, step) in self.shown.steps.iter().enumerate() {
                rows.extend(self.ninja_row(i));
                rows.push(self.step(step, most, cx));
            }
            rows.extend(self.ninja_row(self.shown.steps.len()));
        }
        div().flex().flex_col().mt(px(8.)).text_color(FG).num(MD)
            // Only what the game's own Currency Exchange trades: maps aren't.
            .when(self.about.item.info.exchangeable == Some(true), |d| d.child(div().mb(px(8.)).num(px(12.)).text_color(DIM).child("This item is available on the Currency Exchange Market")))
            .child(self.toolbar(cx)).children(self.total(cx).filter(|_| !loading))
            .children(thin.map(|t| div().px(px(8.)).mb(px(4.)).num(MD).text_color(DIM).child(t)))
            .child(self.head()).children(rows)
    }
}
impl BulkTable {
    /// poe.ninja's price, when it stands before step `at`.
    fn ninja_row(&self, at: usize) -> Option<AnyElement> {
        let (each, place) = self.shown.ninja?;
        (place == at).then(|| div().flex().items_center().h(px(25.)).px(px(8.)).bg(RAISED).border_1().border_color(c(0x4b5563))
            .child(div().w(px(EACH - 8.)).flex_none().child(self.paid(each, 13.))).child(div().px(px(8.)).text_color(DIM).child("Market Ratio")).into_any_element())
    }
}

// ---- the verdict ----

struct Read {
    side: Side,
    insight: BulkInsight,
    ninja: Option<f64>,
    others: Vec<(Side, Other)>,
}

/// What one costs, from the offers of the table that owns it.
pub struct BulkVerdict {
    about: About,
    read: Option<Read>,
    need: f64,
    loading: bool,
    /// The search failed: the table says so.
    failed: bool,
    junk: usize,
    /// Under 1 each, the price each instead of "120 ⇄ 1 div".
    flipped: bool,
}

struct Detail { lead: SharedString, lines: Vec<SharedString> }
impl Render for Detail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().w(px(300.)).num(SM).flex().flex_col().gap(px(3.)).child(self.lead.clone()).children(self.lines.iter().map(|l| {
            div().flex().gap(px(6.)).child(div().flex_none().mt(px(6.5)).size(px(4.)).rounded(px(1.)).bg(ACCENT).opacity(0.8)).child(div().flex_1().min_w_0().child(l.clone()))
        }))
    }
}

impl BulkVerdict {
    pub fn flip(&mut self, cx: &mut Context<Self>) {
        self.flipped = !self.flipped;
        cx.notify();
    }
    fn junk_line(&self) -> Option<String> {
        (self.junk > 0).then(|| format!("{} {} over {JUNK_OVER_NINJA}× poe.ninja left out: stray notes nobody fills", self.junk, if self.junk == 1 { "ask" } else { "asks" }))
    }
    /// The price in a sentence, and what is behind it.
    pub fn detail(&self) -> Option<(String, Vec<String>)> {
        let r = self.read.as_ref()?;
        let (i, side, need) = (&r.insight, r.side, self.need);
        let rates = self.about.rates();
        let small = if rates.small_exalt().is_some() { Side::Exalt } else { Side::Chaos };
        let mut lead = format!("{} each", side.text(i.fair));
        if side != small && let (Some(a), Some(b)) = (side.in_chaos(&rates), small.in_chaos(&rates)) {
            lead += &format!(" ≈ {}", small.text(i.fair * a / b));
        }
        let mut lines = vec![];
        if need > 1. && !i.few_with_stock { lines.push(format!("For your {}: {}", number_text(need), side.text(i.fair * need))) }
        lines.extend(i.spread_text(side));
        let (fair, fast) = (side.text(i.fair), side.text(i.fast()));
        lines.push(format!("Sell fast: {fast} each{}", if fair == fast { String::new() } else { format!(", patient: {fair}") }));
        if i.floor > i.low { lines.push(format!("One offer at {} is far under the rest: maybe worth buying", side.text(i.low))) }
        if i.low_stock > 0 { lines.push(format!("{} {} with under {} in stock left out", i.low_stock, if i.low_stock == 1 { "offer" } else { "offers" }, number_text(need))) }
        if i.few_with_stock && need > 1. { lines.push(format!("Few offers have stock for {}, so smaller ones count too", number_text(need))) }
        lines.extend(self.junk_line());
        lines.extend(i.ninja_note(side, r.ninja));
        lines.extend(r.others.iter().map(|(s, o)| other_line(side, i.fair, *s, *o, &rates)));
        Some((lead, lines))
    }

    fn info(lead: String, lines: Vec<String>) -> Stateful<Div> {
        let (lead, lines): (SharedString, Vec<SharedString>) = (lead.into(), lines.into_iter().map(Into::into).collect());
        div().id("bulk-info").size(px(15.)).flex_none().flex().items_center().justify_center().border_1().border_color(LINE_STRONG).rounded_full().num(XS).semibold()
            .line_height(px(13.)).text_color(DIM).hover(|s| s.text_color(ACCENT).border_color(ACCENT).bg(ACCENT_SOFT)).child("?")
            .tooltip(move |_, cx| -> AnyView { cx.new(|_| Detail { lead: lead.clone(), lines: lines.clone() }).into() })
    }
    fn badge(text: &'static str, colour: Rgba, hint: &'static str) -> Stateful<Div> {
        div().id("bulk-badge").flex_none().label(MD).line_height(px(14.)).px(px(5.)).border_1().rounded(px(2.)).text_color(colour)
            .border_color(if colour == DIM { LINE } else { colour }).child(text).when(!hint.is_empty(), |d| d.tooltip(tip(hint)))
    }
}

impl Render for BulkVerdict {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.failed { return div() }
        let line = || div().flex().flex_wrap().items_center().gap(px(8.)).num(SM).line_height(px(16.)).text_color(DIM);
        let Some(r) = &self.read else {
            let (badge, text) = if self.loading { ("…", "Reading offers…") } else { ("No data", "No offers that can be filled") };
            return verdict_box().child(line().child(Self::badge(badge, DIM, "")).child(text).children(self.junk_line().filter(|_| !self.loading).map(|j| Self::info(j, vec![]))));
        };
        let poe2 = self.about.poe2();
        let (i, side) = (&r.insight, r.side);
        let (name, colour, hint) = match i.confidence {
            Confidence::High => ("Solid", UP, "Several sellers ask about the same"),
            Confidence::Medium => ("OK", ACCENT, "A few sellers, a bit spread out"),
            Confidence::Low => ("Thin", WARN, "Few or widely spread sellers: treat the price as a rough guess"),
            Confidence::None => ("No data", DIM, "No usable offers"),
        };
        let stock = if self.need > 1. && !i.few_with_stock { format!(", with stock for your {}", number_text(self.need)) } else { String::new() };
        let turns = i.fair < 1.;
        let price = if turns && !self.flipped {
            // The item first, at a count worth one of the currency.
            headline("", poe2).child(amount(1. / i.fair)).child(div().id("own-picture").ml(px(2.)).tooltip(super::by_name::name_tip(&self.about.data, self.about.item.info.ref_name.clone())).child(self.about.picture(26.)))
                .child(div().mx(px(8.)).num(MD).text_color(DIM).child("⇄")).child(price_text(&side.text(1.), 28., poe2))
        } else { headline(&side.text(i.fair), poe2) };
        let (lead, lines) = self.detail().unwrap_or_default();
        verdict_box()
            .child(line().child(Self::badge(name, colour, hint)).child(format!("{} offers{stock}", side.label())).child(div().flex_1())
                .child(div().text_size(XS).child(format!("{} {}", i.sellers, if i.sellers == 1 { "seller" } else { "sellers" }))))
            .child(div().flex().items_center().gap(px(8.))
                .child(div().id("bulk-price").child(price).when(turns, |d| d.cursor_pointer().tooltip(tip("Click to flip")).on_click(cx.listener(|this, _, _, cx| this.flip(cx)))))
                .child(Self::info(lead, lines)))
    }
}
