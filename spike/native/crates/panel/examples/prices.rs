//! Draws the poe.ninja and bulk exchange parts off screen, from saved answers:
//! `prices <out folder> [part of a picture's name]`. Nothing goes online.
use gpui::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use woke_core::{Game, GameData, Namespace, parse};
use woke_net::client::Clock;
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::prices::history::{ChartRange, History, Point as Reading};
use woke_net::prices::store::Prices;
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_net::prices::units::PriceUnit;
use woke_net::table::bulk::Side;
use woke_net::travel::Trip;
use woke_net::{Client, ClientOptions};
use woke_panel::filter_chip::{FilterChip, Mark, Verdict};
use woke_panel::bulk_table::{Ask, BulkTable};
use woke_panel::ninja::{About, InstantCard, Kept, NinjaMark, NinjaVerdict, Span, stack_value};
use woke_panel::rate_chip::{Fit, RateChip};
use woke_panel::{Kit, Market, Odd, Panel, Sources};
use woke_panel::related::{CARD_GAP, Folds, Side as SideList};

use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;
use woke_ui::look;
use woke_ui::theme::*;

const DAY: f64 = 86_400_000.;
/// When the saved Covens history was read.
const POE1_NOW: f64 = 1_796_320_800_000.; // 2026-12-03 18:00 UTC
const POE2_NOW: f64 = 1_796_666_400_000.; // 2026-12-07 18:00 UTC

/// As testing/e2e/merc-warrant.spec.ts writes one: the parser's format, not a copy from the game.
/// A belt as Guy checked one, with a Mage's Legacy of its own.
const BELT: &str = "Item Class: Belts\r\nRarity: Rare\r\nDoom Hold\r\nOrnate Belt\r\n--------\r\nItem Level: 79\r\n--------\r\n{ Prefix Modifier \"Rotund\" (Tier: 2) \u{2014} Life }\r\n+150(150-174) to maximum Life\r\n{ Fractured Suffix Modifier \"of Blood\" (Tier: 1) }\r\n18(15-20)% increased bonuses gained from right Equipped Ring (fractured)\r\n{ Suffix Modifier \"of Blood\" (Tier: 1) }\r\nLegacy of Topaz(Amethyst-Topaz)\r\n--------\r\nFractured Item\r\n";
const WARRANT: &str = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";

/// Long lines and one of two rows. Written by hand in the game's format, not a copy from it.
const FORMATION: &str = "Item Class: Body Armours\nRarity: Unique\nThe Fallen Formation\nLamellar Mail\n--------\nQuality: +23% (augmented)\nArmour: 577 (augmented)\nEvasion Rating: 522 (augmented)\n--------\nRequires: Level 65, 48 Str, 48 Dex\n--------\nSockets: S S\n--------\nItem Level: 68\n--------\nGrants Skill: Level 20 Enduring Legacy\n--------\n{ Implicit Modifier }\n18(15-20)% increased Cooldown Recovery Rate\n--------\n{ Unique Modifier — Defences }\n104(90-125)% increased Armour and Evasion\n{ Unique Modifier }\n+60 to Spirit\n{ Unique Modifier — Attribute }\n+20(10-20) to Strength and Dexterity\n{ Unique Modifier — Life }\n8.7(8-12) Life Regeneration per second\n{ Unique Modifier — Damage, Attack }\nAllies in your Presence gain added Attack Damage equal\nto 12(10-15)% of your main hand Weapon's damage\n--------\nCorrupted";

#[derive(Clone)]
struct StillClock(f64, Arc<AtomicU64>);
impl Clock for StillClock {
    fn now(&self) -> f64 { self.1.load(Ordering::SeqCst) as f64 }
    fn wall(&self) -> f64 { self.0 + self.now() }
    fn sleep(&self, ms: f64) {
        self.1.fetch_add(ms.ceil() as u64, Ordering::SeqCst);
        std::thread::yield_now();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Site { Offers, Empty, Busy, Slow, SideFails, Saved, Valdo, /** Trade searches find listings. */ Listed, /** The same, most corrupted, one twice, with two rune sockets. */ Runes, /** The same, with half the allowance used. */ Half, /** Then refused. */ Locked, /** Shop listings, most with a travel pass. */ Doors, /** The same for one not signed in: none has a pass. */ SignedOut, /** Beasts, a few with the Blood Altar's keep mod. */ Beasts }

/// Three prefixes and three suffixes.
fn full_ring() -> String {
    let mods = ["Prefix Modifier \"Hale\"|+15(10-19) to maximum Life", "Prefix Modifier \"Beryl\"|+22(20-24) to maximum Mana", "Prefix Modifier \"Glinting\"|Adds 1 to 3 Physical Damage to Attacks",
        "Suffix Modifier \"of the Newt\"|+8(6-10)% to Fire Resistance", "Suffix Modifier \"of the Inuit\"|+8(6-10)% to Cold Resistance", "Suffix Modifier \"of the Lynx\"|+18(16-20) to Dexterity"];
    let mods: Vec<String> = mods.iter().map(|m| { let (side, line) = m.split_once('|').unwrap(); format!("{{ {side} (Tier: 8) }}\r\n{line}") }).collect();
    format!("Item Class: Rings\r\nRarity: Rare\r\nDoom Loop\r\nRuby Ring\r\n--------\r\nItem Level: 80\r\n--------\r\n{}", mods.join("\r\n"))
}

fn iso(ts: f64) -> String {
    let s = (ts / 1000.) as i64;
    let (y, m, d) = woke_net::js::civil_from_days(s.div_euclid(86_400));
    format!("{y}-{m:02}-{d:02}T{:02}:{:02}:00Z", s / 3600 % 24, s / 60 % 60)
}

/// serde_json sorts keys; the price book reads poe.ninja's own order.
fn in_order(v: &Value) -> String {
    const FIRST: [&str; 6] = ["type", "name", "variant", "chaos", "graph", "lines"];
    match v {
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by_key(|k| FIRST.iter().position(|f| f == k).unwrap_or(9));
            format!("{{{}}}", keys.iter().map(|k| format!("{}:{}", json!(k), in_order(&o[*k]))).collect::<Vec<_>>().join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(in_order).collect::<Vec<_>>().join(",")),
        _ => v.to_string(),
    }
}

/// Prices for what the side lists name, which the stand-in feed has too few of.
fn add_rows(all: &mut Value) {
    let rows: &[(&str, &str, Option<&str>, f64)] = &[
        ("Fragment", "Sacrifice at Dawn", None, 2.4), ("Fragment", "Sacrifice at Noon", None, 3.1), ("Fragment", "Sacrifice at Dusk", None, 1.9), ("Fragment", "Timeless Karui Emblem", None, 5.),
        ("Fragment", "Timeless Vaal Emblem", None, 9.), ("Fossil", "Pristine Fossil", None, 3.), ("Fossil", "Faceted Fossil", None, 160.), ("Fossil", "Bloodstained Fossil", None, 75.), ("Fossil", "Dense Fossil", None, 6.),
        ("Scarab", "Ambush Scarab", None, 1.2), ("Scarab", "Ambush Scarab of Hidden Compartments", None, 0.4), ("Scarab", "Ambush Scarab of Potency", None, 2.),
        ("UniqueAccessory", "Lost Unity", None, 700.), ("UniqueWeapon", "Atziri's Disfavour", None, 90.), ("DivinationCard", "The Fiend", None, 2100.), ("UniqueArmour", "Foulborn Kaom's Heart", None, 260.),
        ("UniqueJewel", "Lethal Pride", None, 20.), ("UniqueJewel", "Brutal Restraint", None, 35.), ("UniqueJewel", "Glorious Vanity", None, 12.),
        ("UniqueAccessory", "Impresence", Some("Cold, Onyx Amulet"), 14.), ("UniqueAccessory", "Impresence", Some("Physical, Onyx Amulet"), 9.), ("UniqueAccessory", "Impresence", Some("Lightning, Onyx Amulet"), 11.),
        ("Oil", "Golden Oil", None, 28.), ("Oil", "Silver Oil", None, 6.), ("Oil", "Opalescent Oil", None, 3.), ("Oil", "Black Oil", None, 2.), ("Oil", "Crimson Oil", None, 1.5), ("Oil", "Violet Oil", None, 1.),
        ("SkillGem", "Greater Multistrike Support", Some("1"), 140.), ("SkillGem", "Invention Support", Some("1"), 60.),
        ("Viscera", "Molten Core", Some("+(2-3)% to maximum Fire Resistance"), 310.), ("Viscera", "Molten Core", Some("+(22-28)% to Fire Resistance"), 6.), ("Viscera", "Molten Core", Some("+(14-18)% to Fire Resistance"), 1.),
    ];
    for (kind, name, variant, chaos) in rows {
        // As in the real feed, a row with no variant doesn't name one.
        let mut line = json!({ "name": name, "chaos": chaos, "graph": [] });
        if let Some(v) = variant { line["variant"] = json!(v) }
        // Beside the feed's own rows of that kind, in place of one with the same name.
        let at = ["currencyOverviews", "itemOverviews"].into_iter().find_map(|k| Some((k, all[k].as_array()?.iter().position(|b| b["type"] == *kind)?)));
        match at {
            Some((k, i)) => if let Some(lines) = all[k][i]["lines"].as_array_mut() {
                lines.retain(|l| l["name"] != *name || l["variant"].as_str() != *variant);
                lines.push(line);
            },
            None => if let Some(blocks) = all["itemOverviews"].as_array_mut() { blocks.push(json!({ "type": kind, "lines": [line] })) },
        }
    }
}

thread_local! {
    /// The side lists of the picture being drawn, saved as text beside it.
    static LISTS: std::cell::RefCell<Vec<Entity<SideList>>> = const { std::cell::RefCell::new(vec![]) };
}

const LOGBOOK: &str = "Item Class: Expedition Logbooks\nRarity: Normal\nExpedition Logbook\n--------\nArea Level: 81\n--------\nItem Level: 81\n--------\nForest Ruins\nBlack Scythe Mercenaries\nArea contains 20% increased number of Runic Monster Markers (implicit)\n--------\nCemetery\nKnights of the Sun\nArea contains 25% increased number of Runic Monster Markers (implicit)\n--------\nTake this item to Dannig in your Hideout to open portals to an expedition.\n";
/// Answers from testing/fixtures; anything else is a 404.
struct Saved { fixtures: PathBuf, site: Site, now: f64 }
impl Saved {
    fn file(&self, path: &str) -> Option<Vec<u8>> { std::fs::read(self.fixtures.join(path)).ok() }

    /// Offers in the shape of the saved exchange answer, spread like a real market.
    fn offers(&self, have: &[String]) -> Value {
        // currency, asks, for, stock, minutes ago, status
        let rows: &[(&str, f64, f64, f64, f64, &str)] = &[
            ("chaos", 7., 1., 14., 12., ""), ("chaos", 7., 1., 60., 45., "afk"), ("chaos", 15., 2., 40., 200., ""), ("chaos", 8., 1., 5., 1500., ""),
            ("chaos", 8., 1., 140., 30., ""), ("chaos", 8., 1., 22., 4000., "afk"), ("chaos", 17., 2., 300., 90., ""), ("chaos", 9., 1., 1200., 11_000., ""),
            ("chaos", 10., 1., 35., 700., ""), ("chaos", 12., 1., 8., 20., ""), ("chaos", 400., 1., 3., 20., ""),
            ("divine", 1., 24., 240., 25., ""), ("divine", 1., 23., 92., 300., ""), ("divine", 2., 45., 450., 1600., "afk"), ("divine", 1., 20., 20., 50., ""),
            ("exalted", 1., 1., 60., 25., ""), ("exalted", 11., 10., 200., 90., ""), ("exalted", 6., 5., 45., 1700., "afk"),
        ];
        let result: serde_json::Map<String, Value> = rows.iter().filter(|r| have.iter().any(|h| h == r.0)).enumerate().map(|(i, r)| {
            let (id, at) = (format!("ex{i:02}"), iso(self.now - r.4 * 60_000.));
            (id.clone(), json!({ "id": id, "item": null, "listing": {
                "indexed": at, "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("SellerChar{i}"), "online": if r.5 == "afk" { json!({ "status": "afk" }) } else { json!({}) } },
                "offers": [{ "exchange": { "currency": r.0, "amount": r.1, "whisper": format!("{{0}} {}", r.0) }, "item": { "currency": "x", "amount": r.2, "stock": r.3, "id": id, "whisper": "{0} Ambush Scarab of Containment" } }],
                "whisper": format!("@SellerChar{i} Hi, I'd like to buy your {{0}} for my {{1}} in Covens.")
            } }))
        }).collect();
        let total = if self.site == Site::SideFails { 400 } else { result.len() };
        json!({ "id": "Q", "total": total, "result": result })
    }

    /// Twelve listings, passes on the first ones; signed out, on none.
    fn listing(&self, id: &str) -> Value {
        let n: usize = id[1..].parse().unwrap();
        let mut listing = json!({
            "indexed": iso(self.now - (n * n) as f64 * 1_800_000.), "price": { "type": "~price", "amount": n + 1, "currency": "divine" },
            "account": { "name": format!("seller{n}#1234"), "lastCharacterName": format!("SellerChar{n}"), "online": {} },
        });
        if n != 8 && n != 9 { listing["fee"] = json!(100) }
        if self.site == Site::Doors && n < 8 { listing["hideout_token"] = json!(format!("pass{n}")) }
        json!({ "id": id, "item": { "ilvl": 84, "corrupted": n == 1 || n == 3, "note": "~price" }, "listing": listing })
    }

    /// Ten beasts, every third with the keep mod.
    fn beasts(&self) -> Value {
        let result: Vec<Value> = (0..10).map(|i| json!({ "id": format!("b{i}"), "listing": {
            "indexed": iso(self.now - (i as f64 * 5. + 1.) * 3_600_000.), "price": { "type": "~price", "amount": 20 + i * 5, "currency": "chaos" },
            "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("SellerChar{i}"), "online": { "league": "Covens" } }, "whisper": "@SellerChar Hi" },
            "item": { "ilvl": 83, "name": "Fearmaw", "typeLine": "Wild Hellion Alpha", "baseType": "Wild Hellion Alpha", "rarity": "Rare", "frameType": 2, "identified": true,
                "explicitMods": if i % 3 == 1 { vec![format!("{}% chance not to be consumed when sacrificed at the Blood Altar", 20 + i)] } else { vec!["Tiger Prey".into()] } } })).collect();
        json!({ "result": result })
    }
    /// Seven made-up Valdo maps, each with a few of the mods they can have.
    fn valdo_maps(&self) -> Value {
        const MODS: [&str; 6] = ["Area contains The Feared", "Players cannot gain Flask Charges", "Players cannot Regenerate Life, Mana or Energy Shield", "Players who Die in area are sent to the Void", "Players have -20% to all maximum Resistances", "Players cannot Suppress Spell Damage"];
        let result: Vec<Value> = (0..7).map(|i| json!({ "id": format!("v{i}"), "listing": {
            "indexed": iso(self.now - (i as f64 * 7. + 1.) * 3_600_000.), "price": { "type": "~price", "amount": 3 + i * 2, "currency": "divine" },
            "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("SellerChar{i}"), "online": { "league": "Covens" } }, "whisper": "@SellerChar Hi" },
            "item": { "ilvl": 100, "name": "Festering Sanctuary", "typeLine": "Valdo Map", "baseType": "Valdo Map", "rarity": "Rare", "frameType": 2, "identified": true,
                "explicitMods": (0..3).map(|k| MODS[(i + k * 2) % MODS.len()]).collect::<Vec<_>>() } })).collect();
        json!({ "result": result })
    }

    fn body(&self, req: &Request) -> Option<Vec<u8>> {
        let path = req.path.as_str();
        let has = |t: &str| path.contains(t);
        if self.site == Site::Beasts && has("/search/") { return Some(json!({ "id": "B", "total": 10, "result": (0..10).map(|i| format!("b{i}")).collect::<Vec<_>>() }).to_string().into_bytes()) }
        if self.site == Site::Beasts && has("/fetch/") { return Some(self.beasts().to_string().into_bytes()) }
        let doors = matches!(self.site, Site::Doors | Site::SignedOut);
        if doors && has("/search/") { return Some(json!({ "id": "Q", "total": 12, "result": (0..12).map(|i| format!("i{i}")).collect::<Vec<_>>() }).to_string().into_bytes()) }
        if doors && let Some(ids) = path.split("/fetch/").nth(1) {
            return Some(json!({ "result": ids.split('?').next()?.split(',').map(|id| self.listing(id)).collect::<Vec<_>>() }).to_string().into_bytes());
        }
        let listed = matches!(self.site, Site::Listed | Site::Runes | Site::Half | Site::Locked);
        if listed && has("/search/") { return Some(json!({ "id": "S", "total": 1234, "result": (0..12).map(|i| format!("row{i}")).collect::<Vec<_>>() }).to_string().into_bytes()) }
        if listed && has("/fetch/") {
            // price, coin, hours ago
            let rows = [(1.5, "divine", 0.2), (310., "chaos", 3.), (2., "divine", 30.), (355.5, "chaos", 200.), (2.25, "divine", 5.), (7., "exalted", 1.), (3., "divine", 60.), (3., "divine", 400.)];
            let runes = self.site == Site::Runes;
            let made = |(i, (amount, coin, hours)): (usize, &(f64, &str, f64))| json!({ "id": format!("row{i}"), "listing": {
                "method": "psapi", "indexed": iso(self.now - hours * 3_600_000.), "whisper": format!("@Seller{i} Hi"), "account": { "name": if i % 4 == 1 { "Coolzero036#1234".into() } else { format!("seller{i}#1234") }, "lastCharacterName": format!("Seller{i}"), "online": {} },
                "price": { "type": "~price", "amount": amount, "currency": coin },
            }, "item": { "name": "Doom Shell", "typeLine": "Astral Plate", "baseType": "Astral Plate", "frameType": 2, "ilvl": 80 + i, "identified": true, "explicitMods": [format!("+{} to maximum Life", 90 + i)],
                "corrupted": runes && i != 3, "doubleCorrupted": runes && i == 5, "fractured": runes && i % 2 == 1, "sockets": if runes { json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }]) } else { json!([]) },
                "socketedItems": if runes && i % 2 == 0 { json!([{ "socket": 0, "baseType": "Body Rune" }]) } else { json!([]) } } });
            return Some(json!({ "result": rows.iter().enumerate().map(made).collect::<Vec<_>>() }).to_string().into_bytes());
        }
        if let Some(body) = &req.body {
            if self.site == Site::Valdo && has("/search/") { return Some(json!({ "id": "Q", "complexity": 8, "total": 7, "result": (0..7).map(|i| format!("v{i}")).collect::<Vec<_>>() }).to_string().into_bytes()) }
            if !path.contains("/exchange/") {
                // Two pages of rings, a third with each resistance; Lightning too rare to price.
                let ids: Vec<String> = (0..20).map(|i| format!("ring{i:02}")).collect();
                return Some(json!({ "id": "Q", "total": if self.site == Site::Empty { 0 } else { 64 }, "result": if self.site == Site::Empty { vec![] } else { ids } }).to_string().into_bytes());
            }
            let have: Vec<String> = serde_json::from_str::<Value>(body).ok()?["query"]["have"].as_array()?.iter().filter_map(|h| h.as_str().map(String::from)).collect();
            return match self.site {
                Site::Saved => self.file("http/www.pathofexile.com/api/trade/exchange/_any.post.json"),
                Site::Empty => Some(json!({ "id": "Q", "total": 0, "result": {} }).to_string().into_bytes()),
                _ => Some(self.offers(&have).to_string().into_bytes()),
            };
        }
        if self.site == Site::Valdo && has("/fetch/") { return Some(self.valdo_maps().to_string().into_bytes()) }
        if has("/fetch/ring") {
            let result: Vec<Value> = path.split("/fetch/").nth(1)?.split('?').next()?.split(',').filter_map(|id| {
                let i: usize = id.strip_prefix("ring")?.parse().ok()?;
                let (what, base) = match i { 0..=7 => ("Fire", 20), 8..=17 => ("Cold", 95), _ => ("Lightning", 40) };
                Some(json!({ "id": id, "item": { "ilvl": 84, "typeLine": "Two-Stone Ring", "explicitMods": [format!("+{}% to {what} Resistance", 38 + i % 7), "+64 to maximum Life"] }, "listing": {
                    "indexed": iso(self.now - (i as f64 + 1.) * 3_600_000.), "price": { "type": "~price", "amount": base + i, "currency": "chaos" },
                    "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("SellerChar{i}"), "online": { "league": "Covens" } }, "whisper": "@x hi" } }))
            }).collect();
            return Some(json!({ "result": result }).to_string().into_bytes());
        }
        if has("type=ImbuedGem") {
            let rows = [("Added Fire Damage", 60., 9), ("Archmage", 900., 12), ("Arcane Surge", 45., 30), ("Added Lightning Damage", 110., 8), ("Controlled Destruction", 520., 14), ("Added Cold Damage", 70., 5), ("Combustion", 40., 6), ("Chance to Bleed", 5., 1)];
            return Some(json!({ "lines": rows.map(|(v, c, n)| json!({ "name": "Fireball", "variant": v, "chaosValue": c, "listingCount": n })) }).to_string().into_bytes());
        }
        if has("/details?") {
            let id = path.split("&id=").nth(1)?;
            let league = if path.starts_with("/poe2") {
                if has("Aldur") { "poe2-runes-of-aldur" } else { "poe2-forbidden-rites" }
            } else if has("Allflame") { "allflame" } else { "covens" };
            return self.file(&format!("ninja-history/{league}-{id}.json"));
        }
        if has("/dense/overviews") {
            // The real feed names a unique's base; the stand-in file leaves it out.
            let text = String::from_utf8(self.file("http/poe.ninja/poe1/api/economy/current/dense/overviews.json")?).ok()?;
            let mut all: Value = serde_json::from_str(&text).ok()?;
            for line in all["itemOverviews"].as_array_mut()?.iter_mut().flat_map(|b| b["lines"].as_array_mut().unwrap()) {
                let (name, base, graph) = match line["name"].as_str() {
                    Some("Headhunter") => ("Headhunter", "Leather Belt", json!([0, -9.31, -17.08, -16.83, -19.56, -24.99, -29.36])),
                    Some("Watcher's Eye") => ("Watcher's Eye", "Prismatic Jewel", json!([0, 1, 3, 2, 4, 6, 8])),
                    _ => continue,
                };
                *line = json!({ "name": name, "variant": base, "chaos": line["chaos"], "graph": graph });
            }
            add_rows(&mut all);
            // The stand-in file has no Nightmare Map or uber fragments: made-up prices, for the strip's picture.
            let line = |(name, chaos): &(&str, f64)| json!({ "name": name, "chaos": chaos, "graph": [0, 0, 0, 0, 0, 0, 0] });
            let block = |kind: &str, lines: &[(&str, f64)]| json!({ "type": kind, "lines": lines.iter().map(line).collect::<Vec<_>>() });
            let blocks = all["itemOverviews"].as_array_mut()?;
            blocks.push(block("Invitation", &[("Nightmare Map", 95.), ("Stacked Deck", 3.), ("Reality Fragment", 160.), ("Awakening Fragment", 52.), ("Decaying Fragment", 71.), ("Blazing Fragment", 33.),
                ("Devouring Fragment", 28.), ("Cosmic Fragment", 44.), ("Synthesising Fragment", 39.), ("Lonely Fragment", 21.), ("Traumatic Fragment", 18.), ("Reverent Fragment", 90.)]));
            blocks.push(block("UniqueFlask", &[("Malachai's Mark", 40.), ("Manastorm", 210.), ("Yoke of Suffering", 25.), ("The Dark Seer", 15.), ("Wraithlord", 30.)]));
            // Rows the header's chips and the gem versions read.
            let more = |kind: &str, rows: &[(&str, &str, f64)]| rows.iter().map(|(name, variant, chaos)| json!({ "name": name, "variant": variant, "chaos": chaos, "graph": [0, 0, 0, 0, 0, 0, 0] }))
                .map(|r| (kind.to_string(), r)).collect::<Vec<_>>();
            let gem = more("SkillGem", &[
                ("Fireball", "1", 1.), ("Fireball", "1/20", 2.), ("Fireball", "20", 4.), ("Fireball", "20/20", 20.), ("Fireball", "20/20c", 15.), ("Fireball", "20/23c", 48.), ("Fireball", "21c", 30.),
                ("Fireball", "21/20c", 110.), ("Fireball", "21/23c", 900.), ("Vaal Fireball", "20/20c", 38.), ("Vaal Fireball", "21/20c", 260.), ("Enlighten Support", "4c", 2100.),
            ]);
            let unique = more("UniqueArmour", &[
                ("Carcass Jack", "Varnished Coat", 9.), ("Carcass Jack", "Varnished Coat, 5L", 14.), ("Carcass Jack", "Varnished Coat, 6L", 72.),
                ("Foulborn Carcass Jack", "Varnished Coat", 30.), ("Foulborn Carcass Jack", "More Area, Varnished Coat", 420.), ("Kaom's Heart", "Glorious Plate", 15.),
            ]);
            let temple = more("IncursionTemple", &[
                ("Locus of Corruption (Tier 3)", "Temple", 140.), ("Doryani's Institute (Tier 3)", "Temple", 95.), ("Apex of Atzoatl", "Temple", 12.), ("Hall of Offerings (Tier 2)", "Temple", 9.),
                ("Breach Containment Chamber (Tier 2)", "Temple", 8.), ("Royal Forge (Tier 2)", "Temple", 30.), ("Surveyor's Study (Tier 1)", "Temple", 7.),
            ]);
            let cards = more("DivinationCard", &[("The Mayor", "", 210.)]);
            for (kind, mut row) in gem.into_iter().chain(unique).chain(more("BaseType", &[("Glorious Plate", "84", 12.)])).chain(temple).chain(cards) {
                if row["variant"] == "" { row.as_object_mut()?.remove("variant"); }
                let blocks = all["itemOverviews"].as_array_mut()?;
                let at = blocks.iter().position(|b| b["type"] == kind.as_str()).unwrap_or_else(|| { blocks.push(json!({ "type": kind, "lines": [] })); blocks.len() - 1 });
                blocks[at]["lines"].as_array_mut()?.push(row);
            }
            let coins = [("Stacked Deck", 4.), ("Gemcutter's Prism", 1.4), ("Vaal Orb", 1.), ("Wild Crystallised Lifeforce", 0.03), ("Primal Crystallised Lifeforce", 0.02), ("Vivid Crystallised Lifeforce", 0.03),
                ("Soul Core of Might", 90.), ("Soul Core of Finesse", 60.), ("Soul Core of Intellect", 240.), ("Soul Core of Instability", 110.)];
            let block = all["currencyOverviews"].as_array_mut()?.iter_mut().find(|b| b["type"] == "Currency")?;
            for (name, chaos) in coins { block["lines"].as_array_mut()?.push(json!({ "name": name, "chaos": chaos, "graph": [0, 0, 0, 0, 0, 0, 0] })) }
            return Some(in_order(&all).into_bytes());
        }
        let kind = path.split("type=").nth(1)?.split('&').next()?;
        // The saved forgemarks stand under the site's older name for them.
        self.file(&format!("poe2-ninja/{}.json", if kind == "Verisium" { "Forgemarks" } else { kind }))
    }
}
impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        if let Some(body) = &req.body {
            if self.site == Site::SideFails && body.contains("[\"chaos\"]") { return Ok(Response { status: 500, ..Default::default() }) }
            if self.site == Site::SignedOut && req.path.contains("/exchange/") { return Ok(Response { status: 401, body: br#"{"error":{"code":8,"message":"Unauthorized"}}"#.to_vec(), ..Default::default() }) }
            if self.site == Site::Slow { std::thread::sleep(Duration::from_secs(4)) }
            if self.site == Site::Busy { return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "42")]), body: b"{}".to_vec() }) }
        }
        let (rules, state) = match self.site {
            Site::Half | Site::Locked if req.path.contains("/search/") => ("15:60:60,60:300:1800", "3:60:0,31:300:0"),
            Site::Locked if req.path.contains("/fetch/") => return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "130"), ("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "12:4:10,16:12:300"), ("X-Rate-Limit-Ip-State", "4:4:0,17:12:130")]), body: b"{}".to_vec() }),
            _ => ("100:10:60", "1:10:0"),
        };
        let headers = [("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", rules), ("X-Rate-Limit-Ip-State", state)];
        Ok(match self.body(req) {
            Some(body) => Response { status: 200, headers: Headers::new(headers), body },
            None => Response { status: 404, ..Default::default() },
        })
    }
}

/// One game's data with its prices loaded.
struct Shop { data: Arc<GameData>, league: &'static str, fixtures: PathBuf, public: PathBuf, chances: Arc<CardChances>, now: f64, kept: PathBuf }
impl Shop {
    fn new(public: &Path, fixtures: &Path, kept: &Path, poe2: bool) -> Self {
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let weights = include_str!("../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json");
        Shop {
            data: Arc::new(GameData::load(public, game).unwrap()), league: if poe2 { "Forbidden Rites" } else { "Covens" }, fixtures: fixtures.into(),
            public: public.into(), chances: Arc::new(CardChances::read(weights).unwrap()), now: if poe2 { POE2_NOW } else { POE1_NOW }, kept: kept.into(),
        }
    }
    fn about(&self, site: Site, text: &str) -> About {
        About {
            item: Arc::new(parse(&self.data, text).unwrap_or_else(|_| panic!("can't read {text}"))), data: self.data.clone(), market: self.market(site),
            league: self.league.into(), unit: PriceUnit::default(), league_start: None, chances: Some(self.chances.clone()), own: Default::default(), unid: None,
        }
    }
    fn market(&self, site: Site) -> Market {
        let clock = StillClock(self.now, Arc::default());
        let options = ClientOptions { poe2: self.data.is_poe2(), ..Default::default() };
        let client = Client::with(options, Box::new(Saved { fixtures: self.fixtures.clone(), site, now: self.now }), Box::new(clock));
        let prices = Prices::new(&client, self.kept.clone(), self.public.join("data"), || {});
        prices.play(&woke_settings::played::Played::new(if self.data.is_poe2() { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, self.league));
        for _ in 0..200 {
            if !prices.book().is_empty() { break }
            std::thread::sleep(Duration::from_millis(20));
        }
        Market { client, prices: Arc::new(prices) }
    }
    fn item(&self, name: &str) -> String {
        std::fs::read_to_string(self.fixtures.join(format!("items/{name}.txt"))).unwrap()
    }
}

/// The window's inside, or bare ground for what floats beside it.
struct Stage { parts: Vec<Part>, inside: bool }
enum Part { Row(f32, Vec<AnyView>), /** Checks and their lists, in the price check's colours. */ Checks(f32, Vec<AnyView>), View(AnyView), Window(AnyView), Wide(AnyView, f32), Stack(About, f64), Text(String) }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let parts: Vec<AnyElement> = self.parts.iter().map(|p| match p {
            Part::View(v) => v.clone().into_any_element(),
            Part::Row(gap, of) => div().flex().items_start().h_full().gap(px(*gap)).children(of.iter().cloned()).into_any_element(),
            Part::Checks(gap, of) => look::check(1., div().flex().items_start().h_full().gap(px(*gap)).children(of.iter().cloned())).into_any_element(),
            Part::Window(v) => div().w(px(woke_panel::WIDTH)).h_full().child(look::check(1., v.clone())).into_any_element(),
            Part::Wide(v, width) => div().w(px(*width)).h_full().child(look::check(1., v.clone())).into_any_element(),
            Part::Stack(a, n) => stack_value(a, *n).unwrap_or_else(|| div().child("no stack line").into_any_element()),
            Part::Text(t) => div().num(XS).text_color(FAINT).my(px(6.)).children(t.lines().map(|l| div().child(l.to_string()))).into_any_element(),
        }).collect();
        let ground = div().size_full().bg(rgb(0x30363c)).text_color(FG).font_family("Inter");
        if self.inside {
            ground.child(look::check(1., div().w(px(woke_panel::WIDTH)).h_full().overflow_hidden().bg(PANEL_SOLID).px(px(28.)).py(px(12.)).children(parts)))
        } else {
            ground.p(px(20.)).flex().flex_wrap().items_start().content_start().gap(px(24.)).children(parts)
        }
    }
}

/// A panel in the window's own size.
struct Boxed(Entity<Panel>);
impl Render for Boxed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex_none().w(px(woke_panel::WIDTH)).h_full().child(self.0.clone())
    }
}
const FIREBALL: &str = "Item Class: Skill Gems\r\nRarity: Gem\r\nFireball\r\n--------\r\nProjectile, Spell, AoE, Fire\r\nLevel: 20 (Max)\r\nCost: 25 Mana\r\nQuality: +20% (augmented)\r\n--------\r\nRequirements:\r\nLevel: 70\r\nInt: 155\r\n--------\r\nUnleashes a ball of fire towards a target which explodes, damaging nearby foes.\r\n--------\r\nPlace into an item socket of the right colour to gain this skill. Right click to remove from a socket.";

/// The app's own saved prices, all at a tenth of a chaos until yesterday, and one session of opened decks.
fn own_files(now: f64) -> woke_panel::own::Files {
    Arc::new(move |op, _| Some(match op {
        "market-daily-item" => (1..14).map(|d| json!({ "date": woke_net::prices::poe2::utc_day(now - d as f64 * 86_400_000.), "chaos": 0.1 })).collect(),
        "deck-sessions-list" => json!([{ "decks": 500, "cards": [{ "name": "The Doctor", "qty": 2 }, { "name": "Rain of Chaos", "qty": 498 }] }]),
        _ => return None,
    }))
}

/// What the app lends a tooltip by name and an item's menu.
fn lend(shop: &Shop, kept: &Path, cx: &mut App) {
    struct Menu;
    impl woke_panel::ties::MenuTies for Menu {
        fn stash(&self, _: &str) {}
        fn search_keys(&self) -> Option<String> { Some("Ctrl + Space".into()) }
        fn search(&self, _: &str, _: &mut App) {}
        fn watched(&self, _: &str, _: &str, _: &str) -> Option<bool> { Some(false) }
        fn menu_hint(&self) -> bool { std::env::var("WOKE_MENU_HINT").is_ok() }
        fn menu_known(&self, _: &mut App) {}
        fn wiki(&self, _: &str, _: &mut App) {}
        fn lookup(&self, _: &'static str, _: &str, _: &mut App) {}
        fn check(&self, _: woke_core::ParsedItem, _: Option<String>, _: gpui::Point<gpui::Pixels>, _: &mut App) {}
        fn trade(&self, _: &str, _: &mut App) {}
        fn watch(&self, _: &str, _: &str, _: &str, _: bool, _: &mut App) -> woke_panel::ties::Undo { std::rc::Rc::new(|_| {}) }
    }
    let game = if shop.data.is_poe2() { Game::Poe2 } else { Game::Poe1 };
    let kit = Kit::new(shop.data.clone(), Tables::load(&shop.public.join("data"), game).unwrap(), &shop.public.join("data"), &kept.join("lend"));
    let _ = kit.tiers.set(woke_price::actions::Tiers::load(&shop.public.join("data"), game).unwrap());
    let market = shop.market(Site::Listed);
    let sources = Sources { history: History::new(&market.client, kept), unid: Arc::new(UnidPrices::new(&market.client, kept.join("none"), || {})), chances: None, league_start: None, leagues: Arc::from([]) };
    cx.set_global(woke_panel::ties::Ties { market: Some(market), sources: Some(sources), kit: Some(Arc::new(kit)), menu: Some(std::rc::Rc::new(Menu)), stash: Some(Arc::new(woke_panel::ties::Stash::new(|_| Some(serde_json::json!({ "tabs": [{ "items": [{ "name": "", "typeLine": "Deafening Essence of Greed", "stack": 34 }, { "name": "", "typeLine": "Iron Rune", "stack": 1200 }] }] }))))), files: Some(own_files(shop.now)), bosses: Default::default() });
}

/// `prices <out folder> roll`: the held search's price when it changes, in both
/// games. When it can be read, against one that doesn't move, and what a drawing costs.
async fn rolls(shops: &[Arc<Shop>; 2], win: AnyWindowHandle, out: &Path, cx: &mut AsyncApp) {
    use std::time::Instant;
    let own = |name: &str| format!("Item Class: Stackable Currency\r\nRarity: Currency\r\n{name}\r\n--------\r\nStack Size: 12/20\r\n--------\r\nx");
    let mid = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); v[v.len() / 2] };
    let draw = |w: &mut Window, cx: &mut App| { let t = Instant::now(); w.refresh(); w.draw(cx).clear(cx); t.elapsed().as_secs_f64() * 1000. };
    // How far two pictures are apart, in all.
    let apart = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as f64).sum::<f64>();
    for (game, shop, name) in [("poe1", &shops[0], "Orb of Annulment"), ("poe2", &shops[1], "Orb of Alchemy")] {
        let about = shop.about(Site::Empty, &own(name));
        let first = about.unit;
        // A new one each time: its first drawing.
        let fresh = |moves: bool, cx: &mut AsyncApp| win.update(cx, |view, w, cx| {
            cx.set_reduce_motion(!moves);
            w.resize(size(px(woke_panel::WIDTH), px(200.)));
            let v = cx.new(|_| NinjaVerdict::new(about.clone(), None, 12., true));
            view.downcast::<Stage>().unwrap().update(cx, |st, cx| { (st.parts, st.inside) = (vec![Part::View(v.clone().into())], true); cx.notify() });
            (v, draw(w, cx))
        }).unwrap();
        let shot = |cx: &mut AsyncApp| win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
        // Its pictures and letters are read once.
        for _ in 0..10 { fresh(false, cx); cx.background_executor().timer(Duration::from_millis(60)).await }
        let (_, _) = fresh(false, cx);
        let still = shot(cx);
        let (v, _) = fresh(true, cx);
        assert!(shot(cx).as_raw() == still.as_raw(), "{game}: the first picture has the whole price in place");
        // The same price again stays put.
        win.update(cx, |_, w, cx| draw(w, cx)).unwrap();
        assert!(shot(cx).as_raw() == still.as_raw(), "{game}: a drawing with the same price moves nothing");
        still.save(out.join(format!("roll-before-{game}.png"))).unwrap();

        let other = if first == PriceUnit::Divine { PriceUnit::Exalt } else { PriceUnit::Divine };
        let (off, _) = fresh(false, cx);
        win.update(cx, |_, w, cx| { off.update(cx, |v, cx| v.set_unit(other, cx)); draw(w, cx) }).unwrap();
        let end = shot(cx);
        assert!(end.as_raw() != still.as_raw(), "{game}: another price");
        end.save(out.join(format!("roll-after-{game}.png"))).unwrap();
        let whole = apart(end.as_raw(), still.as_raw());
        let mut said = vec![];
        for ms in [0u64, 16, 33, 50, 67, 83, 100, 133, 167, 230] {
            let (v, _) = fresh(true, cx);
            let at = win.update(cx, |_, w, cx| {
                v.update(cx, |v, cx| v.set_unit(other, cx));
                draw(w, cx);
                let from = Instant::now();
                std::thread::sleep(Duration::from_millis(ms));
                let at = from.elapsed().as_secs_f64() * 1000.;
                draw(w, cx);
                at
            }).unwrap();
            let now = shot(cx);
            if [33, 67].contains(&ms) { now.save(out.join(format!("roll-{ms}-{game}.png"))).unwrap() }
            said.push(format!("{at:.0} ms {:.0}%", apart(now.as_raw(), end.as_raw()) / whole * 100.));
            if ms == 230 { assert!(now.as_raw() == end.as_raw(), "{game}: it ends in place") }
        }
        println!("{game}: still to go, of old to new: {}", said.join(", "));
        drop(v);

        // What drawing costs: the first, one at rest, and one on the way.
        let mut costs = [vec![], vec![], vec![], vec![]];
        for _ in 0..80 {
            costs[0].push(fresh(false, cx).1);
            let (v, t) = fresh(true, cx);
            costs[1].push(t);
            costs[2].push(win.update(cx, |_, w, cx| draw(w, cx)).unwrap());
            costs[3].push(win.update(cx, |_, w, cx| { v.update(cx, |v, cx| v.set_unit(other, cx)); draw(w, cx); draw(w, cx) }).unwrap());
        }
        let [off, on, rest, going] = costs.map(mid);
        println!("{game}: first drawing {on:.2} ms, with animations off {off:.2}; at rest {rest:.2}, on the way {going:.2}");
    }
}

type Made = (Vec<Part>, bool);
struct Shot { name: &'static str, size: (f32, f32), wait: u64, make: Box<dyn Fn(&mut Window, &mut App) -> Made> }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let fixtures = public.join("../../testing/fixtures");
    let kept = out.join("kept");
    // Yesterday's answers would hide a change in what is asked.
    let _ = std::fs::remove_file(kept.join("ninja-daily.json"));
    std::fs::create_dir_all(&kept).unwrap();
    woke_panel::item_tip::set_data_root(public.clone());
    let one = Arc::new(Shop::new(&public, &fixtures, &kept, false));
    let two = Arc::new(Shop::new(&public, &fixtures, &kept, true));
    let rolling = [one.clone(), two.clone()];
    let shots = shots(one, two, kept);
    let full = size(px(1620.), px(1800.));
    // `LOOK_ICONS`: another folder of game art, laid out as poecdn.com has it.
    let icons = std::env::var_os("LOOK_ICONS").map_or(fixtures.join("icons"), PathBuf::from);
    // `LOOK_LATER=700` draws them that many ms on, for what moves by itself.
    let later: u64 = std::env::var("LOOK_LATER").ok().and_then(|n| n.parse().ok()).unwrap_or(60);
    // `LOOK_MOUSE=200,300` holds the mouse there.
    let mouse = std::env::var("LOOK_MOUSE").ok().and_then(|m| { let (x, y) = m.split_once(',')?; Some(point(px(x.parse().ok()?), px(y.parse().ok()?))) });
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    run(move |cx, done| {
        woke_ui::init(assets.as_ref(), cx);
        // `LOOK_SET="woke.textScale=140"` draws them in another look.
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage { parts: vec![], inside: true }));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            if only == "roll" { rolls(&rolling, win, &out, cx).await; cx.update(done); return }
            for shot in shots.iter().filter(|s| s.name.contains(&only)) {
                // Bigger text needs a higher window to have the listings in.
                let s = size(px(shot.size.0), px(shot.size.1 * gpui::text_scale().max(1.).powf(1.6)));
                win.update(cx, |view, w, cx| {
                    w.resize(s);
                    let (parts, inside) = (shot.make)(w, cx);
                    view.downcast::<Stage>().unwrap().update(cx, |st, cx| { (st.parts, st.inside) = (parts, inside); cx.notify() });
                }).unwrap();
                // Twice: a hover card is placed by where its owner was drawn.
                for wait in [shot.wait, later] {
                    cx.background_executor().timer(Duration::from_millis(wait)).await;
                    if let Some(at) = mouse {
                        win.update(cx, |_, w, cx| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: at, modifiers: Default::default(), pressed_button: None }), cx); }).unwrap();
                    }
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                }
                let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                let file = out.join(format!("{}.png", shot.name));
                img.save(&file).unwrap();
                println!("{} {}x{}", file.display(), img.width(), img.height());
                for (i, list) in LISTS.take().into_iter().enumerate() {
                    let text = win.update(cx, |_, _, cx| list.read(cx).dump()).unwrap();
                    std::fs::write(out.join(format!("{}-{i}.txt", shot.name)), text).unwrap();
                }
            }
            cx.update(done);
        }).detach();
    });
}

fn shots(one: Arc<Shop>, two: Arc<Shop>, kept: PathBuf) -> Vec<Shot> {
    let mut all: Vec<Shot> = vec![];
    let mut add = |name, size, wait, make: Box<dyn Fn(&mut Window, &mut App) -> Made>| all.push(Shot { name, size, wait, make });

    // Instant cards: (picture, PoE 2, item)
    let own = |name: &str, stack: &str| format!("Item Class: Stackable Currency\r\nRarity: Currency\r\n{name}\r\n--------\r\nStack Size: {stack}\r\n--------\r\nx");
    let rune = "Item Class: Augment\r\nRarity: Currency\r\nBody Rune\r\n--------\r\nStack Size: 1/10".to_string();
    let cards: Vec<(&'static str, bool, String)> = vec![
        ("card-currency-stack", false, own("Orb of Annulment", "14/20")), ("card-divine", false, one.item("currency-divine")), ("card-chaos", false, one.item("currency-chaos")),
        ("card-div-card", false, one.item("card-the-doctor")), ("card-scarab", false, one.item("scarab-ambush-containment-329")), ("card-gem", false, one.item("gem-enlighten")),
        ("chips-card-imbue", false, FIREBALL.into()), ("chips-card-deck", false, one.item("currency-stacked-deck")), ("chips-card-gem", false, FIREBALL.into()),
        ("card-beast", false, one.item("beast-craicic-vassal")), ("chips-card-own-decks", false, one.item("currency-stacked-deck")), ("card-own-days", false, own("Orb of Annulment", "14/20")), ("card-no-price", false, one.item("card-the-calling")),
        ("card-poe2-currency", true, own("Orb of Alchemy", "12/20")), ("card-poe2-divine", true, own("Divine Orb", "3/10")), ("card-poe2-exalted", true, own("Exalted Orb", "20/20")), ("card-poe2-rune", true, rune.clone()),
    ];
    for (name, poe2, text) in cards {
        let shop = if poe2 { two.clone() } else { one.clone() };
        let kept = kept.clone();
        add(name, (820., if name.starts_with("chips") { 700. } else { 420. }), 700, Box::new(move |_, cx| {
            if name.contains("own-") { lend(&shop, &kept, cx) }
            let about = shop.about(Site::Empty, &text);
            println!("{name}: answers {}, {:?}", InstantCard::answers(&about), about.found().map(|f| (f.row.name, f.row.chaos)));
            (vec![Part::View(cx.new(|cx| { let mut c = InstantCard::new(about, Span::Week); c.load(cx); c.hover_imbue(name == "chips-card-imbue", cx); c }).into())], false)
        }));
    }

    // The held search's card and the stack line.
    let shop = (one.clone(), two.clone());
    add("held", (woke_panel::WIDTH, 780.), 60, Box::new(move |_, cx| {
        let (one, two) = &shop;
        let mut parts = vec![];
        for (shop, text, need) in [(one, own("Orb of Annulment", "14/20"), 14.), (one, one.item("card-the-doctor"), 2.), (one, one.item("currency-chaos"), 1.), (two, own("Orb of Alchemy", "12/20"), 12.), (two, own("Exalted Orb", "20/20"), 20.)] {
            let about = shop.about(Site::Empty, &text);
            parts.push(Part::View(cx.new(|_| NinjaVerdict::new(about.clone(), None, need, true)).into()));
            parts.push(Part::Stack(about, need));
        }
        (parts, true)
    }));
    let (shop, dir) = (one.clone(), kept.clone());
    add("held-unid", (woke_panel::WIDTH, 330.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for quoted in [false, true] {
            let mut about = shop.about(Site::Empty, &shop.item("unique-watchers-eye"));
            let mut item = (*about.item).clone();
            (item.is_unidentified, item.unique_base) = (true, Some(item.info.clone()));
            about.item = Arc::new(item);
            let store = dir.join(if quoted { "quoted" } else { "none" });
            std::fs::create_dir_all(&store).unwrap();
            if quoted {
                let quote = json!({ "Covens": { "Watcher's Eye": { "chaos": 45, "listings": 12, "ts": shop.now - 2. * 3_600_000. } } });
                std::fs::write(store.join("unid-prices.json"), quote.to_string()).unwrap();
            }
            let unid = Arc::new(UnidPrices::new(&about.market.client, store, || {}));
            parts.push(Part::View(cx.new(|_| NinjaVerdict::new(about, Some(unid), 1., false)).into()));
        }
        (parts, true)
    }));

    // The mark and its chart.
    type Chart = (&'static str, bool, &'static str, Option<ChartRange>, Option<f32>, bool);
    let charts: [Chart; 7] = [
        ("chart-league", false, "unique-headhunter", Some(ChartRange::League), None, false), ("chart-league-hover", false, "card-the-doctor", Some(ChartRange::League), Some(0.5), false),
        ("chart-league-past-today", false, "card-the-doctor", Some(ChartRange::League), Some(0.97), false), ("chart-week", false, "unique-headhunter", Some(ChartRange::Week), Some(0.4), false),
        ("chart-day", false, "unique-headhunter", Some(ChartRange::Day), Some(0.7), true), ("chart-mine", false, "rare-ring", Some(ChartRange::Mine), None, true),
        ("chart-poe2", true, "Chaos Orb", Some(ChartRange::League), Some(0.6), false),
    ];
    for (name, poe2, item, range, hover, more) in charts {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        let text = if poe2 { own(item, "4/20") } else { shop.item(item) };
        add(name, (820., 230.), 700, Box::new(move |_, cx| {
            let about = shop.about(Site::Empty, &text);
            let (now, chaos) = (shop.now, about.found().map_or(100., |f| f.row.chaos));
            let line = |n: usize, step: f64| (0..n).map(|i| Reading { ts: now - (n - 1 - i) as f64 * step, chaos: chaos * (1. + 0.06 * (i as f64 * 0.9).sin()) }).collect::<Vec<_>>();
            let saved = if more { Kept { saved: line(140, 1_800_000.), mine: line(5, DAY * 1.3) } } else { Kept::default() };
            let mark = cx.new(|cx| NinjaMark::new(about.clone(), History::new(&about.market.client, &kept), saved, cx));
            let chart = mark.read(cx).chart();
            mark.update(cx, |m, cx| m.set_listings(about.near().map(|f| f.row.chaos * 1.4), true, cx));
            mark.update(cx, |m, cx| m.toggle(cx));
            chart.update(cx, |c, cx| { if let Some(r) = range { c.pick(r, cx) } c.point_at(hover, cx) });
            let said = mark.read(cx).hover_text(cx);
            (vec![Part::View(mark.into()), Part::View(chart.into()), Part::Text(said)], true)
        }));
    }
    let (shop, dir) = (one.clone(), kept.clone());
    add("mark-states", (woke_panel::WIDTH, 480.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for (item, times, fits) in [("unique-headhunter", 1.02, true), ("unique-headhunter", 0.6, true), ("unique-headhunter", 1., false), ("rare-ring", 1., true)] {
            let about = shop.about(Site::Empty, &shop.item(item));
            let mine = (0..4).map(|i| Reading { ts: shop.now - (3 - i) as f64 * DAY, chaos: 50. + i as f64 * 5. }).collect();
            let kept = if item == "rare-ring" { Kept { mine, ..Default::default() } } else { Kept::default() };
            let mark = cx.new(|cx| NinjaMark::new(about.clone(), History::new(&about.market.client, &dir), kept, cx));
            mark.update(cx, |m, cx| m.set_listings(about.near().map(|f| f.row.chaos * times), fits, cx));
            let said = mark.read(cx).hover_text(cx);
            parts.extend([Part::View(mark.into()), Part::Text(said)]);
        }
        (parts, true)
    }));

    // The bulk exchange.
    let scarab = one.item("scarab-ambush-containment-329").replace("3/20", "20/20");
    let ask = |tag: &str| Ask { tag: tag.into(), ..Default::default() };
    type Bulk = (&'static str, bool, String, Ask, Site, Option<Side>, u64, f32);
    let bulks: Vec<Bulk> = vec![
        ("bulk", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Offers, Some(Side::Chaos), 500, 700.),
        ("bulk-divine-side", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Offers, Some(Side::Divine), 500, 480.),
        ("bulk-saved-answer", false, one.item("currency-divine"), ask("divine"), Site::Saved, None, 500, 480.),
        ("bulk-side-fails", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::SideFails, Some(Side::Chaos), 500, 300.),
        ("bulk-loading", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Slow, None, 60, 420.),
        ("bulk-busy", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Busy, None, 500, 300.),
        ("bulk-empty", false, scarab, ask("ambush-scarab-of-containment"), Site::Empty, None, 500, 300.),
        ("bulk-map", false, one.item("map-rare-t16"), ask("map-16"), Site::Offers, Some(Side::Chaos), 500, 560.),
        ("bulk-poe2", true, own("Orb of Annulment", "10/20"), ask("annul"), Site::Offers, Some(Side::Exalt), 500, 480.),
    ];
    for (name, poe2, text, ask, site, side, wait, high) in bulks {
        let shop = if poe2 { two.clone() } else { one.clone() };
        add(name, (woke_panel::WIDTH, high), wait, Box::new(move |_, cx| {
            let about = shop.about(site, &text);
            let table = cx.new(|cx| BulkTable::new(about, ask.clone(), false, cx));
            if let Some(side) = side {
                let t = table.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(250)).await;
                    cx.update(|cx| {
                        t.update(cx, |t, cx| t.pick_side(side, cx));
                    });
                }).detach();
            }
            (vec![Part::View(table.into())], true)
        }));
    }

    // The whole window, with its price parts: (picture, PoE 2, item, answers, steps)
    type Whole = (&'static str, bool, String, Site, &'static [&'static str]);
    let whole: Vec<Whole> = vec![
        ("window-held", false, own("Orb of Annulment", "14/20"), Site::Offers, &[]),
        ("window-chaos", false, one.item("currency-chaos"), Site::Offers, &[]), ("window-retired", false, one.item("fragment-sacrifice-at-dawn"), Site::Offers, &[]),
        ("window-map", false, one.item("map-rare-t16"), Site::Offers, &["online"]), ("window-map-listed", false, one.item("map-rare-t16"), Site::Doors, &["search"]), ("window-map-exchange", false, one.item("map-rare-t16"), Site::Offers, &["exchange"]),
        ("window-chart", false, one.item("card-the-doctor"), Site::Offers, &["chart"]),
        ("window-poe2-held", true, rune, Site::Offers, &["online"]), ("window-poe2-bulk", true, own("Orb of Annulment", "10/20"), Site::Offers, &[]),
    ];
    let armour = one.item("rare-body-armour-tiers");
    let staff = std::fs::read_to_string(two.fixtures.join("poe2/HighDamageRareItem.txt")).unwrap();
    let map = |name: &str| one.item(name);
    let poe2 = |name: &str| std::fs::read_to_string(two.fixtures.join(format!("poe2/{name}.txt"))).unwrap();
    // A line the trade site has no filter for, and one nobody knows.
    let unread = |name: &str, after: &str| one.item(name).replacen(after, &format!("{after}\n2% additional Physical Damage Reduction per Keystone\n+5 to Something the app never saw"), 1);
    let whole: Vec<Whole> = whole.into_iter().chain([
        ("value-rare", false, armour.clone(), Site::Listed, &[][..]), ("value-pressed", false, armour.clone(), Site::Listed, &["value"]),
        ("value-guess", false, one.item("rare-ring"), Site::Offers, &[]), ("value-oils", false, one.item("rare-onyx-amulet-anointed"), Site::Offers, &["hidden", "click=Allocates"]),
        ("value-unread-unique", false, unread("unique-kaoms-heart", "+500 to maximum Life"), Site::Empty, &[]), ("value-unread-rare", false, unread("rare-body-armour-tiers", "to Fire Resistance"), Site::Empty, &[]),
        ("value-warrant", false, WARRANT.into(), Site::Empty, &["click=Shield Crush", "click=Pulverise", "click=Brutality"]), ("value-poe2", true, poe2("ArmourHighValueRareItem"), Site::Offers, &["click=Armour"]),
        ("value-catalyst", false, one.item("rare-belt-catalysed"), Site::Offers, &[]),
    ]).chain([
        ("map-bad", false, map("map-rare-t16-deadly"), Site::Offers, &["map=bad=Hexproof", "map=want=two Unique"][..]),
        ("map-picked", false, map("map-originator-elder"), Site::Offers, &["map=has=Accuracy", "map=not=Poison", "map=tile=Drops"]),
        ("map-goal", false, map("map-originator-more"), Site::Offers, &["map=goal=Currency", "map=save=Mine", "map=farm-menu=Mine"]),
        ("map-kinds", false, map("map-citadel"), Site::Offers, &["map=kinds"]),
        ("map-list", false, map("map-citadel"), Site::Offers, &["map=list"]),
        ("map-added", false, map("map-rare-t16"), Site::Offers, &["map=not=Chilled Ground", "map=list=reflect"]),
        ("map-chart", false, map("chart-sandy-seabed"), Site::Offers, &[]),
        ("map-nightmare", false, map("map-nightmare-330"), Site::Offers, &[]),
        ("map-nightmare-mods", false, map("map-nightmare-330"), Site::Offers, &["map=fold"]),
        ("map-nightmare-grid", false, map("map-nightmare-330"), Site::Offers, &["map=grid"]),
        ("map-nightmare-vaults", false, map("map-nightmare-330"), Site::Offers, &["map=vaults"]),
        ("map-valdo", false, map("map-valdo"), Site::Valdo, &["map=not=Flask Charges", "map=bad=Suppress", "map=want=The Feared", "search"]),
        ("map-valdo-reward", false, map("map-valdo-void"), Site::Offers, &["map=reward=head"]),
        ("map-poe2-waystone", true, poe2("RareWaystoneT15Corrupted"), Site::Offers, &[]),
        ("map-poe2-bad", true, poe2("RareWaystoneT15Corrupted"), Site::Offers, &["map=bad=less Recovery"]),
        ("map-poe2-list", true, poe2("RareWaystoneT15Corrupted"), Site::Offers, &["map=has=Abyss", "map=list=Prefix"]),
        ("map-poe2-higher", true, poe2("RareWaystoneT15Corrupted"), Site::Empty, &["map=min=Stones 150", "map=min=Revives 3", "map=save=Juicy", "search"]),
        ("map-poe2-saved", true, poe2("RareWaystoneT15Corrupted"), Site::Offers, &["map=min=Stones 100", "map=save=Juicy 16s", "map=min=Rarity 60", "map=save=Cheap runs"]),
        ("map-poe2-sort", true, poe2("RareWaystoneT15Corrupted"), Site::Offers, &["map=list", "map=sort=Pack"]),
        ("map-higher", false, map("map-rare-t16-330"), Site::Empty, &["map=min=Drops 120", "map=save=Mine", "search"]),
        ("map-poe2-tablet", true, poe2("TabletCorruptedFiveMods"), Site::Offers, &[]),
        ("map-poe2-logbook", true, poe2("Logbook"), Site::Offers, &[]), ("map-poe2-saga", true, poe2("SagaOlroth"), Site::Offers, &[]),
        ("window-doors", false, armour.clone(), Site::Doors, &["search"] as &'static [&'static str]), ("window-doors-over", false, armour.clone(), Site::Doors, &["search", "over=3"]),
        ("window-doors-again", false, armour.clone(), Site::Doors, &["search", "over=0"]), ("window-sign-in", false, armour.clone(), Site::SignedOut, &["search"]),
        ("window-ring", false, one.item("rare-ring"), Site::Listed, &["search"]), ("window-poe2-ring", true, poe2("RareRingResLife"), Site::Listed, &["search"]),
        ("window-poe2-doors", true, staff.clone(), Site::Doors, &["search"]), ("window-poe2-doors-over", true, staff.clone(), Site::Doors, &["search", "over=3"]), ("window-currency-sign-in", false, one.item("scarab-ambush-containment-329"), Site::SignedOut, &["search"]), ("window-poe2-currency-sign-in", true, own("Orb of Annulment", "10/20"), Site::SignedOut, &["search"]),
        ("window-poe2-sign-in", true, staff, Site::SignedOut, &["search", "over=1"]),
    ]).collect();
    // The header's chips and strips, with the dust line switched on for one.
    std::fs::create_dir_all(kept.join("kit")).unwrap();
    let _ = std::fs::remove_file(kept.join("kit/folded.json"));
    let jack = one.item("unique-carcass-jack-6l");
    let high = jack.replace("140(120", "149(120").replace("+62(", "+69(").replace("+11(", "+12(").replace("45(", "49(");
    let fireball = FIREBALL.to_string();
    let chips: Vec<Whole> = vec![
        ("chips-drops", false, one.item("card-the-doctor"), Site::Empty, &[]), ("chips-deck", false, one.item("currency-stacked-deck"), Site::Empty, &[]),
        ("chips-imbue", false, FIREBALL.into(), Site::Empty, &["hover=imbue"]),
        ("chips-viscera", false, one.item("viscera-greater-skeletal-leg"), Site::Empty, &[]), ("chips-viscera-tier", false, one.item("viscera-greater-skeletal-leg"), Site::Empty, &["tier=0"]),
        ("chips-ultimatum", false, one.item("ultimatum-cards"), Site::Empty, &[]), ("chips-ultimatum-currency", false, one.item("ultimatum-currency"), Site::Empty, &[]),
        ("chips-temple", false, one.item("chronicle-atzoatl"), Site::Empty, &[]), ("chips-temple-mine", false, one.item("chronicle-atzoatl"), Site::Empty, &["temple"]),
        ("chips-unique", false, high, Site::Empty, &[]), ("chips-dust-verdict", false, jack, Site::Empty, &[]), ("chips-poe2-unique", true, two.item("../poe2/MoriorInvictus"), Site::Empty, &[]),
        ("chips-menu", false, armour.clone(), Site::Listed, &["menu=to Fire Resistance"]), ("chips-poe2-menu", true, poe2("HighDamageRareItem"), Site::Listed, &["menu=Physical Damage"]),
        ("chips-logbook", false, LOGBOOK.into(), Site::Empty, &["area=II"]),
        ("chips-base", false, one.item("normal-glorious-plate"), Site::Empty, &[]),
        ("chips-gem", false, fireball.clone(), Site::Empty, &["gem=21/20c"]), ("chips-gem-vaal", false, fireball.clone(), Site::Empty, &["hover=vaal"]),
        ("chips-gem-folded", false, fireball, Site::Empty, &["fold=gem-versions"]), ("chips-gem-enlighten", false, one.item("gem-enlighten"), Site::Empty, &["fold=gem-versions"]),
    ];
    let rest: Vec<Whole> = vec![
        ("rest-keep", false, one.item("beast-wild-hellion-alpha-keep"), Site::Beasts, &["search", "later:keep"]), ("rest-keep-off", false, one.item("beast-wild-hellion-alpha-keep"), Site::Beasts, &["search"]),
        ("rest-item-menu", false, one.item("rare-body-armour-tiers"), Site::Listed, &["search", "later:item-menu=0"]), ("rest-poe2-item-menu", true, poe2("HighDamageRareItem"), Site::Listed, &["search", "later:item-menu=1"]),
        ("rest-corpse", false, one.item("beast-craicic-vassal"), Site::Empty, &[]), ("rest-flask", false, one.item("magic-flask"), Site::Empty, &[]),
        ("rest-links", false, one.item("unique-carcass-jack-6l"), Site::Empty, &[]), ("rest-links-colours", false, one.item("unique-carcass-jack-6l"), Site::Empty, &["colours"]),
        ("rest-poe2-charm", true, poe2("CharmQuality"), Site::Empty, &[]), ("rest-poe2-relic", true, poe2("MagicRelic"), Site::Empty, &[]), ("rest-poe2-keystone", true, poe2("UniqueKeystone"), Site::Empty, &[]),
        ("rest-poe2-chart", true, own("Orb of Annulment", "10/20"), Site::Offers, &["chart"]),
    ];
    for (name, poe2, text, site, steps) in whole.into_iter().chain(chips).chain(rest) {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (woke_panel::WIDTH + 40., 900.), 700, Box::new(move |w, cx| {
            let About { item, data, market, league, chances, .. } = shop.about(site, &text);
            let tables = Tables::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
            let presets = create_presets(&data, &tables, &item, &Options { map_search: true, ..Options::new(&league) }).unwrap();
            // Each picture starts on a fresh profile.
            let own = kept.join("kit").join(name).join("game");
            let _ = std::fs::remove_dir_all(&own);
            if name.starts_with("chips-") {
                std::fs::create_dir_all(&own).unwrap();
                for f in std::fs::read_dir(kept.join("kit")).unwrap().flatten().filter(|f| f.path().is_file()) { std::fs::copy(f.path(), own.join(f.file_name())).unwrap(); }
            }
            let kit = Arc::new(Kit::new(data, tables, &shop.public.join("data"), &own));
            if name == "chips-dust-verdict" { let mut player = kit.player(); player.disenchant = (true, 5000.); kit.set_player(player) }
            let sources = Sources {
                history: History::new(&market.client, &kept), unid: Arc::new(UnidPrices::new(&market.client, kept.join("none"), || {})), chances, league_start: None, leagues: Arc::from([league.clone(), "Standard".into(), "Hardcore".into()]),
            };
            let now = market.client.now();
            // Only the first rows are in the picture, so each game shows its own half.
            let trips = if poe2 {
                [Trip::Limited(Some(now + 42_000.)), Trip::Failed("Resource not found".into()), Trip::Limited(None), Trip::Expired]
            } else { [Trip::InDemand, Trip::Sending, Trip::Travelling(now + 60_000.), Trip::Travelling(0.)] };
            for (i, trip) in trips.into_iter().enumerate() { market.client.trips().set(&format!("pass{i}"), trip) }
            let web = woke_panel::Web { builtin: site == Site::SignedOut, signs_in: true, ..Default::default() };
            let panel = cx.new(|cx| Panel::new(kit, Check { item, presets }, league, cx).with_web(web).with_market(market).with_prices(sources, cx));
            // These need a file or an answer first.
            let late = name.starts_with("value-") || steps.iter().any(|s| s.starts_with("tier=") || *s == "hover=imbue");
            panel.update(cx, |p, cx| { p.begin(cx); if !late { for s in steps.iter().filter(|s| !s.starts_with("later:")) { p.show(s, w, cx) } } });
            if steps.iter().any(|s| s.starts_with("later:")) {
                let (panel, win) = (panel.clone(), w.window_handle());
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(450)).await;
                    let _ = win.update(cx, |_, w, cx| panel.update(cx, |p, cx| for s in steps.iter().filter_map(|s| s.strip_prefix("later:")) { p.show(s, w, cx) }));
                }).detach();
            }
            if late {
                let (panel, win) = (panel.clone(), w.window_handle());
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(400)).await;
                    let _ = win.update(cx, |_, w, cx| panel.update(cx, |p, cx| for s in steps { p.show(s, w, cx) }));
                }).detach();
            }
            (vec![Part::Window(panel.into())], false)
        }));
    }

    // What is round a check, and checks that aren't one: (picture, PoE 2, item, answers, league, steps)
    type Framed = (&'static str, bool, String, Site, &'static str, &'static [&'static str]);
    let read = |path: &str| std::fs::read_to_string(one.fixtures.join(format!("{path}.txt"))).unwrap();
    let ruby_ring = || read("poe2/RareRingResLife").replace("Gold Ring", "Ruby Ring").replace("{ Implicit Modifier }", "{ Implicit Modifier \u{2014} Elemental, Fire, Resistance }").replace("12(6-15)% increased Rarity of Items found", "+25(20-30)% to Fire Resistance");
    let (armour, poe2_rare) = (one.item("rare-body-armour-tiers"), read("poe2/HighDamageRareItem"));
    let magic = "Item Class: Belts\r\nRarity: Magic\r\nStout Something of Nowhere\r\n--------\r\nItem Level: 80\r\n--------\r\n+20 to maximum Life\r\n";
    let shaped = "Item Class: Amulets\r\nRarity: Unique\r\nOnyx Amulet\r\n--------\r\nRequirements:\r\nLevel: 20\r\n--------\r\nItem Level: 85\r\n--------\r\n+12 to all Attributes (implicit)\r\n--------\r\nUnidentified\r\n";
    let framed: Vec<Framed> = vec![
        // Lines nobody picked: each on one row while the row has room for it.
        ("lines-poe2", true, FORMATION.into(), Site::Runes, "Forbidden Rites", &["click=Strength and Dexterity", "search"]),
        ("lines-poe2-all", true, FORMATION.into(), Site::Runes, "Forbidden Rites", &["click=Strength and Dexterity", "click=Spirit", "click=Life Regen", "click=Armour and", "search"]),
        ("lines-catalysed", false, one.item("unique-belt-catalysed"), Site::Listed, "Covens", &["search"]), ("lines-eldritch", false, one.item("rare-eldritch"), Site::Listed, "Covens", &["search"]),
        ("lines-cluster", false, one.item("rare-cluster-large"), Site::Listed, "Covens", &["search"]), ("lines-watchers-eye", false, one.item("unique-watchers-eye"), Site::Listed, "Covens", &["search"]),
        ("lines-map", false, one.item("map-rare-t16-deadly"), Site::Listed, "Covens", &[]), ("lines-waystone", true, read("poe2/RareWaystoneT15Corrupted"), Site::Listed, "Forbidden Rites", &[]),
        ("frame-wide", false, armour.clone(), Site::Listed, "Covens", &["wide", "search", "craft"]), ("frame-wide-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["wide", "search", "craft"]),
        ("frame-seller", false, armour.clone(), Site::Listed, "Covens", &["search"]), ("frame-seller-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["search"]),
        ("frame-short", false, own("Orb of Annulment", "14/20"), Site::Offers, "Covens", &["moved"]),
        ("frame-look", false, armour.clone(), Site::Listed, "Covens", &["look"]), ("frame-look-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["look"]),
        ("frame-league", false, armour.clone(), Site::Listed, "Hardcore Covens of the Long Name", &["league"]), ("frame-league-poe2", true, poe2_rare.clone(), Site::Listed, "Conquerors of Wraeclast", &["league"]),
        ("frame-allowance", false, armour.clone(), Site::Half, "Covens", &["search", "allowance"]), ("frame-allowance-poe2", true, poe2_rare.clone(), Site::Locked, "Forbidden Rites", &["search", "allowance"]),
        ("frame-sync-half", true, poe2_rare.clone(), Site::Half, "Forbidden Rites", &["search", "allowance"]), ("frame-sync-locked", true, poe2_rare.clone(), Site::Locked, "Forbidden Rites", &["search"]),
        ("frame-offer", false, armour.clone(), Site::Listed, "Standard", &["offer"]), ("frame-stale", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["stale"]),
        ("frame-update", false, armour.clone(), Site::Listed, "Covens", &["update"]), ("frame-update-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["update", "stale"]),
        ("frame-failed", false, armour.clone(), Site::Listed, "", &["failed"]), ("frame-loading", true, poe2_rare.clone(), Site::Listed, "", &["loading"]),
        ("frame-tour-mods", false, armour.clone(), Site::Listed, "Covens", &["search", "tour"]), ("frame-tour-listings", false, armour.clone(), Site::Listed, "Covens", &["search", "tour", "later:next"]),
        ("frame-tour-ninja", true, own("Orb of Annulment", "10/20"), Site::Offers, "Forbidden Rites", &["tour"]),
        ("add-build", false, armour.clone(), Site::Listed, "Covens", &["later:type="]), ("add-build-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["later:type="]),
        ("add-legacy-poe2", true, BELT.into(), Site::Listed, "Forbidden Rites", &["later:type=lega"]), ("add-legacy-in-poe2", true, BELT.into(), Site::Listed, "Forbidden Rites", &["later:add=legacy ruby"]),
        ("ties-menu", false, armour.clone(), Site::Listed, "Covens", &["search", "later:item-menu=0"]), ("flash-add", false, armour.clone(), Site::Listed, "Covens", &["later:flash=add-mod"]),
        ("odd-quest", false, read("quest-items/baleful-gem"), Site::Empty, "Covens", &[]), ("odd-quest-poe2", true, read("quest-items/poe2-sacrificial-heart"), Site::Empty, "Forbidden Rites", &[]),
        ("odd-quest-none", false, "Item Class: Quest Items\r\nRarity: Quest\r\nBrand New Relic\r\n--------\r\n".into(), Site::Empty, "Covens", &[]),
        ("odd-quest-failed", true, read("quest-items/poe2-sacrificial-heart"), Site::Empty, "Forbidden Rites", &["later:failed-notes"]),
        ("odd-new-unique", false, read("items-new-league/unique"), Site::Listed, "Covens", &[]), ("odd-new-unique-poe2", true, read("items-new-league/unique"), Site::Listed, "Forbidden Rites", &[]),
        ("odd-new-gem", false, read("items-new-league/gem-transfigured"), Site::Listed, "Covens", &[]), ("odd-new-fails", false, read("items-new-league/unique"), Site::Busy, "Covens", &[]),
        ("odd-unknown", false, magic.into(), Site::Empty, "Covens", &[]), ("odd-unreadable", true, "Not an item at all\r\nJust some words\r\n".into(), Site::Empty, "Forbidden Rites", &[]),
        // The first lines, with the loot filter's word on the item.
        ("top-unique-poe2", true, FORMATION.into(), Site::Runes, "Forbidden Rites", &[]), ("top-ring-poe2", true, read("poe2/RareRingResLife"), Site::Listed, "Forbidden Rites", &[]),
        ("top-ring-near-poe2", true, read("poe2/RareRingResLife"), Site::Listed, "Forbidden Rites", &["near"]), ("top-ring-value-poe2", true, read("poe2/RareRingResLife"), Site::Listed, "Forbidden Rites", &["value"]), ("top-own-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["scope"]),
        ("top-6l", false, one.item("rare-body-armour-tiers"), Site::Listed, "Covens", &[]), ("top-6l-top", false, one.item("rare-body-armour-tiers"), Site::Listed, "Covens", &["top"]),
        ("top-6l-own", false, one.item("rare-eldritch"), Site::Listed, "Covens", &["scope"]), ("top-6l-base", false, one.item("rare-eldritch"), Site::Listed, "Covens", &["scope", "scope"]),
        ("top-jack", false, one.item("unique-carcass-jack-6l"), Site::Listed, "Covens", &[]), ("top-colours", false, one.item("unique-carcass-jack-6l"), Site::Listed, "Covens", &["colours"]),
        ("top-cluster", false, one.item("rare-cluster-large"), Site::Listed, "Covens", &[]), ("top-magic", false, one.item("magic-ring"), Site::Listed, "Covens", &["scope"]),
        ("sweep-tick", false, one.item("rare-body-armour-tiers"), Site::Listed, "Covens", &["sweep=1 3"]), ("sweep-tick-poe2", true, read("poe2/RareRingResLife"), Site::Listed, "Forbidden Rites", &["sweep=2 0"]),
        ("unfold-closed", false, one.item("rare-ring"), Site::Listed, "Covens", &[]), ("unfold-open", false, one.item("rare-ring"), Site::Listed, "Covens", &["unfold=total Elemental"]),
        ("unfold-closed-poe2", true, ruby_ring(), Site::Listed, "Forbidden Rites", &[]), ("unfold-open-poe2", true, ruby_ring(), Site::Listed, "Forbidden Rites", &["unfold=total Elemental"]), ("unfold-ticked-poe2", true, ruby_ring(), Site::Listed, "Forbidden Rites", &["unfold=total Elemental", "click=Fire", "click=Cold"]),
        // A line of the listings pointed at, a side with no room asked for an empty one, and an added mod with its menu.
        ("seller", false, armour.clone(), Site::Listed, "Covens", &["search", "over=1"]), ("seller-poe2", true, poe2_rare.clone(), Site::Runes, "Forbidden Rites", &["search", "over=1"]),
        ("seller-tags", false, armour.clone(), Site::Runes, "Covens", &["search"]),
        // In a window its content is too high for: the scroll bar has room of its own.
        ("scrolls", false, one.item("rare-ring"), Site::Listed, "Covens", &["low", "search"]), ("scrolls-poe2", true, ruby_ring(), Site::Listed, "Forbidden Rites", &["low", "search"]),
        ("seller-wide", false, armour.clone(), Site::Listed, "Covens", &["wide", "search", "over=2"]), ("seller-ring-poe2", true, read("poe2/RareRingResLife"), Site::Listed, "Forbidden Rites", &["search", "over=1"]),
        ("full", false, full_ring(), Site::Listed, "Covens", &["empty=suffix"]), ("full-poe2", true, full_ring(), Site::Listed, "Forbidden Rites", &["empty=suffix"]),
        ("full-types-poe2", true, full_ring(), Site::Listed, "Forbidden Rites", &["type=empty"]),
        ("added", false, full_ring(), Site::Listed, "Covens", &["add=to Dexterity", "add=to Strength", "later:added-menu=0"]), ("added-poe2", true, full_ring(), Site::Listed, "Forbidden Rites", &["add=to Dexterity", "group=Count", "later:added-menu=0"]),
        ("sweep-ticked", false, one.item("rare-body-armour-tiers"), Site::Listed, "Covens", &["sweep=1 3", "sweep-drop"]),
        ("waiting-rows", false, armour.clone(), Site::Slow, "Covens", &["search"]), ("waiting-rows-poe2", true, poe2_rare.clone(), Site::Slow, "Forbidden Rites", &["search"]),
        ("waiting-old-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["search", "later:click=Attack Speed"]),
        ("waiting-old", false, armour.clone(), Site::Listed, "Covens", &["search", "later:click=maximum Life"]),
        ("top-folded", false, one.item("rare-eldritch"), Site::Listed, "Covens", &["mods-fold"]),
        ("tabs-pseudo", false, one.item("rare-eldritch"), Site::Listed, "Covens", &[]), ("tabs-base", false, one.item("rare-eldritch"), Site::Listed, "Covens", &["area=filters.preset_base_item"]),
        ("tabs-map", false, one.item("map-rare-t16"), Site::Listed, "Covens", &["craft"]), ("tabs-map-bulk", false, one.item("map-rare-t16"), Site::Listed, "Covens", &["bulk"]),
        ("tabs-waystone-poe2", true, read("poe2/RareWaystoneT15Corrupted"), Site::Listed, "Forbidden Rites", &[]), ("tabs-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["area=filters.preset_base_item"]),
        ("unid-pick", false, one.item("unique-mageblood-unid"), Site::Listed, "Covens", &[]), ("unid-taken", false, one.item("unique-mageblood-unid"), Site::Listed, "Covens", &["take", "list"]),
        ("unid-pick-poe2", true, read("poe2/UnidentifiedUnique"), Site::Listed, "Forbidden Rites", &[]), ("unid-taken-poe2", true, read("poe2/UnidentifiedUnique"), Site::Listed, "Forbidden Rites", &["take", "list"]),
        ("unid-influence", false, format!("{shaped}--------\r\nShaper Item\r\nElder Item\r\n"), Site::Listed, "Covens", &[]),
        ("timeless", false, one.item("unique-brutal-restraint-330"), Site::Listed, "Covens", &[]), ("gem-sockets", true, read("poe2/SkillGemSockets"), Site::Listed, "Forbidden Rites", &["search"]),
        ("warrant", false, WARRANT.into(), Site::Listed, "Covens", &[]), ("ties-row-menu", false, WARRANT.into(), Site::Listed, "Covens", &["later:menu=Determination"]),
    ];
    let (one_rare, poe2_worn) = (one.item("rare-body-armour-es"), poe2_rare.clone());
    for (name, poe2, text, site, league, steps) in framed {
        let (one_rare, poe2_worn) = (one_rare.clone(), poe2_worn.clone());
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        let width = if steps.contains(&"wide") { 640. } else { woke_panel::WIDTH };
        add(name, (width + 40., 900.), 900, Box::new(move |w, cx| {
            let market = shop.market(site);
            let tables = Tables::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
            let kit = Arc::new(Kit::new(shop.data.clone(), tables, &shop.public.join("data"), &kept.join(name).join("kit")));
            kit.read_unid_rules();
            if name.starts_with("ties") { lend(&shop, &kept, cx) }
            if name.starts_with("add-build") {
                let _ = kit.tiers.set(woke_price::actions::Tiers::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap());
                let worn = [one_rare.clone(), poe2_worn.clone()][poe2 as usize].clone();
                kit.set_build(Some(Arc::new(move || vec![("Body Armour".into(), worn.clone())])));
            }
            if name.starts_with("frame-seller") { kit.set_player(woke_choices::Choices::read(&json!({ "widgets": [{ "wmType": "price-check", "wokeTooltipLook": false, "showSeller": if poe2 { "ign" } else { "account" } }] }), poe2)) }
            let sources = Sources {
                history: History::new(&market.client, &kept), unid: Arc::new(UnidPrices::new(&market.client, kept.join("none"), || {})), chances: None, league_start: None, leagues: Arc::from([shop.league.into(), "Standard".into(), "Hardcore".into()]),
            };
            let item = parse(&shop.data, &text);
            println!("{name}: {:?}", item.as_ref().map(|i| i.info.name.clone()).map_err(|e| e.as_str()));
            let item = match item {
                Ok(item) if !league.is_empty() => item,
                other => {
                    let error = other.err().map(|e| e.as_str());
                    let odd = cx.new(|cx| Odd::new(kit, &text, error, league.into(), Some(market), Some(&sources), cx));
                    let o = odd.clone();
                    odd.update(cx, |o, cx| for s in steps.iter().filter(|s| !s.starts_with("later:")) { o.show(s, cx) });
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(500)).await;
                        cx.update(|cx| o.update(cx, |o, cx| { println!("{name}: settled {}", o.settled()); for s in steps.iter().filter_map(|s| s.strip_prefix("later:")) { o.show(s, cx) } }));
                    }).detach();
                    return (vec![Part::Window(odd.into())], false);
                }
            };
            let presets = create_presets(&shop.data, &kit.tables, &item, &Options { map_search: true, ..Options::new(league) }).unwrap();
            let panel = cx.new(|cx| Panel::new(kit, Check { item: Arc::new(item), presets }, league.into(), cx).with_unid(cx).with_market(market).with_prices(sources, cx));
            if name.starts_with("top-") {
                let chip = cx.new(|_| FilterChip::default());
                chip.update(cx, |c, cx| c.set(Some(Verdict { mark: Mark::Shown, title: "Shown by your filter".into(), rule: false }), cx));
                panel.update(cx, |p, _| p.filter_chip = Some(chip));
            }
            if name.starts_with("frame-sync") {
                // Every tool's calls, as crates/background tells them.
                let locked = site == Site::Locked;
                let count = |s: u32, f: u32| json!({ "searches": s, "fetches": f });
                let all = json!({ "at": 100_000, "fetch": null, "search": { "readAt": 96_000, "blockedUntil": locked.then_some(142_000), "fullest": { "hits": 16, "max": 20, "period": 60 } },
                    "usage": [{ "period": 60, "byTool": { "price-check": count(6, 9), "stash-sync": count(9, 12), "other": count(1, 0) },
                        "byType": [{ "tool": "stash-sync", "key": "gem", "searches": 7, "fetches": 9 }, { "tool": "price-check", "key": "Rare belts", "searches": 6, "fetches": 9 }, { "tool": "stash-sync", "key": "card", "searches": 2, "fetches": 3 }] }] });
                let ask: woke_panel::allowance::Ask = Arc::new(move |op, _| Some(match op {
                    "trade-allowance" => all.clone(),
                    "poe2-sync-exclusions" => json!({ "excluded": ["card"], "options": [{ "key": "gem", "label": "Skill Gems" }, { "key": "card", "label": "Divination Cards" }] }),
                    "poe2-stash-sync-pause" => json!({ "pausedUntil": null }),
                    _ => json!({}),
                }));
                panel.update(cx, |p, _| p.frame.ask_with(ask));
            }
            panel.update(cx, |p, cx| { if !name.starts_with("unid") && name != "warrant" { p.begin(cx) } for s in steps.iter().filter(|s| !s.starts_with("later:")) { p.show(s, w, cx) } });
            let (p, win) = (panel.clone(), w.window_handle());
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                // Drawn once first: a step can go by where things stand.
                let _ = win.update(cx, |_, w, cx| {
                    for s in steps.iter().filter_map(|s| s.strip_prefix("later:")) {
                        for _ in 0..2 { w.refresh(); w.draw(cx).clear(cx) }
                        p.update(cx, |p, cx| p.show(s, w, cx));
                    }
                });
            }).detach();
            (vec![Part::Wide(panel.into(), width)], false)
        }));
    }

    // What stands beside the window and the instant card.
    woke_panel::item_tip::set_data_root(one.public.clone());
    let side = |about: About, kept: &Path, card: bool, cx: &mut App| {
        let list = cx.new(|cx| SideList::new(about, Arc::new(Folds::open(&kept.join("none"))), card, cx));
        LISTS.with_borrow_mut(|l| l.push(list.clone()));
        list
    };
    // A fixture's name, or an item made from its name as a click on a related one makes it.
    let made = |shop: &Shop, name: &str| {
        let Some((ns, name)) = name.split_once("::") else { return shop.about(Site::Empty, &shop.item(name)) };
        let about = shop.about(Site::Empty, "Item Class: Stackable Currency\r\nRarity: Currency\r\nDivine Orb");
        let ns = [Namespace::Unique, Namespace::Item, Namespace::Gem].into_iter().find(|n| n.as_str() == ns).unwrap();
        let info = shop.data.items_by_ref(ns, name).unwrap().remove(0);
        let item = woke_net::related::made::make(&shop.data, &info, false, None).unwrap();
        About { item: Arc::new(item), ..about }
    };
    // Whole windows with their list, as the overlay lays them: the list towards the screen's middle.
    let windows: [(&'static str, bool, &'static str, bool); 14] = [
        ("side-menu", false, "unique-kaoms-heart", true), ("side-menu-poe2", true, "ITEM::Exalted Orb", true),
        ("side-unique", false, "unique-kaoms-heart", false), ("side-said", false, "unique-kaoms-heart", false), ("side-foulborn", false, "unique-kaoms-heart-foulborn", true), ("side-beast", false, "beast-craicic-vassal", false),
        ("side-beast-keep", false, "beast-wild-hellion-alpha-keep", false), ("side-timeless", false, "unique-brutal-restraint-330", false), ("side-version", false, "unique-impresence-fire", false),
        ("side-base", false, "normal-glorious-plate", false), ("side-uniques", false, "rare-ring", false), ("side-uniques-poe2", true, "../poe2/RareRingResLife", false), ("side-jewel", false, "rare-jewel-cobalt", false), ("side-poe2-exalted", true, "ITEM::Exalted Orb", false),
    ];
    for (name, poe2, item, right) in windows {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (822., 900.), 2500, Box::new(move |_, cx| {
            let about = made(&shop, item);
            if name.starts_with("side-menu") { lend(&shop, &kept, cx) }
            let tables = Tables::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
            let presets = create_presets(&about.data, &tables, &about.item, &Options::new(&about.league)).unwrap();
            let kit = Arc::new(Kit::new(about.data.clone(), tables, &shop.public.join("data"), &kept.join("kit")));
            let sources = Sources {
                history: History::new(&about.market.client, &kept), unid: Arc::new(UnidPrices::new(&about.market.client, kept.join("none"), || {})), chances: about.chances.clone(), league_start: None, leagues: Arc::from([about.league.clone(), "Standard".into()]),
            };
            let check = Check { item: about.item.clone(), presets };
            let panel = cx.new(|cx| Panel::new(kit, check, about.league.clone(), cx).with_market(about.market.clone()).with_prices(sources, cx));
            let window: AnyView = cx.new(|_| Boxed(panel)).into();
            let list = side(about, &kept, false, cx);
            if name.starts_with("side-menu") {
                let list = list.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(1800)).await;
                    let _ = cx.update(|cx| list.update(cx, |l, cx| l.show_menu(cx)));
                }).detach();
            }
            if name == "side-said" { list.update(cx, |l, cx| l.say("Watching Kaom's Heart".into(), Some(std::rc::Rc::new(|_| {})), cx)) }
            let list: AnyView = list.into();
            (vec![Part::Checks(0., if right { vec![list, window] } else { vec![window, list] })], false)
        }));
    }
    // The instant card with its lists.
    for (name, poe2, item) in [("side-card-doctor", false, "card-the-doctor"), ("side-card-scarab", false, "scarab-ambush-containment-329"), ("side-card-gem", false, "GEM::Greater Multistrike Support"),
        ("side-card-beast", false, "beast-black-morrigan"), ("side-card-poe2", true, "ITEM::Greater Exalted Orb"),
        // The longest heading: on one line, open and folded.
        ("side-card-family", true, "ITEM::Bloodvial of Eldra"), ("side-card-family-folded", true, "ITEM::Bloodvial of Eldra"), ("side-card-scarab-folded", false, "scarab-ambush-containment-329")] {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (960., 900.), 2500, Box::new(move |_, cx| {
            let about = made(&shop, item);
            let list = side(about.clone(), &kept, true, cx);
            if name.ends_with("folded") {
                let list = list.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(1800)).await;
                    cx.update(|cx| list.update(cx, |l, cx| l.toggle("related", cx)));
                }).detach();
            }
            let card: AnyView = cx.new(|_| InstantCard::new(about, Span::Week)).into();
            (vec![Part::Row(CARD_GAP, vec![card, list.into()])], false)
        }));
    }
    // The lists alone: sets, recipes, drops, families, emblems.
    let lone: [(&'static str, bool, f32, &[&'static str]); 5] = [
        ("side-lists", false, 1000., &["fragment-sacrifice-at-dawn", "UNIQUE::The Will of Xoph", "UNIQUE::Lethal Pride"]),
        ("side-lists-more", false, 1000., &["unique-headhunter", "gem-transfigured", "UNIQUE::Atziri's Disfavour"]),
        ("side-lists-last", false, 1000., &["ITEM::Pristine Fossil", "unique-baleful-dominion", "unique-kaoms-heart-foulborn"]),
        ("side-lists-poe2", true, 1000., &["ITEM::Exalted Orb", "ITEM::Body Rune", "UNIQUE::Headhunter"]),
        // Too little room: the last groups fold.
        ("side-folded", false, 440., &["fragment-sacrifice-at-dawn", "unique-headhunter", "unique-baleful-dominion"]),
    ];
    for (name, poe2, height, items) in lone {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (960., height), 2500, Box::new(move |_, cx| {
            let lists = items.iter().map(|i| side(made(&shop, i), &kept, false, cx).into()).collect();
            (vec![Part::Checks(20., lists)], false)
        }));
    }

    // What a boss drops, with its rolled uniques at what unidentified copies sell for: looked up, too few listed, being looked up, never asked.
    for (name, poe2, item, quotes) in [
        ("side-unid-poe2", true, "ITEM::Ancient Crisis Fragment", &[("Morior Invictus", Some(210.), 1846., 2.), ("Prism of Belief", Some(190.), 2878., 14.)][..]),
        ("side-unid-none-poe2", true, "ITEM::Ancient Crisis Fragment", &[("Prism of Belief", None, 1., 2.)]),
        ("side-unid", false, "ITEM::Incandescent Invitation", &[("Forbidden Flame", Some(3100.), 215., 14.), ("Forbidden Flesh", None, 2., 2.)]),
    ] {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.join(name));
        add(name, (420., 900.), 2500, Box::new(move |_, cx| {
            std::fs::create_dir_all(&kept).unwrap();
            let all: serde_json::Map<String, Value> = quotes.iter().map(|(n, chaos, listings, ago)| (n.to_string(), json!({ "chaos": chaos, "listings": listings, "ts": shop.now - ago * 3_600_000. }))).collect();
            std::fs::write(kept.join(if poe2 { "unid-prices-poe2.json" } else { "unid-prices.json" }), json!({ shop.league: all }).to_string()).unwrap();
            let about = made(&shop, item);
            let unid = Arc::new(UnidPrices::new(&about.market.client, kept.clone(), || {}));
            (vec![Part::Checks(0., vec![side(About { unid: Some(unid), ..about }, &kept, false, cx).into()])], false)
        }));
    }

    // Tooltips by name.
    for (name, poe2, names) in [("name-tips", false, &["Headhunter", "The Doctor", "Divine Orb", "Fireball"][..]), ("name-tips-poe2", true, &["Headhunter", "Iron Rune", "Exalted Orb", "Fireball"]),
        ("name-facts", false, &["Vaal Regalia", "Quicksilver Flask", "Deafening Essence of Greed", "Strand Map"]), ("name-facts-poe2", true, &["Heavy Belt", "Gemini Bow", "Iron Rune"])] {
        let shop = if poe2 { two.clone() } else { one.clone() };
        let kept = kept.clone();
        add(name, (1220., 780.), 2500, Box::new(move |w, cx| (vec![Part::Row(16., { lend(&shop, &kept, cx); names }.iter().map(|n| woke_panel::by_name::name_tip(&shop.data, *n)(w, cx)).collect())], false)));
    }

    // One of every kind that stacks, and two as the Craft window has them: what they do for its item comes first.
    for (name, poe2, gear, names) in [
        ("stack-1a", false, "", &["Divine Orb", "Deafening Essence of Greed", "Essence of Hysteria"][..]),
        ("stack-1b", false, "", &["Abrasive Catalyst", "Bloodstained Fossil", "Ambush Scarab", "Amber Oil"]),
        ("stack-1c", false, "", &["Headhunter", "Craicic Vassal", "Sacrifice at Dusk", "Chaos Orb"]),
        ("stack-1-craft", false, "Body Armours", &["Deafening Essence of Greed", "Essence of Hysteria"]),
        ("stack-2a", true, "", &["Divine Orb", "Essence of Hysteria", "Perfect Jeweller's Orb", "Omen of Whittling"]),
        ("stack-2b", true, "", &["Iron Rune", "Soul Core of Tacati", "Flesh Catalyst", "Uncut Spirit Gem"]),
        ("stack-2c", true, "", &["Headhunter", "Liquid Paranoia", "Simulacrum", "Exalted Orb"]),
        ("stack-2-craft", true, "Boots", &["Essence of Hysteria", "Iron Rune"]),
        ("other-1a", false, "", &["Watcher's Eye", "Strand Map", "Craicic Vassal", "Vaal Regalia"]),
        ("other-2a", true, "", &["Megalomaniac", "Mageblood", "Heavy Belt", "Vile Robe"]),
    ] {
        let shop = if poe2 { two.clone() } else { one.clone() };
        let kept = kept.clone();
        add(name, (1900., 760.), 2500, Box::new(move |w, cx| {
            lend(&shop, &kept, cx);
            woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: shop.data.clone(), league: "Standard".into() })));
            let of = |n: &&str| woke_ui::parts::item::Named { gear: Some(gear.into()).filter(|_| !gear.is_empty()), ..woke_ui::parts::item::Named::new(n.to_string()) };
            (vec![Part::Row(14., names.iter().filter_map(|n| woke_ui::parts::item::tooltip(&of(n), w, cx)).collect())], false)
        }));
    }

    // What a list knows beside the name: a whole stack, several prices, a filter's unique base, which effect of a Viscera.
    for (name, poe2, from) in [("more-1a", false, 0), ("more-1b", false, 3), ("more-1c", false, 6), ("more-2a", true, 0), ("more-2b", true, 3)] {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (1500., 900.), 2500, Box::new(move |w, cx| {
            use woke_ui::parts::item::{Named, OnBase, tooltip};
            use woke_ui::theme::{ACCENT, DIM, DOWN};
            lend(&shop, &kept, cx);
            woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: shop.data.clone(), league: "Standard".into() })));
            let on = |name: &'static str, chaos, word, ink| OnBase { name: name.into(), chaos, word, ink };
            let all = if poe2 { vec![Named::new("Divine Orb").count(3.), Named::new("Heavy Belt"), Named::new("Headhunter").prices([900., 4200., 12000.]), Named::new("Iron Rune").count(12.)] } else {
                vec![
                    Named::new("Divine Orb").count(23.), Named::new("Vaal Regalia"), Named::new("Fireball").kind(Some("SkillGem")).prices([1., 40., 260.]),
                    Named { on_base: vec![on("Headhunter", Some(9000.), "worth it", ACCENT), on("Belt of the Deceiver", Some(1.), "trash", DOWN), on("The Magnate", Some(12.), "some value", DIM), on("Mageblood", None, "", DIM)], ..Named::new("Heavy Belt") },
                    Named { on_base: vec![on("Goldrim", None, "", DIM), on("Wurm's Molt", None, "", DIM)], ..Named::new("Leather Cap") },
                    Named::new("Molten Core").kind(Some("Viscera")).variant(Some("+(22-28)% to Fire Resistance")), Named::new("Bastion of Hope").kind(Some("ForbiddenJewel")).variant(Some("Forbidden Flesh, Guardian")),
                ]
            };
            (vec![Part::Row(14., all.iter().skip(from).take(3).filter_map(|n| tooltip(n, w, cx)).collect())], false)
        }));
    }

    // poe.ninja's rows that are named after what sets their price, not after an item.
    {
        let (shop, kept) = (one.clone(), kept.clone());
        add("rows-1", (1620., 700.), 2500, Box::new(move |w, cx| {
            lend(&shop, &kept, cx);
            woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: shop.data.clone(), league: "Standard".into() })));
            let rows = [("Bastion of Hope", "ForbiddenJewel", "Forbidden Flesh, Guardian"), ("Axe Attacks deal 12% increased Damage with Hits and Ailments", "ClusterJewel", "8 passives, 84"), ("Strand Map", "Map", "Tier 16")];
            let tips = rows.iter().filter_map(|(n, k, v)| woke_ui::parts::item::tooltip(&woke_ui::parts::item::Named::new(*n).kind(Some(*k)).variant(Some(*v)), w, cx)).collect();
            (vec![Part::Row(14., tips)], false)
        }));
    }
    // A beast, a listed gem version and a temple's room.
    let (shop, dir) = (one.clone(), kept.clone());
    add("name-others", (1220., 780.), 2500, Box::new(move |w, cx| {
        use woke_panel::by_name::{name_tip, room_tip, version_tip};
        lend(&shop, &dir, cx);
        let tips = vec![name_tip(&shop.data, "Craicic Vassal")(w, cx), version_tip(&shop.data, "Fireball".into(), "20/20", "Search this version (1 trade search)")(w, cx), room_tip("Locus of Corruption (Tier 3)")(w, cx)];
        (vec![Part::Row(16., tips)], false)
    }));

    // Tooltips dragged off their rows: two compared, one more at the pointer with Alt held.
    for (name, poe2, names) in [("kept", false, ["Headhunter", "Belt of the Deceiver", "The Doctor"]), ("kept-poe2", true, ["Headhunter", "Mageblood", "Fireball"])] {
        let shop = if poe2 { two.clone() } else { one.clone() };
        let kept = kept.clone();
        add(name, (1600., 600.), 6500, Box::new(move |w, cx| {
            lend(&shop, &kept, cx);
            let tips = woke_ui::kept::KeptTips::host(cx);
            let table = cx.new(|cx| { cx.observe(&tips, |_, _, cx| cx.notify()).detach(); Table { data: shop.data.clone(), names, tips: tips.clone() } });
            let win = w.window_handle();
            cx.spawn(async move |cx| {
                let alt = Modifiers::alt();
                let go = async |cx: &mut AsyncApp, wait: u64, event: PlatformInput| {
                    let _ = win.update(cx, |_, w, cx| { w.dispatch_event(event, cx); w.refresh(); w.draw(cx).clear(cx) });
                    cx.background_executor().timer(Duration::from_millis(wait)).await;
                    let _ = win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.draw(cx).clear(cx) });
                };
                let to = |x: f32, y: f32, modifiers, held: bool| PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x), px(y)), modifiers, pressed_button: held.then_some(MouseButton::Left) });
                for (n, (x, y)) in [(640., 130.), (700., 190.)].into_iter().enumerate() {
                    let row = 30. + 24. * n as f32;
                    go(cx, 800, to(60., row, Modifiers::none(), false)).await;
                    let grip = (60. + 80., row + 30.);
                    go(cx, 100, to(grip.0, grip.1, alt, false)).await;
                    go(cx, 100, PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: point(px(grip.0), px(grip.1)), modifiers: alt, click_count: 1, first_mouse: false })).await;
                    go(cx, 50, to(grip.0 + 9., grip.1, alt, true)).await;
                    go(cx, 100, to(x, y, alt, true)).await;
                    go(cx, 100, PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: point(px(x), px(y)), modifiers: alt, click_count: 1 })).await;
                }
                go(cx, 800, to(60., 78., Modifiers::none(), false)).await;
                go(cx, 50, to(62., 78., alt, false)).await;
            }).detach();
            (vec![Part::Wide(table.into(), 1560.)], false)
        }));
    }
    // What a unique's says under its mods, and with the menu's hint.
    for (name, names) in [("name-uniques", &["Glorious Vanity", "Foulborn Carcass Jack", "Mageblood"][..])] {
        let (shop, kept) = (one.clone(), kept.clone());
        add(name, (1500., 780.), 2500, Box::new(move |w, cx| (vec![Part::Row(16., { lend(&shop, &kept, cx); names }.iter().map(|n| woke_panel::by_name::name_tip(&shop.data, *n)(w, cx)).collect())], false)));
    }

    // The title bar's rate.
    add("rate", (700., 400.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for (shop, unit, fit, open) in [(&one, PriceUnit::default(), Fit::Full, true), (&two, PriceUnit::default(), Fit::Full, true), (&two, PriceUnit::Chaos, Fit::Short, true)] {
            let about = shop.about(Site::Empty, "Item Class: Stackable Currency\r\nRarity: Currency\r\nChaos Orb");
            let chip = cx.new(|_| RateChip::new(about.market, about.data.is_poe2(), unit));
            chip.update(cx, |c, cx| { c.set_fit(fit, cx); c.show_ladder(open, cx) });
            parts.push(Part::View(chip.into()));
            parts.push(Part::Text(" ".repeat(50)));
        }
        (parts, false)
    }));
    all
}

struct Table { data: Arc<GameData>, names: [&'static str; 3], tips: Entity<woke_ui::kept::KeptTips> }
impl Render for Table {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().children(self.names.iter().map(|n| div().id(*n).h(px(24.)).w(px(200.)).child(*n).tooltip(woke_panel::by_name::name_tip(&self.data, *n))))
            .children(self.tips.read(cx).busy().then(|| self.tips.clone()))
    }
}

/// `go` calls its second argument when it's through.
#[cfg(not(target_os = "linux"))]
fn run(go: impl FnOnce(&mut App, fn(&mut App)) + 'static) { gpui_platform::application().run(move |cx| go(cx, |cx| cx.quit())) }
/// Linux: no display needed. Drawn by Vulkan (Mesa's software one will do), on a clock of its own.
#[cfg(target_os = "linux")]
fn run(go: impl FnOnce(&mut App, fn(&mut App)) + 'static) {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    cx.update(|cx| go(cx, |_| DONE.store(true, Ordering::Relaxed)));
    while !DONE.load(Ordering::Relaxed) {
        cx.run_until_parked();
        // Answers and pictures come from threads that don't follow this clock.
        std::thread::sleep(Duration::from_millis(1));
        cx.advance_clock(Duration::from_millis(5));
    }
    std::process::exit(0);
}
