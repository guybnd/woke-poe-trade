//! Trades with no window, no clock and no game: what testing/e2e/trade.spec.ts
//! checks of today's window, for the parts of it that aren't drawing. In both games.
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_feature::Unsent;
use woke_core::Game;
use woke_trades::book::*;
use woke_trades::desk::*;
use woke_trades::history::{Save, What};
use woke_trades::sales::Sale;

const T: i64 = 1_800_000_000_000;
#[derive(Default)]
struct Fake { now: i64, chat: Vec<String>, saved: Vec<(&'static str, String)>, sold: Vec<Sale>, unsold: Vec<String>, pings: u32, announced: HashSet<String>, failed: Vec<Save>, disk_full: bool }
impl Hands for Fake {
    fn now(&self) -> i64 { self.now }
    fn league(&self) -> String { "Mirage".into() }
    fn chat(&mut self, text: &str) -> u32 { self.chat.push(text.into()); self.chat.len() as u32 }
    fn keep(&mut self, s: Save) {
        self.saved.push(match &s.what { What::Keep(o) => ("keep", o.who.clone()), What::Delete(id) => ("delete", id.clone()) });
        if self.disk_full { self.failed.push(s) }
    }
    fn log_sale(&mut self, s: &Sale) { self.sold.push(s.clone()) }
    fn unlog_sale(&mut self, s: &Sale) { self.unsold.push(s.id.clone()) }
    fn ping(&mut self) { self.pings += 1 }
    fn price(&self, name: &str) -> Option<f64> { match name { "Divine Orb" => Some(200.), "Chaos Orb" => Some(1.), "Exalted Orb" => Some(10.), _ => None } }
    fn divine(&self) -> Option<f64> { Some(200.) }
    fn announced(&mut self, line: &str) -> bool { !self.announced.insert(line.into()) }
    fn since(&self) -> i64 { T }
}

struct Play { d: Desk, h: Fake }
const BOTH: [Game; 2] = [Game::Poe1, Game::Poe2];
fn play_with(game: Game, set: Value) -> Play {
    let mut p = Play { d: Desk::new(game, Set::of(&set)), h: Fake { now: T, ..Fake::default() } };
    p.d.loaded(vec![], &mut p.h);
    p.d.read_back([], &mut p.h);
    p
}
fn play(game: Game) -> Play { play_with(game, json!({})) }
fn stamp(at: i64) -> String { format!("2026/11/04 21:40:{:02} {at} cff94598 [INFO Client 21088] ", (at / 1000) % 60) }
fn wants(game: Game, who: &str) -> String {
    let what = if game == Game::Poe2 { "Tabula Rasa Garment listed for 5 exalted" } else { "Tabula Rasa Simple Robe listed for 5 chaos" };
    format!("@From <GLD> {who}: Hi, I would like to buy your {what} in Standard (stash tab \"Sale\"; position: left 3, top 5)")
}
impl Play {
    fn line(&mut self, text: &str) { let (now, l) = (self.h.now, format!("{}{text}", stamp(self.h.now))); self.d.live(&l, now, now, &mut self.h) }
    fn whisper(&mut self, who: &str) -> String { let l = wants(self.d.game, who); self.line(&l); self.id(who) }
    fn id(&self, who: &str) -> String { self.d.book.offers.iter().rev().find(|o| o.who == who).unwrap_or_else(|| panic!("no offer of {who}")).id.clone() }
    fn wait(&mut self, ms: i64) {
        let end = self.h.now + ms;
        // As the app does: only when it's due.
        while let Some(t) = self.d.due().filter(|t| *t <= end) { self.h.now = t.max(self.h.now); self.d.tick(&mut self.h); assert!(self.d.due().is_none_or(|n| n > self.h.now), "it would tick without end") }
        self.h.now = end;
    }
    fn press(&mut self, what: &str) { self.wait(600); self.d.key(what, &mut self.h) }
    fn reply(&mut self, id: &str, r: Reply) { self.wait(600); self.d.reply(id, r, &mut self.h) }
    fn drop_last(&mut self) { let n = self.h.chat.len() as u32; self.d.dropped(n, Unsent::Away, &mut self.h) }
    fn offer(&self, id: &str) -> &Offer { self.d.book.get(id).unwrap() }
    fn close(&mut self, id: &str) { let l = self.d.lines().into_iter().find(|l| l.key == id).expect("its line is up"); self.d.line_closed(id, &l.text, &mut self.h) }
    fn said(&self) -> Vec<String> { self.d.lines().into_iter().map(|l| l.text).collect() }
    fn in_history(&self, id: &str) -> bool { self.d.history.get(id).is_some_and(|o| o.reopened_at.is_none() && o.removed_at.is_none()) }
}

#[test]
fn one_key_walks_a_sale() {
    for g in BOTH {
        let mut p = play(g);
        let first = p.whisper("Kaltenhalt");
        assert!(p.said()[0].starts_with("Kaltenhalt: Tabula Rasa"), "{:?}", p.said());
        assert_eq!((p.d.count(), p.h.pings, p.d.in_dock()), (1, 1, true));
        p.wait(1000);
        p.whisper("Second");
        // The newer one is in front until you pick.
        p.d.pick(&first);
        p.press("step");
        assert_eq!(p.h.chat, ["/invite Kaltenhalt"]);
        // A double press is one.
        p.d.key("step", &mut p.h);
        assert_eq!(p.h.chat.len(), 1);
        p.line(": Kaltenhalt has joined the area.");
        assert!(p.d.someone_here());
        p.press("step");
        p.line(": Trade accepted.");
        assert_eq!((p.h.sold.len(), p.h.sold[0].league.as_str()), (1, "Mirage"));
        assert_eq!(p.h.sold[0].chaos, Some(if g == Game::Poe2 { 50. } else { 5. }));
        p.press("step");
        p.press("step");
        assert_eq!(p.h.chat, ["/invite Kaltenhalt", "/tradewith Kaltenhalt", "@Kaltenhalt Thanks, have fun!", "/kick Kaltenhalt"]);
        p.press("busy");
        assert!(p.h.chat.last().unwrap().starts_with("@Second Busy right now"));
        // A sale is in the log, not in the history.
        assert!(p.h.saved.is_empty(), "{:?}", p.h.saved);
    }
}

#[test]
fn a_dropped_line_leaves_its_step() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Kaltenhalt");
        p.reply(&id, Reply::Step(Step::Invite));
        p.drop_last();
        assert_eq!(p.offer(&id).state(Step::Invite), StepState::Now);
        assert_eq!(p.d.unsent(&id), Some("Not sent: the game wasn't in front. Try again"));
        assert!(p.said().iter().any(|l| l == "Your message to Kaltenhalt wasn't sent: the game wasn't in front"));
        assert_eq!(p.h.chat.len(), 1, "nothing goes out by itself");
        // At once: no waiting after one that didn't go.
        p.d.reply(&id, Reply::Step(Step::Invite), &mut p.h);
        assert_eq!((p.h.chat.len(), p.d.unsent(&id)), (2, None));
        assert!(!p.said().iter().any(|l| l.contains("wasn't sent")));
        // Another tool's line is no news.
        p.d.dropped(77, Unsent::Away, &mut p.h);
        assert_eq!(p.offer(&id).state(Step::Invite), StepState::Done);
        // One that closed the offer: open again, and out of the history.
        p.reply(&id, Reply::Sold);
        assert!(p.in_history(&id));
        p.drop_last();
        assert!(p.offer(&id).is_open() && !p.in_history(&id) && p.d.unsent(&id).is_some());
        assert_eq!(p.h.saved.last().unwrap(), &("delete", id.clone()));
        assert_eq!((p.offer(&id).state(Step::Trade), p.d.front().map(|o| o.id.as_str())), (StepState::Now, Some(id.as_str())));
        // It moved on by itself: nothing left to say.
        p.line(": Kaltenhalt has joined the area.");
        assert_eq!(p.d.unsent(&id), None);
    }
}

#[test]
fn an_earlier_line_of_an_offer_that_closed_is_said_and_it_stays_closed() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Kaltenhalt");
        p.reply(&id, Reply::Step(Step::Invite));
        p.reply(&id, Reply::Sold);
        let saves = p.h.saved.len();
        p.d.dropped(1, Unsent::Away, &mut p.h);
        assert!(!p.offer(&id).is_open() && p.in_history(&id));
        assert!(p.said().iter().any(|l| l.starts_with("A message to Kaltenhalt wasn't sent")));
        assert!(p.h.saved.len() <= saves + 1);
        // Closed by hand: no news.
        let id = p.whisper("Other");
        p.reply(&id, Reply::Step(Step::Invite));
        p.d.dismiss(&id, &mut p.h);
        p.drop_last();
        assert!(!p.said().iter().any(|l| l.contains("Other")));
    }
}

#[test]
fn rows_open_and_close() {
    for g in BOTH {
        let mut p = play(g);
        let one = p.whisper("One");
        p.wait(1000);
        let two = p.whisper("Two");
        let front = |p: &Play| p.d.front().map(|o| o.id.clone());
        // The newest.
        assert_eq!(front(&p), Some(two.clone()));
        p.d.pick(&one);
        assert_eq!(front(&p), Some(one.clone()));
        p.d.pick(&two);
        // The key answers the one you see, and leaves it in front.
        p.press("step");
        assert_eq!((p.h.chat.last().unwrap().as_str(), front(&p)), ("/invite Two", Some(two.clone())));
        // It goes: the front one is open.
        p.d.dismiss(&two, &mut p.h);
        assert_eq!(front(&p), Some(one.clone()));
        // Closed stays on screen a moment, with a way back to where it was.
        assert!(p.d.shown().iter().any(|o| o.id == two));
        p.d.reopen(&two, &mut p.h);
        assert_eq!((front(&p), p.d.count()), (Some(two.clone()), 2));
        // All closed by hand: the next that comes opens by itself.
        p.d.clear_all(&mut p.h);
        let three = p.whisper("Three");
        assert_eq!(front(&p), Some(three));
    }
}

#[test]
fn the_newest_whisper_is_in_front_but_never_under_the_mouse() {
    for g in BOTH {
        let mut p = play(g);
        let front = |p: &Play| p.d.front().map(|o| o.who.clone()).unwrap();
        let one = p.whisper("One");
        p.wait(1000);
        // Picked before: news goes first all the same.
        p.d.pick(&one);
        p.whisper("Two");
        assert_eq!(front(&p), "Two");
        // With the card open the lit button stays that buyer's.
        p.d.card(true);
        p.wait(1000);
        p.whisper("Three");
        assert_eq!(front(&p), "Two");
        p.press("step");
        assert_eq!(p.h.chat.last().unwrap(), "/invite Two");
        p.d.card(false);
        assert_eq!(front(&p), "Three");
        // Who stands in your hideout waits for you.
        p.line(": One has joined the area.");
        assert_eq!(front(&p), "One");
    }
}
#[test]
fn buyers_of_one_item_share_a_card_and_hear_that_it_is_sold() {
    for g in BOTH {
        let mut p = play(g);
        let one = p.whisper("One");
        let two = p.whisper("Two");
        assert_eq!(p.offer(&one).card(), p.offer(&two).card());
        p.d.pick(&two);
        p.press("step");
        p.line(": Two has joined the area.");
        p.line(": Trade accepted.");
        assert!(!p.d.is_sold(p.offer(&two)) && p.d.is_sold(p.offer(&one)));
        p.press("step");
        p.press("step");
        // The other one is next, and gets an answer instead of an invite.
        assert_eq!((p.d.front().map(|o| o.id.clone()), p.d.answer(p.offer(&one))), (Some(one.clone()), Some(Reply::Sold)));
        p.press("step");
        assert!(p.h.chat.last().unwrap().starts_with("@One Sorry, "), "{:?}", p.h.chat);
        assert_eq!(p.d.count(), 0);
        // Much later the same words mean another one of it.
        p.wait(200_000);
        let three = p.whisper("Three");
        assert!(!p.d.is_sold(p.offer(&three)));
    }
}

#[test]
fn a_wrong_price_closes_the_offer_and_all_of_an_item_go_at_once() {
    for g in BOTH {
        let mut p = play(g);
        let one = p.whisper("One");
        p.reply(&one, Reply::Wrong);
        assert_eq!((p.h.chat.last().unwrap().as_str(), p.d.count()), ("@One Sorry, that price was a mistake.", 0));
        let ids = [p.whisper("Two"), p.whisper("Three")];
        p.d.dismiss_all(&ids, &mut p.h);
        assert_eq!(p.d.count(), 0);
        let n = p.d.note().unwrap().n;
        p.d.undo(n, &mut p.h);
        assert_eq!(p.d.count(), 2);
    }
}

#[test]
fn a_purchase_has_a_trade_before_the_thanks() {
    for g in BOTH {
        let mut p = play(g);
        let l = wants(g, "Seller").replace("@From", "@To");
        p.line(&l);
        for _ in 0..3 { p.press("step") }
        assert_eq!(p.h.chat, ["/hideout Seller", "/tradewith Seller", "@Seller Thanks!"]);
        assert_eq!(p.d.count(), 0);
    }
}

#[test]
fn the_dock_line_counts_down_and_leaves_a_mark() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Kaltenhalt");
        assert_eq!(p.d.lines()[0].stays, Stays::Until(T + 30_000));
        assert!(!p.d.unseen());
        p.wait(29_000);
        assert_eq!(p.said().len(), 1);
        p.wait(2000);
        assert_eq!((p.said().len(), p.d.in_dock(), p.d.unseen()), (0, true, true));
        // Opening the card is looking.
        p.d.card(true);
        assert!(!p.d.unseen());
        p.d.card(false);
        assert!(!p.d.unseen());
        // One seen as it came leaves none.
        p.d.card(true);
        p.whisper("Second");
        p.d.card(false);
        p.wait(31_000);
        assert!(!p.d.unseen() && p.d.count() == 2);
        // Nothing for half an hour: they run out, and nothing is left to wait for.
        p.wait(OPEN_FOR + CLOSED_FOR + 5000);
        assert_eq!((p.d.in_dock(), p.d.due(), p.d.count()), (false, None, 0));
        assert!(p.in_history(&id));
    }
}

#[test]
fn each_buyer_has_a_line_the_last_on_top() {
    for g in BOTH {
        let mut p = play(g);
        let one = p.whisper("One");
        p.wait(1000);
        let two = p.whisper("Two");
        let keys = |p: &Play| p.d.lines().into_iter().map(|l| l.key).collect::<Vec<_>>();
        assert_eq!(keys(&p), [one.clone(), two.clone()]);
        // Skipped to the other: that one is on top.
        p.press("skip");
        assert_eq!((p.d.front().unwrap().id.clone(), keys(&p).last().cloned()), (one.clone(), Some(one.clone())));
        p.press("skip");
        assert_eq!(keys(&p).last(), Some(&two));
        // Their x: with the last of them it's over, and unseen ones say so.
        p.close(&one);
        assert_eq!(keys(&p), [two.clone()]);
        assert!(!p.d.unseen());
        p.close(&two);
        assert!(keys(&p).is_empty() && p.d.unseen());
        // The line is over: a skip says who's next in one of its own.
        p.press("skip");
        assert!(p.said()[0].starts_with("Next: "), "{:?}", p.said());
        p.wait(3000);
        assert!(p.said().is_empty());
        for id in [&one, &two] { p.d.dismiss(id, &mut p.h) }
        p.d.reopen(&one, &mut p.h);
        assert_eq!(keys(&p), [one.clone()]);
    }
}

#[test]
fn a_new_buyer_doesnt_bring_back_a_line_that_was_over() {
    for g in BOTH {
        let mut p = play(g);
        let one = p.whisper("One");
        p.wait(20_000);
        let two = p.whisper("Two");
        let lines = |p: &Play| p.d.lines().into_iter().map(|l| (l.key, l.stays)).collect::<Vec<_>>();
        assert_eq!(lines(&p), [(one.clone(), Stays::Until(T + 30_000)), (two.clone(), Stays::Until(T + 50_000))], "each its own time");
        p.wait(11_000);
        assert_eq!(lines(&p), [(two.clone(), Stays::Until(T + 50_000))]);
        p.wait(20_000);
        assert!(lines(&p).is_empty());
        let three = p.whisper("Three");
        assert_eq!((lines(&p), p.d.count()), (vec![(three.clone(), Stays::Until(T + 81_000))], 3));
        // An answer to one that is up keeps that one; to one that was over, nothing comes back.
        p.d.pick(&three);
        p.press("step");
        p.reply(&one, Reply::Step(Step::Invite));
        assert_eq!(lines(&p), [(three, Stays::Until(T + 81_600))]);
    }
}

#[test]
fn after_a_restart_open_offers_are_back_without_a_sound() {
    for g in BOTH {
        let mut p = play(g);
        let old: Vec<(String, i64)> = [(wants(g, "Kaltenhalt"), T - 60_000), (wants(g, "TooOld"), T - REPLAY - 1000), ("nothing".into(), T - 500)].into_iter().map(|(l, at)| (format!("{}{l}", stamp(at)), at)).collect();
        let mut again = Desk::new(g, p.d.set.clone());
        again.loaded(vec![], &mut p.h);
        again.read_back(old.iter().map(|(l, at)| (l.as_str(), *at)), &mut p.h);
        p.d = again;
        assert_eq!((p.said().len(), p.d.count(), p.h.pings), (1, 1, 0));
        // Another read of the log later doesn't bring its line back.
        p.wait(31_000);
        p.d.read_back(old.iter().map(|(l, at)| (l.as_str(), *at)), &mut p.h);
        assert_eq!((p.said().len(), p.d.count()), (0, 1), "the same lines again are the same offer");
        // Written while the app ran and nobody listened: news.
        let l = format!("{}{}", stamp(p.h.now), wants(g, "Missed"));
        let at = p.h.now - 2000;
        p.d.read_back([(l.as_str(), at)], &mut p.h);
        assert_eq!((p.h.pings, p.said().len()), (1, 1), "only its own line");
    }
}

#[test]
fn what_was_closed_or_sold_before_a_restart_isnt_open_again() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Closed");
        p.d.dismiss(&id, &mut p.h);
        p.wait(1000);
        p.whisper("Buyer");
        p.line(": Buyer has joined the area.");
        p.line(": Trade accepted.");
        let (closed, sale) = (p.d.history.get(&id).unwrap().clone(), p.h.sold[0].clone());
        let at = T;
        let lines = [(wants(g, "Closed"), at), (wants(g, "Buyer"), at + 1000), (": Buyer has joined the area.".into(), at + 1000), (": Trade accepted.".into(), at + 1000)].map(|(l, at)| (format!("{}{l}", stamp(at)), at));
        let mut d = Desk::new(g, p.d.set.clone());
        d.loaded(vec![closed], &mut p.h);
        d.sales_loaded(vec![sale]);
        d.read_back(lines.iter().map(|(l, at)| (l.as_str(), *at)), &mut p.h);
        assert_eq!((d.count(), d.sales.len(), p.h.sold.len(), p.h.pings), (0, 1, 1, 2), "{:?}", d.book.offers);
    }
}

#[test]
fn one_opened_again_before_a_restart_comes_back_however_old() {
    for g in BOTH {
        let mut p = play(g);
        let old = |who: &str, reopened: Option<i64>| -> Offer {
            let at = T - 3 * 86_400_000;
            let mut o = json!({ "id": format!("old-{who}"), "dir": "sell", "who": who, "body": "x", "item": "Doedre's Damning, Paua Ring", "qty": 1, "bulk": false, "price": { "amount": 10, "currency": "Chaos Orb" }, "league": "L", "tab": null, "note": "",
                "at": at, "lastAt": at, "repeats": 0, "step": 0, "inArea": false, "traded": false, "offline": false, "messages": [], "skippedAt": null, "actedAt": null, "closedAt": at + 60_000, "closed": "dismissed" });
            if let Some(r) = reopened { o["reopenedAt"] = r.into() }
            serde_json::from_value(o).unwrap()
        };
        p.d.loaded(vec![old("Open", Some(T - 60_000)), old("LongAgo", Some(T - OPEN_FOR - 1)), old("Closed", None)], &mut p.h);
        p.d.read_back([], &mut p.h);
        assert_eq!((p.d.count(), p.d.front().unwrap().who.as_str()), (1, "Open"));
        assert_eq!(p.d.older().iter().map(|o| o.who.as_str()).collect::<HashSet<_>>(), HashSet::from(["LongAgo", "Closed"]));
        p.d.reopen("old-Closed", &mut p.h);
        assert_eq!((p.d.count(), p.d.older().len()), (2, 1));
    }
}

#[test]
fn removed_ones_come_back_with_one_undo() {
    for g in BOTH {
        let mut p = play(g);
        let ids: Vec<String> = ["One", "Two", "Three"].iter().map(|w| { p.wait(10); p.whisper(w) }).collect();
        p.d.window(true, true);
        p.d.clear_all(&mut p.h);
        let n = p.d.note().unwrap();
        assert_eq!((n.text.as_str(), n.has_undo()), ("Cleared 3 offers", true));
        p.wait(CLOSED_FOR + 1000);
        assert_eq!(p.d.older().len(), 3);
        for id in &ids[..2] { p.d.remove(id, &mut p.h) }
        assert_eq!((p.d.older().len(), p.d.note().unwrap().text.as_str()), (1, "Removed 2 offers from History"));
        let n = p.d.note().unwrap().n;
        // The time of the note before is over: not this one's.
        p.d.note_over(n - 1);
        p.d.undo(n, &mut p.h);
        assert_eq!((p.d.older().len(), p.d.note()), (3, None));
        p.d.undo(n, &mut p.h);
        // Long after another: its own undo.
        p.d.remove(&ids[0], &mut p.h);
        p.wait(6000);
        p.d.remove(&ids[1], &mut p.h);
        let n = p.d.note().unwrap();
        assert!(n.text.starts_with("Removed Tabula Rasa"), "{}", n.text);
        let n = n.n;
        p.d.undo(n, &mut p.h);
        assert_eq!(p.d.older().len(), 2);
    }
}

#[test]
fn marked_as_sold_and_the_log_undone() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Kaltenhalt");
        p.d.traded(&id, &mut p.h);
        p.d.traded(&id, &mut p.h);
        assert_eq!((p.h.sold.len(), p.d.sales.len()), (1, 1));
        // Remembered, but the history doesn't show it.
        assert_eq!((p.h.saved.len(), p.d.older().len()), (1, 0));
        let sale = p.d.sales[0].id.clone();
        p.d.remove_sale(&sale, &mut p.h);
        assert_eq!((p.h.unsold.clone(), p.d.sales.len()), (vec![sale], 0));
        let n = p.d.note().unwrap().n;
        p.d.undo(n, &mut p.h);
        assert_eq!((p.d.sales.len(), p.h.sold.len()), (1, 2));
        assert_eq!((p.d.league_sales("Mirage").len(), p.d.league_sales("Other").len()), (1, 0));
    }
}

#[test]
fn a_disk_that_wont_take_it_isnt_asked_without_end() {
    let mut p = play(Game::Poe1);
    p.h.disk_full = true;
    let one = p.whisper("One");
    p.d.dismiss(&one, &mut p.h);
    for s in std::mem::take(&mut p.h.failed) { p.d.history.failed(s) }
    let saves = p.h.saved.len();
    for _ in 0..5 { p.line("#Spammer: hi"); p.wait(1000) }
    assert_eq!(p.h.saved.len(), saves);
    // With the next that closes it is tried again.
    p.h.disk_full = false;
    let two = p.whisper("Two");
    p.d.dismiss(&two, &mut p.h);
    assert_eq!(p.h.saved[saves..].iter().map(|s| s.1.as_str()).collect::<HashSet<_>>(), HashSet::from(["One", "Two"]));
}

#[test]
fn whispers_you_send_only_when_you_track_them() {
    for g in BOTH {
        for on in [true, false] {
            let mut p = play_with(g, json!({ "trackBuying": on }));
            let l = wants(g, "Ozzy").replace("@From <GLD>", "@To");
            p.line(&l);
            assert_eq!((p.d.shown().len(), p.d.count(), p.h.pings), (on as usize, 0, 0));
        }
    }
}

#[test]
fn an_offer_whose_line_you_closed_isnt_lost_when_the_other_ends() {
    for g in BOTH {
        let mut p = play_with(g, json!({ "bubbleSeconds": 0 }));
        let one = p.whisper("One");
        p.wait(1000);
        let two = p.whisper("Two");
        p.close(&one);
        p.d.dismiss(&two, &mut p.h);
        assert_eq!((p.said().len(), p.d.unseen(), p.d.count()), (0, true, 1));
        // Closed and opened again, it has its line back.
        p.d.dismiss(&one, &mut p.h);
        p.d.reopen(&one, &mut p.h);
        assert_eq!(p.said().len(), 1);
    }
}

#[test]
fn any_time_the_settings_hold_is_taken() {
    for (seconds, stays) in [(json!(0.5), Stays::Until(T + 500)), (json!(-3), Stays::Listed), (json!(1e18), Stays::Until(T + 7 * 86_400_000)), (Value::Null, Stays::Until(T + 30_000))] {
        let mut p = play_with(Game::Poe1, json!({ "bubbleSeconds": seconds }));
        p.whisper("Kaltenhalt");
        assert_eq!(p.d.lines()[0].stays, stays);
    }
}

/// Today it would come back in the history as one that wasn't traded.
#[test]
fn one_opened_again_and_traded_leaves_the_history() {
    for g in BOTH {
        let mut p = play(g);
        let id = p.whisper("Kaltenhalt");
        p.d.dismiss(&id, &mut p.h);
        assert!(p.in_history(&id));
        p.wait(1000);
        p.d.reopen(&id, &mut p.h);
        p.reply(&id, Reply::Step(Step::Invite));
        p.line(": Kaltenhalt has joined the area.");
        p.line(": Trade accepted.");
        assert_eq!((p.h.sold.len(), p.h.saved.last()), (1, Some(&("delete", id.clone()))));
        assert!(p.d.history.get(&id).is_none());
    }
}

/// Today's dock knows a closed line by its text too: the same buyer with another price is news.
#[test]
fn a_closed_line_comes_back_with_another_price() {
    for g in BOTH {
        for stay in [0, 30] {
            let mut p = play_with(g, json!({ "bubbleSeconds": stay }));
            let one = p.whisper("One");
            p.wait(1000);
            let two = p.whisper("Two");
            let was = p.said()[0].clone();
            p.close(&one);
            // Asked again as before: still closed.
            p.whisper("One");
            assert_eq!((p.said().len(), p.d.count()), (1, 2));
            let (paid, pays) = if g == Game::Poe2 { ("5 exalted", "7 divine") } else { ("5 chaos", "7 divine") };
            p.line(&wants(g, "One").replace(paid, pays));
            assert_eq!(p.id("One"), one, "the same offer");
            let now = p.said().into_iter().find(|l| l.starts_with("One: ")).expect("its line is back");
            assert!(now != was && now.contains('7'), "{now}");
            // A close of what it said before, on its way meanwhile, isn't one of this.
            p.d.line_closed(&one, &was, &mut p.h);
            assert_eq!(p.said().len(), 2);
            assert_eq!(p.h.pings, 3, "with its sound");
            // Closed too, and the first price again: that is news as well.
            p.close(&one);
            assert_eq!(p.said().len(), 1);
            p.wait(1000);
            p.whisper("One");
            assert!(p.said().contains(&was) && p.h.pings == 4, "{:?}", p.said());
            // In its line you see the price change: no sound.
            p.line(&wants(g, "One").replace(paid, "9 divine"));
            assert!(p.said().iter().any(|l| l.contains('9')) && p.h.pings == 4);
            // The only one up, closed: the same again is nothing new, another price is.
            p.d.dismiss(&two, &mut p.h);
            p.close(&one);
            assert!(p.said().is_empty() && p.d.unseen());
            p.wait(1000);
            p.line(&wants(g, "One").replace(paid, "9 divine"));
            assert!(p.said().is_empty() && p.h.pings == 4);
            p.line(&wants(g, "One").replace(paid, "8 divine"));
            assert!(p.said().len() == 1 && p.said()[0].contains('8') && p.h.pings == 5, "{:?}", p.said());
            // Closed, it stays so when another comes.
            p.close(&one);
            p.whisper("Three");
            assert!(p.said().len() == 1 && p.said()[0].starts_with("Three: "), "{:?}", p.said());
        }
    }
}
#[test]
fn a_time_of_zero_keeps_the_lines_as_long_as_offers_are_open() {
    let mut p = play_with(Game::Poe2, json!({ "bubbleSeconds": 0, "ping": false }));
    let id = p.whisper("Kaltenhalt");
    assert_eq!((p.d.lines()[0].stays, p.h.pings), (Stays::Listed, 0));
    p.wait(20 * 60_000);
    assert_eq!(p.said().len(), 1);
    p.d.dismiss(&id, &mut p.h);
    assert!(p.said().is_empty());
}
