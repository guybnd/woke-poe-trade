//! The search of 57 items, as recorded once and looked over (goldens/price/search-*): which mods are ticked, their
//! numbers, every chip both ways, the settings, and exchanges.
use crate::bend::bend;
use crate::world::*;
use serde_json::Value;
use woke_core::{ParsedItem, parse};
use woke_price::trade::{bulk, exchange_body, map_exchange, search_body};
use woke_price::*;

/// `how` names a setting where the text is as it was.
fn options(how: &str) -> Options {
    let mut o = Options::new("Standard");
    match how {
        "range 0" => o.search_stat_range = 0.,
        "range 25" => o.search_stat_range = 25.,
        "everyone" => o.merchant_only = false,
        "divine only" => o.currency = Some("divine".into()),
        "stock" => o.activate_stock_filter = true,
        _ => {}
    }
    o
}

/// Where the two first differ. The order of the keys counts: a search's text names it in the player's log.
fn differs(at: &str, mine: &Value, want: &Value) -> Option<String> {
    match (mine, want) {
        (Value::Object(a), Value::Object(b)) if a.keys().eq(b.keys()) => a.iter().find_map(|(k, v)| differs(&format!("{at}.{k}"), v, &b[k])),
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a.iter().zip(b).enumerate().find_map(|(i, (a, b))| differs(&format!("{at}[{i}]"), a, b)),
        _ if same(mine, want) && !mine.is_object() => None,
        _ => Some(format!("{at}\n  mine {mine}\n  want {want}")),
    }
}

fn body(w: &World, p: &FilterPreset, want: &Value) -> Option<String> {
    match search_body(&w.data, &p.filters, &p.stats) {
        Ok(mine) => differs("body", &mine, want),
        Err(_) if want["throws"] == true => None,
        Err(e) => Some(e.to_string()),
    }
}

fn exchange(w: &World, item: &ParsedItem, made: &Presets, want: &Value) -> Option<String> {
    let poe2 = w.data.is_poe2();
    let map = map_exchange(item, poe2);
    let tag = map.as_ref().map(|m| &m.tag).or(item.info.trade_tag.as_ref());
    let Some(tag) = tag else { return Some("no exchange".into()) };
    let seen = map.as_ref().map_or(Value::Null, |m| serde_json::json!([m.tag, m.label]));
    let mine = exchange_body(&made.presets[0].filters, tag, &bulk::have(&item.info.ref_name, poe2));
    differs("map", &seen, &want["map"]).or_else(|| (!same(&mine, &want["body"])).then(|| format!("exchange\n  mine {mine}\n  want {}", want["body"])))
}

fn run(w: &World, name: &str, many: usize) {
    let (mut n, mut wrong) = (0, vec![]);
    for g in lines(name) {
        n += 1;
        let at = format!("{} {}", g["id"], g["how"]);
        let item = parse(&w.data, g["text"].as_str().unwrap()).unwrap_or_else(|e| panic!("{at}: {}", e.as_str()));
        let made = create_presets(&w.data, &w.tables, &item, &options(g["how"].as_str().unwrap())).unwrap_or_else(|e| panic!("{at}: {e:?}"));
        let want = g["presets"].as_array().unwrap();
        assert_eq!((made.active, made.presets.len()), (g["active"].as_str().unwrap(), want.len()), "{at}");
        for t in want {
            let p = made.presets.iter().find(|p| p.id == t[0]).unwrap_or_else(|| panic!("{at}: no {}", t[0]));
            wrong.extend(body(w, p, &t[1]).map(|d| format!("{at} {}: {d}", t[0])));
        }
        if !g["bulk"].is_null() { wrong.extend(exchange(w, &item, &made, &g["bulk"]).map(|d| format!("{at}: {d}"))) }
        for (how, t) in g["bent"].as_array().into_iter().flatten().enumerate() {
            let mut p = create_presets(&w.data, &w.tables, &item, &Options::new("Mirage")).unwrap().presets.pop().unwrap();
            bend(&mut p.filters, &mut p.stats, how + 1);
            wrong.extend(body(w, &p, t).map(|d| format!("{at} bent {}: {d}", how + 1)));
        }
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(n, many);
}

#[test]
fn poe1_searches_as_recorded() { run(&ONE, "search-poe1", 31) }
#[test]
fn poe2_searches_as_recorded() { run(&TWO, "search-poe2", 26) }

/// "Next price checks, tick this mod": a mod you always want takes one of the four places, and one you never want takes none.
#[test]
fn your_own_choices_count_among_the_four() {
    use woke_price::filters::wanted::tick_key;
    for (w, class, base, mods) in [
        (&*ONE, "Rings", "Ruby Ring", ["{ Prefix Modifier \"Rotund\" (Tier: 1) \u{2014} Life }\n+75(70-79) to maximum Life", "{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+47(46-48)% to Fire Resistance",
            "{ Suffix Modifier \"of the Ice\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }\n+47(46-48)% to Cold Resistance", "{ Suffix Modifier \"of Bameth\" (Tier: 1) \u{2014} Chaos, Resistance }\n+34(31-35)% to Chaos Resistance"]),
        (&*TWO, "Rings", "Ruby Ring", ["{ Prefix Modifier \"Rotund\" (Tier: 1) \u{2014} Life }\n+115(100-119) to maximum Life", "{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+43(41-45)% to Fire Resistance",
            "{ Suffix Modifier \"of the Ice\" (Tier: 1) \u{2014} Elemental, Cold, Resistance }\n+43(41-45)% to Cold Resistance", "{ Suffix Modifier \"of Bameth\" (Tier: 1) \u{2014} Chaos, Resistance }\n+25(24-27)% to Chaos Resistance"]),
    ] {
        let (data, tables, game) = (&w.data, &w.tables, base);
        let item = woke_core::parse(data, &format!("Item Class: {class}\nRarity: Rare\nDoom Hold\n{base}\n--------\nItem Level: 84\n--------\n{}\n", mods.join("\n"))).unwrap();
        let rows = |opts: &woke_price::Options| -> Vec<(String, bool)> {
            let p = woke_price::create_presets(data, tables, &item, opts).unwrap();
            woke_price::actions::rows(&p.presets[0].stats).filter(|f| f.hidden.is_none() && f.tag != woke_price::filters::FilterTag::Property).map(|f| (tick_key(f.tag.as_str(), f), !f.disabled)).collect()
        };
        let mut opts = woke_price::Options::new("Standard");
        let plain = rows(&opts);
        let ticked: Vec<&String> = plain.iter().filter(|r| r.1).map(|r| &r.0).collect();
        assert!(!ticked.is_empty() && ticked.len() <= 4, "{game:?}: {plain:?}");
        // Always for one that starts off: with it there are still four at most.
        for (key, _) in plain.iter().filter(|r| !r.1) {
            opts.ticks = [(key.clone(), true)].into();
            let now = rows(&opts).iter().filter(|r| r.1 && r.0 != *key).count();
            assert!(now + 1 <= 4, "{game:?}: {key} makes {}", now + 1);
        }
        // Never for one that starts on: its place goes to the next.
        opts.ticks = [(ticked[0].clone(), false)].into();
        let others = rows(&opts).iter().filter(|r| r.1 && r.0 != *ticked[0]).count();
        assert!(others >= ticked.len() - 1, "{game:?}: {others}");
    }
}

/// A rare weapon starts with one DPS row, and never with an attribute, a resistance, leech or life on kill, whatever their tier.
#[test]
fn a_weapon_starts_with_one_dps_row_and_no_filler() {
    let on = |w: &World, text: &str| -> Vec<String> {
        let item = parse(&w.data, text).unwrap();
        let p = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
        woke_price::actions::rows(&p.presets[0].stats).filter(|f| !f.disabled).map(|f| f.stat_ref.clone()).collect()
    };
    let trap = text("pictures/poe2-trap.txt");
    let physical = |range: &str| on(&TWO, &trap.replace("Physical Damage: 46-88", &format!("Physical Damage: {range}")));
    // 20%, 70% and 79% of its damage: Total up to three quarters, never Elemental.
    assert_eq!(physical("46-88"), ["Total DPS: #"]);
    assert_eq!(physical("600-640"), ["Total DPS: #"]);
    assert_eq!(physical("900-1100"), ["Physical DPS: #"]);
    // The total counts the chaos damage: its mod isn't asked for on top.
    assert_eq!(on(&ONE, &text("items/rare-sword-ele-chaos.txt")), ["Total DPS: #"]);
    let sword = "Item Class: One Hand Swords\nRarity: Rare\nDoom Edge\nJewelled Foil\n--------\nOne Handed Sword\nPhysical Damage: 120-220 (augmented)\nElemental Damage: 5-10 (augmented)\nCritical Strike Chance: 5.50%\nAttacks per Second: 1.60\n--------\nItem Level: 84\n--------\n{ Prefix Modifier \"Flaring\" (Tier: 1) \u{2014} Damage, Physical, Attack }\nAdds 22(20-25) to 45(41-46) Physical Damage\n{ Suffix Modifier \"of the Gods\" (Tier: 1) \u{2014} Attribute }\n+52(51-55) to Strength\n{ Suffix Modifier \"of the Vampire\" (Tier: 1) \u{2014} Life, Attack }\nGrants 5(4-5) Life per Enemy Hit\n{ Suffix Modifier \"of the Magma\" (Tier: 1) \u{2014} Elemental, Fire, Resistance }\n+47(46-48)% to Fire Resistance\n";
    assert_eq!(on(&ONE, sword), ["Physical DPS: #"]);
}
