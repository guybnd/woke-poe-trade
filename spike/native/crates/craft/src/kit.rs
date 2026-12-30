//! The game's files Craft works with. They are read when its window or its key
//! first needs them, and let go when it's done.
use crate::anoint::{Recipe, recipes};
use crate::data::Extras;
use crate::emotions::{EmotionRow, emotion_rows};
use crate::item::{CraftItem, game_class};
use crate::pool::ModFile;
use crate::read::{Base, read_copy};
use crate::runes::{Rune, runes_for, socketables};
use crate::copy_text::{entry_text, unique_text};
use crate::setup::{CraftBase, CraftType, craft_bases, craft_types, item_class};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use woke_core::{BaseType, Game, GameData, Namespace, parse};
use woke_net::related::{made::{ModLines, unique_mods}, tips::Tips};

pub struct Kit {
    pub game: Game,
    root: PathBuf,
    data: GameData,
    file: ModFile,
    pub extras: Extras,
    pub bases: Arc<Vec<CraftBase>>,
    pub types: Arc<Vec<(&'static str, Vec<CraftType>)>>,
    socketables: Vec<BaseType>,
    recipes: OnceLock<Result<Arc<Vec<Recipe>>, String>>,
}

/// What an item's class and mod list bring to it, besides the mods.
#[derive(Clone, Default)]
pub struct Brings { pub runes: Arc<Vec<Rune>>, /** The corruption enchantments it can get. */ pub enchants: Arc<Vec<String>>, pub emotions: Arc<Vec<EmotionRow>> }

impl Kit {
    /// `root`: as `GameData::load` takes it.
    pub fn load(root: &Path, game: Game) -> Result<Kit, String> {
        let data = GameData::load(root, game).map_err(|e| e.to_string())?;
        let file = ModFile::load(&root.join("data"), game)?;
        let extras = Extras::load(&root.join("data"), game);
        let items: Vec<BaseType> = data.items("\"craftable\"", &[]).collect();
        let bases = craft_bases(&items, &file, &extras.stats);
        Ok(Kit {
            game, root: root.into(), types: craft_types(game, &bases).into(), bases: bases.into(), extras, file,
            socketables: if game == Game::Poe2 { socketables(&data) } else { vec![] },
            data, recipes: OnceLock::new(),
        })
    }
    /// Where the mods come from, and of when.
    pub fn source(&self) -> String { self.file.source() }
    /// An item as copied in the game; else why Craft can't work on it.
    pub fn read(&self, text: &str) -> Result<(CraftItem, Base), String> {
        let parsed = parse(&self.data, text).map_err(|_| "Couldn't read that item.")?;
        if parsed.is_unidentified { return Err("Identify it first: Craft needs its modifiers.".into()) }
        read_copy(text, &parsed, &self.file).map_err(|class| format!("No mod list for {} yet.", if class.is_empty() { "that item" } else { &class }))
    }
    /// What the Ctrl + Space search opens Craft on: a Normal base at item level 82, or a unique with its mods at typical rolls.
    pub fn entry(&self, info: &BaseType) -> Option<String> {
        if info.namespace != Namespace::Unique { return entry_text(info, &self.file, &self.extras.stats) }
        let base = self.data.items_by_ref(Namespace::Item, &info.unique.as_ref()?.base)?.first()?.clone();
        let tips = Tips::load(&self.root, &self.data);
        let mods = unique_mods(&self.data, &tips, info, None).unwrap_or(ModLines { base: String::new(), implicits: vec![], explicits: vec![] });
        Some(unique_text(&info.ref_name, &base.ref_name, &item_class(self.game, base.craftable.as_ref()?.category.as_str()), &mods.implicits, &mods.explicits))
    }
    /// A unique by its name, with its mods.
    pub fn unique(&self, name: &str) -> Option<(CraftItem, Base)> {
        let info = self.data.items_by_ref(Namespace::Unique, name)?.first()?.clone();
        self.read(&self.entry(&info)?).ok()
    }
    /// The uniques an Orb of Chance can make of an item: those with its base, or with any base of its class.
    pub fn chances(&self, item: &CraftItem, any: bool) -> Vec<String> {
        let of = |base: &str| self.base(base).map(|b| (&b.class, &b.category));
        let class = of(&item.base);
        self.extras.chances.iter().filter(|(_, base)| if any { class.is_some() && of(base) == class } else { *base == item.base }).map(|x| x.0.clone()).collect()
    }
    pub fn base(&self, name: &str) -> Option<&CraftBase> { self.bases.iter().find(|b| b.name == name) }
    /// The base of a unique's white item. A PoE 2 unique can be on a Runeforged or Runemastered
    /// base, which has no Normal item: then the plain one.
    pub fn white_base(&self, unique: &CraftItem) -> Option<&CraftBase> {
        let plain = ["Runeforged ", "Runemastered "].iter().find_map(|p| unique.base.strip_prefix(p)).unwrap_or(&unique.base);
        self.base(&unique.base).or_else(|| self.base(plain))
    }
    /// A white item of a base.
    pub fn white(&self, base: &CraftBase, level: i32) -> Result<(CraftItem, Base), String> { self.white_of(base, level, &[]) }
    /// With these influences on it.
    pub fn white_of(&self, base: &CraftBase, level: i32, influences: &[woke_core::parser::item::ItemInfluence]) -> Result<(CraftItem, Base), String> { self.read(&base.copy_of(level, influences)) }
    pub fn brings(&self, base: &Base) -> Brings {
        let (class, pool) = (&base.class, &base.pool);
        Brings {
            runes: if self.game == Game::Poe2 { runes_for(class, &self.socketables) } else { vec![] }.into(),
            enchants: self.extras.enchants(game_class(class), base.defences()).into(),
            emotions: self.extras.emotions.as_ref().map_or(vec![], |f| emotion_rows(f, pool)).into(),
        }
    }
    /// The anoints, read with the first amulet.
    pub fn recipes(&self) -> Result<Arc<Vec<Recipe>>, String> { self.recipes.get_or_init(|| recipes(&self.root, &self.data).map(Arc::new)).clone() }
}
