//! Answers: cards that lookups give for what was typed. Each kind is a function
//! in a list; the other tools' come from their own crates (`Offers`).
use crate::world::World;
use std::sync::Arc;
use woke_search_rows::{Card, Cx, Offers};

/// What it's asked for, and in what order the cards come.
pub struct Kind { pub id: &'static str, pub order: i32, pub look: fn(&World, &str, &Cx) -> Vec<Card> }

fn kinds(_poe2: bool) -> &'static [Kind] { &[] }

pub fn all(w: &World, typed: &str, cx: &Cx, offers: &[Arc<dyn Offers>]) -> Vec<Card> {
    enum One<'a> { Own(&'a Kind), Tool(&'a dyn Offers) }
    let mut list: Vec<(i32, &str, One)> = kinds(cx.poe2).iter().map(|k| (k.order, k.id, One::Own(k))).chain(offers.iter().map(|o| (o.order(), o.id(), One::Tool(&**o)))).collect();
    list.sort_by_key(|l| (l.0, l.1));
    list.iter().flat_map(|l| match &l.2 { One::Own(k) => (k.look)(w, typed, cx), One::Tool(o) => o.look_up(typed, cx) }).collect()
}
/// PoE 2's item cards for a name.
pub fn items(_w: &World, _typed: &str, _cx: &Cx) -> Vec<Card> { vec![] }
/// Things to try, in the empty box.
pub fn examples(_w: &World, _cx: &Cx) -> Vec<Card> { vec![] }
