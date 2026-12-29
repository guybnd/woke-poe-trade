//! What's new's Show me (WidgetLootFilter.vue's useGoto): the page each line's
//! spot is on, and what flashes there.
use crate::find::{self, Place};
use crate::names;
use crate::nav::{Focus, Gear, Loot, Nav, Tab};
use gpui::Context;
use woke_loot::cats::Kind;
use woke_loot::currency;
use woke_loot::tuning::Game;

/// Flashed where a Loot page opened a section or an item.
pub const FOCUS: &str = "focus";
pub const EXTRA: &str = "base-extra";

#[derive(Debug, Clone, PartialEq)]
pub enum Where { Here, At(Place), Gear(Gear) }

/// A spot's page, and the mark on it that flashes. None: no spot of ours.
pub fn of(spot: &str, game: Game) -> Option<(Where, &'static str)> {
    let poe2 = game == Game::Poe2;
    let tab = |t: Tab| (Where::At(Place::Tab(t)), "page");
    let loot = |tier: &str| {
        let to = find::place(currency::TYPE, tier, &[], None, &[], game);
        // A page this game doesn't have: what it has in its place.
        let to = match to {
            Some(Place::Loot(Loot::Priced(k), _)) if names::sections(k, poe2).is_none() => match k {
                Kind::Maps if poe2 => Place::Loot(Loot::Waystones, None),
                Kind::Flasks if poe2 => Place::Loot(Loot::Flasks, None),
                k => Place::Loot(Loot::Priced(k), None),
            },
            Some(Place::Loot(Loot::Recipes, _)) if poe2 => Place::Loot(Loot::Priced(Kind::Currency), None),
            // A section only the other game has: this page's first.
            Some(Place::Loot(Loot::Priced(k), Some(Focus::Section(c)))) => {
                let all = names::sections(k, poe2).unwrap_or_default();
                Place::Loot(Loot::Priced(k), all.iter().find(|s| s.cat == c).or(all.first()).map(|s| Focus::Section(s.cat)))
            }
            Some(p) => p,
            None => Place::Tab(Tab::Loot),
        };
        let at = if matches!(to, Place::Loot(_, Some(_))) { FOCUS } else { "page" };
        (Where::At(to), at)
    };
    Some(match spot {
        "filter-help" => (Where::Here, "help"),
        "editor-tabs" => (Where::Here, "tabs"),
        "editor-footer" => (Where::Here, "footer"),
        "noapp-copy" => (Where::Here, "offline"),
        "profiles" => (Where::Here, "profiles"),
        "loot-strictness" => (Where::At(Place::Tab(Tab::Loot)), "all"),
        "gear-ranks" => (Where::Gear(Gear::Ranks), "page"),
        "base-extra" => (Where::Gear(Gear::Ranks), EXTRA),
        "equip-tinctures" if !poe2 => (Where::Gear(Gear::Tinctures), "page"),
        "equip-tinctures" | "id-mods" | "rare-legend" | "gear-strictness" | "gear-special" => (Where::Gear(Gear::Rares), "page"),
        "loot-legend" => tab(Tab::Legend),
        "preview-steps" => tab(Tab::Preview),
        "price-review" | "price-log" => tab(Tab::Prices),
        "history" => tab(Tab::History),
        "loot-special" => loot("cat:sgveil:"),
        "loot-gold" => loot("cat:gold:"),
        "loot-levelling" => loot("levelling"),
        "loot-always" => (Where::At(Place::Loot(Loot::AlwaysOn, None)), "page"),
        "loot-flasks" => loot("cat:flasklife:"),
        "league-always" => loot("lgchron"),
        "boss-world" => loot("cat:uniqbossmix:"),
        "high-variance" => loot("cat:uniqvar:"),
        "map-normal-mode" => loot("cat:mapnormal:"),
        "map-looks" => loot("mapfloor"),
        "jewels-no-price" => loot("cat:jewplain:"),
        "exceptional-uniques" => loot("cat:uniqplain:"),
        "recipes-by-price" => loot("recipes"),
        "loot-chancing" => loot("chancing"),
        "loot-pin" => loot("cat:orbs:Regal Orb"),
        "own-lists" => loot("cat:orbs:Divine Orb"),
        "loot-kit" | "section-look" | "section-steps" | "section-ruler" | "loot-on" | "own-filter" | "palette" => loot("cat:orbs:Chaos Orb"),
        _ => return None,
    })
}
/// Goes there, as if you had picked it yourself.
pub fn go(n: &mut Nav, to: Where, mark: &str, cx: &mut Context<Nav>) {
    match to {
        Where::Here => {}
        Where::At(Place::Tab(t)) => n.pick_tab(t, cx),
        Where::At(Place::Search(k, name)) => { n.query = name.to_string().into(); n.pick(Loot::Priced(k), cx) }
        Where::At(Place::Loot(l, at)) => { n.focus = at; n.query = "".into(); n.pick(l, cx) }
        Where::Gear(g) => { if mark == EXTRA { n.focus = Some(Focus::ExtraScore) } n.pick_tab(Tab::Gear, cx); n.pick_gear(g, cx) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every spot a What's new line may name, from the page's own list.
    fn spots() -> Vec<&'static str> {
        let all = include_str!("../../../../../renderer/src/web/woke/tab-bar/goto-targets.ts");
        let line = all.lines().find(|l| l.trim_start().starts_with("'woke-loot-filter': { 'filter-help'")).unwrap();
        line.split("': 'editor'").filter_map(|p| p.rsplit('\'').next()).filter(|s| !s.contains('}')).collect()
    }
    #[test]
    fn every_spot_has_a_page_in_both_games() {
        assert!(spots().len() > 35, "{:?}", spots());
        for game in [Game::Poe1, Game::Poe2] {
            for s in spots() {
                let (to, _) = of(s, game).unwrap_or_else(|| panic!("{s} goes nowhere"));
                if let Where::At(Place::Loot(l, _)) = to {
                    assert_ne!(crate::rail::name_of(Tab::Loot, l, game == Game::Poe2), "Loot", "{s} in {game:?}: {l:?} isn't on the rail");
                }
            }
        }
    }
}
