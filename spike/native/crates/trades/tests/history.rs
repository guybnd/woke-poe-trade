//! Removing offers from the history: renderer/test/woke/trade-history-remove.test.ts.
use woke_trades::{book::*, history::*, read::{Asked, Event}};

const NOW: i64 = 1_800_000_000_000;
fn closed_ago(id: &str, ms: i64) -> Offer {
    let mut b = Book::default();
    let asked = Asked { item: "Praxis, Paua Ring".into(), qty: 1., price: None, league: "Standard".into(), tab: None, note: String::new(), bulk: false };
    b.hear(&Event::Whisper { sent: false, who: "Ignithor".into(), body: "x".into(), asked: Some(asked) }, NOW - ms - 1000);
    let mut o = b.offers.remove(0);
    o.id = id.into();
    o.dismiss(NOW - ms);
    o
}
fn with(list: &[&Offer]) -> History {
    let mut h = History::default();
    h.loaded(list.iter().map(|o| (*o).clone()).collect(), NOW);
    h
}
fn ids(h: &History) -> Vec<&str> { h.all().map(|o| o.id.as_str()).collect() }

#[test]
fn deletes_one_a_restart_cant_read_back() {
    let old = closed_ago("old", REPLAY + 1000);
    let mut h = with(&[&old]);
    assert_eq!(h.discard(&old, NOW).what, What::Delete("old".into()));
    assert!(ids(&h).is_empty());
}
#[test]
fn keeps_one_it_could_unseen_and_still_closing_the_whisper() {
    let recent = closed_ago("recent", 60_000);
    let mut h = with(&[&recent]);
    let What::Keep(kept) = h.discard(&recent, NOW).what else { panic!() };
    assert_eq!((kept.removed_at, h.get("recent").unwrap().removed_at), (Some(NOW), Some(NOW)));
    assert!(h.closed_before(&recent));
    assert!(!h.closed_before(&Offer { at: NOW - 1000, ..recent.clone() }));
    // Undo, and opening it again, bring it back as it was.
    let hidden = h.get("recent").unwrap().clone();
    h.add(&hidden);
    assert_eq!(h.get("recent").unwrap().removed_at, None);
    h.discard(&recent, NOW);
    h.reopened("recent", NOW);
    assert_eq!((h.get("recent").unwrap().removed_at, h.get("recent").unwrap().reopened_at), (None, Some(NOW)));
    h.forget_reopened("recent");
    assert_eq!(h.get("recent").unwrap().reopened_at, None);
}
#[test]
fn clears_what_has_done_its_job() {
    let stale = Offer { removed_at: Some(NOW - REPLAY), ..closed_ago("stale", REPLAY + 1000) };
    let live = Offer { removed_at: Some(NOW - 60_000), ..closed_ago("live", 60_000) };
    let traded = Offer { traded: true, ..closed_ago("traded", REPLAY + 1000) };
    let mut h = History::default();
    let gone = h.loaded(vec![stale, live, traded], NOW);
    assert_eq!(gone.iter().map(|s| s.what.clone()).collect::<Vec<_>>(), [What::Delete("stale".into()), What::Delete("traded".into())]);
    assert_eq!(ids(&h), ["live"]);
}
#[test]
fn a_failed_save_puts_back_only_its_own_row() {
    let (a, b) = (closed_ago("a", REPLAY + 1000), closed_ago("b", REPLAY + 2000));
    let mut h = with(&[&a, &b]);
    let first = h.discard(&a, NOW);
    h.discard(&b, NOW);
    h.failed(first);
    assert_eq!(ids(&h), ["a"]);
    // One that couldn't be added isn't in the list, unless it changed since.
    let c = closed_ago("c", 5);
    let (one, two) = (h.add(&c), h.add(&c));
    h.failed(one);
    assert_eq!(ids(&h), ["c", "a"]);
    h.failed(two);
    assert_eq!(ids(&h), ["a"]);
}
#[test]
fn a_late_read_doesnt_bring_back_what_was_deleted_nor_undo_what_was_added() {
    let old = closed_ago("old", REPLAY + 1000);
    let mut h = with(&[&old]);
    h.discard(&old, NOW);
    let new = Offer { note: "new".into(), ..closed_ago("n", 10) };
    h.add(&new);
    h.loaded(vec![old, Offer { note: "file".into(), ..new.clone() }, closed_ago("z", 20)], NOW);
    assert_eq!(ids(&h), ["n", "z"]);
    assert_eq!(h.get("n").unwrap().note, "new");
}
#[test]
fn draws_the_line_at_the_restart_window() {
    assert!(closed_ago("x", REPLAY).may_return(NOW));
    assert!(!closed_ago("x", REPLAY + 1).may_return(NOW));
}
