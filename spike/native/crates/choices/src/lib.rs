//! What the player chose in Settings, as the price check needs it: the league,
//! how a search starts, and what shows. Read from the settings as saved, for
//! either game. See README.md for the lines that connect it.
use serde_json::{Map, Value, json};
use woke_net::prices::units::PriceUnit;
use woke_net::trade::leagues::Saved;
use woke_price::filters::{Collapse, FilterOrGroup, Options, StatFilter, magic_base::MagicBase, wanted::{choice, tick_key, was_total}};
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

#[derive(Clone, Debug, PartialEq)]
pub struct Choices {
    pub merchant_only: bool,
    /// What listings are priced in; none for any currency.
    pub currency: Option<String>,
    pub collapse: Collapse,
    pub stock_filter: bool,
    /// How far around a roll a search looks, in %.
    pub stat_range: f64,
    pub rare_auto_tick: bool,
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
}

impl Choices {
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
            rare_auto_tick: check["wokeRareAutoTick"] != "off",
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
            rare_auto_tick: self.rare_auto_tick,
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
        let (got, new) = (c.options("Standard", None), Options { map_search: true, ..Options::new("Standard") });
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
        assert!(keep_tooltip_moves(&mut kept, false) && !Choices::read(&kept, false).tooltip_moves && !keep_tooltip_moves(&mut kept, false));
        assert_eq!(league(&json!([]), true), Saved::default());
        assert!(!keep_league(&mut Value::Null, false, &Saved { league_id: Some("Standard".into()), ..Saved::default() }));
    }
}
