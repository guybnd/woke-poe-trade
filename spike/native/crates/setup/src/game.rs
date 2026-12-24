//! Which game the app is for. Ported from main/src/woke/game.ts.
pub use woke_settings::Game;

pub fn id(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "poe1",
        Game::Poe2 => "poe2",
    }
}
pub fn of_id(id: &str) -> Option<Game> {
    match id {
        "poe1" => Some(Game::Poe1),
        "poe2" => Some(Game::Poe2),
        _ => None,
    }
}

/// The install folder, the folder under Documents\My Games, and the exact
/// title of the game's window.
pub fn folder(game: Game) -> &'static str {
    match game {
        Game::Poe1 => "Path of Exile",
        Game::Poe2 => "Path of Exile 2",
    }
}
/// The game's own settings file, newest name first.
pub fn config_files(game: Game) -> &'static [&'static str] {
    match game {
        Game::Poe1 => &["production_Config.ini"],
        Game::Poe2 => &["poe2_production_Config.ini", "production_Config.ini"],
    }
}
pub fn steam_id(game: Game) -> u32 {
    match game {
        Game::Poe1 => 238960,
        Game::Poe2 => 2694490,
    }
}

/// Settings › Install: a game, or the one that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Auto,
    Fixed(Game),
}
impl Choice {
    pub fn id(self) -> &'static str {
        match self {
            Choice::Auto => "auto",
            Choice::Fixed(g) => id(g),
        }
    }
    pub fn of_id(id: &str) -> Option<Choice> {
        if id == "auto" { Some(Choice::Auto) } else { of_id(id).map(Choice::Fixed) }
    }
}

/// By a "Path of Exile 2" or "Path of Exile" folder in the path. None: a folder
/// of the player's own naming.
pub fn of_path(p: &str) -> Option<Game> {
    let has = |g: Game| p.split(['\\', '/']).any(|part| part.to_lowercase() == folder(g).to_lowercase());
    [Game::Poe2, Game::Poe1].into_iter().find(|&g| has(g))
}

/// A path saved for the other game reads as "find it" here.
pub fn path_for(p: Option<&str>, game: Game) -> &str {
    p.filter(|p| of_path(p).is_none_or(|g| g == game)).unwrap_or("")
}

/// The game for this start. A fixed choice wins; auto takes the running game,
/// the last one played when both or neither run.
pub fn pick(choice: Choice, running: &[Game], last: Option<Game>) -> Game {
    match (choice, running) {
        (Choice::Fixed(g), _) => g,
        (_, [one]) => *one,
        _ => last.unwrap_or(Game::Poe1),
    }
}

/// Setup is done or closed: the game to start again for, if the app isn't on it.
pub fn after_setup(finished: Option<Game>, choice: Choice, now: Game) -> Option<Game> {
    let game = finished.unwrap_or(match choice {
        Choice::Auto => now,
        Choice::Fixed(g) => g,
    });
    (game != now).then_some(game)
}
/// The window titles to look for, the first one first. `typed`: Settings ›
/// Look's own title, which stands for the game picked. Ported from
/// `windowTitleFor`; on Automatic both games are looked for, the last one
/// played first, and no restart is needed for the other.
pub fn titles(typed: &str, choice: Choice, last: Option<Game>) -> Vec<String> {
    let typed = typed.trim();
    if !typed.is_empty() && of_title(typed).is_none() {
        return vec![typed.into()];
    }
    match (choice, last) {
        (Choice::Fixed(g), _) => vec![folder(g).into()],
        (_, Some(Game::Poe2)) => vec![folder(Game::Poe2).into(), folder(Game::Poe1).into()],
        _ => vec![folder(Game::Poe1).into(), folder(Game::Poe2).into()],
    }
}
pub fn of_title(title: &str) -> Option<Game> {
    [Game::Poe1, Game::Poe2].into_iter().find(|&g| folder(g) == title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_looked_for() {
        let both = titles("Path of Exile", Choice::Auto, None);
        assert_eq!(both, ["Path of Exile", "Path of Exile 2"]);
        assert_eq!(titles(" ", Choice::Auto, Some(Game::Poe2)), ["Path of Exile 2", "Path of Exile"]);
        assert_eq!(titles("Path of Exile", Choice::Fixed(Game::Poe2), Some(Game::Poe1)), ["Path of Exile 2"]);
        assert_eq!(titles(" GeForce NOW ", Choice::Auto, None), ["GeForce NOW"]);
    }
}
