//! The bulk exchange: offers for one kind of item, cheapest first, with
//! poe.ninja's price among them and a whisper to each seller.
use woke_ui::places::Placed as _;
use super::listing_words as words;
use super::ninja::{About, coin_file};
use super::no_answer::{Slow, silent_strip};
use gpui::{
    AnyElement, ClickEvent, Context, Div, Entity, EventEmitter, MouseButton, Pixels, Rgba, SharedString, Stateful, Subscription,
    Window, div, prelude::*, px,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use woke_net::trade::ask::{AskAgain, NO_ANSWER};
use woke_core::parser::meta::ItemCategory;
use woke_net::client::number_text;
use woke_net::js::date_parse;
use woke_net::table::bulk::{Market, Side, amount, buyable, cheapest_first, cheapest_side, lots_for, most, ninja_ratio, real_ask, snap_amount, unit};
use woke_net::table::rows::{AgeTone, age_tone, short_age};
use woke_net::trade::bulk::{BulkQuery, BulkSearch, Offer, STALE, thin_note, whisper_text};
use woke_net::trade::listing::AccountStatus;
use woke_net::trade::poe2::exchange_url;
use woke_net::trade::ratelimit::wait_named;
use woke_price::actions::number;
use woke_ui::text_input::{Field, FieldEvent, wheel};
use woke_ui::look;
use woke_ui::parts::look::PANEL_2;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

const EACH: f32 = 72.;
const STOCK: f32 = 54.;
/// The amount box and Whisper.
const ASK: f32 = 118.;
const LISTED: f32 = 56.;
const ROW: f32 = 25.;
const WAITING_ROWS: usize = 8;
const RAISED: Rgba = c(0x27221b);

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
    /// Paste this into the game's chat and send it. The app says so if it never went out.
    Whisper { text: String },
    /// The word for who is searched was clicked here: open its menu.
    OnlineMenu(gpui::Bounds<Pixels>),
    /// The mouse came onto it or left it.
    OnlineHover(bool, gpui::Bounds<Pixels>),
    /// A map's Exchange chip or "Back to listings".
    Back,
    /// This trade site page, in the app or the browser as the player set it.
    Browse(String),
    /// Sign in to pathofexile.com, then search again.
    SignIn,
}

#[derive(Default)]
struct SideState {
    found: Option<BulkSearch>,
    failed: bool,
    /// It failed because the trade site never answered.
    unanswered: bool,
    loading: bool,
    /// Its own question's clock and Try again, once it is asked for alone.
    slow: Option<(Slow, AskAgain)>,
}

/// The shown side, worked out once per change.
#[derive(Default)]
struct Shown {
    /// Cheapest first.
    offers: Vec<Offer>,
    /// poe.ninja's price, and which offer it stands before.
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
    /// The trade site never answered: the player says when to ask again.
    no_answer: bool,
    /// What the trade site is taking its time over: the first search. A side asked for later has its own.
    slow: Slow,
    again: AskAgain,
    shown: Shown,
    /// Amounts typed for a seller, by offer, until the next search.
    typed: HashMap<String, f64>,
    boxes: HashMap<String, (Entity<Field>, Subscription)>,
    /// What a Whisper did, for a moment, in the Seller heading.
    note: Option<SharedString>,
    /// The last whisper's text, until it is known not to have gone out.
    whispered: String,
    /// Bumped by each search, so an older one's answer is dropped.
    run: u32,
    /// "Trade" can open in the app too.
    pub(crate) builtin: bool,
    /// The app may sign in, and whether its window for that is open.
    pub(crate) signs_in: Option<Arc<AtomicBool>>,
    /// The bookmark: just saved, and what a press does.
    pub(crate) save: Option<(bool, super::save_box::SaveAt)>,
    /// Who is searched, and whether that is narrower than most would want.
    pub(crate) who: (SharedString, bool),
    who_at: super::online::Spot,
}
impl EventEmitter<BulkEvent> for BulkTable {}

impl BulkTable {
    /// Searches at once. `by_account`: the setting for seller names.
    pub fn new(about: About, ask: Ask, by_account: bool, cx: &mut Context<Self>) -> Self {
        let mut table = BulkTable {
            side: Side::all(about.poe2())[0], about, ask, by_account, asked: vec![], sides: HashMap::new(), picked: false, searched: false, error: None,
            whispered: String::new(), retry_at: None, no_answer: false, slow: Slow::new(), again: AskAgain::default(), shown: Shown::default(), typed: HashMap::new(), boxes: HashMap::new(), note: None, run: 0, builtin: false, signs_in: None, save: None, who: ("Online".into(), false), who_at: Default::default(),
        };
        table.search(cx);
        table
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
        self.no_answer = false;
        (self.slow, self.again) = (Slow::new(), AskAgain::default());
        self.count_up(None, cx);
        self.sides.clear();
        self.typed.clear();
        self.boxes.clear();
        let job = self.about.market.client.bulk_asked(self.query(&self.asked), self.again.clone());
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
                    Err(e) if e == NO_ANSWER => this.no_answer = true,
                    Err(e) => this.fail(e, cx),
                }
                this.work(cx);
            });
        }).detach();
        self.work(cx);
    }
    /// A new question: a tick a second while it's unanswered, for the slow answer's clock.
    fn count_up(&self, side: Option<Side>, cx: &mut Context<Self>) {
        let run = self.run;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let more = this.update(cx, |this, cx| { let more = this.run == run && match side { Some(s) => this.sides.get(&s).is_some_and(|s| s.loading), None => this.loading() }; if more { cx.notify() } more });
            if !more.unwrap_or(false) { break }
        }).detach();
    }
    /// The shown side's question.
    fn asking(&self) -> (&Slow, &AskAgain) { self.sides.get(&self.side).and_then(|s| s.slow.as_ref()).map_or((&self.slow, &self.again), |(s, a)| (s, a)) }
    /// Asks the same once more; the first request stays open.
    fn ask_again(&mut self, cx: &mut Context<Self>) {
        let (slow, again) = self.sides.get_mut(&self.side).and_then(|s| s.slow.as_mut()).map_or((&mut self.slow, &self.again), |(s, a)| (s, a));
        slow.pressed(again.press());
        cx.notify();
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
        let again = AskAgain::default();
        (state.loading, state.failed, state.slow) = (true, false, Some((Slow::new(), again.clone())));
        self.count_up(Some(side), cx);
        let (run, job) = (self.run, self.about.market.client.bulk_asked(self.query(&[side]), again));
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.run != run { return }
                let unanswered = matches!(&answer, Err(e) if e == NO_ANSWER);
                // Any other failure is said in the box, as the first search's is.
                if let Err(e) = &answer && !unanswered && e != STALE { this.fail(e.clone(), cx) }
                let found = answer.ok().and_then(|list| list.into_iter().flatten().next());
                if let Some(found) = &found
                    && let [other] = this.asked.iter().filter(|s| **s != side).copied().collect::<Vec<_>>()[..]
                    && let Some(rest) = this.sides.get_mut(&other).and_then(|s| s.found.as_mut())
                {
                    // Its count was a guess: it is all that search found less this side.
                    rest.total = (rest.query_total - found.total).max(0.);
                }
                this.sides.insert(side, SideState { failed: found.is_none(), unanswered, found, loading: false, slow: None });
                this.lead();
                this.work(cx);
            });
        }).detach();
    }
    fn pick(&mut self, side: Side, cx: &mut Context<Self>) {
        (self.picked, self.side) = (true, side);
        if self.asked.contains(&side) { self.load(side, cx) }
        self.work(cx);
    }
    pub fn pick_side(&mut self, side: Side, cx: &mut Context<Self>) {
        self.pick(side, cx);
    }

    /// poe.ninja's price of one in a side's currency.
    fn ninja_each(&self, side: Side) -> Option<f64> {
        Some(self.about.found()?.row.chaos / side.in_chaos(&self.about.rates())?)
    }
    fn found(&self, side: Side) -> Option<&BulkSearch> {
        self.sides.get(&side)?.found.as_ref()
    }
    /// Shows the cheaper side, until the player picks one.
    fn lead(&mut self) {
        if self.picked { return }
        let markets: Vec<Market> = Side::all(self.about.poe2()).iter().filter(|s| self.asked.contains(s)).map(|s| Market {
            side: *s, offers: self.found(*s).map(|f| f.listed.iter().filter(|o| real_ask(o, self.ninja_each(*s))).cloned().collect()), total: self.found(*s).map(|f| f.total),
        }).collect();
        if let Some(side) = cheapest_side(&markets, self.need(), &self.about.rates()) { self.side = side }
    }
    pub fn set_unit(&mut self, unit: woke_net::prices::units::PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        self.refresh(cx);
        cx.notify();
    }
    /// The price book changed.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        // Another league's: what the offers were compared with when they came stays.
        if self.about.market.prices.book().league != self.about.league { return }
        self.work(cx);
    }

    pub(crate) fn league(&self) -> &str { &self.about.league }
    pub(crate) fn set_who(&mut self, who: (gpui::SharedString, bool), cx: &mut Context<Self>) { self.who = who; cx.notify() }
    pub(crate) fn loading(&self) -> bool {
        self.error.is_none() && !self.no_answer && (!self.searched || self.sides.get(&self.side).is_some_and(|s| s.loading))
    }

    /// Works the shown side out again.
    fn work(&mut self, cx: &mut Context<Self>) {
        let offers: Vec<Offer> = self.found(self.side).map(|f| cheapest_first(&f.listed, self.ninja_each(self.side)).into_iter().map(|i| f.listed[i].clone()).collect()).unwrap_or_default();
        let rates = self.about.rates();
        // Chaos and exalts only for what is under about a divine.
        let ninja = self.about.near().filter(|f| self.side == Side::Divine || f.row.chaos < rates.divine.unwrap_or(9999.) * 1.06)
            .and_then(|f| Some(f.row.chaos / self.side.in_chaos(&rates)?))
            .map(|each| { let (price, items) = ninja_ratio(each, self.side); price / items })
            .map(|each| (each, offers.iter().position(|o| unit(o) >= each).unwrap_or(offers.len())));
        self.shown = Shown { offers, ninja };
        cx.notify();
    }

    // ---- amounts and whispers ----

    /// How many a whisper asks for: one lot until another is typed.
    fn items(&self, o: &Offer) -> f64 {
        self.typed.get(&o.id).copied().unwrap_or(o.item_amount)
    }
    fn seller(&self, o: &Offer) -> String {
        if self.by_account { o.account_name.clone() } else { o.ign.clone() }
    }
    fn can_whisper(o: &Offer) -> bool {
        buyable(o) && o.whisper.is_some()
    }
    fn text_for(&self, o: &Offer) -> Option<String> {
        whisper_text(o, lots_for(o, self.items(o)))
    }
    pub fn whisper(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(o) = self.shown.offers.get(i) else { return };
        let (Some(text), name) = (self.text_for(o), o.ign.clone()) else { return };
        self.whispered.clone_from(&text);
        cx.emit(BulkEvent::Whisper { text });
        self.say(format!("Whispered {name}"), cx);
    }
    /// A line never went out: "Whispered" isn't true of it.
    pub fn line_lost(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.whispered.is_empty() || self.whispered != text { return }
        self.whispered.clear();
        self.note = None;
        cx.notify();
    }
    #[cfg(test)]
    pub(crate) fn has_offers(&self) -> bool { !self.shown.offers.is_empty() }
    #[cfg(test)]
    pub(crate) fn said(&self) -> (Option<&str>, &str) { (self.note.as_deref(), &self.whispered) }
    fn say(&mut self, note: String, cx: &mut Context<Self>) {
        let note: SharedString = note.into();
        self.note = Some(note.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |this, cx| if this.note.as_ref() == Some(&note) { this.note = None; cx.notify() });
        }).detach();
    }
    pub fn trade_link(&self) -> String {
        let (client, poe2) = (&self.about.market.client, self.about.poe2());
        exchange_url(client.options().host(), &self.about.league, &self.query(&[self.side]).body(), poe2)
    }

    /// Boxes need the window, so they are made while drawing.
    fn make_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows: Vec<(String, f64)> = self.shown.offers.iter().filter(|o| Self::can_whisper(o)).map(|o| (o.id.clone(), self.items(o))).collect();
        for (id, items) in rows {
            let field = self.boxes.entry(id.clone()).or_insert_with(|| {
                let field = cx.new(|cx| Field::number("", window, cx).stepped());
                let heard = cx.subscribe(&field, move |this: &mut Self, field, e: &FieldEvent, cx| {
                    if let FieldEvent::Step(up) = e { return this.step(&id, *up, cx) }
                    if !matches!(e, FieldEvent::Submit | FieldEvent::Blur) { return }
                    let Some(o) = this.shown.offers.iter().find(|o| o.id == id) else { return };
                    // Shown as snapped: the box says what Whisper asks for.
                    let snapped = field.read(cx).value().filter(|n| *n >= 1.).map(|n| snap_amount(o, n));
                    let n = snapped.unwrap_or_else(|| this.items(o));
                    if snapped.is_some() { this.typed.insert(id.clone(), n); }
                    field.update(cx, |f, cx| f.set_value(Some(n), cx));
                    cx.notify();
                });
                (field, heard)
            }).0.clone();
            if !field.read(cx).is_focused(window) && field.read(cx).value() != Some(items) { field.update(cx, |f, cx| f.set_value(Some(items), cx)) }
        }
    }

    #[cfg(test)]
    pub(crate) fn asked(&self, id: &str) -> Option<f64> { self.typed.get(id).copied() }
    /// One lot more or fewer, up to what they have.
    pub(crate) fn step(&mut self, id: &str, up: bool, cx: &mut Context<Self>) {
        let Some(o) = self.shown.offers.iter().find(|o| o.id == id) else { return };
        let Some((field, _)) = self.boxes.get(id) else { return };
        let lot = Some(o.item_amount);
        let Some(n) = number::wheel(&number::WheelBox { value: field.read(cx).value(), step: lot, min: lot, max: Some(most(o)), from: None }, up) else { return };
        self.typed.insert(id.into(), n);
        field.update(cx, |f, cx| f.set_value(Some(n), cx));
        cx.notify();
    }

    // ---- drawing ----

    fn coin(&self) -> &'static str {
        side_coin(self.side, self.about.poe2())
    }
    fn small(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
        div().placed(id).flex().flex_none().items_center().px(px(6.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).num(XS).line_height(px(16.))
            .text_color(GOLD_HI).cursor_pointer().hover(|s| s.border_color(GOLD))
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let poe2 = self.about.poe2();
        let bar = div().flex().items_start().gap(px(5.)).min_h(px(24.)).mb(px(4.)).pl(px(8.)).label(SM).text_color(DIM).whitespace_nowrap();
        // Three sides and a map's chip take two lines; the link stays on the first.
        let left = div().flex().flex_1().min_w_0().flex_wrap().items_center().gap_x(px(5.)).gap_y(px(4.));
        let map = self.is_map().then(|| div().placed("exchange-chip").flex().items_center().h(look::tall(19.)).px(px(6.)).border_1().border_color(GOLD).rounded(px(3.)).label(XS).text_color(GOLD_HI)
            .cursor_pointer().child("Exchange").tooltip(tip("Back to listings")).on_click(cx.listener(|_, _, _, cx| cx.emit(BulkEvent::Back))));
        if !self.searched { return bar.child(left.child(div().text_color(FAINT).child("...")).children(map)) }
        let sides = Side::all(poe2).iter().enumerate().map(|(i, side)| {
            let side = *side;
            let total = self.sides.get(&side).and_then(|s| s.found.as_ref()).map(|f| f.total);
            let (on, off) = (self.side == side, !self.asked.contains(&side));
            let hint = format!("Offers asking {}: {}", side.what(), total.map_or("not searched yet, click to search".into(), number_text));
            div().placed(side.label()).flex().items_center().gap(px(3.)).h(look::tall(20.)).px(px(7.)).when(i > 0, |d| d.border_l_1().border_color(LINE_SOFT))
                .when(on, |d| d.bg(CHIP_GROUND).text_color(GOLD_HI))
                .map(|d| if off { d.opacity(0.5) } else { d.cursor_pointer().when(!on, |d| d.hover(|s| s.text_color(FG))).on_click(cx.listener(move |this, _, _, cx| this.pick(side, cx))) })
                .child(picture(side_coin(side, poe2), 18.)).child(side.label())
                .child(div().num(SM).semibold().child(total.map_or("?".into(), number_text))).tooltip(tip(hint))
        });
        let (who, narrow) = self.who.clone();
        let link = self.trade_link();
        bar.child(left.child(div().flex().flex_none().border_1().border_color(LINE).rounded(px(2.)).overflow_hidden().children(sides))
            .child(div().placed("bulk-online").relative().child(super::online::keeps_spot(&self.who_at)).flex().items_center().gap(px(3.)).px(px(4.)).cursor_pointer().when(narrow, |d| d.text_color(WARN)).hover(|s| s.text_color(FG)).child(icon('\u{f1da}', px(10.))).child(who)
                .on_hover(cx.listener(|this, on: &bool, _, cx| cx.emit(BulkEvent::OnlineHover(*on, this.who_at.get()))))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| cx.emit(BulkEvent::OnlineMenu(this.who_at.get())))))
            .children(map))
            .child({
                let (this, inside, saved) = (cx.weak_entity(), link.clone(), link.clone());
                let mark = self.save.clone().map(|(done, press)| super::save_box::bookmark(22., done, move |at, w, cx| press(at, saved.clone(), w, cx)));
                div().flex().flex_none().child(super::travel::trade_links(22., self.builtin, move |cx| { let _ = this.update(cx, |_, cx| cx.emit(BulkEvent::Browse(inside.clone()))); }, move |cx| woke_ui::open_link(&link, cx))).children(mark)
            })
    }

    fn head(&self) -> Div {
        let cell = || div().flex_none().px(px(8.));
        // A line of its own would move the rows under the mouse.
        let seller = div().placed("bulk-seller").flex_1().min_w_0().px(px(8.)).truncate().map(|d| match &self.note {
            Some(n) => d.num(SM).text_color(FG).tooltip(tip(n.clone())).children(woke_ui::places::word(|| n.clone())).child(n.clone()),
            None => d.child("SELLER"),
        });
        div().flex().w_full().items_center().h(look::tall(21.)).bg(PANEL_2).border_b_1().border_color(LINE_STRONG).num(XS).spaced(0.06).font_weight(gpui::FontWeight::MEDIUM).text_color(FAINT)
            .child(cell().w(look::wide(EACH)).child("EACH")).child(cell().w(look::wide(STOCK)).flex().justify_end().child("STOCK")).child(seller)
            .child(cell().w(look::wide(LISTED)).flex().justify_end().child(div().placed("listed").child("LISTED")
                .tooltip(tip("When the offer was listed. Green: under an hour. Yellow: over a day. Red: over a week."))))
    }

    fn age(&self, o: &Offer) -> Option<f64> {
        let at = o.indexed_at.as_deref().and_then(date_parse)?;
        Some((self.about.market.client.now() - at).max(0.))
    }
    fn age_cell(age: Option<f64>) -> Div {
        let colour = match age_tone(age) { Some(AgeTone::New) => UP, Some(AgeTone::Week) => WARN, Some(AgeTone::Old) => DOWN, _ => DIM };
        div().num(SM).whitespace_nowrap().text_color(colour).child(age.map(short_age).unwrap_or_default())
    }

    fn each(&self, n: f64) -> Div {
        div().flex().flex_none().items_center().whitespace_nowrap().gap(px(1.6)).child(amount(n)).child(picture(self.coin(), 14.6))
    }
    fn offer(&self, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let o = &self.shown.offers[i];
        let status = match o.account_status {
            AccountStatus::Afk => Some(("AFK", WARN)),
            AccountStatus::Offline => Some(("offline", DOWN)),
            AccountStatus::Online => None,
        };
        let lot = (o.item_amount != 1.).then(|| format!("Sold by {}, for {} {}", amount(o.item_amount), amount(o.exchange_amount), self.side.tag()));
        let name = if o.is_mine {
            div().placed(("bulk-name", i)).flex_none().px(px(4.)).rounded(px(2.)).bg(ACCENT_SOFT).text_color(ACCENT).text_size(XS).child("You")
        } else { let who = self.seller(o); div().placed(("bulk-name", i)).min_w_0().truncate().tooltip(tip(who.clone())).child(who) };
        let field = self.boxes.get(&o.id).filter(|_| Self::can_whisper(o)).map(|b| b.0.clone());
        div().flex().w_full().items_center().h(look::tall(ROW)).border_b_1().border_color(LINE_SOFT).num(MD).hover(|s| s.bg(CHIP_GROUND))
            .child(div().placed(("bulk-each", i)).w(look::wide(EACH)).flex_none().px(px(8.)).child(self.each(unit(o))).when_some(lot, |d, t| d.tooltip(tip(t))))
            .child(div().w(look::wide(STOCK)).flex_none().px(px(8.)).flex().justify_end().child(o.stock.to_string()))
            .child(div().flex().flex_1().min_w_0().items_center().px(px(8.)).whitespace_nowrap().overflow_hidden().child(name)
                .children(status.map(|(t, colour)| div().flex_none().ml(px(4.)).text_size(XS).text_color(colour).child(t))))
            .children(field.map(|field| div().w(look::wide(ASK)).flex().flex_none().items_center().justify_end().gap(px(4.)).px(px(8.)).whitespace_nowrap()
                .child(div().placed(("bulk-amount", i)).on_scroll(cx.listener({ let id = o.id.clone(); move |this, e, _, cx| if let Some(up) = wheel::notch(&id, e, cx) { this.step(&id, up, cx) } }))
                    .child(amount_box(MD).child(field)).tooltip(tip(format!("How many from {}: up to {}", self.seller(o), number_text(most(o))))))
                .child(Self::small(("bulk-whisper", i)).child("Whisper").tooltip(tip(format!("Whisper: {}", self.text_for(o).unwrap_or_default())))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.whisper(i, cx))))))
            .child(div().placed(("bulk-age", i)).w(look::wide(LISTED)).flex_none().px(px(8.)).flex().justify_end().child(Self::age_cell(self.age(o))).tooltip(tip(o.relative_date.clone())))
            .into_any_element()
    }
    /// poe.ninja's price, when it stands before offer `at`.
    fn ninja_row(&self, at: usize) -> Option<AnyElement> {
        let (each, place) = self.shown.ninja?;
        (place == at).then(|| div().flex().items_center().h(look::tall(ROW)).num(MD).bg(RAISED).border_1().border_color(c(0x4b5563))
            .child(div().w(look::wide(EACH - 1.)).flex_none().px(px(8.)).child(self.each(each))).child(div().px(px(8.)).text_color(DIM).child("Market Ratio")).into_any_element())
    }

    /// The trade site shows its offers to signed-in players only, and this one isn't.
    pub(crate) fn wants_sign_in(&self) -> bool { self.error.as_deref().is_some_and(words::wants_sign_in) }
    fn sign_in_box(&self, cx: &mut Context<Self>) -> Div {
        let link = self.trade_link();
        let waiting = self.signs_in.as_ref().map(|w| w.load(Ordering::Relaxed));
        let why = if waiting.is_some() { "The trade site only shows bulk offers to signed-in players." } else { "The trade site only shows bulk offers to signed-in players. Turn on Stash reader in the Net worth settings to sign in." };
        div().mt(px(8.)).mb(px(8.)).p(px(12.)).border_1().border_color(LINE_STRONG).bg(WELL).num(SM).flex().flex_col().gap(px(8.))
            .relative().children(woke_ui::places::word(|| "sign in".to_string())).child(div().label(LG).text_color(GOLD_HI).child("Sign in to see offers")).child(why)
            .child(div().flex().gap(px(6.))
                .child(match waiting {
                    Some(true) => woke_ui::widgets::bevel("bulk-sign-in").opacity(0.5).child("Signing in\u{2026}"),
                    Some(false) => woke_ui::widgets::bevel("bulk-sign-in").tooltip(tip("Opens the pathofexile.com sign-in. The offers load by themselves after it.")).child("Sign in")
                        .on_click(cx.listener(|_, _, _, cx| { cx.emit(BulkEvent::SignIn); cx.notify() })),
                    None => woke_ui::widgets::bevel("bulk-retry").child("Retry").on_click(cx.listener(|this, _, _, cx| this.search(cx))),
                })
                .child(woke_ui::widgets::bevel("bulk-browser").child("Browser").on_click(cx.listener(move |_, _, _, cx| cx.emit(BulkEvent::Browse(link.clone())))))
                .when(self.is_map(), |d| d.child(woke_ui::widgets::bevel("bulk-back").child("Back to listings").on_click(cx.listener(|_, _, _, cx| cx.emit(BulkEvent::Back))))))
    }
    fn error_box(&self, error: &str, cx: &mut Context<Self>) -> Div {
        let wait = self.retry_at.map_or(0., |t| t.saturating_duration_since(Instant::now()).as_secs_f64().ceil());
        let link = self.trade_link();
        let retry = woke_ui::widgets::bevel("bulk-retry").child(if wait > 0. { format!("Retry ({wait}s)") } else { "Retry".into() });
        div().mt(px(8.)).mb(px(8.)).p(px(12.)).border_1().border_color(BAD_LINE).bg(WELL).num(SM).flex().flex_col().gap(px(8.))
            .relative().children(woke_ui::places::word(|| format!("failed {}", words::failure(error)))).child(div().label(LG).text_color(BAD_FG).child(words::FAILED)).child(words::failure(error))
            .child(div().flex().gap(px(6.))
                .child(if wait > 0. { retry.opacity(0.5) } else { retry.on_click(cx.listener(|this, _, _, cx| this.search(cx))) })
                .child(woke_ui::widgets::bevel("bulk-browser").child("Browser").on_click(cx.listener(move |_, _, _, cx| cx.emit(BulkEvent::Browse(link.clone())))))
                .when(self.is_map(), |d| d.child(woke_ui::widgets::bevel("bulk-back").child("Back to listings").on_click(cx.listener(|_, _, _, cx| cx.emit(BulkEvent::Back))))))
    }
}

fn side_coin(side: Side, poe2: bool) -> &'static str {
    coin_file(match side { Side::Chaos => "c", Side::Divine => "div", Side::Exalt => "ex" }, poe2)
}
fn amount_box(size: Pixels) -> Div {
    div().w(look::tall(46.)).h(look::tall(18.)).flex_none().flex().items_center().px(px(3.)).border_1().border_color(LINE_STRONG).rounded(px(3.)).num(size).text_color(FG)
}

impl Render for BulkTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _still = crate::as_the_check();
        if self.wants_sign_in() { return self.sign_in_box(cx) }
        if let Some(e) = self.error.clone() { return self.error_box(&e, cx) }
        self.make_boxes(window, cx);
        let failed = self.sides.get(&self.side).is_some_and(|s| s.failed && s.found.is_none());
        let loading = self.loading();
        let thin = (!loading && !failed && !self.no_answer).then(|| thin_note(&self.shown.offers, self.about.poe2(), self.ask.offline)).flatten();
        let mut rows: Vec<AnyElement> = vec![];
        if loading {
            rows.extend((1..=WAITING_ROWS).map(|i| div().h(px(ROW)).px(px(8.)).flex().items_center().border_b_1().border_color(LINE_SOFT)
                .child(woke_ui::parts::states::waiting_bar(("waiting", i), px(9.), (30. + (i * 17 % 45) as f32) / 100.)).into_any_element()));
        } else if failed {
            let side = self.side;
            rows.push(div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(4.)).num(MD).child(if self.sides.get(&side).is_some_and(|s| s.unanswered) { format!("{NO_ANSWER}.") } else { "These offers didn't load.".into() })
                .child(Self::small("bulk-again").child("Try again").on_click(cx.listener(move |this, _, _, cx| { this.load(side, cx); this.work(cx) }))).into_any_element());
        } else {
            for i in 0..self.shown.offers.len() {
                rows.extend(self.ninja_row(i));
                rows.push(self.offer(i, cx));
            }
            rows.extend(self.ninja_row(self.shown.offers.len()));
        }
        div().flex().flex_col().mt(px(8.)).text_color(FG).num(MD)
            // Only what the game's own Currency Exchange trades: maps aren't.
            .when(self.about.item.info.exchangeable == Some(true), |d| d.child(div().mb(px(8.)).num(px(12.)).text_color(DIM).child(words::EXCHANGE)))
            .child(self.toolbar(cx))
            .children(self.no_answer.then(|| {
                let link = self.trade_link();
                silent_strip(false, cx.listener(|this, _, _, cx| this.search(cx)), Self::small("bulk-browser").child("Browser").on_click(cx.listener(move |_, _, _, cx| cx.emit(BulkEvent::Browse(link.clone())))))
            }))
            .children(loading.then(|| self.asking()).and_then(|(slow, again)| slow.strip(again.stage(), cx.listener(|this, _, _, cx| this.ask_again(cx)))))
            .children(thin.map(|t| div().px(px(8.)).mb(px(4.)).num(MD).text_color(DIM).child(t)))
            .child(self.head()).children(rows)
    }
}
