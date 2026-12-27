//! The skills PoE 2's items grant are lines of theirs to search as any other.
use crate::common;
use common::App;
use woke_search::{Search, world::World};

#[test]
fn a_skill_finds_the_uniques_and_the_base_that_grant_it() {
    let mut app = App::new("poe2");
    let world = World::new(app.search.world.data.clone(), &app.search.world.root);
    app.search = Search::new(world);
    let names = |q: &str| app.find(q).into_iter().flat_map(|s| s.entries).map(|e| e.name.to_string()).collect::<Vec<_>>();
    assert!(names("holyflame link").iter().any(|n| n == "The Hallowed Monarch"), "{:?}", names("holyflame link"));
    let said = |q: &str| format!("{:?}", app.cards(q));
    assert!(said("the hallowed monarch").contains("Grants Skill: Level (1-20) Holyflame Link"));
    assert!(said("akoyan spear").contains("Grants Skill: Spear Throw"));
}
