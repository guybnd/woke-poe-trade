//! Maps ring quieter than anything else on their step, and a volume you set stays.
use woke_loot::cats::Cat;
use woke_loot::compose::Config;
use woke_loot::look::full;
use woke_loot::style::Sound;
use woke_loot::tuning::Game;

#[test]
fn only_maps_are_quieter() {
    for game in [Game::Poe1, Game::Poe2] {
        let mut c = Config::fresh(game).presets.currency;
        let loud = |c: &_, cat| [2, 3, 4, 5].map(|s| full(s, cat, c, None, None, false).sound.flatten().map(|x| x.volume));
        assert_eq!(loud(&c, Cat::Mapblight), [126., 175., 210., 210.].map(Some));
        assert_eq!(loud(&c, Cat::Orbs), [180., 250., 300., 300.].map(Some));
        c.steps[3].sound = Some(Some(Sound { id: "3".into(), volume: 250. }));
        c.steps[4].sound = Some(None);
        assert_eq!(loud(&c, Cat::Mapblight), [Some(126.), Some(250.), None, Some(210.)]);
    }
}
