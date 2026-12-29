//! Each kind of item draws, with nothing broken on the way: a fault in a part would only show as its notice.
use super::*;
use gpui::IntoElement;
use std::sync::atomic::{AtomicU32, Ordering};

static FAULTS: AtomicU32 = AtomicU32::new(0);
fn fault(_: &mut gpui::Window, _: &mut gpui::App) -> gpui::AnyElement { FAULTS.fetch_add(1, Ordering::Relaxed); gpui::Empty.into_any_element() }

/// Each pseudo total opens into rows for all its mods, changes no search by it, and folds without a trace.
fn every_total_opens(o: &mut Open, name: &str) -> usize {
    use woke_price::actions;
    let ids: Vec<_> = o.panel.read_with(o.cx, |p, _| actions::rows(p.stats()).filter(|f| actions::is_total(f)).map(|f| (f.id, f.text.clone())).collect());
    let all = |o: &mut Open| o.panel.read_with(o.cx, |p, _| (crate::edits::ticks(p.stats()), p.body()));
    for (id, text) in &ids {
        let before = all(o);
        let open = o.panel.read_with(o.cx, |p, _| p.facts.of(*id).unfolded);
        if open.is_none() { println!("{name}: nothing to open in {text}"); continue }
        o.panel.update(o.cx, |p, cx| p.toggle_unfold(*id, cx));
        let now = all(o);
        assert!(now.0.len() > before.0.len() && now.1 == before.1, "{name}: {text}");
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.facts.of(*id).unfolded), Some(true), "{name}: {text}");
        o.cx.run_until_parked();
        o.panel.update(o.cx, |p, cx| p.toggle_unfold(*id, cx));
        assert_eq!(all(o), before, "{name}: {text}");
    }
    ids.len()
}

/// One of each kind of item.
fn every_item_draws(game: Game, names: &[&str], cx: &mut TestAppContext) {
    gpui::set_fault_view(fault);
    let mut totals = 0;
    for name in names {
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.cx.run_until_parked();
        for step in ["chart", "legacies"] { o.step(step) }
        totals += every_total_opens(&mut o, &format!("{game:?} {name}"));
    }
    assert!(totals > 0, "no total was opened");
    assert_eq!(FAULTS.load(Ordering::Relaxed), 0);
}

#[gpui::test]
fn every_item_draws_poe1(cx: &mut TestAppContext) {
    every_item_draws(Game::Poe1, &["rare-body-armour-tiers", "rare-ring", "unique-watchers-eye", "unique-belt-twice-corrupted", "rare-unid-gloves", "gem-transfigured", "map-rare-t16", "rare-cluster-large", "magic-flask", "currency-divine", "card-the-doctor", "beast-craicic-vassal"], cx)
}

#[gpui::test]
fn every_item_draws_poe2(cx: &mut TestAppContext) {
    every_item_draws(Game::Poe2, &["RareItem", "RareRingResLife", "UniqueItem", "UnidentifiedUnique", "SkillGemSockets", "WaystoneMagic", "RareTimeLostSapphire", "UniqueRelic", "CharmQuality", "TabletRareRemnant", "UniqueBriskwrapCorrupted3Sockets", "DjinnBarya"], cx)
}

/// Told where it will stand, a check isn't drawn a second time only to put it there.
#[gpui::test]
fn the_first_drawing_is_already_in_place(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
        // It fills the test's window.
        let told = std::rc::Rc::new(std::cell::Cell::new(None));
        let kept = told.clone();
        let o = open(game, &item(game, name), empty(), move |p, _| { p.frame.will_stand(0., 0., 1920.); kept.set(Some(p.frame.at.get())); p }, cx);
        let (told, untold) = (told.get().unwrap(), gpui::Bounds::default());
        o.panel.read_with(o.cx, |p, _| assert!(p.frame.stands_as_told(told) && !p.frame.stands_as_told(untold), "{game:?}: {told:?}, drawn at {:?}", p.frame.at.get()));
    }
}
