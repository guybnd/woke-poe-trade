//! Which sites an item has, their links, and what a key does while one is open
//! (item-lookup/lookup.ts, item-lookup/poe2/links.ts).
use regex::Regex;
use std::sync::LazyLock;
use woke_core::ParsedItem;
use woke_net::js::encode_uri_component;
use woke_settings::keys::key_id;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Site { Wiki, Poedb, Coe }
impl Site {
    pub const ALL: [Site; 3] = [Site::Wiki, Site::Poedb, Site::Coe];
    pub fn name(self) -> &'static str { match self { Site::Wiki => "Wiki", Site::Poedb => "poedb", Site::Coe => "Craft of Exile" } }
    /// Its key in the settings of Item info.
    pub fn key(self) -> &'static str { match self { Site::Wiki => "wikiKey", Site::Poedb => "poedbKey", Site::Coe => "craftOfExileKey" } }
    /// As today's page calls its tab.
    pub fn of_name(name: &str) -> Option<Site> { match name { "wiki" => Some(Site::Wiki), "poedb" => Some(Site::Poedb), "coe" => Some(Site::Coe), _ => None } }
    /// What its key copies the item for.
    pub fn target(self) -> &'static str { match self { Site::Wiki => "open-wiki", Site::Poedb => "open-poedb", Site::Coe => "open-craft-of-exile" } }
    pub fn of_target(target: &str) -> Option<Site> { Site::ALL.into_iter().find(|s| s.target() == target) }
}

/// What the pages of an item are found by.
#[derive(Clone, Debug, PartialEq)]
pub struct Named { pub name: String, pub ref_name: String, pub text: String, pub can_craft: bool }
impl Named {
    pub fn of(item: &ParsedItem, poe2: bool) -> Named { Named { name: item.info.name.clone(), ref_name: item.info.ref_name.clone(), text: item.raw_text.clone(), can_craft: can_craft(item, poe2) } }
    pub fn url(&self, site: Site, poe2: bool) -> String {
        let name = if poe2 { page_name(&self.ref_name) } else { &self.ref_name };
        match (site, poe2) {
            // 3.30 maps copy as plain "Map", with no area: the wiki's list of maps.
            (Site::Wiki, false) if name == "Map" => "https://www.poewiki.net/wiki/List_of_maps".into(),
            (Site::Wiki, _) => format!("https://www.{}.net/wiki/{}", if poe2 { "poe2wiki" } else { "poewiki" }, encode_uri_component(&name.replace(' ', "_"))),
            (Site::Poedb, _) => format!("https://{}.tw/us/{}", if poe2 { "poe2db" } else { "poedb" }, encode_uri_component(&name.replace('\'', "").replace(' ', "_"))),
            (Site::Coe, _) => format!("https://craftofexile.com/?game={}&eimport={}", if poe2 { "poe2" } else { "poe1" }, encode_uri_component(&self.text)),
        }
    }
    /// Craft of Exile can't do anything with a corrupted or mirrored item: it has a tab for one only
    /// when it was asked for by its key.
    pub fn sites(&self, opened: Option<Site>) -> &'static [Site] { if self.can_craft || opened == Some(Site::Coe) { &Site::ALL } else { &Site::ALL[..2] } }
}
/// "Waystone (Tier 14)" and "Uncut Skill Gem (Level 19)" have one page for every tier or level.
fn page_name(name: &str) -> &str {
    static END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" \((Tier|Level) [0-9]+\)$").unwrap());
    END.find(name).map_or(name, |m| &name[..m.start()])
}
/// What Craft of Exile's PoE 2 calculator takes: PoE 2's data marks gems, currency, omens and fragments craftable too.
const COE_POE2: [&str; 31] = [
    "Body Armour", "Helmet", "Gloves", "Boots", "Shield", "Buckler", "Focus", "Quiver", "Ring", "Amulet", "Belt", "Talisman", "Jewel", "Flask", "Charm",
    "One Hand Mace", "Two Hand Mace", "One Hand Axe", "Two Hand Axe", "One Hand Sword", "Two Hand Sword", "Dagger", "Flail", "Spear", "Sceptre", "Wand", "Staff", "Warstaff", "Bow", "Crossbow", "Map",
];
pub fn can_craft(item: &ParsedItem, poe2: bool) -> bool {
    let Some(c) = &item.info.craftable else { return false };
    let class = c.category.as_str();
    (!poe2 || class == "TowerAugment" || COE_POE2.contains(&class)) && !item.is_corrupted && !item.is_mirrored
}

/// An item the data doesn't know yet (new in a patch) still has a page, under the name on its
/// copy: a unique's own, a rare's base, a quality item's without "Superior". An identified magic
/// item's name has its affixes in it, so it has none. English copies only.
pub fn name_plate(text: &str) -> Option<Named> {
    static BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\r?\n--------").unwrap());
    static HIDDEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^Unidentified( \(Tier [0-9]+\))?\r?$").unwrap());
    let lines = |block: &str| block.split('\n').map(|l| plain(l.trim())).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    let mut blocks = BLOCK.split(text).map(lines);
    let mut plate = blocks.next()?;
    if plate.first().is_some_and(|l| l.starts_with("Item Class: ") && l.len() > 12) { plate.remove(0); }
    // PoE 2 puts "You cannot use this item..." under the rarity when the character can't, and the name in the next block.
    if plate.len() == 2 && plate[1].starts_with("You cannot use this item") { plate.truncate(1); plate.extend(blocks.next().unwrap_or_default()) }
    let rarity = plate.first()?.strip_prefix("Rarity: ").filter(|r| !r.is_empty())?;
    let name = plate.get(1)?;
    if rarity == "Magic" && !HIDDEN.is_match(text) { return None }
    let bare = |n: &str, of: &str| n.strip_prefix(of).unwrap_or(n).to_string();
    // PoE 2's Verisium gear reads "Exceptional Vaal Tower Shield": the base is the rest.
    let name = match (rarity, plate.get(2)) {
        ("Rare", Some(base)) => bare(base, "Exceptional "),
        ("Normal", _) => bare(&bare(name, "Superior "), "Exceptional "),
        _ => name.clone(),
    };
    Some(Named { ref_name: name.clone(), name, text: text.into(), can_craft: false })
}
/// The copy's markup, as the parser drops it: `<<set:..>>` goes, and an `<if:..>{..}` keeps its text.
fn plain(line: &str) -> String {
    static SET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<<set:.+?>>").unwrap());
    static IF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<(if:.+?|elif:.+?|else)>\{(.+?)\}").unwrap());
    if !line.contains('<') { return line.into() }
    let line = SET.replace_all(line, "");
    IF.replace_all(&line, |c: &regex::Captures| if c[1].starts_with("if:") { c[2].to_string() } else { String::new() }).into_owned()
}

// ---- its window ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tab { Site(Site), /** A saved page, opened from the list. */ Page, Bookmarks }
/// The keys that work while a page is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys { pub sites: [Option<String>; 3], pub bookmarks: Option<String> }
impl Keys {
    pub fn of(&self, tab: Tab) -> Option<&str> { match tab { Tab::Site(s) => self.sites[s as usize].as_deref(), Tab::Bookmarks => self.bookmarks.as_deref(), Tab::Page => None } }
    pub fn all(&self) -> Vec<String> { self.sites.iter().chain([&self.bookmarks]).flatten().cloned().collect() }
}
/// The page has the keyboard, so a key with no Ctrl or Alt would be taken from what is typed in it: such a one doesn't work there.
pub fn inner(key: &str) -> Option<String> {
    let f = key.strip_prefix('F').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    let held = ["Ctrl +", "Alt +"].iter().any(|m| key.starts_with(m) || key.contains(&format!("+ {m}")));
    (f || held).then(|| key.into())
}
/// One name for a key: the settings go by its place on the keyboard, our own windows hear what it types.
fn same(shortcut: &str) -> String {
    let id = key_id(shortcut);
    let (held, key) = id.rsplit_once(" + ").map_or(("", id.as_str()), |(h, k)| (h, k));
    let key = match key {
        "backquote" => "`", "minus" => "-", "equal" => "=", "bracketleft" => "[", "bracketright" => "]", "backslash" => "\\", "semicolon" => ";", "quote" => "'", "comma" => ",", "period" => ".", "slash" => "/",
        "numpadmultiply" => "*", "numpadsubtract" => "-", "numpaddecimal" => ".", "numpaddivide" => "/",
        k => k.strip_prefix("arrow").or(k.strip_prefix("numpad").filter(|n| n.len() == 1)).unwrap_or(k),
    };
    format!("{held} + {key}")
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pressed { /** This page, in the player's own browser. */ Out, To(Tab) }
/// The key of the tab you're on sends it to your browser; another's goes to that tab, if the item has it.
pub fn pressed(key: &str, now: Tab, sites: &[Site], keys: &Keys) -> Option<Pressed> {
    let key = same(key);
    let is = |t: Tab| keys.of(t).is_some_and(|k| same(k) == key);
    if is(now) { return (now != Tab::Bookmarks).then_some(Pressed::Out) }
    if is(Tab::Bookmarks) { return Some(Pressed::To(Tab::Bookmarks)) }
    sites.iter().map(|s| Tab::Site(*s)).find(|t| is(*t)).map(Pressed::To)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_key_by_its_place_and_by_what_it_types() {
        let keys = Keys { sites: [Some("Alt + Backquote".into()), Some("Ctrl + Alt + ArrowUp".into()), Some("Alt + Numpad1".into())], bookmarks: Some("F5".into()) };
        let to = |key: &str| pressed(key, Tab::Page, &Site::ALL, &keys);
        for (typed, named, tab) in [("Alt + `", "Alt + Backquote", Tab::Site(Site::Wiki)), ("Ctrl + Alt + up", "Ctrl + Alt + ArrowUp", Tab::Site(Site::Poedb)), ("Alt + 1", "Alt + Numpad1", Tab::Site(Site::Coe)), ("f5", "F5", Tab::Bookmarks)] {
            assert_eq!((to(typed), to(named)), (Some(Pressed::To(tab)), Some(Pressed::To(tab))), "{typed}");
        }
        assert_eq!((to("`"), to("Alt + up"), to("Shift + f5")), (None, None, None));
        assert_eq!(pressed("Alt + `", Tab::Site(Site::Wiki), &Site::ALL, &keys), Some(Pressed::Out));
    }
}
