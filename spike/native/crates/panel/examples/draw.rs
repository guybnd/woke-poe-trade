//! Draws one saved check off screen:
//! `draw <assets> <data> <golden.ndjson.gz> <item id> <out.png> [height]`.
#[path = "../../price/tests/saved/mod.rs"]
mod saved;
use gpui::*;
use serde_json::Value;
use std::sync::Arc;
use std::time::Instant;
use woke_core::{Game, GameData};
use woke_price::*;

fn num(v: &Value) -> Option<FilterNumeric> {
    Some(FilterNumeric { value: v["value"].as_f64()?, max: v["max"].as_f64(), disabled: v["disabled"] == true, suggested: v["suggested"] == true })
}
fn text(v: &Value) -> Option<String> { v.as_str().map(Into::into) }
fn search(v: &Value) -> SearchFilter {
    SearchFilter { name: text(&v["name"]), base_type: text(&v["baseType"]), category_trade: text(&v["categoryTrade"]), ..Default::default() }
}

fn filters(v: &Value, item: &woke_core::ParsedItem) -> ItemFilters {
    let mut f = ItemFilters::new(TradeOptions { offline: false, online_in_league: false, merchant_only: true, listed: None, currency: None,
        league: "Standard".into(), collapse_listings: Collapse::Api, collapse_merchant: false });
    f.search_exact = search(&v["searchExact"]);
    if v["searchRelaxed"].is_object() {
        let mut s = search(&v["searchRelaxed"]);
        s.category = item.category.clone();
        f.search_relaxed = Some(RelaxedSearch { search: s, disabled: v["searchRelaxed"]["disabled"] == true, magic_group: None });
    }
    if v["rarity"].is_object() { f.rarity = Some(RarityFilter { value: text(&v["rarity"]["value"]).unwrap(), disabled: v["rarity"]["disabled"] == true }) }
    if v["corrupted"].is_object() {
        let search = match v["corrupted"]["search"].as_str() { Some("corrupted") => CorruptedSearch::Corrupted, Some("not-corrupted") => CorruptedSearch::NotCorrupted, _ => CorruptedSearch::Any };
        f.corrupted = Some(CorruptedFilter { search, twice: false });
    }
    let switch = |v: &Value| v.is_object().then(|| Switch { disabled: v["disabled"] == true, hidden: v["hidden"] == true });
    f.mirrored = switch(&v["mirrored"]);
    f.split = switch(&v["split"]);
    f.not_catalysed = switch(&v["notCatalysed"]);
    f.unidentified = switch(&v["unidentified"]);
    f.linked_sockets = num(&v["linkedSockets"]);
    f.quality = num(&v["quality"]);
    f.item_level = num(&v["itemLevel"]);
    f.required_level = num(&v["requiredLevel"]);
    f.gem_level = num(&v["gemLevel"]);
    f.map_tier = num(&v["mapTier"]);
    f.influences = item.influences.iter().map(|i| InfluenceFilter { value: *i, disabled: true }).collect();
    f
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (assets, out) = (a[1].clone(), a[5].clone());
    let height: f32 = a.get(6).map_or(900., |h| h.parse().unwrap());
    let game = if a[3].contains("poe2") { Game::Poe2 } else { Game::Poe1 };
    let data = Arc::new(GameData::load(a[2].as_ref(), game).unwrap());
    let golden = saved::lines(a[3].as_ref()).find(|g| g["id"] == a[4].as_str()).expect("no such item");
    let item = saved::read(&data, &golden).unwrap();
    let league = &golden["leagues"][0];
    let presets = league["presets"].as_array().unwrap().iter().map(|p| FilterPreset {
        id: p["id"].as_str().unwrap().to_owned().leak(), filters: filters(&p["filters"], &item), stats: saved::rows(&data, &item, &p["stats"]).unwrap(),
    }).collect();
    let check = Check { item, presets: Presets { active: league["active"].as_str().unwrap().to_owned().leak(), presets } };
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let full = size(px(woke_panel::WIDTH), px(height));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, move |_, cx| cx.new(|cx| woke_panel::Panel::new(data, check, "Standard".into(), cx)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            win.update(cx, |_, w, _| w.resize(full)).unwrap();
            cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
            for pass in 0..3 {
                let t = Instant::now();
                win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                println!("draw {pass}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.);
            }
            let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
            img.save(&out).unwrap();
            println!("saved {out} {}x{}", img.width(), img.height());
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
