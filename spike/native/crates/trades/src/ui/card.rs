//! The open offers by their item: the one in front with its price, its buyers and
//! what can be sent, the rest a line each under it. A click brings one to the front.
use super::item::{about, parts, tile};
use super::offer::{Look, again, age, grid, offer, status, tag};
use super::{PAD, Tell, small};
use crate::book::{Dir, Offer, Reply, Step, StepState};
use crate::feature::{Card, Check, Do, Shown};
use crate::market::{Seen, Verdict};
use crate::read::{Price, price_label};
use crate::{currency, replies};
use gpui::{AnyElement, App, ClickEvent, Div, Entity, MouseButton, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};
use woke_base::time::now_ms;
use woke_core::Game;
use woke_ui::parts::bits::{ghost, keys};
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, Popups, item as line, click_menu};
use woke_ui::parts::price::{price_text, window_price};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::on;
use woke_ui::places::{Placed as _, spot, word};
use woke_ui::widgets::{tip, whole};

/// As the mock-up of 27 December has them: a step taller than a window's own.
const TALL: f32 = 36.;
const WORDS: gpui::Pixels = px(13.5);
/// A price this far off poe.ninja's is worth a look.
const OFF: f64 = 0.1;

/// A reply's name on a button.
pub fn verb(r: Reply) -> &'static str { match r { Reply::Step(s) => replies::name(s), Reply::Sold => "Sold", _ => "Reply" } }
fn sign(s: Step) -> char { match s { Step::Invite => '\u{f234}', Step::Trade => '\u{f362}', Step::Thanks => '\u{f075}', Step::Kick => '\u{f52b}', Step::Hideout => '\u{f015}' } }

struct Draw<'a> { s: &'a Shown, now: i64, popups: &'a Entity<Popups>, tell: &'a Tell }

/// Every open offer, and those that just closed: in the window and in the dock's card.
pub fn cards(s: &Shown, popups: &Entity<Popups>, tell: &Tell) -> Vec<AnyElement> {
    let d = Draw { s, now: now_ms(), popups, tell };
    let mut out = vec![];
    if let Some((front, rest)) = s.cards.split_first() {
        out.push(d.front(front));
        out.extend(rest.iter().map(|c| d.row(c)));
    }
    out.extend(s.offers.iter().filter(|r| !r.offer.is_open()).enumerate().map(|(i, r)| offer(&r.offer, Look { now: d.now, game: s.game, first: i == 0 && s.cards.is_empty(), popups }, tell)));
    out
}

impl Draw<'_> {
    fn poe2(&self) -> bool { self.s.game == Game::Poe2 }
    fn act(&self, what: Do) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static { let tell = self.tell.clone(); move |_, _, cx| { cx.stop_propagation(); tell(what.clone()) } }
    fn of(&self, c: &Card) -> &Offer { &self.s.offers[c.picked].offer }
    fn asks(&self, o: &Offer) -> String { price_label(o.price.as_ref(), self.s.game) }
    fn price(&self, o: &Offer, size: f32) -> Div {
        let text = self.asks(o);
        let d = if size > 15. { price_text(&text, size, self.poe2()).digits() } else { window_price(&text, size, self.poe2()) };
        d.text_color(if o.dir == Dir::Sell { ACCENT } else { FG }).children(word(|| text.clone()))
    }
    /// What a click would send, for its tooltip.
    fn says(&self, o: &Offer, r: Reply) -> String { replies::text(&self.s.replies, o, r, self.s.game).unwrap_or_else(|| "No words set for this in Settings".into()) }

    fn front(&self, c: &Card) -> AnyElement {
        let o = self.of(c);
        let p = parts(o, c.own.as_ref());
        let head = div().flex().items_center().gap(px(10.))
            .child(about(div().placed("tile").flex_none().child(tile(o, c.own.as_ref(), 48.)), o, c.own.as_ref(), self.popups))
            .child(div().flex().flex_col().flex_1().min_w_0()
                .child(about(div().placed("item").min_w_0().truncate().label(XL).text_color(p.ink).children(word(|| p.name.clone())).child(p.name.clone()), o, c.own.as_ref(), self.popups))
                .children((!p.base.is_empty()).then(|| div().min_w_0().truncate().text_size(WORDS).text_color(DIM).child(p.base.clone()))))
            .child(self.price(o, 19.));
        let done = c.is_sold || o.traded;
        div().placed("front").flex().flex_none().flex_col().gap(px(10.)).p(px(PAD)).body(LG)
            .child(head)
            .children(if done { vec![self.done(o)] } else { self.value(c) })
            .child(self.buyers(c))
            .children((!done).then(|| self.place(o)).flatten())
            .children(self.s.offers[c.picked].unsent.clone().map(|why| div().text_size(WORDS).text_color(WARN).child(why)))
            .child(self.buttons(c)).into_any_element()
    }

    // ---- what it is worth ----

    /// One line in a frame, with a button at its end.
    fn says_line(id: &'static str, ink: Option<Rgba>, words: String, end: Option<AnyElement>) -> Div {
        let d = div().children(spot(|| id.to_string())).flex().flex_none().items_center().gap(px(8.)).min_h(px(42.)).pl(px(10.)).pr(px(6.)).py(px(5.)).rounded(px(2.)).border_1();
        let d = match ink { Some(i) => d.text_color(i).bg(Rgba { a: 0.1, ..i }).border_color(Rgba { a: 0.32, ..i }).child(icon('\u{f071}', px(11.))), None => d.text_color(DIM).border_color(LINE) };
        d.child(div().flex_1().min_w_0().child(words)).children(end)
    }
    fn done(&self, o: &Offer) -> AnyElement {
        div().children(spot(|| "is-sold".to_string())).flex().flex_none().h(px(42.)).px(px(10.)).rounded(px(2.)).border_1().border_color(LINE).child(div().flex().flex_1().items_center().gap(px(8.)).text_color(UP).child(icon('\u{f00c}', px(11.))).child(format!("{} for {}", if o.dir == Dir::Sell { "Sold" } else { "Bought" }, self.asks(o)))).into_any_element()
    }
    fn check_button(&self, o: &Offer, lit: bool, words: &'static str) -> AnyElement {
        small("check-price", lit).h(px(30.)).px(px(10.)).label(LG).child(words).tooltip(tip("One search on the trade site for similar items")).on_click(self.act(Do::Check(o.id.clone()))).into_any_element()
    }
    /// The price check's own window on it.
    fn full(&self, c: &Card) -> Option<AnyElement> {
        let (text, id) = c.own.as_ref().filter(|w| !w.text.is_empty()).map(|w| (w.text.clone(), w.id.clone()))?;
        Some(ghost("full-check").text_color(DIM).child("Price Check").child(icon('\u{f35d}', px(11.))).on_click(move |e, w, cx| { item::check(&text, Some(&id), e.position(), w, cx); }).into_any_element())
    }
    fn value(&self, c: &Card) -> Vec<AnyElement> {
        let o = self.of(c);
        let sell = o.dir == Dir::Sell;
        let mut out = vec![];
        if let Some(was) = &c.listed {
            let read = c.own.as_ref().and_then(|w| w.read).map_or("Your listing as it was last read".into(), |t| format!("Your listing as read {} ago", ago(self.now - t)));
            out.push(div().id("listed-for").child(Self::says_line("less-than-listed", Some(DOWN), format!("Whisper says {}, you listed {was}", self.asks(o)), None)).tooltip(tip(read)).into_any_element());
        }
        let line = match &c.check {
            Check::Asking => Self::says_line("checking", None, "Checking similar items".into(), Some(icon('\u{f110}', px(12.)).pr(px(6.)).into_any_element())),
            Check::Failed(why) => Self::says_line("check-failed", None, why.clone(), Some(self.check_button(o, false, "Try Again"))),
            Check::Done(seen) => return { out.push(self.seen(c, seen)); out },
            Check::None => {
                let near = |d: f64| { if d >= 1. { return format!("{} times poe.ninja's price", woke_net::js::num(woke_net::js::fixed(d + 1., 1))) } let n = woke_base::num::half_up(d.abs() * 100.); if n == 0. { "Same as poe.ninja".into() } else { format!("{n}% {} poe.ninja", if d > 0. { "over" } else { "under" }) } };
                let (n, minutes) = self.rush(c);
                match c.ninja {
                    Some(d) => Self::says_line("poe-ninja", None, near(d), (!o.bulk && d.abs() >= OFF).then(|| self.check_button(o, sell == (d < 0.), "Check Price"))),
                    // Nothing to compare it with, and nothing to search by.
                    None if o.bulk => return out,
                    None if n > 1 => Self::says_line("rush", Some(WARN), format!("{n} buyers in {minutes} minute{}", if minutes == 1 { "" } else { "s" }), Some(self.check_button(o, true, "Check Price"))),
                    None => Self::says_line("unchecked", None, "Price not checked".into(), Some(self.check_button(o, c.listed.is_some(), "Check Price"))),
                }
            }
        };
        out.push(line.into_any_element());
        out
    }
    /// How many ask for it within how many minutes.
    fn rush(&self, c: &Card) -> (usize, i64) {
        let all = || c.rows.iter().map(|i| self.s.offers[*i].offer.at);
        let took = all().max().unwrap_or(0) - all().min().unwrap_or(0);
        if took > 10 * 60_000 { return (1, 0) }
        (c.rows.len(), (took + 59_999).div_euclid(60_000).max(1))
    }
    /// A mark per listing, yours among them.
    fn seen(&self, c: &Card, seen: &Seen) -> AnyElement {
        let o = self.of(c);
        let sell = o.dir == Dir::Sell;
        let verdict = c.verdict.unwrap_or(Verdict::Few);
        if verdict == Verdict::Few {
            let words = match seen.total { 0 => "Nothing similar is listed".into(), n => format!("Only {n} similar, too few to judge") };
            let words = if c.chaos.is_none() { "This price can't be compared".into() } else { words };
            return Self::says_line("too-few", None, words, self.full(c)).into_any_element()
        }
        let (says, good) = match verdict { Verdict::Low => ("Looks low", !sell), Verdict::High => ("Looks high", sell), _ => ("Fair price", true) };
        let ink = if good { UP } else { DOWN };
        let more = (seen.total > seen.asks.len()).then(|| format!("The {} cheapest are shown", seen.asks.len()));
        let head = div().flex().items_center().gap(px(8.)).child(div().children(word(|| says.to_string())).bold().text_size(px(16.)).text_color(ink).child(says))
            .child(div().id("similar").mr_auto().text_size(WORDS).text_color(DIM).child(format!("{} similar", seen.total)).when_some(more, |d, m| d.tooltip(tip(m)))).children(self.full(c));
        let yours = c.chaos.unwrap_or(1.);
        let (cheapest, dearest) = (seen.asks[0].chaos, seen.asks[seen.asks.len() - 1].chaos);
        let (lo, hi) = (yours.min(cheapest).ln(), yours.max(dearest).ln());
        // By how many times more, not by how much: 5 and 10 are as far apart as 50 and 100.
        let at = move |chaos: f64| if hi - lo < 1e-6 { 0.5 } else { ((chaos.ln() - lo) / (hi - lo)) as f32 };
        let text = |chaos: f64| self.s.rates.price(chaos);
        let label = |chaos: f64, words: String| div().absolute().top_0().left(relative(at(chaos))).w(px(120.)).ml(px(-60.)).flex().justify_center().num(px(12.)).whitespace_nowrap().child(words);
        let far = |chaos: f64| (at(chaos) - at(yours)).abs() > 0.28;
        let strip = div().placed("strip").relative().h(px(42.)).mx(px(26.))
            .child(div().absolute().left(px(-6.)).right(px(-6.)).top(px(28.)).h(px(2.)).bg(WELL_LINE))
            .children(seen.middle().map(|(a, b)| div().absolute().top(px(24.)).h(px(10.)).left(relative(at(a))).w(relative(at(b) - at(a))).rounded(px(2.)).bg(Rgba { a: 0.25, ..ACCENT })))
            .children(seen.asks.iter().enumerate().map(|(i, s)| div().id(("ask", i)).absolute().top(px(24.)).left(relative(at(s.chaos))).ml(px(-5.)).size(px(10.)).rounded(px(5.)).bg(ACCENT).border_1().border_color(WELL).hover(|d| d.bg(GOLD_HI))
                .tooltip(tip(match s.at { Some(t) => format!("{}, listed {} ago", text(s.chaos), ago(self.now - t)), None => text(s.chaos) }))))
            .child(div().absolute().top(px(18.)).left(relative(at(yours))).ml(px(-1.)).w(px(3.)).h(px(21.)).bg(ink))
            .child(label(yours, format!("{} {}", if sell { "Yours" } else { "Theirs" }, text(yours))).when(at(yours) < 0.1, |d| d.justify_start().ml(px(-26.))).semibold().text_color(ink))
            .children(far(cheapest).then(|| label(cheapest, text(cheapest)).text_color(DIM)))
            .children((far(dearest) && (at(dearest) - at(cheapest)).abs() > 0.2).then(|| label(dearest, text(dearest)).text_color(DIM)));
        let wide = |id: &'static str| small(id, false).flex_1().h(px(30.)).label(LG);
        let set = c.better.map(|(amount, tag)| {
            let to = price_label(Some(&Price { amount, currency: currency::name(tag, self.s.game) }), self.s.game);
            wide("set-price").child(icon(if c.is_set { '\u{f00c}' } else { '\u{f02b}' }, px(11.))).child(if c.is_set { format!("New price {to}") } else { format!("Set {to}") })
                .tooltip(tip(if c.is_set { "Change it in your stash too\n[[Click]] to take it back" } else { "Saves it as the new price for this item in Net Worth" })).on_click(self.act(Do::SetPrice(o.id.clone())))
        });
        let wrong = (sell && verdict == Verdict::Low).then(|| wide("wrong-price").child(icon('\u{f05e}', px(11.))).child("Wrong Price").tooltip(tip(self.says(o, Reply::Wrong))).on_click(self.act(Do::Reply(o.id.clone(), Reply::Wrong))));
        let last = (set.is_some() || wrong.is_some()).then(|| div().flex().gap(px(6.)).children(set).children(wrong));
        div().flex().flex_none().flex_col().gap(px(6.)).px(px(11.)).py(px(9.)).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).child(head).child(strip).children(last).into_any_element()
    }

    // ---- who, and where ----

    fn buyers(&self, c: &Card) -> AnyElement {
        let many = c.rows.len() > 1;
        let rows = c.rows.iter().enumerate().map(|(nth, i)| {
            let (r, is_on) = (&self.s.offers[*i], *i == c.picked);
            let o = &r.offer;
            let sold = many && !o.traded && (c.is_sold || self.of(c).traded);
            let end = if sold { small("tell-sold", false).ml_auto().h(px(24.)).label(WORDS).child("Sold").tooltip(tip(self.says(o, Reply::Sold))).on_click(self.act(Do::Reply(o.id.clone(), Reply::Sold))).into_any_element() }
                else { div().ml_auto().flex_none().num(px(12.5)).text_color(FAINT).child(age(o, self.now)).into_any_element() };
            let state = status(o, r.unsent.is_some()).map(|(sign, says, ink)| tag(ink).children(spot(|| format!("is {says}"))).child(icon(sign, XS)).child(says));
            div().placed(SharedString::from(format!("buyer-{}", o.id))).flex().items_center().gap(px(8.)).h(px(32.)).px(px(10.)).when(nth > 0, |d| d.border_t_1().border_color(LINE))
                .when(many && is_on, |d| d.bg(ca(0xd4a64a, 0.13)))
                .when(many, |d| d.cursor_pointer().reach().hover(|s| s.bg(LINE_SOFT)).on_click(self.act(Do::Pick(o.id.clone())))
                    .child(div().flex_none().size(px(9.)).rounded(px(5.)).border_1().map(|d| if is_on { d.bg(ACCENT).border_color(ACCENT) } else { d.border_color(FAINT) })))
                .child(div().min_w_0().truncate().bold().children(word(|| o.who.clone())).child(o.who.clone())).children(again(o)).children(state).child(end)
        });
        let o = self.of(c);
        let said = |id: gpui::ElementId, text: String| whole(id, text).px(px(10.)).py(px(3.)).text_size(WORDS).text_color(DIM).into_any_element();
        let note = (!o.note.is_empty()).then(|| said("note".into(), format!("\"{}\"", o.note)));
        let messages = o.messages.iter().enumerate().map(|(i, m)| said(("said", i).into(), format!("› {m}")));
        div().flex().flex_none().flex_col().border_1().border_color(LINE).rounded(px(2.)).children(rows).children(note).children(messages).into_any_element()
    }
    /// The tab, and once they come the place in it.
    fn place(&self, o: &Offer) -> Option<AnyElement> {
        let coming = o.step > 0 || o.in_area;
        let name = |t: &crate::read::Tab| whole("tab-name", format!("\"{}\"", t.name)).bold().text_color(FG);
        let d = div().flex().flex_none().items_center().gap(px(10.)).text_size(WORDS).text_color(DIM);
        if !coming { return o.tab.as_ref().map(|t| d.child(div().flex().min_w_0().gap(px(4.)).child("Tab").child(name(t))).child(div().flex_none().child(format!("left {}, top {}", t.left, t.top))).into_any_element()) }
        Some(d.children(o.tab.as_ref().map(grid))
            .children(o.tab.as_ref().map(|t| div().min_w_0().child(div().flex().gap(px(4.)).child("Tab").child(name(t))).child(format!("left {}, top {}", t.left, t.top))))
            .child(div().ml_auto().flex().flex_none().flex_col().items_end().child(if o.dir == Dir::Sell { "Expect" } else { "You Pay" }).child(self.price(o, 19.))).into_any_element())
    }

    // ---- what can be sent ----

    fn buttons(&self, c: &Card) -> AnyElement {
        let o = self.of(c);
        let all: Vec<String> = c.rows.iter().map(|i| self.s.offers[*i].offer.id.clone()).collect();
        let bar = div().flex().flex_none().gap(px(6.));
        if c.is_sold { return bar.child(small("dismiss", false).flex_1().h(px(TALL)).label(LG).child("Close").on_click(self.act(Do::DismissAll(all)))).into_any_element() }
        // A price that looks wrong takes the light off the button, not the button away.
        let calm = o.dir == Dir::Sell && (c.verdict == Some(Verdict::Low) || c.listed.is_some());
        let key = self.s.step_key.as_deref();
        let states = o.bar();
        let steps = states.iter().enumerate().map(|(i, (s, state))| {
            let (now, name) = (*state == StepState::Now, replies::name(*s));
            // Where it stands, for a test: "now Trade".
            let stands = spot(|| format!("{} {name}", match state { StepState::Done => "done", StepState::Now => "now", StepState::Missed => "missed", _ => "later" }));
            let says = self.says(o, Reply::Step(*s));
            let d = small(name, now && !calm).h(px(TALL)).rounded_none().children(stands).when(i > 0, |d| d.ml(px(-1.))).on_click(self.act(Do::Reply(o.id.clone(), Reply::Step(*s))));
            match state {
                StepState::Now => d.flex_1().min_w_0().label(px(if c.rows.len() > 1 && *s == Step::Invite && key.is_none() { 15. } else { 17. })).when(calm, |d| d.border_color(FRAME_HI)).child(icon(sign(*s), px(13.))).child(div().min_w_0().truncate().child(if c.rows.len() > 1 && *s == Step::Invite && key.is_none() { format!("{name} {}", o.who) } else { name.into() })).children(key.map(keys)).tooltip(tip(says)),
                other => d.px_0().w(px(38.)).map(|d| match other {
                    StepState::Done => d.text_color(ACCENT).bg(PRESSED).child(icon('\u{f00c}', px(13.))).tooltip(tip(format!("{name}: done\n[[Click]] to send again"))),
                    StepState::Missed => d.text_color(WARN).child(icon('\u{f071}', px(13.))).tooltip(tip(format!("{name}: not sent"))),
                    _ => d.text_color(DIM).child(icon(sign(*s), px(13.))).tooltip(tip(says)),
                }),
            }
        });
        let menu = { let (entries, popups, id) = (self.replies(o), self.popups.clone(), format!("replies-{}", o.id)); move |e: &ClickEvent, _: &mut Window, cx: &mut App| { cx.stop_propagation(); click_menu(id.clone(), entries.clone(), e.position(), &popups, cx) } };
        bar.child(div().flex().flex_1().min_w_0().when(!states.iter().any(|s| s.1 == StepState::Now), |d| d.justify_start()).children(steps))
            .child(small("replies", false).px_0().w(px(TALL)).h(px(TALL)).child(icon('\u{f141}', px(13.))).tooltip(tip("Replies")).on_click(menu))
            .child(small("dismiss", false).px_0().w(px(TALL)).h(px(TALL)).child(icon('\u{f00d}', px(13.))).tooltip(tip(if all.len() > 1 { "Remove these offers" } else { "Remove this offer" })).on_click(self.act(Do::DismissAll(all)))).into_any_element()
    }
    fn replies(&self, o: &Offer) -> Vec<Entry> {
        let does = |what: Do| { let tell = self.tell.clone(); on(move |(), _: &mut Window, _: &mut App| tell(what.clone())) };
        let send = |r: Reply, name: &'static str, sign: char| line(name, does(Do::Reply(o.id.clone(), r))).sign(sign).title(self.says(o, r)).into();
        let mut all: Vec<Entry> = match o.dir {
            Dir::Sell => vec![send(Reply::Busy, "Busy", '\u{f017}'), send(Reply::Still, "Still Interested?", '\u{f128}'), send(Reply::Sold, "Already Sold", '\u{f05e}')],
            Dir::Buy => vec![send(Reply::Again, "Send My Whisper Again", '\u{f2f9}')],
        };
        all.extend([Entry::Line, line(if o.dir == Dir::Sell { "Log as Sold" } else { "Log as Bought" }, does(Do::Traded(o.id.clone()))).sign('\u{f00c}').into()]);
        all
    }

    // ---- the ones behind it ----

    fn row(&self, c: &Card) -> AnyElement {
        let o = self.of(c);
        let p = parts(o, c.own.as_ref());
        let (n, minutes) = self.rush(c);
        let chip = |ink: Rgba, words: String, says: String| div().id("chip").flex_none().num(XS).semibold().px(px(6.)).py(px(1.)).rounded(px(2.)).border_1().border_color(ink).text_color(ink).child(words).tooltip(tip(says)).into_any_element();
        let chip = match (c.verdict, &c.listed) {
            _ if c.is_sold || o.traded => None,
            (_, Some(was)) => Some(chip(DOWN, "low".into(), format!("You listed it for {was}"))),
            (Some(Verdict::Low), _) if o.dir == Dir::Sell => Some(chip(DOWN, "low".into(), "Similar ones ask more".into())),
            (None, _) if n > 1 && c.ninja.is_none() => Some(chip(WARN, format!("{n} buyers"), format!("Within {minutes} minute{}", if minutes == 1 { "" } else { "s" }))),
            _ => None,
        };
        let here = status(o, self.s.offers[c.picked].unsent.is_some()).map(|(sign, says, ink)| div().id("status").flex_none().text_color(ink.unwrap_or(DIM)).children(spot(|| format!("is {says}"))).child(icon(sign, XS)).tooltip(tip(says)));
        let next = c.next.map(|r| small("next", false).h(px(26.)).px(px(9.)).label(px(14.)).child(verb(r)).tooltip(tip(format!("{}: {}", o.who, self.says(o, r)))).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click({
            let (tell, id) = (self.tell.clone(), o.id.clone());
            move |_, _, cx| { cx.stop_propagation(); tell(Do::Pick(id.clone())); tell(Do::Reply(id.clone(), r)) }
        }));
        let row: Stateful<Div> = div().placed(SharedString::from(format!("offer-{}", o.id)));
        row.flex().flex_none().items_center().gap(px(9.)).h(px(42.)).px(px(PAD)).border_t_1().border_color(LINE).cursor_pointer().reach().hover(|s| s.bg(LINE_SOFT)).on_click(self.act(Do::Pick(o.id.clone())))
            .child(about(div().placed("tile").flex_none().child(tile(o, c.own.as_ref(), 28.)), o, c.own.as_ref(), self.popups))
            .child(div().flex().flex_col().flex_1().min_w_0().items_start()
                .child(about(div().placed("item").max_w_full().truncate().text_size(px(14.5)).line_height(px(17.)).text_color(p.ink).children(word(|| p.name.clone())).child(p.name.clone()), o, c.own.as_ref(), self.popups))
                .child(div().max_w_full().truncate().text_size(px(12.5)).line_height(px(15.)).text_color(DIM).children(word(|| o.who.clone())).child(format!("{}{}", if o.dir == Dir::Buy { "You buy from " } else { "" }, o.who))))
            .children(here).children(chip).child(self.price(o, 13.5)).children(next).into_any_element()
    }
}
/// "40m", "3h", "2d".
fn ago(ms: i64) -> String { let m = (ms / 60_000).max(1); if m < 60 { format!("{m}m") } else if m < 48 * 60 { format!("{}h", m / 60) } else { format!("{}d", m / 1440) } }
