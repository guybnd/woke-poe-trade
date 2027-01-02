//! What the player chose in Settings, as the price check needs it: the league,
//! how a search starts, and what shows. Read from the settings as saved, for
//! either game. See README.md for the lines that connect it.
use serde_json::{Map, Value, json};
use woke_net::prices::units::PriceUnit;
use woke_net::trade::leagues::Saved;
use woke_price::filters::{Collapse, FilterOrGroup, Options, StatFilter, magic_base::MagicBase, wanted::{Fractured, Kind, MOST, MOST_OF, Obvious, Start, choice, tick_key, was_total}};
use std::collections::BTreeMap;

/// As JavaScript's `if (v)`.
fn on(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}
fn text(v: &Value) -> Option<String> { v.as_str().filter(|s| !s.is_empty()).map(Into::into) }
fn texts(v: &Value) -> Option<Vec<String>> { Some(v.as_array()?.iter().filter_map(|s| s.as_str().map(Into::into)).collect()) }

/// Whose name a listing shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seller { No, Account, Character }
/// Which lines of the item say what they could have rolled, "(60-69)".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ranges { Always, Ticked, Off }

#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub merchant_only: bool,
    /// What listings are priced in; none for any currency.
    pub currency: Option<String>,
    pub collapse: Collapse,
    pub stock_filter: bool,
    /// How far around a roll a search looks, in %.
    pub stat_range: f64,
    pub start: Start,
    /// How many mods "Best" ticks.
    pub most: usize,
    /// What "Obvious" is about.
    pub obvious: Obvious,
    /// Which fractured mods a check starts with.
    pub fractured: Fractured,
    /// A check with listings searches again after a click.
    pub search_again: bool,
    /// New checks ask for items as corrupted or sanctified as theirs.
    pub like_mine: bool,
    pub magic_base: MagicBase,
    /// The groups ticked for "Per group", kept while another choice is on.
    pub magic_groups: Vec<String>,
    /// "Disenchant or sell" (PoE 1): on, and its line in dust per chaos.
    pub disenchant: (bool, f64),
    /// A check searches by itself: with the quick key, and with the one that stays open.
    pub auto_search: bool,
    pub auto_search_locked: bool,
    /// What poe.ninja prices is searched on a click only.
    pub ninja_first: bool,
    /// And its price comes on a small card in place of the window.
    pub ninja_card: bool,
    pub seller: Seller,
    /// Seconds added to each of the trade site's own waits.
    pub latency: f64,
    /// Marks your own listings.
    pub account: String,
    /// The check looks like the item's tooltip. Off only for who picked the classic look.
    pub tooltip_look: bool,
    /// And its lines, numbers and lights move.
    pub tooltip_moves: bool,
    /// Its mods say their tier without Alt too.
    pub tiers_always: bool,
    /// An item's tooltip has its Bonded modifiers without Alt too (PoE 2).
    pub bonded_always: bool,
    pub ranges: Ranges,
    /// Its lines stand closer together.
    pub tight: bool,
    /// How good the rolls behind a DPS or a defence are, and what runes in the empty sockets would make of it (PoE 2).
    pub roll_percent: bool,
    pub runes_added: bool,
    /// The gold box around the checked item.
    pub outline: bool,
    /// A rare with something ticked searches by itself too.
    pub rares_at_once: bool,
    /// The check closes once the site lets you travel to a seller.
    pub travel_shuts: bool,
    /// A letter over the check looks for a mod to add. Off: any key there goes back to the game.
    pub type_adds: bool,
    /// Unticks every mod, and ticks the best: while a check is open. None: taken off.
    pub tick_keys: [Option<String>; 2],
}

impl Choices {
    /// The price check stands still: its own "Animations", in the look that has the switch.
    pub fn stands_still(&self) -> bool { self.tooltip_look && !self.tooltip_moves }
    /// `settings`: all of them, as saved.
    pub fn read(settings: &Value, poe2: bool) -> Choices {
        let check = settings["widgets"].as_array().into_iter().flatten().find(|w| w["wmType"] == "price-check").unwrap_or(&Value::Null);
        // Saved by a version that didn't have the key yet: as a new player's.
        let or = |key: &str, new: bool| check.get(key).map_or(new, on);
        let magic = &check["wokeMagicBase"];
        Choices {
            merchant_only: or("merchantOnly", true),
            // Each game has its own.
            currency: text(if poe2 { &settings["woke"]["poe2"]["defaultCurrency"] } else { &check["defaultCurrency"] }),
            collapse: if check.get("collapseListings").is_none_or(|v| v == "api") { Collapse::Api } else { Collapse::App },
            stock_filter: or("activateStockFilter", false),
            stat_range: check["searchStatRange"].as_f64().unwrap_or(10.),
            start: match check["wokeRareAutoTick"].as_str() { Some("off") => Start::Nothing, Some("wanted") => Start::Best, _ => Start::Obvious },
            most: check["wokeBestMods"].as_f64().map(|n| n.round() as usize).filter(|n| MOST_OF.contains(n)).unwrap_or(MOST),
            obvious: {
                let mut o = Obvious::default();
                if let Some(t) = check["wokeObviousTier"].as_f64().filter(|t| [1., 2., 3.].contains(t)) { o.tier = t }
                for k in Kind::ALL { if let Some(on) = check["wokeObviousKinds"][k.id()].as_bool() { o.set(k, on) } }
                o
            },
            fractured: match check["wokeFracturedStart"].as_str() { Some("always") => Fractured::Always, Some("never") => Fractured::Never, _ => Fractured::Good },
            search_again: check["wokeSearchAgain"] == true,
            like_mine: check["wokeCorruptedStart"] == "mine",
            magic_base: match magic["mode"].as_str() {
                Some("always") => MagicBase::Always,
                Some("group") | None => MagicBase::Groups(texts(&magic["groups"]).unwrap_or_default()),
                Some(_) => MagicBase::Never,
            },
            magic_groups: texts(&magic["groups"]).unwrap_or_default(),
            disenchant: { let d = &settings["woke"]["disenchantVerdict"]; (on(&d["on"]), d["line"].as_f64().unwrap_or(5000.)) },
            auto_search: or("smartInitialSearch", true),
            auto_search_locked: or("lockedInitialSearch", true),
            ninja_first: check["wokeNinjaFirst"] != false,
            ninja_card: check["wokeNinjaFirst"] != false && check["wokeNinjaInstant"] != false,
            seller: match &check["showSeller"] { v if !on(v) => Seller::No, v if v == "ign" => Seller::Character, _ => Seller::Account },
            latency: check["apiLatencySeconds"].as_f64().unwrap_or(2.),
            account: settings["accountName"].as_str().unwrap_or("").into(),
            tooltip_look: check["wokeTooltipLook"] != false,
            tooltip_moves: check["wokeTooltipMoves"] != false,
            tiers_always: check["wokeTiersShown"] == true,
            bonded_always: check["wokeBondedShown"] == true,
            ranges: match check["wokeRollRanges"].as_str() { Some("ticked") => Ranges::Ticked, Some("off") => Ranges::Off, _ => Ranges::Always },
            tight: check["wokeTightLines"] == true,
            roll_percent: check["wokeRollPercent"] != false,
            runes_added: check["wokeRunesAdded"] != false,
            outline: check["showCursor"] != false,
            rares_at_once: check["wokeRaresAtOnce"] == true,
            travel_shuts: check["wokeTravelShuts"] == true,
            type_adds: check["wokeTypeAdds"] != false,
            tick_keys: woke_settings::keys::tick_keys(check),
        }
    }
    /// What a check starts with. `last`: the currency picked for the same
    /// item just before, which it keeps, "any" too.
    pub fn options(&self, league: &str, last: Option<Option<String>>) -> Options {
        Options {
            merchant_only: self.merchant_only,
            currency: last.unwrap_or_else(|| self.currency.clone()),
            collapse_listings: self.collapse,
            activate_stock_filter: self.stock_filter,
            search_stat_range: self.stat_range,
            start: self.start,
            most: self.most,
            obvious: self.obvious,
            fractured: self.fractured,
            like_mine: self.like_mine,
            magic_base: self.magic_base.clone(),
            map_search: true,
            ..Options::new(league)
        }
    }
}

/// "Next price checks, tick this mod": Always (true) or Never, by a row's kind
/// and stat. Both games share them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ticks(BTreeMap<String, bool>);
impl Ticks {
    pub fn read(settings: &Value) -> Ticks {
        let kept = settings["widgets"].as_array().into_iter().flatten().find(|w| w["wmType"] == "price-check").and_then(|w| w["wokeTickPrefs"].as_object());
        Ticks(kept.into_iter().flatten().filter(|(_, v)| on(v)).map(|(k, v)| (k.clone(), v != "off")).collect())
    }
    pub fn get(&self, row: &StatFilter) -> Option<bool> { choice(&self.0, row) }
    /// All of them, for `Options::ticks`.
    pub fn all(&self) -> BTreeMap<String, bool> { self.0.clone() }
    /// Remembers it in the settings, to be saved; None forgets.
    pub fn set(&mut self, settings: &mut Value, row: &StatFilter, choice: Option<bool>) {
        self.0.remove(&tick_key(row.tag.as_str(), row));
        // Or forgetting would bring the old one back.
        if was_total(row) { self.0.remove(&tick_key("pseudo", row)); }
        if let Some(on) = choice { self.0.insert(tick_key(row.tag.as_str(), row), on); }
        let widget = settings["widgets"].as_array_mut().into_iter().flatten().find(|w| w["wmType"] == "price-check");
        if let Some(w) = widget { w["wokeTickPrefs"] = self.0.iter().map(|(k, on)| (k.clone(), json!(if *on { "on" } else { "off" }))).collect::<Map<_, _>>().into() }
    }
    /// Lays them over a new check, every search of it but the bulk one. Rows
    /// kept off on purpose stay off.
    pub fn apply(&self, stats: &mut [FilterOrGroup]) {
        for s in stats {
            let FilterOrGroup::Row(row) = s else { continue };
            if row.not || row.in_total || row.hidden.is_some() || row.map_kind.is_some() || row.map_extra { continue }
            if let Some(on) = self.get(row) { row.disabled = !on }
        }
    }
}

/// "Prices in", of this game: Settings, the pages and every price's own menu.
pub fn unit(settings: &Value, poe2: bool) -> PriceUnit {
    let woke = &settings["woke"];
    match (poe2, woke["priceUnit"][if poe2 { "poe2" } else { "poe1" }].as_str()) {
        (_, Some("div")) => PriceUnit::Divine,
        (false, _) | (true, Some("chaos")) => PriceUnit::Chaos,
        (true, Some("ex")) => PriceUnit::Exalt,
        // Its older pick.
        (true, _) => if woke["poe2"]["smallUnit"] == "chaos" { PriceUnit::Chaos } else { PriceUnit::Exalt },
    }
}
/// Puts it there. False: nothing to save.
pub fn keep_unit(settings: &mut Value, poe2: bool, to: PriceUnit) -> bool {
    // PoE 1 has no price in exalts.
    let to = if !poe2 && to == PriceUnit::Exalt { PriceUnit::Chaos } else { to };
    if unit(settings, poe2) == to { return false }
    settings["woke"]["priceUnit"][if poe2 { "poe2" } else { "poe1" }] = json!(to);
    true
}

/// Puts back when magic items start on their base type, and says whether that
/// changed anything to save. As today's app, nothing is kept for what a new player has.
pub fn keep_magic_base(settings: &mut Value, choice: &MagicBase, groups: &[String]) -> bool {
    let Some(check) = settings.get_mut("widgets").and_then(Value::as_array_mut).into_iter().flatten().find(|w| w["wmType"] == "price-check").and_then(Value::as_object_mut) else { return false };
    let mode = match choice { MagicBase::Never => "never", MagicBase::Groups(_) => "group", MagicBase::Always => "always" };
    let new = (mode != "group" || !groups.is_empty()).then(|| json!({ "mode": mode, "groups": groups }));
    if check.get("wokeMagicBase") == new.as_ref() { return false }
    match new { Some(v) => { check.insert("wokeMagicBase".into(), v); } None => { check.remove("wokeMagicBase"); } }
    true
}

/// Whether the price check looks like the item's tooltip. False: nothing to save.
pub fn keep_tooltip(settings: &mut Value, on: bool) -> bool {
    let Some(check) = settings.get_mut("widgets").and_then(Value::as_array_mut).into_iter().flatten().find(|w| w["wmType"] == "price-check") else { return false };
    if (check["wokeTooltipLook"] != false) == on { return false }
    check["wokeTooltipLook"] = on.into();
    true
}
/// Whether that look moves. False: nothing to save.
pub fn keep_tooltip_moves(settings: &mut Value, on: bool) -> bool {
    let Some(check) = settings.get_mut("widgets").and_then(Value::as_array_mut).into_iter().flatten().find(|w| w["wmType"] == "price-check") else { return false };
    if (check["wokeTooltipMoves"] != false) == on { return false }
    check["wokeTooltipMoves"] = on.into();
    true
}

/// One choice of the price check window's own settings, which Settings has too or keeps for it.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick { Start(Start), Most(usize), Tier(f64), Kind(Kind, bool), Fractured(Fractured), LikeMine(bool), Range(f64), SearchAgain(bool), MerchantOnly(bool), Currency(Option<String>), Seller(Seller), RaresAtOnce(bool), TravelShuts(bool), TypeAdds(bool), TiersAlways(bool), BondedAlways(bool), /** The rest are in Look. */ Ranges(Ranges), Tight(bool), Outline(bool), RollPercent(bool), RunesAdded(bool) }
impl Pick {
    /// What a new player has in Settings: the look stays as it is.
    pub fn defaults() -> Vec<Pick> {
        let mut all = vec![Pick::Start(Start::Obvious), Pick::Most(MOST), Pick::Tier(3.), Pick::Fractured(Fractured::Good), Pick::LikeMine(false), Pick::Range(10.), Pick::SearchAgain(false), Pick::MerchantOnly(true), Pick::Currency(None), Pick::Seller(Seller::No), Pick::RaresAtOnce(false), Pick::TravelShuts(false), Pick::TypeAdds(true), Pick::TiersAlways(false), Pick::BondedAlways(false)];
        all.extend(Kind::ALL.map(|k| Pick::Kind(k, k.starts_on())));
        all
    }
}
impl Choices {
    pub fn pick(&mut self, pick: &Pick) {
        match pick {
            Pick::Start(to) => self.start = *to, Pick::Most(n) => self.most = *n, Pick::Tier(to) => self.obvious.tier = *to, Pick::Kind(k, on) => self.obvious.set(*k, *on), Pick::Fractured(to) => self.fractured = *to, Pick::LikeMine(on) => self.like_mine = *on,
            Pick::Range(to) => self.stat_range = *to, Pick::SearchAgain(on) => self.search_again = *on, Pick::MerchantOnly(on) => self.merchant_only = *on,
            Pick::Currency(to) => self.currency = to.clone(), Pick::Seller(to) => self.seller = *to,
            Pick::RaresAtOnce(on) => self.rares_at_once = *on, Pick::TravelShuts(on) => self.travel_shuts = *on, Pick::TypeAdds(on) => self.type_adds = *on,
            Pick::TiersAlways(on) => self.tiers_always = *on, Pick::BondedAlways(on) => self.bonded_always = *on, Pick::Ranges(to) => self.ranges = *to, Pick::Tight(on) => self.tight = *on, Pick::Outline(on) => self.outline = *on, Pick::RollPercent(on) => self.roll_percent = *on, Pick::RunesAdded(on) => self.runes_added = *on,
        }
    }
}
/// Puts them in the settings. False: nothing to save.
pub fn keep_picks(settings: &mut Value, poe2: bool, picks: &[Pick]) -> bool {
    let was = settings.clone();
    if poe2 { for p in picks { if let Pick::Currency(to) = p { settings["woke"]["poe2"]["defaultCurrency"] = json!(to) } } }
    let Some(check) = settings.get_mut("widgets").and_then(Value::as_array_mut).into_iter().flatten().find(|w| w["wmType"] == "price-check") else { return false };
    for p in picks {
        match p {
            Pick::Start(to) => check["wokeRareAutoTick"] = match to { Start::Nothing => "off", Start::Obvious => "obvious", Start::Best => "wanted" }.into(),
            Pick::Most(n) => check["wokeBestMods"] = json!(n),
            Pick::Tier(to) => check["wokeObviousTier"] = json!(*to as u32),
            Pick::Kind(k, on) => check["wokeObviousKinds"][k.id()] = (*on).into(),
            Pick::Fractured(to) => check["wokeFracturedStart"] = match to { Fractured::Good => "good", Fractured::Always => "always", Fractured::Never => "never" }.into(),
            Pick::LikeMine(on) => check["wokeCorruptedStart"] = if *on { "mine" } else { "any" }.into(),
            Pick::Range(to) => check["searchStatRange"] = json!(*to as u32),
            Pick::SearchAgain(on) => check["wokeSearchAgain"] = (*on).into(),
            Pick::MerchantOnly(on) => check["merchantOnly"] = (*on).into(),
            Pick::Currency(to) => if !poe2 { check["defaultCurrency"] = json!(to) },
            Pick::Seller(to) => check["showSeller"] = match to { Seller::No => false.into(), Seller::Account => "account".into(), Seller::Character => "ign".into() },
            Pick::RaresAtOnce(on) => check["wokeRaresAtOnce"] = (*on).into(),
            Pick::TravelShuts(on) => check["wokeTravelShuts"] = (*on).into(),
            Pick::TypeAdds(on) => check["wokeTypeAdds"] = (*on).into(),
            Pick::TiersAlways(on) => check["wokeTiersShown"] = (*on).into(),
            // PoE 1 has no row for it: its defaults leave it alone.
            Pick::BondedAlways(on) => if poe2 { check["wokeBondedShown"] = (*on).into() },
            Pick::Ranges(to) => check["wokeRollRanges"] = match to { Ranges::Always => "always", Ranges::Ticked => "ticked", Ranges::Off => "off" }.into(),
            Pick::Tight(on) => check["wokeTightLines"] = (*on).into(),
            Pick::Outline(on) => check["showCursor"] = (*on).into(),
            Pick::RollPercent(on) => check["wokeRollPercent"] = (*on).into(),
            Pick::RunesAdded(on) => check["wokeRunesAdded"] = (*on).into(),
        }
    }
    *settings != was
}

/// The league picked in this game, and those listed and seen before. Settings,
/// the setup window and today's app all keep them here.
pub fn league(settings: &Value, poe2: bool) -> Saved {
    let woke = &settings["woke"];
    let (id, lists) = if poe2 { (&woke["poe2"]["leagueId"], &woke["poe2"]["leagues"]) } else { (&settings["leagueId"], &woke["leagues"]) };
    Saved { league_id: text(id), list: texts(&lists["list"]).unwrap_or_default(), known: texts(&lists["known"]) }
}

/// Puts them back, and says whether that changed anything to save. The other
/// game's stay as they are.
pub fn keep_league(settings: &mut Value, poe2: bool, saved: &Saved) -> bool {
    if league(settings, poe2) == *saved { return false }
    let Some(all) = settings.as_object_mut() else { return false };
    let put = |to: &mut Map<String, Value>| match &saved.league_id {
        Some(id) => { to.insert("leagueId".into(), json!(id)); }
        None => { to.remove("leagueId"); }
    };
    if !poe2 { put(all) }
    // A new player's settings have it: today's app adds it at its first start.
    let Some(woke) = all.get_mut("woke").and_then(Value::as_object_mut) else { return !poe2 };
    let at = if poe2 {
        let own = woke.entry("poe2").or_insert_with(|| json!({}));
        if !own.is_object() { *own = json!({}) }
        let own = own.as_object_mut().expect("made just now");
        put(own);
        own
    } else { woke };
    // None before the first list was read.
    if let Some(known) = &saved.known { at.insert("leagues".into(), json!({ "list": saved.list, "known": known })); }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_that_are_not_there() {
        let c = Choices::read(&Value::Null, false);
        let (got, new) = (c.options("Standard", None), Options { map_search: true, start: Start::Obvious, fractured: Fractured::Good, like_mine: false, ..Options::new("Standard") });
        assert_eq!(format!("{got:?}"), format!("{new:?}"));
        assert!(c.auto_search && c.auto_search_locked && c.ninja_first && c.ninja_card);
        assert_eq!((c.seller, c.latency, c.account.as_str()), (Seller::No, 2., ""));
        // The tooltip look is everybody's until they pick the classic one.
        assert!(c.tooltip_look && Choices::read(&json!({ "widgets": [{ "wmType": "price-check" }] }), true).tooltip_look);
        assert!(!Choices::read(&json!({ "widgets": [{ "wmType": "price-check", "wokeTooltipLook": false }] }), true).tooltip_look);
        let mut kept = json!({ "widgets": [{ "wmType": "price-check" }] });
        assert!(!keep_tooltip(&mut kept, true) && keep_tooltip(&mut kept, false) && !keep_tooltip(&mut kept, false));
        assert!(!Choices::read(&kept, false).tooltip_look && !keep_tooltip(&mut Value::Null, true));
        // It moves until that's switched off.
        assert!(c.tooltip_moves && Choices::read(&kept, false).tooltip_moves && !keep_tooltip_moves(&mut kept, true));
        assert!(!c.stands_still() && keep_tooltip_moves(&mut kept, false) && !Choices::read(&kept, false).tooltip_moves && !keep_tooltip_moves(&mut kept, false));
        // The classic look has no such switch, so it goes on as it was.
        assert!(!Choices::read(&kept, false).stands_still() && keep_tooltip(&mut kept, true) && Choices::read(&kept, false).stands_still());
        // The window's own settings come back as they were picked, and the defaults are a new player's.
        for poe2 in [false, true] {
            let mut kept = json!({ "widgets": [{ "wmType": "price-check" }], "woke": {} });
            let new = Choices::read(&kept, poe2);
            let picks = [Pick::Start(Start::Best), Pick::Most(6), Pick::Tier(1.), Pick::Fractured(Fractured::Never), Pick::Kind(Kind::Life, false), Pick::Kind(Kind::Attributes, true), Pick::LikeMine(true), Pick::Range(0.), Pick::SearchAgain(true), Pick::MerchantOnly(false), Pick::Currency(Some("divine".into())), Pick::Seller(Seller::Character), Pick::RaresAtOnce(true), Pick::TravelShuts(true), Pick::TypeAdds(false), Pick::TiersAlways(true), Pick::BondedAlways(poe2)];
            let mut want = new.clone();
            picks.iter().for_each(|p| want.pick(p));
            assert!(keep_picks(&mut kept, poe2, &picks) && !keep_picks(&mut kept, poe2, &picks));
            assert_eq!(Choices::read(&kept, poe2), want);
            assert!(keep_picks(&mut kept, poe2, &Pick::defaults()));
            assert_eq!(Choices::read(&kept, poe2), new);
            // The look starts as agreed, and the defaults of Settings leave it alone.
            assert!(!new.tiers_always && !new.bonded_always && new.ranges == Ranges::Always && !new.tight && new.outline && new.roll_percent && new.runes_added);
            let look = [Pick::Ranges(Ranges::Ticked), Pick::Tight(true), Pick::Outline(false), Pick::RollPercent(false), Pick::RunesAdded(false)];
            let mut want = new.clone();
            look.iter().for_each(|p| want.pick(p));
            assert!(keep_picks(&mut kept, poe2, &look) && !keep_picks(&mut kept, poe2, &Pick::defaults()));
            assert_eq!(Choices::read(&kept, poe2), want);
        }
        assert_eq!(league(&json!([]), true), Saved::default());
        assert!(!keep_league(&mut Value::Null, false, &Saved { league_id: Some("Standard".into()), ..Saved::default() }));
    }
}
