//! Draws the loot filter's pages off screen, for both games, from saved
//! prices: `pages <out folder> [only names with this]`. A shot may press and
//! drag first, by where things stood in the shot before.
//! `LOOK_SET="woke.textScale=150 woke.density=compact"` draws them in another look.
use gpui::*;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_core::{Game, GameData};
use woke_filter_ui::nav::{Focus, Gear, Loot, Tab};
use woke_filter_ui::{Disk, Editor, Filter, GameFilter, ItemCard, Market, Reload, SIZE};
use woke_loot::Str;
use woke_loot::cats::{Cat, Kind};
use woke_loot::clusters::NinjaLine;
use woke_loot::compose::{Config, Snapshot};
use woke_loot::cond;
use woke_loot::currency::ItemEdit;
use woke_loot::doc::Visibility;
use woke_loot::economy::{Price, Prices2};
use woke_loot::label_look::LabelLook;
use woke_loot::own_rules::OwnRule;
use woke_loot::style::{Colour, Effect, Icon, Patch, Sound};
use woke_loot::tuning::Game as LootGame;
use woke_loot::weight_settings::{BaseMode, Wk};

#[derive(Deserialize)]
struct One { items: Vec<(Str, Str, Str, f64, f64)>, clusters: Vec<NinjaLine> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Two { divine_chaos: f64, items: Vec<(Str, Str, Str, f64, f64)> }

/// The prices the goldens are taken with too.
fn prices(public: &Path, poe2: bool) -> Snapshot {
    if poe2 {
        let d: Two = woke_loot::ranks::json(&public.join("data/poe2/day1-prices.json")).unwrap();
        let item: std::collections::HashMap<Str, f64> = d.items.iter().filter(|r| r.2.is_empty()).map(|r| (r.1.clone(), r.3 * d.divine_chaos)).collect();
        let unique = item.iter().map(|(k, v)| (k.clone(), vec![(Str::new(), *v)])).collect();
        return Snapshot { divine: Some(d.divine_chaos), two: Prices2 { item, unique }, ..Default::default() };
    }
    let c: One = serde_json::from_slice(&std::fs::read(public.join("../../testing/fixtures/drops/poe1-prices.json")).unwrap()).unwrap();
    let items = c.items.into_iter().map(|(kind, name, variant, chaos, gaps)| Price { kind, name, variant, chaos, gaps: Some(gaps), ..Price::default() }).collect();
    Snapshot { divine: Some(174.), items, clusters: woke_loot::clusters::read(&c.clusters), ..Default::default() }
}

/// Prices have moved: every fifth item up, every seventh down, some a lot.
fn shaken(m: &Market, poe2: bool) -> Market {
    let mut s = (**m.prices.as_ref().unwrap()).clone();
    let by = |i: usize| if i % 35 == 1 { 14. } else if i % 5 == 0 { 2.2 } else if i % 7 == 0 { 0.3 } else { 1. };
    let mut rows: Vec<(String, String, f64)> = vec![];
    if poe2 {
        let mut names: Vec<Str> = s.two.item.keys().cloned().collect();
        names.sort();
        for (i, n) in names.iter().enumerate() { let v = s.two.item.get_mut(n).unwrap(); *v *= by(i); rows.push(("Currency".into(), n.to_string(), *v)) }
    } else {
        for (i, p) in s.items.iter_mut().enumerate() { p.chaos *= by(i); rows.push((p.kind.to_string(), p.name.to_string(), p.chaos)) }
    }
    let mut kinds: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    kinds.sort();
    kinds.dedup();
    let line = |(i, r): (usize, &(String, String, f64))| { let g: Vec<i32> = (0..7).map(|d| ((d * d + i as i32 * 7) % 23) * if i % 2 == 0 { 1 } else { -1 }).collect(); format!(r#"{{"name":{},"chaos":{},"graph":{g:?}}}"#, serde_json::Value::from(r.1.as_str()), r.2) };
    let blocks: Vec<String> = kinds.iter().map(|k| format!(r#"{{"type":"{k}","lines":[{}]}}"#, rows.iter().enumerate().filter(|r| r.1.0 == *k).map(line).collect::<Vec<_>>().join(","))).collect();
    let book = woke_net::prices::book::PriceBook::read(format!("[{}]", blocks.join(",")), "Standard", poe2, 1.7e12).ok().map(Arc::new);
    if book.is_none() { println!("no price book") }
    Market { prices: Some(Arc::new(s)), book, ..m.clone() }
}

static SMALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `1`: the filter, whose steps for a new file the overlay draws over its windows.
struct Stage(Option<AnyView>, Option<Entity<Filter>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let steps = self.1.as_ref().and_then(|f| woke_filter_ui::new_file::steps(f, cx));
        let d = div().relative().size_full().bg(woke_ui::look::Look::behind(0)).p(px(4.)).children(self.0.clone().map(|v| woke_ui::look::panel(1., v)))
            .children(steps.map(|s| div().absolute().top(gpui::relative(0.18)).left_0().right_0().flex().justify_center().child(s)));
        // At its smallest. A window that isn't shown keeps its first size, so it's its page that shrinks.
        if SMALL.load(std::sync::atomic::Ordering::Relaxed) { d.w(px(768.)).h(px(428.)) } else { d }
    }
}

/// What a shot does before its picture.
#[derive(Clone, Copy)]
#[allow(dead_code)]
enum Do { Tap(&'static str, &'static str), Drop(&'static str, f32), Go(Tab, Loot), OnGear(Gear), Click(f32, f32), Hover(f32, f32), Drag((f32, f32), (f32, f32)), Wheel(f32, f32, f32), Find(&'static str), Type(&'static str), Type2(&'static str), Key(&'static str), Copy(&'static str), Right(f32, f32), Set(fn(&mut Config)), Ui(fn(&mut Editor, &mut Window, &mut Context<Editor>)), Shake, Sec(Kind, Cat), Item(Kind, &'static str) }
use Do::*;
/// (name, steps): each goes on from the one before it.
type Shot = (&'static str, &'static [Do]);
const CURRENCY: Loot = Loot::Priced(Kind::Currency);
const ONE: &[Shot] = &[
    ("currency", &[Go(Tab::Loot, CURRENCY)]),
    ("state-menu", &[Click(60., 142.), Click(700., 338.)]),
    ("look-panel", &[Key("escape"), Hover(300., 342.), Click(389., 342.), Hover(5., 400.)]),
    ("steps-panel", &[Hover(300., 342.), Click(410., 342.), Hover(5., 400.)]),
    ("step", &[Hover(300., 342.), Click(410., 342.), Click(280., 338.), Click(480., 215.)]),
    ("drag", &[Click(480., 215.), Drag((525., 236.), (570., 236.))]),
    ("tooltip", &[Hover(290., 389.)]),
    ("card", &[Click(290., 389.), Hover(5., 400.)]),
    ("card-look", &[Click(306., 590.), Hover(5., 400.)]),
    ("card-menu", &[Click(341., 445.)]),
    ("all-loot", &[Click(341., 445.), Click(280., 338.), Click(60., 142.), Hover(5., 400.)]),
    ("profiles", &[Click(60., 142.), Click(906., 20.)]),
    ("unsaved", &[Click(906., 20.), Click(347., 132.)]),
    ("maps-auto", &[Click(734., 146.)]),
    ("offline", &[Key("escape"), Click(838., 742.)]),
    ("search", &[Click(838., 742.), Find("essence of h")]),
    ("found", &[Go(Tab::Loot, CURRENCY), Type("grace")]),
    ("found-none", &[Type("zzzz")]),
    ("found-jump", &[Type("exalted orb"), Key("enter")]),
    ("empty-page", &[Type(""), Go(Tab::Loot, Loot::AlwaysOn)]),
];
/// Rules, what's always on, looks and the other tabs, after ONE in both games.
const RULES: &[Shot] = &[
    ("rules-none", &[Go(Tab::Loot, Loot::OwnRules)]),
    ("rules-new", &[Click(580., 183.), Hover(5., 400.)]),
    ("rules", &[Set(some_rules), Go(Tab::Loot, Loot::AlwaysOn), Go(Tab::Loot, Loot::OwnRules)]),
    ("rules-menu", &[Right(400., 180.)]),
    ("always", &[Key("escape"), Click(5., 400.), Set(some_edits), Go(Tab::Loot, Loot::AlwaysOn)]),
    ("always-menu", &[Right(400., 200.)]),
    ("style", &[Click(5., 400.), Go(Tab::Style, Loot::AlwaysOn)]),
    ("preview-plain", &[Go(Tab::Preview, Loot::AlwaysOn)]),
    ("style-moved", &[Go(Tab::Style, Loot::AlwaysOn), Set(some_look)]),
    ("legend", &[Go(Tab::Legend, Loot::AlwaysOn)]),
    ("legend-uniques", &[Click(148., 132.)]),
    ("legend-rares", &[Click(695., 132.)]),
    ("legend-again", &[Go(Tab::Loot, CURRENCY), Go(Tab::Legend, Loot::AlwaysOn), Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| { f.switching = true; cx.notify() }))]),
    ("preview", &[Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| { f.switching = false; cx.notify() })), Go(Tab::Preview, Loot::AlwaysOn)]),
    ("preview-real", &[Click(426., 128.)]),
    ("preview-menu", &[Right(300., 300.)]),
    ("preview-pick", &[Key("escape"), Click(5., 400.), Type("grace"), Key("enter")]),
    ("history", &[Go(Tab::History, Loot::AlwaysOn)]),
    ("history-open", &[Click(400., 190.)]),
];
/// What opens over the window.
const OVER: &[Shot] = &[
    ("tour", &[Go(Tab::Loot, CURRENCY), Ui(|e, _, cx| e.tour().clone().update(cx, |t, cx| t.replay(cx)))]),
    ("help", &[Ui(|e, _, cx| e.tour().clone().update(cx, |t, cx| { t.end(cx); t.toggle_help(cx) }))]),
    ("new-file", &[Ui(|e, _, cx| { e.back_out(cx); e.show_new_file(cx) })]),
    ("share", &[Key("escape"), Ui(|e, w, cx| { e.back_out(cx); e.filter().clone().update(cx, |f, cx| f.close_new_file(false, cx)); e.share().clone().update(cx, |s, cx| s.start(false, w, cx)) })]),
    ("share-long", &[Ui(|e, w, cx| {
        e.filter().clone().update(cx, |f, cx| { let id = f.profiles.active(); f.rename_profile(id, "WWW My Mirage mapping filter for maps MW", cx) });
        e.share().clone().update(cx, |s, cx| s.start(false, w, cx));
    })]),
    ("import", &[Ui(|e, w, cx| e.share().clone().update(cx, |s, cx| {
        s.start(true, w, cx);
        s.paste(&friends_code(), cx);
    }))]),
    // What's new's Show me: the page, and the gold frame on its spot.
    ("show-extra", &[Ui(|e, _, cx| { e.back_out(cx); e.show_me("base-extra", cx) })]),
    ("show-section", &[Ui(|e, _, cx| e.show_me("jewels-no-price", cx))]),
    ("show-item", &[Ui(|e, _, cx| e.show_me("loot-pin", cx))]),
    ("show-footer", &[Ui(|e, _, cx| e.show_me("noapp-copy", cx))]),
];
/// Your own ranks and extra scores, a base in Never, a step by hand.
fn some_ranks(c: &mut Config) {
    let w = &mut c.presets.weights;
    w.on = true;
    w.ranks.push(("Vaal Regalia".into(), Wk::R2));
    w.extra = vec![("Bows".into(), 10.), ("Two-Toned Boots".into(), -5.), ("Sapphire Ring".into(), 15.)];
    w.bases.push(("Iron Ring".into(), BaseMode::Never));
    c.presets.currency.items.insert("Fractured with a veiled mod".into(), ItemEdit { step: Some(3), ..ItemEdit::default() });
}
/// A code with one page and an item no filter has; it says no game.
fn friends_code() -> String {
    base64_url(r#"{"v":2,"name":"Bossing","parts":["loot","currency"],"presets":{"currency":{"on":true,"items":{"Chaos Orb":{"step":5},"Old Relic":{"step":4}}}}}"#)
}
fn base64_url(text: &str) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = "WOKEF0.".to_string();
    for c in text.as_bytes().chunks(3) {
        let n = c.iter().fold(0u32, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - c.len()));
        out.extend((0..=c.len()).map(|i| char::from(A[(n >> (18 - 6 * i)) as usize & 63])));
    }
    out
}
/// Last: they move the prices.
const PRICES: &[Shot] = &[
    ("prices", &[Ui(|e, _, cx| { e.back_out(cx); }), Go(Tab::Prices, Loot::AlwaysOn), Shake]),
    ("prices-ask", &[Set(|c| c.presets.currency.review = Some(true.into())), Shake]),
    ("prices-menu", &[Right(400., 300.)]),
];
/// One of every kind of condition, one off, one that can't be read.
fn some_rules(c: &mut Config) {
    let rule = |id: f64, name: &str, conditions| OwnRule { id, name: name.into(), on: true, conditions, visibility: Visibility::Show, patch: Patch { font_size: Some(42.), text: Some(Colour::new([255., 119., 0.], 255.)), border: Some(Some(Colour::new([255., 119., 0.], 255.))), sound: Some(Some(Sound { id: "2".into(), volume: 200. })), effect: Some(Some(Effect { color: "Orange".into(), temp: false })), icon: Some(Some(Icon { size: 0., color: "Orange".into(), shape: "Star".into() })), ..Patch::default() } };
    c.rules = vec![
        rule(1., "Good rings", vec![cond!("Class", "==", "Rings", "Amulets"), cond!("BaseType", "==", "Sapphire Ring", "Saphire Ring"), cond!("ItemLevel", ">=", "80"), cond!("Rarity", "<=", "Rare"), cond!("Corrupted", "", "False")]),
        OwnRule { on: false, visibility: Visibility::Hide, ..rule(2., "No scrolls", vec![cond!("BaseType", "==", "Scroll of Wisdom")]) },
        rule(3., "Not finished", vec![cond!("Class", "==", ..Vec::<&str>::new())]),
    ];
}
fn some_look(c: &mut Config) {
    let p = &mut c.presets;
    p.look = LabelLook { on: true, size: 120., background: 50., colour: 60. };
    (p.bigger.on, p.colour_blind.on, p.volume.on) = (true, true, true);
}
fn some_edits(c: &mut Config) {
    let set = |step, min, supply| ItemEdit { step, min, supply, ..ItemEdit::default() };
    let edits = &mut c.presets.currency;
    for (name, e) in [("Orb of Chance", set(Some(4), None, None)), ("Scroll of Wisdom", set(Some(0), None, None)), ("Orb of Alchemy", set(None, Some(2), None)), ("Orb of Transmutation", set(None, None, Some(10.)))] { edits.items.insert(name.into(), e); }
    edits.off_by.insert("currency".into(), vec![1]);
}
/// The pages of gear, flasks and levelling, after ONE in both games.
const GEAR: &[Shot] = &[
    ("gear", &[OnGear(Gear::Rares), Hover(5., 400.)]),
    ("gear-drops", &[Click(975., 417.), Hover(5., 400.)]),
    ("ranks", &[OnGear(Gear::Ranks)]),
    ("ranks-own", &[Set(some_ranks)]),
    ("ranks-boots", &[Click(420., 420.), Hover(5., 400.)]),
    ("gear-own", &[OnGear(Gear::Rares), Hover(5., 400.)]),
    ("levelling", &[Go(Tab::Loot, Loot::Levelling)]),
    ("levelling-more", &[Wheel(600., 500., 900.)]),
];
/// What the test script clicks, by the names it clicks them by (tools/test/parts/loot-editor.mjs).
/// Only with "by-name" as the pages to draw: each shot then says what it has.
const BY_NAME: &[Shot] = &[
    ("by-name-start", &[Go(Tab::Loot, CURRENCY)]),
    ("by-name-open", &[Tap("", "head-orbs")]),
    ("by-name-folded", &[Tap("", "head-orbs")]),
    ("by-name-found", &[Type("orb of a")]),
    ("by-name-item", &[Type("Orb of Annulment"), Key("enter")]),
    ("by-name-cycled", &[Tap("row-Orb of Annulment", "state")]),
    ("by-name-undo", &[Tap("", "undo")]),
    ("by-name-sec", &[Tap("card-body-Orb of Annulment", "sec")]),
    ("by-name-look", &[Tap("card-body-Orb of Annulment", "look")]),
    ("by-name-lower", &[Wheel(480., 560., 400.)]),
    ("by-name-sound", &[Tap("card-body-Orb of Annulment", "Sound-on")]),
    ("by-name-ruler", &[Wheel(480., 560., -400.), Tap("card-body-Orb of Annulment", "look"), Tap("card-body-Orb of Annulment", "item")]),
    ("by-name-dragged", &[Drop("track", 0.4)]),
    ("by-name-rules", &[Tap("rail", "Your rules")]),
    ("by-name-new", &[Tap("rules", "new")]),
    ("by-name-class", &[Tap("builder", "adder"), Type2("Rings")]),
    ("by-name-classed", &[Key("enter")]),
    ("by-name-history", &[Tap("", "History")]),
    ("by-name-redo", &[Tap("history", "redo")]),
    ("by-name-saved", &[Ui(|e, _, cx| { let f = e.filter().clone(); f.update(cx, |f, cx| f.save(cx)) })]),
    ("by-name-other", &[Type("Orb of Annulment"), Key("enter"), Tap("row-Orb of Annulment", "state")]),
    ("by-name-discard", &[Tap("", "discard")]),
    ("by-name-back", &[Tap("", "toast-undo")]),
    ("by-name-menu", &[Tap("", "profile")]),
    ("by-name-share", &[Tap("menu", "5")]),
    ("by-name-shut", &[Tap("", "share-close")]),
    ("by-name-again", &[Tap("", "profile")]),
    ("by-name-read", &[Tap("menu", "6")]),
    ("by-name-readable", &[Ui(|e, _, cx| e.share().clone().update(cx, |s, cx| s.paste(&friends_code(), cx)))]),
    ("by-name-into", &[Tap("", "read")]),
    ("by-name-help", &[Tap("", "share-close"), Tap("", "how")]),
    ("by-name-shown", &[Tap("filter-help", "show-0")]),
    ("by-name-gold", &[Tap("rail", "Currency"), Key("tab"), Key("enter")]),
    ("by-name-ladder", &[Tap("", "ladder"), Key("right")]),
    ("by-name-always", &[Tap("rail", "Always on")]),
    ("by-name-gear", &[Tap("", "Gear"), Tap("gear-rail", "Base ranks")]),
    ("by-name-copy", &[Tap("", "Your rules"), Tap("", "profile")]),
    ("by-name-named", &[Tap("menu", "3")]),
    ("by-name-made", &[Tap("", "go")]),
];
/// The title bar's own menu, and the bar alone.
const BAR: &[Shot] = &[
    ("bar-menu", &[Set(|c| c.presets.chancing.on = false), Go(Tab::Loot, Loot::Chancing), Ui(|e, _, cx| { e.sized = true; cx.notify() }), Right(300., 20.)]),
    ("bar-small", &[Key("escape"), Ui(|e, _, cx| { e.small = true; cx.notify() }), Hover(5., 400.)]),
    ("bar-small-menu", &[Right(60., 20.)]),
    ("bar-back", &[Ui(|e, _, cx| {
        // The menu hangs under the bar and tells where; closed for a while, the pages are made anew.
        assert!(e.popup_at(cx).is_some_and(|b| b.bottom() > px(woke_filter_ui::SMALL.1 + 20.)), "{:?}", e.popup_at(cx));
        (e.small, e.sized) = (false, false);
        e.rest(cx);
        assert!(e.back_out(cx));
        cx.notify();
    }), Set(some_rules), Go(Tab::Loot, Loot::OwnRules), Hover(5., 400.)]),
];
const GEAR1: &[Shot] = &[("flasks", &[OnGear(Gear::Flasks)]), ("tinctures", &[OnGear(Gear::Tinctures)])];
const GEAR2: &[Shot] = &[("charms", &[OnGear(Gear::Charms)]), ("lifemana", &[Go(Tab::Loot, Loot::Flasks)])];
/// The other pages, each as it opens and then unfolded.
const MORE: &[Shot] = &[
    ("gold", &[Go(Tab::Loot, Loot::Priced(Kind::Gold))]),
    ("fragments", &[Go(Tab::Loot, Loot::Priced(Kind::Fragments))]),
    ("cards", &[Go(Tab::Loot, Loot::Priced(Kind::Cards))]),
    ("uniques", &[Go(Tab::Loot, Loot::Priced(Kind::Uniques))]),
    ("gems", &[Go(Tab::Loot, Loot::Priced(Kind::Gems))]),
    ("maps", &[Go(Tab::Loot, Loot::Priced(Kind::Maps))]),
    ("jewels", &[Go(Tab::Loot, Loot::Priced(Kind::Jewels))]),
    ("league", &[Go(Tab::Loot, Loot::Priced(Kind::League))]),
    ("chancing", &[Go(Tab::Loot, Loot::Chancing)]),
    ("recipes", &[Go(Tab::Loot, Loot::Recipes)]),
    ("ladder-key", &[Go(Tab::Loot, Loot::Priced(Kind::Maps)), Hover(5., 400.)]),
    ("ring", &[Go(Tab::Loot, CURRENCY), Click(5., 400.), Key("tab"), Key("tab"), Key("tab"), Key("tab"), Key("tab"), Key("tab")]),
    ("ring-ladder", &[Key("tab"), Key("tab"), Key("tab"), Key("tab")]),
    ("ring-arrow", &[Key("right")]),
    ("ring-on", &[Key("tab"), Key("tab"), Key("tab"), Key("tab")]),
    ("title-keys", &[Go(Tab::Loot, CURRENCY), Hover(903., 21.)]),
    ("cards-open", &[Sec(Kind::Cards, Cat::Cardcur)]),
    ("uniques-open", &[Sec(Kind::Uniques, Cat::Uniqplain)]),
    ("uniques-item", &[Item(Kind::Uniques, "Onyx Amulet")]),
    ("gems-item", &[Item(Kind::Gems, "Empower Support 3c")]),
    ("maps-open", &[Sec(Kind::Maps, Cat::Mapnormal), Sec(Kind::Maps, Cat::Maporig)]),
    ("maps-item", &[Item(Kind::Maps, "Map (Tier 16)")]),
    ("jewels-open", &[Sec(Kind::Jewels, Cat::Jewclus)]),
    ("card-chaos", &[Item(Kind::Currency, "Chaos Orb")]),
    ("card-canbe", &[Item(Kind::Uniques, "Leather Belt")]),
    ("league-open", &[Sec(Kind::League, Cat::Lgheist)]),
];
const MORE2: &[Shot] = &[
    ("ring", &[Go(Tab::Loot, CURRENCY), Click(5., 400.), Key("tab"), Key("tab"), Key("tab"), Key("tab"), Key("tab"), Key("tab")]),
    ("gold", &[Go(Tab::Loot, Loot::Priced(Kind::Gold))]),
    ("fragments", &[Go(Tab::Loot, Loot::Priced(Kind::Fragments))]),
    ("uniques", &[Go(Tab::Loot, Loot::Priced(Kind::Uniques))]),
    ("gems", &[Go(Tab::Loot, Loot::Priced(Kind::Gems))]),
    ("jewels", &[Go(Tab::Loot, Loot::Priced(Kind::Jewels))]),
    ("league", &[Go(Tab::Loot, Loot::Priced(Kind::League))]),
    ("waystones", &[Go(Tab::Loot, Loot::Waystones)]),
    ("uniques-open", &[Sec(Kind::Uniques, Cat::Uniqplain)]),
    ("gems-open", &[Sec(Kind::Gems, Cat::Gemskill2)]),
    ("fragments-open", &[Sec(Kind::Fragments, Cat::Tablets2)]),
    ("jewels-open", &[Sec(Kind::Jewels, Cat::Jewels2)]),
    ("card-chaos", &[Item(Kind::Currency, "Chaos Orb")]),
    ("card-canbe", &[Item(Kind::Uniques, "Heavy Belt")]),
];

/// The Alt+F card over items as the game copies them.
const RARE1: &str = "Item Class: Body Armours\nRarity: Rare\nVaal Regalia\n--------\nEnergy Shield: 171\n--------\nRequirements:\nLevel: 68\nInt: 194\n--------\nSockets: B-B-B-B-B\n--------\nItem Level: 84\n--------\nUnidentified\n--------\nElder Item\n";
const KNOWN1: &str = "Item Class: Boots\nRarity: Rare\nDoom Stride\nTwo-Toned Boots\n--------\nItem Level: 86\n--------\n{ Prefix Modifier \"Hellion's\" (Tier: 1) — Speed }\n35% increased Movement Speed\n{ Prefix Modifier \"Fecund\" (Tier: 1) — Life }\n+99(90-99) to maximum Life\n{ Suffix Modifier \"of the Magma\" (Tier: 3) — Elemental, Fire, Resistance }\n+34(31-35)% to Fire Resistance\n";
const WHITE1: &str = "Item Class: Body Armours\nRarity: Normal\nPlate Vest\n--------\nArmour: 23\n--------\nSockets: R-R B\n--------\nItem Level: 74\n";
const UNIQUE1: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nLeather Belt\n--------\nRequirements:\nLevel: 40\n--------\nItem Level: 80\n--------\n+40(25-40) to maximum Life (implicit)\n--------\n+55(40-55) to Strength\n";
const FLASK1: &str = "Item Class: Utility Flasks\nRarity: Magic\nQuicksilver Flask\n--------\nQuality: +20% (augmented)\nLasts 7.20 (augmented) Seconds\n--------\nRequirements:\nLevel: 4\n--------\nItem Level: 85\n--------\nUnidentified\n";
const CHAOS: &str = "Item Class: Stackable Currency\nRarity: Currency\nChaos Orb\n--------\nStack Size: 5/20\n";
const CARD1: &[Shot] = &[
    ("altf-rare", &[Copy(RARE1), Hover(5., 700.)]),
    ("altf-white", &[Copy(WHITE1), Hover(5., 700.)]), ("altf-step", &[Key("4"), Hover(5., 700.)]),
    ("altf-known", &[Copy(KNOWN1), Hover(5., 700.)]),
    ("altf-unique", &[Copy(UNIQUE1), Hover(5., 700.)]), ("altf-chaos", &[Copy(CHAOS), Hover(5., 700.)]), ("altf-flask", &[Copy(FLASK1), Hover(5., 700.)]),
    ("altf-small", &[Drag((100., 16.), (100., 266.)), Tap("item-card", "small"), Hover(5., 700.)]), ("altf-small-menu", &[Right(60., 124.)]), ("altf-back", &[Key("escape"), Tap("item-card", "small"), Hover(5., 700.)]),
];
const RARE2: &str = "Item Class: Body Armours\nRarity: Rare\nVile Robe\n--------\nEnergy Shield: 160\n--------\nRequirements:\nLevel: 65\nInt: 157\n--------\nItem Level: 81\n--------\nUnidentified\n";
const WHITE2: &str = "Item Class: Boots\nRarity: Normal\nRough Greaves\n--------\nArmour: 14\n--------\nItem Level: 30\n";
const UNIQUE2: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 80\n--------\n+55(40-55) to Strength\n";
const CARD2: &[Shot] = &[("altf-rare", &[Copy(RARE2), Hover(5., 700.)]), ("altf-white", &[Copy(WHITE2), Hover(5., 700.)]), ("altf-unique", &[Copy(UNIQUE2), Hover(5., 700.)]), ("altf-chaos", &[Copy(CHAOS), Hover(5., 700.)]), ("altf-step", &[Key("2"), Hover(5., 700.)]),
    ("altf-small", &[Drag((100., 16.), (100., 266.)), Tap("item-card", "small"), Hover(5., 700.)]), ("altf-small-menu", &[Right(60., 124.)]), ("altf-back", &[Key("escape"), Tap("item-card", "small"), Hover(5., 700.)])];
/// With the filters in the game's own folder: a new file, another filter picked
/// in the game, and a game that still runs the last version.
const IN_GAME: &[Shot] = &[
    ("ingame-yours", &[YOURS]), ("ingame-new", &[Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| f.save(cx)))]),
    ("ingame-wrong", &[Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| { f.close_new_file(true, cx); game_has(f, Some("Someone else.filter"), cx) }))]),
    ("ingame-before", &[BEFORE]), ("ingame-before-list", &[Click(700., 829.)]),
    ("small-saved", &[Ui(small)]), ("small-theirs", &[THEIRS]), ("small-kept", &[Ui(small)]), ("small-restored", &[RESTORED]),
];
/// A filter that isn't ours in the file, and nothing saved here.
const YOURS: Do = Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| {
    std::fs::write(f.folder().join(f.file()), "Show\n").unwrap();
    f.page_settings(&serde_json::json!({ "folder": f.folder().to_string_lossy() }), cx);
}));
/// The window at its smallest, with why the file waits for your save.
fn small(e: &mut Editor, _: &mut Window, cx: &mut Context<Editor>) { SMALL.store(true, std::sync::atomic::Ordering::Relaxed); e.filter().clone().update(cx, |f, cx| { f.close_new_file(true, cx); f.save(cx) }) }
const THEIRS: Do = Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| {
    f.close_new_file(true, cx);
    std::fs::write(f.folder().join(f.file()), "Show # theirs\n").unwrap();
    let m = Market { at: Some(woke_filter_ui::store::now()), ..f.market.clone() };
    f.set_market(m, cx);
}));
const RESTORED: Do = Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| if let Some(b) = f.before.first().cloned() { f.put_file_back(&b, cx) }));
/// Someone else's filter under our name, then a save over it, and the list to put it back from.
const BEFORE: Do = Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| {
    std::fs::write(f.folder().join(f.file()), "Show\n").unwrap();
    f.save(cx);
}));
fn game_has(f: &mut Filter, name: Option<&str>, cx: &mut Context<Filter>) {
    let name = Some(name.map_or_else(|| f.file(), str::to_string));
    f.game_uses(GameFilter { name, loaded: Some(true) }, cx);
}
const OURS: Do = Ui(|e, _, cx| e.filter().clone().update(cx, |f, cx| game_has(f, None, cx)));
const IN_GAME1: &[Shot] = &[("ingame-altf-wrong", &[Copy(WHITE1), Hover(5., 700.)]), ("ingame-altf-older-hidden", &[OURS, Key("2"), Hover(5., 700.)]), ("ingame-altf-older-look", &[Copy(CHAOS), Key("2"), Hover(5., 700.)])];
const IN_GAME2: &[Shot] = &[("ingame-altf-wrong", &[Copy(WHITE2), Hover(5., 700.)]), ("ingame-altf-older-hidden", &[OURS, Key("4"), Hover(5., 700.)]), ("ingame-altf-older-look", &[Copy(CHAOS), Key("2"), Hover(5., 700.)])];

/// The lowest place of that name as last drawn, within the place `within`: as the test script picks it.
fn place(within: &str, name: &str, scale: f32) -> Option<[f32; 4]> {
    let [areas, _] = woke_ui::places::taken();
    let f = |b: [i32; 4]| b.map(|v| v as f32 / scale);
    let of = |n: &str| areas.iter().find(|a| a.0 == n).map(|a| f(a.1));
    let boxed = if within.is_empty() { None } else { Some(of(within)?) };
    areas.iter().filter(|a| a.0 == name).map(|a| f(a.1))
        .filter(|b| boxed.is_none_or(|o| { let (x, y) = (b[0] + b[2] / 2., b[1] + b[3] / 2.); x >= o[0] && x <= o[0] + o[2] && y >= o[1] && y <= o[1] + o[3] }))
        .max_by(|a, b| a[1].total_cmp(&b[1]))
}

fn mouse(w: &mut Window, cx: &mut App, what: Do) {
    let at = |x: f32, y: f32| point(px(x + 4.), px(y + 4.));
    let to = |w: &mut Window, cx: &mut App, p, held| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: p, pressed_button: held, modifiers: Default::default() }), cx); };
    let down = |w: &mut Window, cx: &mut App, p| { w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: p, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx); };
    let up = |w: &mut Window, cx: &mut App, p| { w.dispatch_event(PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: p, modifiers: Default::default(), click_count: 1 }), cx); };
    match what {
        Hover(x, y) => to(w, cx, at(x, y), None),
        Click(x, y) => { let p = at(x, y); to(w, cx, p, None); w.draw(cx).clear(cx); down(w, cx, p); w.draw(cx).clear(cx); up(w, cx, p) }
        Drag(a, b) => {
            let (a, b) = (at(a.0, a.1), at(b.0, b.1));
            to(w, cx, a, None); w.draw(cx).clear(cx); down(w, cx, a); w.draw(cx).clear(cx);
            to(w, cx, b, Some(MouseButton::Left)); w.draw(cx).clear(cx); up(w, cx, b)
        }
        Wheel(x, y, by) => { w.dispatch_event(ScrollEvent { position: at(x, y), delta: ScrollDelta::Pixels(point(px(0.), px(-by))), ..Default::default() }.to_platform_input(), cx); }
        Key(k) => {
            let keystroke = Keystroke::parse(k).unwrap();
            w.dispatch_keystroke(keystroke.clone(), cx);
            // A button is pressed as the key comes up again.
            if woke_ui::places::is_on() { w.draw(cx).clear(cx); w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx); }
        }
        Right(x, y) => {
            let p = at(x, y);
            to(w, cx, p, None); w.draw(cx).clear(cx);
            w.dispatch_event(PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Right, position: p, modifiers: Default::default(), click_count: 1, first_mouse: false }), cx);
        }
        Tap(..) | Drop(..) | Type2(_) | Go(..) | OnGear(_) | Find(_) | Type(_) | Copy(_) | Set(_) | Ui(_) | Shake | Sec(..) | Item(..) => {}
    }
}

/// Windows: hidden windows, as the app draws them. `go` calls its second
/// argument when it's through.
#[cfg(not(target_os = "linux"))]
fn run(go: impl FnOnce(&mut App, fn(&mut App)) + 'static) {
    gpui_platform::application().run(move |cx| go(cx, |cx| cx.quit()));
}
/// Linux: no display needed. Drawn by Vulkan (Mesa's software one will do), on a clock of its own.
#[cfg(target_os = "linux")]
fn run(go: impl FnOnce(&mut App, fn(&mut App)) + 'static) {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    // Pictures of what has landed, not of what falls.
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update(|cx| go(cx, |_| DONE.store(true, std::sync::atomic::Ordering::Relaxed)));
    while !DONE.load(std::sync::atomic::Ordering::Relaxed) {
        cx.run_until_parked();
        // Pictures load on threads that don't follow this clock.
        std::thread::sleep(Duration::from_millis(1));
        cx.advance_clock(Duration::from_millis(20));
    }
    std::process::exit(0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let kept = std::env::temp_dir().join(format!("woke-loot-pages-{}", std::process::id()));
    let icons = public.join("../../testing/fixtures/icons");
    // Pictures the fixtures lack: WOKE_NATIVE_ICONS holds more, and lists those it lacks too.
    let more = std::env::var_os("WOKE_NATIVE_ICONS").map(PathBuf::from);
    woke_ui::art::set_fetch(move |url| {
        let at = url.split_once("poecdn.com/")?.1;
        if let Ok(b) = std::fs::read(icons.join(at)) { return Some(b) }
        let more = more.as_ref()?;
        std::fs::read(more.join(at)).ok().or_else(|| {
            let mut list = std::fs::OpenOptions::new().create(true).append(true).open(more.join("missing.txt")).ok()?;
            let _ = std::io::Write::write_all(&mut list, format!("{url}\n").as_bytes());
            None
        })
    });
    woke_panel::item_tip::set_data_root(public.clone());
    if only.starts_with("by-name") { woke_ui::places::on() }
    run(move |cx, done| {
        woke_ui::init(assets.as_ref(), cx);
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx);
        let full = size(px(SIZE.0 + 8.), px(SIZE.1 + 8.));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None, None)));
        cx.spawn(async move |cx| {
            let win = opening.await.unwrap();
            // Drawing needs the view free, so by the window alone from here.
            let stage = win.update(cx, |_, _, cx| cx.entity()).unwrap();
            let win: AnyWindowHandle = win.into();
            // The cards last: from the first one on it stands in the window's place.
            let all = |gear: &[Shot], more: &[Shot], card: &[Shot]| if only.starts_with("by-name") { BY_NAME.to_vec() } else { [ONE, RULES, GEAR, gear, more, OVER, PRICES, BAR, card].concat() };
            for (poe2, in_game, shots) in [(false, false, all(GEAR1, MORE, CARD1)), (true, false, all(GEAR2, MORE2, CARD2)), (false, true, [IN_GAME, IN_GAME1].concat()), (true, true, [IN_GAME, IN_GAME2].concat())] {
                let (core, game, tag) = if poe2 { (Game::Poe2, LootGame::Poe2, "p2") } else { (Game::Poe1, LootGame::Poe1, "p1") };
                let data = GameData::load(&public, core).ok().map(Arc::new);
                let market = Market { prices: Some(Arc::new(prices(&public, poe2))), league: "Standard".into(), at: Some(1.7e12), start: None, book: None, build: None };
                let public = public.clone();
                let there = kept.join(format!("game-{tag}"));
                let (disk, reload): (_, Option<Reload>) = if in_game { let _ = std::fs::create_dir_all(there.join("filters")); (Disk::for_game(&there, game, there.join("filters")), Some(Rc::new(|_, _| {}))) } else { (Disk::new(&kept, game), None) };
                let read = data.clone();
                let (editor, card) = win.update(cx, |_, w, cx| {
                    w.resize(full);
                    let filter = Filter::open(public, disk, game, data, market, cx);
                    let card = cx.new(|cx| ItemCard::new(filter.clone(), reload.clone(), cx));
                    let e = cx.new(|cx| Editor::new(filter, reload, w, cx));
                    stage.update(cx, |st, cx| { (st.0, st.1) = (Some(e.clone().into()), Some(e.read(cx).filter().clone())); cx.notify() });
                    (e, card)
                }).unwrap();
                let settled = async |cx: &mut AsyncApp| for _ in 0..3000 {
                    let done = cx.update(|cx| { let f = editor.read(cx).filter().read(cx); if let Some(e) = &f.error { println!("{tag}: {e}") } f.error.is_some() || (f.built.is_some() && !f.building) });
                    if done { break }
                    cx.background_executor().timer(Duration::from_millis(20)).await;
                };
                // The filter isn't read yet.
                if !in_game && "loading".contains(&only) {
                    let img = win.update(cx, |_, w, cx| { w.draw(cx).clear(cx); w.render_to_image() }).unwrap().unwrap();
                    img.save(out.join(format!("{tag}-loading.png"))).unwrap();
                }
                settled(cx).await;
                win.update(cx, |_, _, cx| editor.read(cx).tour().clone().update(cx, |t, cx| t.end(cx))).unwrap();
                win.update(cx, |_, _, cx| card.update(cx, |c, cx| c.end_tour(cx))).unwrap();
                for (name, steps) in shots.iter().filter(|s| s.0.contains(&only)) {
                    for s in *steps {
                        win.update(cx, |_, w, cx| {
                            if matches!(s, Tap(..)) { woke_ui::places::on() }
                            let _ = woke_ui::places::taken();
                            if woke_ui::places::is_on() { w.refresh() }
                            w.draw(cx).clear(cx);
                            match *s {
                                Tap(within, name) => match place(within, name, w.scale_factor()) {
                                    Some([x, y, bw, bh]) => mouse(w, cx, Click(x + bw / 2. - 4., y + bh / 2. - 4.)),
                                    None => println!("MISSING {tag} {name} in {within:?}"),
                                },
                                Drop(name, by) => match place("", name, w.scale_factor()) {
                                    Some([x, y, bw, bh]) => { let (x, y) = (x + bw / 2. - 4., y + bh / 2. - 4.); mouse(w, cx, Drag((x, y), (x + by * bw, y))) }
                                    None => println!("MISSING {tag} {name}"),
                                },
                                Type2(t) => for c in t.chars() { w.dispatch_keystroke(Keystroke { key: c.to_lowercase().to_string().into(), key_char: Some(c.to_string().into()), modifiers: Default::default() }, cx); },
                                Go(tab, page) => editor.read(cx).nav().clone().update(cx, |n, cx| { n.search("".into(), cx); if tab == Tab::Loot { n.pick(page, cx) } else { n.pick_tab(tab, cx) } }),
                                OnGear(g) => editor.read(cx).nav().clone().update(cx, |n, cx| { n.pick_tab(Tab::Gear, cx); n.pick_gear(g, cx) }),
                                Find(q) => editor.read(cx).nav().clone().update(cx, |n, cx| n.search(q.into(), cx)),
                                Set(f) => editor.read(cx).filter().clone().update(cx, |x, cx| x.edit(cx, f)),
                                Copy(t) => {
                                    let parsed = read.as_ref().and_then(|d| woke_core::parse(d, t).ok()).map(Arc::new);
                                    card.update(cx, |c, cx| c.show(t.into(), parsed, cx));
                                    stage.update(cx, |st, cx| { st.0 = Some(card.clone().into()); cx.notify() });
                                    w.focus(&card.focus_handle(cx), cx);
                                }
                                Ui(f) => editor.update(cx, |e, cx| f(e, w, cx)),
                                Shake => editor.read(cx).filter().clone().update(cx, |x, cx| { let m = shaken(&x.market, poe2); x.set_market(m, cx) }),
                                Type(t) => { let find = editor.read(cx).search_box().clone(); let h = find.focus_handle(cx); w.focus(&h, cx); find.update(cx, |f, cx| { f.set(t, cx); cx.emit(woke_ui::text_input::FieldEvent::Changed) }) }
                                Sec(k, c) => editor.read(cx).nav().clone().update(cx, |n, cx| n.open(k, Focus::Section(c), cx)),
                                Item(k, name) => editor.read(cx).nav().clone().update(cx, |n, cx| n.open_item(k, name.into(), cx)),
                                s => mouse(w, cx, s),
                            }
                        }).unwrap();
                        cx.background_executor().timer(Duration::from_millis(60)).await;
                    }
                    settled(cx).await;
                    // Hints show after a rest; places are known a draw later.
                    for wait in [60, 700, 60] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        win.update(cx, |_, w, cx| { w.refresh(); let _ = woke_ui::places::taken(); w.draw(cx).clear(cx) }).unwrap();
                    }
                    if woke_ui::places::is_on() {
                        let [areas, words] = woke_ui::places::taken();
                        let list = |all: &[woke_ui::places::Place]| all.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join(" | ");
                        println!("{tag}-{name}\n  areas: {}\n  words: {}", list(&areas), list(&words));
                    }
                    let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                    let file = out.join(format!("{tag}-{name}.png"));
                    img.save(&file).unwrap();
                    println!("{} {}x{}", file.display(), img.width(), img.height());
                }
            }
            let _ = std::fs::remove_dir_all(&kept);
            cx.update(done);
        }).detach();
    });
}
