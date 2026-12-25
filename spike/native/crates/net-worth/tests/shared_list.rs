//! What one of each thing counts at, against the shared price list
//! (woke_net::prices::list), which has no last read or saved days to go by.
mod common;
use common::*;
use woke_net::prices::book::{PriceBook, namespace_for_type};
use woke_net_worth::guard::{Guard, count, over_cap};
use woke_net_worth::item::{Item, Uniques};
use woke_net_worth::prefs::Prefs;
use woke_net_worth::price::{Prices, Saved};

#[test]
fn counts_as_the_shared_list_does() {
    let (mut same, mut held, mut days, mut other) = (0, 0, 0, vec![]);
    for poe2 in [false, true] {
        let uniques = Uniques::read(&data(poe2));
        for v in lines(if poe2 { "prices-poe2" } else { "prices-poe1" }) {
            let now = v["now"].as_f64().unwrap();
            let book = PriceBook::read(v["text"].as_str().unwrap().into(), "L", poe2, now).unwrap();
            let (saved, list) = (Saved::default(), book.list());
            let mut prices = Prices::new(&book, &uniques, &saved, &|_| None);
            // A Divine and a Chaos Orb are what the rest is counted in: never held.
            for i in list.items.iter().filter(|i| i.variant.is_empty() && !matches!(&*i.name, "Divine Orb" | "Chaos Orb")) {
                let frame = match namespace_for_type(&i.kind) { "DIVINATION_CARD" => 6, "ITEM" => 5, _ => continue };
                // The first of a name is the one a stash item is priced by.
                if list.items.iter().find(|x| x.name == i.name && x.variant.is_empty() && namespace_for_type(&x.kind) == namespace_for_type(&i.kind)).is_some_and(|x| !std::ptr::eq(x, i)) { continue }
                let item = Item { frame, type_line: i.name.to_string(), stack: 1., ..Item::default() };
                // PoE 2 counts poe.ninja's price as it is, and none over what a card's drop rate allows.
                let ours = if poe2 { prices.of(&item).filter(|p| !over_cap(p)).map(|p| p.chaos).filter(|c| *c > 0.) } else { count(&item, "k", &mut prices, &Prefs::default(), Guard { before: None, now: now as i64 }, false).map(|c| c.chaos).filter(|c| *c > 0.) };
                held += i.held.is_some() as usize;
                if ours == i.counted().filter(|c| *c > 0.) { same += 1 }
                // "Priced today only" counts from the first day the Divine Orb has here, from the first of its own page there.
                else if ours.is_none() || i.held.as_ref().is_some_and(|h| h.kind == "one-day") { days += 1; println!("another first day: poe2 {poe2} {} {}: ninja {} here {ours:?} list {:?}", i.kind, i.name, i.chaos, i.counted()) }
                else { other.push(format!("poe2 {poe2} {} {}: ninja {} here {ours:?} list {:?} ({:?})", i.kind, i.name, i.chaos, i.counted(), i.held.as_ref().map(|h| h.kind))) }
            }
        }
    }
    println!("{same} the same, {held} held, {days} by another first day");
    assert!(other.is_empty(), "{} differ:\n{}", other.len(), other[..other.len().min(25)].join("\n"));
}
