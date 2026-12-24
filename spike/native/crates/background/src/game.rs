//! Which game a folder belongs to. Ported from main/src/woke/game.ts.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Poe1,
    Poe2,
}

impl Game {
    /// The install folder, and the folder under Documents\My Games.
    pub fn folder(self) -> &'static str {
        match self {
            Game::Poe1 => "Path of Exile",
            Game::Poe2 => "Path of Exile 2",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Game::Poe1 => "poe1",
            Game::Poe2 => "poe2",
        }
    }
    pub fn from_id(id: &str) -> Option<Game> {
        [Game::Poe1, Game::Poe2].into_iter().find(|g| g.id() == id)
    }
}

/// By a "Path of Exile 2" or "Path of Exile" folder in the path. None: a folder
/// of the player's own naming.
pub fn game_of_path(p: &str) -> Option<Game> {
    let has = |g: Game| p.split(['\\', '/']).any(|part| part.to_lowercase() == g.folder().to_lowercase());
    [Game::Poe2, Game::Poe1].into_iter().find(|&g| has(g))
}

/// Plainly the other game's (a folder of the player's own naming isn't).
pub fn is_other_games_path(p: &str, game: Game) -> bool {
    game_of_path(p).is_some_and(|g| g != game)
}

/// A log saved in settings for the other game reads as "find it".
pub fn path_for_game(p: Option<&str>, game: Game) -> &str {
    p.filter(|p| !is_other_games_path(p, game)).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paths of testing/main/game.test.ts.
    #[test]
    fn folders_tell_the_game() {
        assert_eq!(game_of_path("D:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt"), Some(Game::Poe2));
        assert_eq!(game_of_path("C:/Program Files (x86)/Grinding Gear Games/path of exile/logs/Client.txt"), Some(Game::Poe1));
        assert_eq!(game_of_path("D:\\Games\\PoE\\logs\\Client.txt"), None);
        assert_eq!(path_for_game(Some("D:\\Path of Exile\\logs\\Client.txt"), Game::Poe2), "");
        assert_eq!(path_for_game(Some("D:\\PoE\\Client.txt"), Game::Poe2), "D:\\PoE\\Client.txt");
        assert_eq!(path_for_game(None, Game::Poe1), "");
    }
}
