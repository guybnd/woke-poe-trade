//! Craft as its window and the item key work it, with real items of both games.
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_core::Game;
use woke_craft::bench::{Bench, View};
use woke_craft::edits::{Comes, ModEdit};
use woke_craft::feature::{Craft, Do, Edit, Fold, KIND, Phase, State, TARGET};
use woke_craft::item::Rarity;
use woke_craft::pool::Gen;
use woke_feature::*;
use woke_net::prices::book::PriceBook;

fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
fn unzip(name: &str) -> String {
    let mut out = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens").join(name)).unwrap()).read_to_string(&mut out).unwrap();
    out
}

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, opened: Mutex<Vec<String>>, log: Mutex<Vec<String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<woke_settings::Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, _: Value) { self.opened.lock().unwrap().push(kind.into()) }
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: woke_settings::Game) -> PathBuf { public() }
    fn log(&self, line: &str) { self.log.lock().unwrap().push(line.into()) }
}
struct Desk { h: Handle<Craft>, app: Arc<Fake>, all: Features, took: Vec<(String, Duration)> }
impl Desk {
    fn new(poe2: bool, keep: Duration) -> Desk {
        let game = if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [{ "wmId": 3, "wmType": KIND, "hotkey": "Alt + C", "action": "chaos", "omens": [] }] }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(move || Craft::with(Some(7), keep));
        all.settings(&|_| true);
        let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 200 }, { "name": "Exalted Orb", "chaos": 10 }] }]).to_string();
        all.prices(Arc::new(PriceBook::read(text, "Mirage", poe2, 1e12).unwrap()));
        Desk { h, app, all, took: vec![] }
    }
    fn copy(&self, text: &str) { self.all.told(topics::ITEM, &json!({ "target": TARGET, "text": text, "position": { "x": 5, "y": 5 }, "screen": { "w": 1280, "h": 720 } })) }
    fn until(&mut self, what: &str, f: impl Fn(&State) -> bool) -> Arc<State> {
        let from = Instant::now();
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { self.took.push((what.into(), from.elapsed())); return s }
            assert!(from.elapsed() < Duration::from_secs(20), "{what}: {:?}", self.app.log.lock().unwrap());
            std::thread::sleep(Duration::from_micros(200));
        }
    }
    fn bench(&self) -> Arc<Bench> { self.h.state().unwrap().bench.clone().unwrap() }
    /// Does it, and waits until the item is another.
    fn item(&mut self, what: &str, d: Do) -> Arc<Bench> { let rev = self.bench().rev; self.h.act(d); self.until(what, |s| s.bench.as_ref().is_some_and(|b| b.rev != rev)).bench.clone().unwrap() }
    fn on(&mut self, what: &str, e: Edit) -> Arc<Bench> { let rev = self.bench().rev; self.item(what, Do::On(rev, e)) }
    fn hand(&mut self, what: &str, d: Do, f: impl Fn(&Bench) -> bool) -> Arc<Bench> { self.h.act(d); self.until(what, |s| s.bench.as_ref().is_some_and(|b| f(b))).bench.clone().unwrap() }
}

fn copies(poe2: bool) -> Vec<String> { unzip(if poe2 { "parser-poe2.ndjson.gz" } else { "parser-poe1.ndjson.gz" }).lines().skip(1).map(|l| serde_json::from_str::<Value>(l).unwrap()["text"].as_str().unwrap().to_owned()).collect() }
fn find(all: &[String], has: &[&str], not: &[&str]) -> String {
    all.iter().find(|t| has.iter().all(|h| t.contains(h)) && !not.iter().any(|n| t.contains(n))).unwrap_or_else(|| panic!("no item with {has:?}")).clone()
}

fn crafts(poe2: bool) {
    let all = copies(poe2);
    let mut d = Desk::new(poe2, Duration::from_secs(70));
    let rare = find(&all, &["Item Class: Body Armours", "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Fractured", "fractured", "desecrated"]);
    // The key works with the window shut: it opens it, and says it's loading.
    d.copy(&rare);
    let s = d.until("load and read", |s| s.phase == Phase::Item);
    assert_eq!(*d.app.opened.lock().unwrap(), [KIND]);
    d.h.act(Do::Shown(true));
    let b = s.bench.clone().unwrap();
    assert_eq!((b.steps.len(), b.steps[0].label.as_str(), b.action().map(|a| &*a.id)), (1, "Your item", Some("chaos")));
    assert!(!b.held && b.can_use && b.lists.iter().any(|l| l.rows.iter().any(|r| r.of.chance.is_some())));
    let bases = s.bases.clone().unwrap();
    assert!(bases.all.len() > 300 && bases.types.len() > 3);
    // Held, a click on the item uses it.
    let b = d.hand("pick up", Do::PickUp("divine".into()), |b| b.held);
    assert_eq!(b.view, View::Rolls);
    d.until("divine totals", |s| s.divine.is_some());
    d.hand("pick up", Do::PickUp("chaos".into()), |b| b.action().is_some_and(|a| &*a.id == "chaos"));
    let b = d.on("chaos", Edit::Slam(None));
    assert_eq!((b.steps.len(), b.steps[1].label.as_str(), b.steps[1].used.as_deref()), (2, "Chaos", Some("Chaos Orb")));
    assert_eq!(d.h.state().unwrap().worth.get("Chaos Orb"), Some(&1.));
    // A click on the item as it was does nothing on this one.
    d.h.act(Do::On(b.rev - 1, Edit::Slam(None)));
    // The held one again: let go, and kept so in the settings.
    d.hand("let go", Do::PickUp("chaos".into()), |b| b.pick.is_none());
    assert_eq!(d.bench().steps.len(), 2);
    assert!(d.app.settings.lock().unwrap()["widgets"][0]["action"].is_null());
    let b = d.item("undo", Do::Step(-1));
    assert_eq!((b.at, b.steps.len(), b.before.is_some()), (0, 2, false));
    d.item("redo", Do::Step(1));
    // Dragging the level is one step; back to where it was, none.
    let level = b.item.level;
    d.item("level", Do::Level(75));
    d.item("level", Do::Level(70));
    let b = d.item("level", Do::Level(60));
    assert_eq!((b.steps.len(), b.item.level), (3, 60));
    let b = d.item("level", Do::Level(level));
    assert_eq!((b.steps.len(), b.item.level), (2, level));
    // A mod's roll, its removal and one from the list.
    let r = b.rolls.iter().find(|r| r.values.iter().any(|v| v.hi > v.lo)).unwrap();
    let k = r.values.iter().position(|v| v.hi > v.lo).unwrap();
    let hi = r.values[k].hi;
    let at = r.at;
    d.on("roll", Edit::Roll { at: at.0, line: at.1, k, value: r.values[k].lo });
    let b = d.on("roll", Edit::Roll { at: at.0, line: at.1, k, value: hi });
    assert_eq!(b.steps.len(), 3);
    assert_eq!(b.rolls.iter().find(|r| r.at == at).unwrap().values[k].now, hi);
    let b = d.on("remove", Edit::Mod(0, ModEdit::Remove));
    let row = Gen::BOTH.into_iter().flat_map(|g| &b.lists[g].rows).find(|r| r.of.state == woke_craft::rows::State::Can && b.room(r.of.side, false)).expect("room for one more");
    let mods = b.item.mods.len();
    let b = d.on("add", Edit::Add(row.of.tiers.iter().find(|t| !t.too_high).unwrap().data.clone(), Comes::default()));
    assert_eq!(b.item.mods.len(), mods + 1);
    // An essence in hand, its row's own one, and off it again.
    let e = b.essences.iter().find(|e| e.1).or(b.essences.first()).unwrap().0.clone();
    d.hand("essence", Do::Essence(e.essence.clone(), e.side), |b| b.held && b.pick.as_ref().is_some_and(|p| p.essence.is_some()));
    d.hand("essence off", Do::Essence(e.essence.clone(), e.side), |b| !b.held);
    // Its icon stays at it, and the wheel there goes through its ranks with nothing taken in hand.
    assert!(d.bench().essence_now.as_ref().is_some_and(|n| n.0.essence == e.essence));
    let ranked = d.bench().essences.iter().map(|x| x.0.clone()).find(|x| woke_craft::rows::essence_rank(&x.essence) == if poe2 { "Lesser" } else { "Screaming" }).expect("one with ranks");
    d.hand("a low rank", Do::Essence(ranked.essence.clone(), ranked.side), |b| b.held);
    let up = d.hand("the next rank", Do::Rank(true), |b| b.pick.as_ref().and_then(|p| p.essence.as_ref()).is_some_and(|x| x.essence != ranked.essence));
    assert!(up.held && up.essence_now.as_ref().is_some_and(|n| woke_craft::rows::essence_type(&n.0.essence) == woke_craft::rows::essence_type(&ranked.essence) && !n.1.is_empty()));
    let back = d.hand("back a rank", Do::Rank(false), |b| b.pick.as_ref().and_then(|p| p.essence.as_ref()).is_some_and(|x| x.essence == ranked.essence));
    assert!(back.held);
    d.hand("let go", Do::LetGo, |b| b.pick.is_none());
    d.hand("wheel, nothing in hand", Do::Rank(true), |b| b.pick.is_none() && b.essence_now.as_ref().is_some_and(|n| n.0.essence != ranked.essence));
    // Another base and back: its own mod list each time.
    let other = bases.all.iter().find(|x| x.category == "Ring").unwrap();
    let pool = d.bench().pool.clone();
    let b = d.item("another base", Do::Base(other.name.clone()));
    assert_ne!(b.pool.kind, pool.kind);
    assert!(Arc::ptr_eq(&d.item("undo", Do::Step(-1)).pool, &pool));
    d.item("white", Do::White);
    assert_eq!(d.bench().item.rarity, Rarity::Normal);
    d.item("rare", Do::Rarity(Rarity::Rare));
    // The key on the same item carries on; another starts anew.
    let run = d.bench().run;
    d.copy(&rare);
    d.h.act(Do::Fold(Fold::Anoint));
    d.until("fold", |s| !s.folds.open(&Fold::Anoint));
    assert_eq!(d.bench().run, run);
    // A unique: one view, and what a Vaal Orb does to it.
    let unique = find(&all, &["Rarity: Unique", "{ Unique Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Jewel", "Flask", "Map", "Charm", "Waystone", "Tablet", "Relic"]);
    d.copy(&unique);
    let b = d.until("a unique", |s| s.bench.as_ref().is_some_and(|b| b.stacked())).bench.clone().unwrap();
    assert!(b.run > run && !b.blocks.is_empty() && b.can_reset && b.lists.iter().all(|l| l.rows.is_empty()));
    d.until("divine totals", |s| s.divine.is_some());
    let b = d.hand("vaal", Do::PickUp("vaal".into()), |b| b.held);
    assert!(b.can_use);
    let b = d.on("vaal", Edit::Slam(None));
    assert!(b.item.corrupted);
    let b = d.item("magic from a unique", Do::Rarity(Rarity::Magic)); // PoE 1: the Vaal Orb can make it a rare.
    assert!(!b.item.corrupted && !b.lists.prefix.rows.is_empty(), "{}", b.item.base);
    // What can't be crafted says why, and the bases are there to start from.
    d.copy("no item");
    let s = d.until("not an item", |s| s.phase == Phase::Empty);
    assert_eq!(s.why.as_deref(), Some("Couldn't read that item."));
    // From scratch.
    let base = s.bases.as_ref().unwrap().all.iter().find(|b| b.category == "Amulet").unwrap().name.clone();
    d.h.act(Do::Start(base.clone(), 82));
    let b = d.until("from scratch", |s| s.phase == Phase::Item).bench.clone().unwrap();
    assert_eq!((b.item.rarity, b.item.level, b.steps[0].label.as_str()), (Rarity::Normal, 82, "New"));
    let made = b.anoint.as_ref().unwrap().recipes.clone().unwrap();
    let b = d.item("anoint", Do::Anoint(made[0].clone()));
    assert_eq!(b.item.anoints, [made[0].name.to_string()]);
    assert_eq!(d.app.settings.lock().unwrap()["widgets"][0]["lastBase"], json!(base));
    if poe2 { poe2_only(&mut d, &all) }
    // Newer files: the craft goes on.
    d.all.told(topics::DATA, &Value::Null);
    d.until("loading", |s| s.phase == Phase::Item && s.bases.is_none());
    d.until("newer files", |s| s.bases.is_some());
    assert!(d.bench().steps.len() > 1);
    // Another game: nothing of it stays.
    d.all.played(Played::new(if poe2 { woke_settings::Game::Poe1 } else { woke_settings::Game::Poe2 }, "Mirage"));
    let s = d.until("the other game", |s| s.phase == Phase::Empty && s.bases.is_some());
    assert!(s.bench.is_none() && (s.game == Game::Poe1) == poe2);
    for (what, t) in &d.took { println!("{poe2} {what}: {t:?}") }
    let log = d.app.log.lock().unwrap();
    assert!(log.is_empty(), "{log:?}");
}
fn poe2_only(d: &mut Desk, all: &[String]) {
    // A bone, the Well, a rune, a mark.
    let base = d.h.state().unwrap().bases.as_ref().unwrap().all.iter().find(|b| b.category == "Ring").unwrap().name.clone();
    d.h.act(Do::Start(base, 82));
    d.until("ring", |s| s.bench.as_ref().is_some_and(|b| b.item.class.contains("Ring") && b.steps.len() == 1));
    d.item("rare", Do::Rarity(Rarity::Rare));
    let bone = d.bench().rail.iter().find(|o| o.now.family() == "bone").unwrap().now.id.clone();
    let b = d.hand("bone", Do::PickUp(bone), |b| b.held);
    assert!(!b.omens.is_empty() && b.focus.is_some());
    let b = d.on("desecrate", Edit::Slam(None));
    assert!(!b.held && b.well.as_ref().is_some_and(|w| w.any && w.shown.is_none()));
    let b = d.hand("the Well", Do::DrawWell, |b| b.well.as_ref().is_some_and(|w| w.shown.is_some()));
    assert_eq!(b.well.as_ref().unwrap().shown.as_ref().unwrap().three.len(), 3);
    let b = d.on("reveal", Edit::Keep(1));
    assert!(b.well.is_none() && b.steps.last().unwrap().odds.starts_with("Kept 1 of 3 shown, from "));
    // An orb's grades by the wheel.
    let b = d.hand("grade", Do::Grade("exalt".into(), true), |b| b.rail.iter().any(|o| &*o.id == "exalt" && o.mark == "II"));
    assert!(b.rail.iter().find(|o| &*o.id == "exalt").unwrap().grades.len() == 3);
    // A jewel's emotion, and one of another side.
    d.copy(&find(all, &["Item Class: Jewels", "Rarity: Rare", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified"]));
    let b = d.until("a jewel", |s| s.bench.as_ref().is_some_and(|b| !b.emotions.is_empty())).bench.clone().unwrap();
    let (side, row) = b.emotions.iter().find_map(|(s, l)| Some((*s, l.iter().find(|r| r.1)?.0.clone()))).unwrap();
    d.hand("emotion", Do::Emotion(row.name.clone(), side), |b| b.held);
    let b = d.on("use emotion", Edit::Slam(None));
    assert_eq!(b.steps.last().unwrap().used.as_ref(), Some(&row.name));
}
/// The otherworldly mods come from an Altered Collarbone and from no other bone, and a jewel has its own bone.
#[test]
fn every_bone_brings_its_own() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let start = |d: &mut Desk, category: &str| {
        let base = d.until("bases", |s| s.bases.is_some()).bases.as_ref().unwrap().all.iter().find(|b| b.category == category).unwrap().name.clone();
        d.h.act(Do::Start(base.clone(), 82));
        d.until("the base", |s| s.bench.as_ref().is_some_and(|b| b.item.base == base && b.steps.len() == 1));
        d.item("rare", Do::Rarity(Rarity::Rare))
    };
    let otherworldly = |b: &Bench| b.bones.iter().flatten().filter(|r| r.of.badge == "Otherworldly").count();
    let shown = |b: &Bench| b.bones.iter().flatten().filter(|r| r.of.badge == "Otherworldly" && r.of.chance.is_some()).count();
    for (category, many) in [("Ring", 16), ("Belt", 16), ("Amulet", 4)] {
        let b = start(&mut d, category);
        assert_eq!(otherworldly(&b), many, "{category}");
        for (bone, brings) in [("bone:altered-collarbone", true), ("bone:preserved-collarbone", false)] {
            let b = d.hand(bone, Do::PickUp(bone.into()), |b| b.held && b.action().is_some_and(|a| &*a.id == bone));
            assert_eq!(otherworldly(&b), if brings { many } else { 0 }, "{category} {bone}");
            let b = d.on(bone, Edit::Slam(None));
            assert_eq!((b.well.as_ref().unwrap().any, shown(&b) > 0), (true, brings), "{category} {bone}");
            // Its tag at the Well says so too.
            if brings { let m = b.pool.otherworldly[0].clone(); assert_eq!(b.whose(&m), "Otherworldly") }
            d.item("back", Do::Step(-1));
        }
    }
    let b = start(&mut d, "Jewel");
    let bone = b.rail.iter().find(|o| o.now.family() == "bone").unwrap();
    assert_eq!((&*bone.id, bone.usable, bone.grades.len()), ("bone", true, 1));
    d.hand("cranium", Do::PickUp("bone:preserved-cranium".into()), |b| b.held);
    assert!(d.on("cranium", Edit::Slam(None)).well.as_ref().unwrap().any);
}
/// What the omens that change a currency's whole work do: Putrefaction, Sanctification, the Blessed, Chance and the Ancients.
#[test]
fn omens_that_change_the_work() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let start = |d: &mut Desk, base: &str| {
        d.until("bases", |s| s.bases.is_some());
        d.h.act(Do::Start(base.into(), 82));
        d.until("the base", |s| s.bench.as_ref().is_some_and(|b| b.item.base == base && b.steps.len() == 1)).bench.clone().unwrap()
    };
    let with = |d: &mut Desk, orb: &str, omen: &'static str| {
        d.h.act(Do::LetGo);
        let b = d.hand(orb, Do::PickUp(orb.into()), |b| b.held && b.action().is_some_and(|a| &*a.id == orb));
        // What hovering it shows is what a click brings.
        let tried = woke_craft::fates::with_omen(&b, omen);
        let b = d.hand(omen, Do::Omen(omen), |b| b.omens.iter().any(|o| o.1 && o.0.name == omen));
        assert!(tried.is_none_or(|t| t == *b.shows) && woke_craft::fates::with_omen(&b, omen).is_none(), "{omen}");
        b
    };
    // Whittling, on both sides and on one: the levels of those it can come to.
    start(&mut d, "Ruby Ring");
    d.item("rare", Do::Rarity(Rarity::Rare));
    for _ in 0..4 { d.h.act(Do::LetGo); d.hand("exalt", Do::PickUp("exalt".into()), |b| b.held); d.on("exalt", Edit::Slam(None)); }
    let b = with(&mut d, "chaos", "Omen of Whittling");
    let low = b.shows.levels.iter().map(|l| l.1).min().unwrap();
    assert!(b.shows.levels.len() == 4 && b.shows.fates.iter().all(|f| b.shows.levels.contains(&(f.at, low))));
    let tried = woke_craft::fates::with_omen(&b, "Omen of Dextral Erasure").unwrap();
    let b = d.hand("one side", Do::Omen("Omen of Dextral Erasure"), |b| b.omens.iter().filter(|o| o.1).count() == 2);
    assert!(tried == *b.shows && b.shows.levels.iter().all(|l| b.item.mods[l.0].side == Gen::Suffix));
    // Putrefaction: six unrevealed ones, corrupted, and each still goes to the Well.
    start(&mut d, "Ruby Ring");
    d.item("rare", Do::Rarity(Rarity::Rare));
    with(&mut d, "bone:altered-collarbone", "Omen of Dextral Necromancy");
    let b = d.hand("putrefaction", Do::Omen("Omen of Putrefaction"), |b| b.omens.iter().any(|o| o.1 && o.0.name == "Omen of Putrefaction"));
    assert_eq!(b.omens.iter().filter(|o| o.1).count(), 1, "a side's omen doesn't go with it");
    let mut b = d.on("putrefy", Edit::Slam(None));
    assert!(b.item.corrupted && b.item.mods.len() == 6 && b.item.mods.iter().all(|m| m.unrevealed));
    for left in (1..=6).rev() {
        assert_eq!(b.well.as_ref().map(|w| (w.left, w.any)), Some((left, true)));
        d.hand("the Well", Do::DrawWell, |b| b.well.as_ref().is_some_and(|w| w.shown.is_some()));
        b = d.on("reveal", Edit::Keep(0));
    }
    assert!(b.well.is_none() && b.item.corrupted && b.item.mods.iter().all(|m| m.desecrated && !m.lines.is_empty()));
    // The Blessed: the implicit's number only.
    let was = start(&mut d, "Ruby Ring").implicits.clone();
    d.item("rare", Do::Rarity(Rarity::Rare));
    d.hand("exalt", Do::PickUp("exalt".into()), |b| b.held);
    let mods = d.on("exalt", Edit::Slam(None)).item.mods[0].lines.clone();
    let b = with(&mut d, "divine", "Omen of the Blessed");
    assert_eq!(b.rolls.len(), 1);
    let b = d.on("bless", Edit::Slam(None));
    assert!(b.implicits != was && b.item.mods[0].lines == mods, "{was:?} {:?}", b.implicits);
    // Sanctification: nothing changes it after, but Craft can take it back.
    let b = d.hand("sanctification", Do::Omen("Omen of Sanctification"), |b| b.omens.iter().any(|o| o.1 && o.0.name == "Omen of Sanctification"));
    assert!(b.can_use && b.omens.iter().filter(|o| o.1).count() == 1);
    let b = d.on("sanctify", Edit::Slam(None));
    assert!(b.item.sanctified && !b.item.corrupted && !b.can_use && !b.rail.iter().any(|o| o.usable));
    assert!(!d.item("unsanctify", Do::Uncorrupt).item.sanctified);
    // Chance: a unique of its base or none; the Ancients: always one, of its class.
    let list = |b: &Bench| b.corrupting.outcomes.iter().find(|o| o.id == "unique").map_or(vec![], |o| o.list.clone());
    start(&mut d, "Stellar Amulet");
    let b = d.hand("chance", Do::PickUp("chance".into()), |b| b.held);
    let own = list(&b);
    assert!(own.contains(&"Astramentis".to_owned()) && b.corrupting.outcomes.len() == 2);
    let b = d.on("chance", Edit::Slam(None));
    assert!(b.item.gone.is_some() || own.contains(&b.item.name), "{}", b.item.name);
    start(&mut d, "Stellar Amulet");
    let b = with(&mut d, "chance", "Omen of the Ancients");
    assert!(list(&b).len() > own.len() && b.corrupting.outcomes.len() == 1);
    let all = list(&b);
    let b = d.on("the Ancients", Edit::Slam(None));
    assert!(b.stacked() && b.item.gone.is_none() && all.contains(&b.item.name));
    // A unique isn't sanctified, and that omen doesn't keep a Divine Orb off it.
    with(&mut d, "divine", "Omen of the Blessed");
    assert!(d.bench().omens.iter().all(|o| o.0.name != "Omen of Sanctification"));
    // No jewel can come of it: refused, not destroyed.
    start(&mut d, "Ruby");
    let b = with(&mut d, "chance", "Omen of the Ancients");
    assert!(!b.can_use && b.outcome.as_ref().unwrap().why.is_some());
    // A rolled implicit stays behind with its base, corrupted too; a sanctified amulet takes no anoint.
    start(&mut d, "Ruby Ring");
    d.item("rare", Do::Rarity(Rarity::Rare));
    with(&mut d, "divine", "Omen of the Blessed");
    d.on("bless", Edit::Slam(None));
    with(&mut d, "bone:preserved-collarbone", "Omen of Putrefaction");
    d.on("putrefy", Edit::Slam(None));
    let b = d.item("another base", Do::Base("Topaz Ring".into()));
    assert!(b.item.corrupted && b.implicits.iter().all(|l| l.contains("Lightning")), "{:?}", b.implicits);
    start(&mut d, "Stellar Amulet");
    d.item("rare", Do::Rarity(Rarity::Rare));
    with(&mut d, "divine", "Omen of Sanctification");
    let b = d.on("sanctify", Edit::Slam(None));
    assert!(b.anoint.as_ref().unwrap().refusal.is_some() && b.lists.iter().any(|l| l.rows.iter().any(|r| r.of.chance.is_some())));
}
#[test]
fn poe1() { crafts(false) }
#[test]
fn poe2() { crafts(true) }

/// Picked in the Ctrl + Space search, with its window shut: a base comes Normal at item level 82, a unique with its mods.
#[test]
fn entries() {
    for poe2 in [false, true] {
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let data = woke_core::GameData::load(&public(), game).unwrap();
        let of = |ns, name: &str| data.items_by_ref(ns, name).unwrap()[0].clone();
        let (base, unique) = if poe2 { ("Ruby Ring", "Astramentis") } else { ("Ruby Ring", "Headhunter") };
        d.h.act(Do::Entry(of(woke_core::Namespace::Item, base)));
        let b = d.until("a base", |s| s.phase == Phase::Item).bench.clone().unwrap();
        assert_eq!((b.item.base.as_str(), b.item.rarity, b.item.level), (base, Rarity::Normal, 82));
        assert_eq!(*d.app.opened.lock().unwrap(), [KIND]);
        d.h.act(Do::Entry(of(woke_core::Namespace::Unique, unique)));
        let b = d.until("a unique", |s| s.bench.as_ref().is_some_and(|b| b.item.rarity == Rarity::Unique)).bench.clone().unwrap();
        assert!(b.stacked() && !b.item.mods.is_empty() && !b.rolls.is_empty(), "{:?}", b.item.mods.len());
    }
}

/// Uses what's in hand on the item as it is now, again and again, until `f` holds.
fn until_pressed(d: &mut Desk, orb: &str, f: impl Fn(&Bench) -> bool) -> Arc<Bench> {
    let at = d.bench().at;
    if !d.bench().action().is_some_and(|a| &*a.id == orb) { d.hand(orb, Do::PickUp(orb.into()), |b| b.action().is_some_and(|a| &*a.id == orb)); }
    for _ in 0..600 {
        let b = d.on(orb, Edit::Slam(None));
        if f(&b) { return b }
        d.item("back", Do::Go(at));
    }
    panic!("{orb}: never in 600 presses")
}
fn unique(d: &mut Desk, poe2: bool, name: &str) -> Arc<Bench> {
    let data = woke_core::GameData::load(&public(), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
    d.h.act(Do::Entry(data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0].clone()));
    d.until(name, |s| s.bench.as_ref().is_some_and(|b| b.item.name == name)).bench.clone().unwrap()
}
fn outcomes(b: &Bench, currency: &str) -> Vec<&'static str> { b.blocks.iter().filter(|x| x.currency == currency).flat_map(|x| &x.outcomes).map(|o| o.id).collect() }

/// What a Vaal Orb does to a few items only, and the currencies that act on a corrupted one.
#[test]
fn corrupting_poe2() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    // Headhunter's own enchantment names a modifier, and its list stays in sight once it's corrupted.
    let b = unique(&mut d, true, "Headhunter");
    assert!(outcomes(&b, "Vaal Orb").contains(&"headhunter"));
    let b = until_pressed(&mut d, "vaal", |b| b.item.enchant.as_ref().is_some_and(|e| e.starts_with("When stealing ")));
    let line = b.item.enchant.clone().unwrap();
    assert!(woke_craft::special::STOLEN.iter().any(|m| line.starts_with(&format!("When stealing {m}, instead "))), "{line}");
    assert_eq!(outcomes(&b, "Vaal Orb"), ["headhunter"]);
    // It turns into another unique, which has mods of its own to work with.
    unique(&mut d, true, "Guiding Palm of the Heart");
    let b = until_pressed(&mut d, "vaal", |b| b.item.name == "Palm of the Dreamer");
    assert!(b.item.corrupted && !b.item.mods.is_empty() && !b.rolls.is_empty());
    // An Omen of Corruption: never unchanged.
    d.h.act(Do::Start("Ruby Ring".into(), 82));
    d.until("ring", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Ruby Ring"));
    until_pressed(&mut d, "alch", |_| true);
    let b = d.hand("vaal", Do::PickUp("vaal".into()), |b| b.held);
    assert!(b.corrupting.outcomes.iter().any(|o| o.id == "none"));
    let b = d.hand("omen", Do::Omen("Omen of Corruption"), |b| b.omens.iter().any(|o| o.1));
    assert!(b.corrupting.outcomes.iter().all(|o| o.id != "none"));
    // Corrupted, a Vaal Siphoner takes none of its modifiers away.
    let b = until_pressed(&mut d, "vaal", |b| b.item.mods.len() > 1);
    let mods = b.item.mods.len();
    assert_eq!(until_pressed(&mut d, "siphon", |_| true).item.mods.len(), mods);
    // An Essence of Insanity's belt gains two enchantments, and only that.
    d.h.act(Do::Start("Heavy Belt".into(), 82));
    d.until("belt", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Heavy Belt"));
    until_pressed(&mut d, "alch", |_| true);
    d.hand("essence", Do::Essence("Essence of Insanity".into(), Gen::Suffix), |b| b.held);
    d.on("essence", Edit::Slam(None));
    let b = until_pressed(&mut d, "vaal", |_| true);
    assert!(b.item.enchant.is_some() && b.item.enchant2.is_some() && b.item.enchant != b.item.enchant2, "{:?}", b.item.mods);
    // One of Atziri's Soul Cores: never unchanged.
    let gloves = d.h.state().unwrap().bases.as_ref().unwrap().all.iter().find(|b| b.category == "Gloves").unwrap().name.clone();
    d.h.act(Do::Start(gloves.clone(), 82));
    let b = d.until("gloves", |s| s.bench.as_ref().is_some_and(|b| b.item.base == gloves)).bench.clone().unwrap();
    d.item("a soul core", Do::Rune(b.runes.iter().find(|r| r.name.starts_with("Atziri's Soul Core of ")).unwrap().name.clone()));
    assert!(!d.bench().corrupting.outcomes.iter().any(|o| o.id == "none"));
    // Glimpse of Chaos takes another Vaal Orb once corrupted.
    unique(&mut d, true, "Glimpse of Chaos");
    until_pressed(&mut d, "vaal", |b| b.item.enchant.is_some() && b.item.enchant2.is_some());
    assert!(d.bench().item.corrupted && d.bench().can_use);
    until_pressed(&mut d, "vaal", |b| b.item.gone.is_some());
    // An armour piece's enchantments are for its own defences.
    let armour = |b: &Bench| b.corrupting.outcomes.iter().find(|o| o.id == "enchant").unwrap().list.iter().filter(|l| l.contains("increased ") && (l.contains("Armour") || l.contains("Evasion") || l.contains("Energy Shield"))).cloned().collect::<Vec<_>>();
    let plate = d.h.state().unwrap().bases.as_ref().unwrap().all.iter().find(|b| b.category == "Body Armour" && b.defences == [woke_craft::setup::Defence::Armour]).unwrap().name.clone();
    d.h.act(Do::Start(plate.clone(), 82));
    let b = d.until("plate", |s| s.bench.as_ref().is_some_and(|b| b.item.base == plate)).bench.clone().unwrap();
    assert!(armour(&b).len() == 1 && !armour(&b)[0].contains("Evasion"), "{:?}", armour(&b));
    // An Infuser takes 20% quality past it, or corrupts.
    let b = until_pressed(&mut d, "infuse-armourer", |b| !b.item.corrupted);
    assert!((21..=22).contains(&b.item.quality));
}
/// On a sceptre the Perfect Essence of Command is a suffix, its other ranks prefixes: the wheel gets to it and back.
#[test]
fn a_rank_on_the_other_side() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let base = d.until("bases", |s| s.bases.is_some()).bases.as_ref().unwrap().all.iter().find(|b| b.category == "Sceptre").unwrap().name.clone();
    d.h.act(Do::Start(base, 82));
    d.until("a sceptre", |s| s.bench.is_some());
    let of = |rank: &str| { let name = format!("{rank} Essence of Command"); move |b: &Bench| b.pick.as_ref().and_then(|p| p.essence.as_ref()).is_some_and(|e| *e.essence == *name) };
    let greater = d.bench().essences.iter().map(|e| e.0.clone()).find(|e| &*e.essence == "Greater Essence of Command").unwrap();
    d.hand("greater", Do::Essence(greater.essence.clone(), greater.side), of("Greater"));
    let b = d.hand("perfect", Do::Rank(true), of("Perfect"));
    assert!(b.essence_now.as_ref().unwrap().0.side != greater.side);
    d.hand("greater again", Do::Rank(false), of("Greater"));
}
/// A Vaal Cultivation Orb: each Vaal unique's own list, and the modifiers it can't take away.
#[test]
fn cultivating() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    let own = |b: &Bench| b.blocks.iter().filter(|x| x.currency == "Vaal Cultivation Orb").flat_map(|x| &x.outcomes).filter(|o| o.id == "cult").flat_map(|o| o.list.clone()).collect::<Vec<_>>();
    // Patch 1.0 took Rathpith Globe's two for Mana out and put one for minions in, all its lines one modifier.
    for (name, count, has, not) in [("Rathpith Globe", 4, "\nMinions deal 7% increased Damage", "maximum Mana"), ("Atziri's Acuity", 4, "Life Leeched", "chance to inflict Bleeding"), ("Doryani's Prototype", 3, "to Armour", "to Lightning Resistance"), ("Zalatl's Ire", 5, "Perfect Timing", "?")] {
        unique(&mut d, true, name);
        let list = own(&until_pressed(&mut d, "vaal", |b| b.item.corrupted && b.item.gone.is_none()));
        assert!(list.len() == count && list.iter().any(|l| l.contains(has)) && !list.iter().any(|l| l.contains(not)), "{name}: {list:?}");
    }
    for (name, line) in [("Quecholli", "no Critical Damage Bonus"), ("Atziri's Contempt", "Bloodstone Lance on Hit"), ("Mask of the Stitched Demon", "Cannot have Energy Shield")] {
        unique(&mut d, true, name);
        until_pressed(&mut d, "vaal", |b| b.item.corrupted && b.item.gone.is_none());
        let presses = std::cell::Cell::new(0);
        until_pressed(&mut d, "cultivate", |b| {
            assert!(b.item.mods.iter().any(|m| m.lines.iter().any(|l| l.contains(line))), "{name} lost {line}: {:?}", b.item.mods);
            presses.set(presses.get() + 1);
            presses.get() == 20
        });
    }
}
#[test]
fn corrupting_poe1() {
    let mut d = Desk::new(false, Duration::from_secs(70));
    // A jewel becomes a unique of its base.
    d.copy(&find(&copies(false), &["Item Class: Jewels", "Rarity: Rare", "Cobalt Jewel", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified"]));
    d.until("a jewel", |s| s.bench.is_some());
    let b = until_pressed(&mut d, "vaal", |b| b.item.rarity == Rarity::Unique);
    assert!(b.item.corrupted && b.item.base == "Cobalt Jewel" && !b.item.mods.is_empty() && b.stacked(), "{}", b.item.name);
    // Glimpse of Chaos takes another Vaal Orb once corrupted.
    unique(&mut d, false, "Glimpse of Chaos");
    until_pressed(&mut d, "vaal", |b| b.item.gone.is_none() && b.item.rarity == Rarity::Unique);
    assert!(d.bench().item.corrupted && d.bench().can_use);
    // A Volatile Vaal Orb: past its range or gone.
    unique(&mut d, false, "Headhunter");
    until_pressed(&mut d, "volatile", |b| b.item.gone.is_some());
    d.item("back", Do::Go(0));
    let b = until_pressed(&mut d, "volatile", |b| b.item.gone.is_none());
    assert!(b.item.corrupted);
}

/// Shut, it lets the game's files go, and has the craft again when it opens.
#[test]
fn lets_go() {
    let mut d = Desk::new(false, Duration::from_millis(100));
    d.h.act(Do::Shown(true));
    let base = d.until("bases", |s| s.bases.is_some()).bases.as_ref().unwrap().all[0].name.clone();
    d.h.act(Do::Start(base, 80));
    d.until("item", |s| s.bench.is_some());
    d.item("magic", Do::Rarity(Rarity::Magic));
    d.h.act(Do::Shown(false));
    d.until("gone", |s| s.bench.is_none() && s.bases.is_none());
    d.h.act(Do::Shown(true));
    let b = d.until("back", |s| s.phase == Phase::Item).bench.clone().unwrap();
    assert_eq!((b.steps.len(), b.at, b.item.rarity), (2, 1, Rarity::Magic));
}

/// A base's implicit can give a side more room or less ("-1 Prefix Modifier allowed"), and a rune's
/// room stays behind with the rune.
fn room(poe2: bool, bases: &[(&str, [i32; 2])]) {
    let mut d = Desk::new(poe2, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    d.until("bases", |s| s.bases.is_some());
    let limits = |b: &Bench| [b.slots.prefix.limit as i32, b.slots.suffix.limit as i32];
    let counts = |b: &Bench| [Gen::Prefix, Gen::Suffix].map(|g| b.item.mods.iter().filter(|m| m.side == g).count() as i32);
    for (name, want) in bases {
        let run = d.h.state().and_then(|s| s.bench.as_ref().map(|b| b.run));
        d.h.act(Do::Start((*name).into(), 82));
        d.until("started", |s| s.bench.as_ref().is_some_and(|b| Some(b.run) != run));
        let b = d.item("rare", Do::Rarity(Rarity::Rare));
        assert_eq!(limits(&b), *want, "{name}");
        // PoE 2's Chaos Orb swaps one mod: there the item is only filled by hand, below.
        if !poe2 { d.hand("in hand", Do::PickUp("chaos".into()), |b| b.pick.is_some()); }
        for _ in 0..if poe2 { 0 } else { 5 } {
            let b = d.on("chaos", Edit::Slam(None));
            let n = counts(&b);
            assert!(n[0] <= want[0] && n[1] <= want[1], "{name}: {n:?}");
            assert!(n[0] + n[1] >= 4.min(want[0] + want[1]), "{name}: {n:?}");
        }
        loop {
            let b = d.bench();
            let next = [Gen::Prefix, Gen::Suffix].into_iter().filter(|&g| b.room(g, false)).find_map(|g| b.lists[g].rows.iter().find(|r| r.of.state == woke_craft::rows::State::Can)?.of.tiers.iter().find(|t| !t.too_high).map(|t| t.data.clone()));
            let Some(data) = next else { break };
            d.on("add", Edit::Add(data, Comes::default()));
        }
        assert_eq!(counts(&d.bench()), *want, "{name}, full");
    }
}
#[test]
fn room_poe1() { room(false, &[("Manifold Ring", [4, 1]), ("Composite Ring", [6, 0])]) }

/// Onto a base with less room, and one of another kind of gear with a rune's room.
#[test]
fn room_after_a_base_change() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let bases = d.until("bases", |s| s.bases.is_some()).bases.clone().unwrap();
    d.h.act(Do::Start("Tenebrous Ring".into(), 82));
    d.until("ring", |s| s.bench.is_some());
    d.item("rare", Do::Rarity(Rarity::Rare));
    for _ in 0..5 {
        let b = d.bench();
        let t = b.lists.suffix.rows.iter().find(|r| r.of.state == woke_craft::rows::State::Can).unwrap().of.tiers.iter().find(|t| !t.too_high).unwrap().data.clone();
        d.on("add", Edit::Add(t, Comes::default()));
    }
    let b = d.item("a plain ring", Do::Base("Sapphire Ring".into()));
    assert_eq!((b.item.mods.len(), b.slots.suffix.limit), (3, 3));
    let note = &b.steps.last().unwrap().note;
    assert!(note.contains("it has no room for ") && note.contains("so those came off"), "{note}");

    let armour = bases.all.iter().find(|b| b.category == "Body Armour").unwrap().name.clone();
    let run = d.bench().run;
    d.h.act(Do::Start(armour, 82));
    d.until("armour", |s| s.bench.as_ref().is_some_and(|b| b.run != run));
    let b = d.item("rare", Do::Rarity(Rarity::Rare));
    let rune = b.runes.iter().find(|r| r.effect.extra.is_some_and(|x| x.suffix == 1)).expect("a rune that gives room").name.clone();
    let b = d.item("the rune", Do::Rune(rune));
    assert_eq!(b.slots.suffix.limit, 4);
    let b = d.item("a ring", Do::Base("Sapphire Ring".into()));
    assert_eq!((b.item.runes.len(), b.slots.suffix.limit), (0, 3));
}

/// What two fast clicks could do before the window is drawn anew.
#[test]
fn clicks_past_the_rules() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let bases = d.until("bases", |s| s.bases.is_some()).bases.clone().unwrap();
    d.h.act(Do::Start(bases.all.iter().find(|b| b.category == "Body Armour").unwrap().name.clone(), 82));
    d.until("armour", |s| s.bench.is_some());
    let had = d.bench().item.sockets;
    for _ in 0..6 { d.h.act(Do::Sockets(1)) }
    d.h.act(Do::EmptySockets);
    d.h.act(Do::Rarity(Rarity::Rare));
    let b = d.until("rare", |s| s.bench.as_ref().is_some_and(|b| b.item.rarity == Rarity::Rare)).bench.clone().unwrap();
    assert_eq!((b.item.sockets, b.steps.len() as i32), (had + 6, 6 + 2));
    for _ in 0..12 { d.h.act(Do::Sockets(-1)) }
    d.h.act(Do::Rarity(Rarity::Magic));
    let b = d.until("magic", |s| s.bench.as_ref().is_some_and(|b| b.item.rarity == Rarity::Magic)).bench.clone().unwrap();
    assert_eq!(b.item.sockets, 0);
    // The strip sets a number of them at once, and an exceptional base's quality.
    assert_eq!(d.item("two", Do::Sockets(2)).item.sockets, 2);
    d.h.act(Do::Sockets(-3));
    assert_eq!((d.item("30%", Do::Quality(30)).item.quality, d.bench().item.sockets), (30, 2));
}

/// Runes past what the game allows: more than three, on a corrupted item, and one changed for another in its place.
#[test]
fn any_rune_anywhere() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let bases = d.until("bases", |s| s.bases.is_some()).bases.clone().unwrap();
    d.h.act(Do::Start(bases.all.iter().find(|b| b.category == "Body Armour").unwrap().name.clone(), 82));
    d.until("armour", |s| s.bench.is_some());
    d.item("rare", Do::Rarity(Rarity::Rare));
    let runes = d.bench().runes.clone();
    let room = runes.iter().find(|r| r.effect.extra.is_some_and(|x| x.suffix == 1)).expect("a rune that gives room").name.clone();
    let plain: Vec<_> = runes.iter().filter(|r| r.group == woke_craft::runes::RuneGroup::Rune).map(|r| r.name.clone()).collect();
    for r in [&plain[0], &room, &plain[1], &plain[2]] { d.item("a rune", Do::Rune(r.clone())); }
    let b = d.bench();
    assert_eq!((b.item.sockets, b.item.runes.len(), b.slots.suffix.limit), (4, 4, 4));
    // What the old one gave goes with it, and the others keep their places.
    let b = d.on("changed", Edit::ChangeRune(1, plain[3].clone()));
    assert_eq!((&b.item.runes[..], b.item.sockets, b.slots.suffix.limit), (&[plain[0].clone(), plain[3].clone(), plain[1].clone(), plain[2].clone()][..], 4, 3));
    assert_eq!(b.item.rune_gives.len(), 4);
    assert_eq!(d.item("undo", Do::Step(-1)).item.runes[1], room);
    // On an item that has changed since, or where no rune is: nothing.
    d.h.act(Do::On(d.bench().rev - 1, Edit::ChangeRune(1, plain[3].clone())));
    d.h.act(Do::On(d.bench().rev, Edit::ChangeRune(9, plain[3].clone())));
    d.hand("vaal", Do::PickUp("vaal".into()), |b| b.held);
    let b = d.on("corrupted", Edit::Slam(None));
    assert!(b.item.corrupted);
    let (had, n) = (b.item.runes.len(), b.item.sockets);
    let b = d.item("one more", Do::Rune(plain[0].clone()));
    assert!(b.item.corrupted && b.item.runes.len() == had + 1 && b.item.sockets == n.max(had as i32 + 1));
    d.on("changed on it", Edit::ChangeRune(0, plain[3].clone()));
    let b = d.on("out of it", Edit::Unsocket(2));
    let (runes, clean) = (b.item.runes.clone(), d.item("uncorrupted", Do::Uncorrupt).item.clone());
    assert!(!clean.corrupted && clean.runes == runes && clean.rune_gives.len() == runes.len(), "what was socketed on it since stays: {:?} {runes:?}", clean.runes);
}

/// A fractured mod Craft's lists don't know, as a belt's "bonuses gained from right Equipped Ring", changed by hand.
fn locked(poe2: bool) {
    let mut d = Desk::new(poe2, Duration::from_secs(70));
    let file = if poe2 { "poe2/FracturedFireResBody.txt" } else { "items/rare-body-fractured-fire-res.txt" };
    let text = std::fs::read_to_string(public().join("../../testing/fixtures").join(file)).unwrap();
    let text: Vec<&str> = text.lines().map(|l| if l.contains("Fire Resistance") { "18(15-20)% increased bonuses gained from right Equipped Ring (fractured)" } else { l }).collect();
    d.copy(&text.join("\n"));
    d.h.act(Do::Shown(true));
    let was = d.until("read", |s| s.phase == Phase::Item).bench.clone().unwrap();
    let at = was.item.mods.iter().position(|m| m.fractured).expect("the fractured mod");
    let m = &was.item.mods[at];
    assert!(was.item.fractured && m.data.is_none() && m.lines[0].contains("right Equipped Ring"));
    let all = was.item.mods.len();
    let undo = |d: &mut Desk| { let b = d.item("undo", Do::Step(-1)); assert!(b.item.fractured && b.item.mods.len() == all && b.item.mods[at].fractured && b.item.rarity == Rarity::Rare) };
    // The mod stays, unlocked; its numbers; and off.
    let b = d.on("unlock", Edit::Mod(at, ModEdit::Fracture));
    assert!(!b.item.fractured && b.item.mods.len() == all && !b.item.mods[at].fractured);
    undo(&mut d);
    let b = d.on("best", Edit::Mod(at, ModEdit::Best));
    assert!(b.item.fractured && b.item.mods[at].lines[0].starts_with("20(15-20)%"), "{:?}", b.item.mods[at].lines);
    undo(&mut d);
    let b = d.on("remove", Edit::Mod(at, ModEdit::Remove));
    assert!(!b.item.fractured && b.item.mods.len() == all - 1 && b.steps[1].note == "Removed 18% increased bonuses gained from right Equipped Ring", "{}", b.steps[1].note);
    undo(&mut d);
    // White has no mods, by its button and by its rarity; Magic keeps the fractured one and one of the other side.
    for to in [Do::White, Do::Rarity(Rarity::Normal)] {
        let b = d.item("white", to);
        assert!(b.item.rarity == Rarity::Normal && b.item.mods.is_empty() && !b.item.fractured);
        undo(&mut d);
    }
    let b = d.item("magic", Do::Rarity(Rarity::Magic));
    let sides = |g| b.item.mods.iter().filter(|m| m.side == g).map(|m| m.fractured).collect::<Vec<_>>();
    assert_eq!((b.item.fractured, sides(Gen::Prefix), sides(Gen::Suffix)), (true, vec![false], vec![true]));
    // White again from there: nothing left behind.
    let b = d.item("white", Do::Rarity(Rarity::Normal));
    assert!(b.item.mods.is_empty() && !b.item.fractured);
    d.h.act(Do::Go(0));
    d.until("at its start", |s| s.bench.as_ref().is_some_and(|b| b.at == 0));
    if !poe2 {
        // The game's Orb of Scouring leaves the fractured one, on a Magic item.
        d.hand("scour in hand", Do::PickUp("scour".into()), |b| b.held);
        let b = d.on("scour", Edit::Slam(None));
        assert_eq!((b.item.rarity, b.item.fractured, b.item.mods.iter().map(|m| m.fractured).collect::<Vec<_>>()), (Rarity::Magic, true, vec![true]));
    }
}
#[test]
fn locked_poe1() { locked(false) }
/// A fractured mod the lists do know comes off from its row there too.
#[test]
fn a_fractured_row_comes_off() {
    for (poe2, file) in [(false, "items/rare-body-fractured-fire-res.txt"), (true, "poe2/FracturedFireResBody.txt")] {
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        d.copy(&std::fs::read_to_string(public().join("../../testing/fixtures").join(file)).unwrap());
        d.h.act(Do::Shown(true));
        let b = d.until("read", |s| s.phase == Phase::Item).bench.clone().unwrap();
        let at = b.item.mods.iter().position(|m| m.fractured).unwrap();
        assert!(b.lists.iter().flat_map(|l| &l.rows).any(|r| r.of.on == Some(at) && r.removable));
        let b = d.on("off", Edit::TakeOff(at));
        assert!(!b.item.fractured && !b.item.mods.iter().any(|m| m.fractured));
    }
}
/// What only a Rare can have: off on a Magic item, and one not revealed yet can be taken off.
#[test]
fn only_a_rares() {
    use woke_craft::edits::{mod_step, rarity_step};
    use woke_craft::item::{ItemMod, Mark, Marked};
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.copy(&std::fs::read_to_string(public().join("../../testing/fixtures/poe2/FracturedFireResBody.txt")).unwrap());
    d.h.act(Do::Shown(true));
    let item = (*d.until("read", |s| s.phase == Phase::Item).bench.clone().unwrap().item).clone();
    let plain: Vec<ItemMod> = item.mods.iter().filter(|m| m.side == Gen::Prefix).take(1).cloned().collect();
    let magic = |mods: Vec<ItemMod>| rarity_step(&woke_craft::item::CraftItem { fractured: false, ..item.with(mods) }, Rarity::Magic).item.mods.clone();
    let veiled = ItemMod { desecrated: true, unrevealed: true, ..ItemMod::new(Gen::Suffix) };
    let bone = ItemMod { desecrated: true, ..item.mods.last().unwrap().clone() };
    assert_eq!(magic([plain.clone(), vec![veiled.clone()]].concat()).len(), 1);
    assert_eq!(magic([plain.clone(), vec![bone]].concat()).len(), 1);
    let note = rarity_step(&item.with([plain.clone(), vec![veiled.clone()]].concat()), Rarity::Magic).note;
    assert_eq!(note, "Made magic: the unrevealed suffix came off");
    let step = mod_step(&item.with([plain.clone(), vec![veiled]].concat()), 1, &ModEdit::Remove, &mut || 0.5);
    assert_eq!((step.item.mods.len(), step.note.as_str()), (1, "Removed the unrevealed suffix"));
    // A mod that made room for two more takes the one past it along.
    let mut giver = plain[0].clone();
    giver.lines = vec!["+1 Suffix Modifier allowed".into()];
    let last = item.mods.last().unwrap().clone();
    let full = woke_craft::item::CraftItem { fractured: false, ..item.with(vec![giver, last.clone(), last.clone(), last.clone(), last]) };
    let step = mod_step(&full, 0, &ModEdit::Remove, &mut || 0.5);
    assert_eq!((step.item.mods.len(), step.item.extra()), (3, Default::default()));
    assert!(step.note.contains("no room for"), "{}", step.note);
    // An Upgrading Forgemark goes, its mod stays; a Forgemark that is a mod itself goes.
    let marked = |kind| Some(Marked { kind, grade: None, min_level: None, vial: None });
    let up = magic(vec![ItemMod { mark: marked(Mark::Upgrade), ..plain[0].clone() }]);
    assert!(up.len() == 1 && up[0].mark.is_none());
    assert!(magic(vec![ItemMod { mark: marked(Mark::Forge), ..ItemMod::new(Gen::Prefix) }]).is_empty());
}
/// An entry from before the window kept its place is put in the middle once; one you moved stays.
#[test]
fn starts_in_the_middle_once() {
    let mut d = Desk::new(false, Duration::from_secs(70));
    d.until("started", |_| true);
    let entry = |d: &Desk| d.app.settings.lock().unwrap()["widgets"][0].clone();
    assert_eq!((entry(&d)["anchor"].clone(), entry(&d)["moved"] == true), (json!({ "pos": "cc", "x": 50, "y": 50 }), true));
    let own = json!({ "pos": "tl", "x": 3, "y": 4 });
    d.app.change(&mut |s| s["widgets"][0]["anchor"] = own.clone());
    d.all.settings(&|_| true);
    d.h.act(Do::Shown(true));
    d.until("bases", |s| s.bases.is_some());
    assert_eq!(entry(&d)["anchor"], own);
}

/// A base's own limits: a fire wand has no cold mods, a Grasping Mail has a ring's, the Grand pieces have a list.
/// And a flux: a resistance becomes its element's, at the same tier.
#[test]
fn bases_and_fluxes() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let start = |d: &mut Desk, base: &str| {
        d.until("bases", |s| s.bases.is_some());
        d.h.act(Do::Start(base.into(), 82));
        d.until("the base", |s| s.bench.as_ref().is_some_and(|b| b.item.base == base && b.steps.len() == 1)).bench.clone().unwrap()
    };
    let mut says = |base: &str| -> Vec<String> { start(&mut d, base); d.bench().base.pool.mods.iter().map(|m| m.words.to_string()).collect() };
    let has = |l: &[String], w: &str| l.iter().any(|x| x.contains(w));
    let (fire, plain) = (says("Volatile Wand"), says("Attuned Wand"));
    assert!(has(&fire, "all Fire Spell Skills") && !has(&fire, "all Cold Spell Skills") && has(&plain, "all Cold Spell Skills"));
    let (mail, grand) = (says("Grasping Mail"), says("Grand Regalia"));
    assert!(has(&mail, "increased Cast Speed") && !has(&grand, "increased Cast Speed") && has(&mail, "to Spirit"));
    for b in ["Grand Visage", "Grand Cuisses", "Grand Manchettes"] { assert!(says(b).len() > 100, "{b}") }
    // Its own mods keep their chance next to the ring's.
    start(&mut d, "Grasping Mail");
    let b = d.bench();
    let of = |w: &str| b.base.pool.mods.iter().find(|m| m.words.contains(w)).unwrap().clone();
    assert!(of("to Spirit").weight > 0. && of("to Fire Resistance").weight > 0. && of("increased Armour, Evasion").weight > 0.);
    // A ring's Evasion isn't the armour's.
    let evasion = |family: &str| { let m = b.base.pool.mods.iter().find(|m| &*m.family == family && m.text.ends_with(" to Evasion Rating") && !m.text.contains("\n")).unwrap(); let i = b.item.with(vec![woke_craft::item::ItemMod { data: Some(m.clone()), lines: vec!["+50 to Evasion Rating".into()], ..woke_craft::item::ItemMod::new(m.side) }]); b.numbers(&i).defence.unwrap()[1] };
    assert!(evasion("BaseLocalDefences") > evasion("IncreasedEvasionRating"));

    use woke_craft::engine::fluxed;
    use woke_craft::item::ItemMod;
    start(&mut d, "Ruby Ring");
    let b = d.bench();
    let pool = &b.base.pool;
    let find = |el: &str, tier: i32| pool.mods.iter().find(|m| m.tier == tier && m.words.ends_with(&format!("to {el} Resistance"))).unwrap().clone();
    let with = |of: &[(&str, i32)]| b.item.with(of.iter().map(|(el, tier)| { let m = find(el, *tier); ItemMod { data: Some(m.clone()), ..ItemMod::new(m.side) } }).collect());
    let to = |of: &[(&str, i32)], el: &str| fluxed(&with(of), pool, 0, el).map(|m| m.text.to_string());
    assert_eq!(to(&[("Cold", 1)], "Fire").as_deref(), Some("+(41-45)% to Fire Resistance"));
    assert_eq!(to(&[("Cold", 1)], "Chaos").as_deref(), Some("+(24-27)% to Chaos Resistance"));
    assert_eq!(to(&[("Cold", 4)], "Chaos").as_deref(), Some("+(16-19)% to Chaos Resistance"));
    // One an essence added counts by its numbers.
    let greater = pool.essences.iter().find(|e| &*e.text == "+(31-35)% to Fire Resistance").unwrap();
    let own = b.item.with(vec![ItemMod { data: Some(Arc::new(greater.as_mod(greater.side))), ..ItemMod::new(greater.side) }]);
    assert_eq!(fluxed(&own, pool, 0, "Cold").map(|m| m.text.to_string()).as_deref(), Some("+(31-35)% to Cold Resistance"));
    assert_eq!((to(&[("Fire", 1)], "Fire"), to(&[("Cold", 1), ("Fire", 3)], "Fire")), (None, None));
}

/// A catalyst's quality raises the mods of its type and no other, on a copied item too; an Omen of
/// Catalysing Exaltation uses it up for likelier mods of that type.
#[test]
fn catalysts() {
    use woke_craft::catalysts::CATALYSING;
    use woke_craft::engine::outcome;
    use woke_craft::actions::{action, omens};
    let start = |d: &mut Desk, base: &str| {
        d.until("bases", |s| s.bases.is_some());
        d.h.act(Do::Start(base.into(), 82));
        d.until("the base", |s| s.bench.as_ref().is_some_and(|b| b.item.base == base && b.steps.len() == 1)).bench.clone().unwrap()
    };
    let first = |l: &str| l.trim_start_matches('+').split('%').next().unwrap().parse::<f64>().unwrap();
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let was = first(&start(&mut d, "Ruby Ring").implicits[0]);
    let b = d.item("Fire", Do::Catalyst(Some("Fire")));
    assert_eq!((b.item.quality, first(&b.implicits[0])), (20, (was * 1.2).trunc()));
    let b = d.item("Cold", Do::Catalyst(Some("Cold")));
    assert_eq!(first(&b.implicits[0]), was);
    let b = d.item("rare", Do::Rarity(Rarity::Rare));
    let omen: Vec<_> = omens(Game::Poe2).iter().filter(|o| o.name == CATALYSING).cloned().collect();
    let cold = |omens: &[_]| outcome(&b.item, &b.base.pool, action(Game::Poe2, "exalt").unwrap(), omens).lines().filter(|l| b.item.types.of(&l.tiers[0].0, "Cold")).filter_map(|l| l.chance).sum::<f64>();
    let (plain, more) = (cold(&[]), cold(&omen));
    assert!((more - 5. * plain / (1. + 4. * plain)).abs() < 1e-9 && plain > 0., "{plain} {more}");
    d.hand("exalt", Do::PickUp("exalt".into()), |b| b.action().is_some_and(|a| &*a.id == "exalt"));
    d.hand("omen", Do::Omen(CATALYSING), |b| b.omens.iter().any(|o| o.1));
    let b = d.on("used up", Edit::Slam(None));
    assert_eq!((b.item.catalyst, b.item.quality, b.item.mods.len()), (None, 0, 1));
    d.hand("Neural", Do::PickUp("catalyst:mana".into()), |b| b.action().is_some_and(|a| &*a.name == "Neural Catalyst"));
    let b = d.on("Mana", Edit::Slam(None));
    assert!(b.item.catalyst == Some("Mana") && matches!(b.item.quality, 1 | 2));
    let b = d.item("another type", Do::Catalyst(Some("Life")));
    assert_eq!(b.item.quality, 20);
    // Onto armour it goes; a Breach Ring takes more, and a jewel has catalysts of its own.
    let b = d.item("a helmet", Do::Base("Grand Visage".into()));
    assert_eq!((b.item.catalyst, b.item.quality), (None, 20));
    d.item("a ring again", Do::Base("Ruby Ring".into()));
    assert_eq!(d.item("the helmet", Do::Base("Grand Visage".into())).item.quality, 20);
    start(&mut d, "Breach Ring");
    assert_eq!(d.item("40%", Do::Catalyst(Some("Life"))).item.quality, 40);
    assert_eq!(d.item("less room", Do::Base("Ruby Ring".into())).item.quality, 20);
    // Crit on an amulet is no Attack modifier, though a weapon's reads the same.
    let b = start(&mut d, "Amber Amulet");
    let crit: Vec<_> = b.base.pool.mods.iter().filter(|m| &*m.words == "#% increased Critical Hit Chance").collect();
    assert!(!crit.is_empty() && crit.iter().all(|m| !b.item.types.of(m, "Attack")));
    let has = |b: &Bench, id: &str| b.rail.iter().any(|o| &*o.id == id);
    let b = start(&mut d, "Ruby");
    assert!(has(&b, "refined") && !has(&b, "catalyst"));
    let b = start(&mut d, "Grasping Mail");
    assert!(has(&b, "catalyst") && b.item.quality == 20 && b.numbers(&b.item).defence != b.numbers(&woke_craft::item::CraftItem { catalyst: Some("Life"), ..(*b.item).clone() }).defence);

    let raised = |b: &Bench| b.item.mods.iter().filter(|m| b.item.raise(m) > 0).map(|m| m.lines[0].split(" to ").last().unwrap().to_owned()).collect::<Vec<_>>();
    d.copy(&find(&copies(true), &["Quality (Mana Modifiers): +18%", "\"Blue\"", "of the Ice"], &[]));
    let b = d.until("the copy", |s| s.bench.as_ref().is_some_and(|b| b.item.quality == 18)).bench.clone().unwrap();
    assert_eq!(raised(&b), ["maximum Mana"]);

    let mut d = Desk::new(false, Duration::from_secs(70));
    d.h.act(Do::Shown(true));
    let b = start(&mut d, "Heavy Belt");
    assert!(has(&b, "catalyst"));
    d.hand("Prismatic", Do::PickUp("catalyst:resistance".into()), |b| b.action().is_some_and(|a| &*a.name == "Prismatic Catalyst"));
    assert_eq!(d.on("resistance", Edit::Slam(None)).item.catalyst, Some("Resistance"));
    d.copy(&find(&copies(false), &["Quality (Attribute Modifiers): +20%", "Heavy Belt", "of the Lynx", "Fecund"], &[]));
    let b = d.until("the copy", |s| s.bench.as_ref().is_some_and(|b| b.item.catalyst == Some("Attribute"))).bench.clone().unwrap();
    assert_eq!(raised(&b), ["Dexterity"]);
    // A unique's by what its copy says; an implicit nothing scales stays.
    d.copy(&find(&copies(false), &["Quality (Attack Modifiers): +20%", "Crystal Belt", "per Power Charge"], &[]));
    let b = d.until("a unique", |s| s.bench.as_ref().is_some_and(|b| b.item.catalyst == Some("Attack"))).bench.clone().unwrap();
    assert_eq!(b.item.mods.iter().map(|m| b.item.raise(m)).filter(|x| *x > 0).collect::<Vec<_>>(), [20]);
}

/// A mod dragged on a full item goes in place of the one it's dropped on; one that clashes only in place of what it clashes with.
#[test]
fn dropped_on_a_mod() {
    use woke_craft::edits::{Fits, fits};
    for poe2 in [false, true] {
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        d.h.act(Do::Shown(true));
        d.until("bases", |s| s.bases.is_some());
        d.h.act(Do::Start("Ruby Ring".into(), 82));
        d.until("the ring", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Ruby Ring"));
        let mut b = d.item("rare", Do::Rarity(Rarity::Rare));
        while let Some(g) = Gen::BOTH.into_iter().find(|g| b.room(*g, false)) {
            let r = b.lists[g].rows.iter().find(|r| r.of.state == woke_craft::rows::State::Can).unwrap();
            let m = r.of.tiers.iter().filter(|t| !t.too_high).last().unwrap().data.clone();
            assert!(fits(&b.item, &m, Comes::default()).add);
            b = d.on("add", Edit::Add(m, Comes::default()));
        }
        let of = |b: &Bench, g: Gen| (0..6).filter(|n| b.item.mods[*n].side == g).collect::<Vec<_>>();
        let (prefixes, first) = (of(&b, Gen::Prefix), b.item.mods[of(&b, Gen::Prefix)[0]].data.clone().unwrap());
        let other = b.pool.mods.iter().find(|m| m.side == Gen::Prefix && m.level <= 82 && b.item.mods.iter().all(|o| !m.clashes(o.data.as_ref().unwrap().families()))).unwrap().clone();
        let better = b.pool.mods.iter().find(|m| m.family == first.family && m.words == first.words && m.text != first.text && m.level <= 82).unwrap().clone();
        assert_eq!(fits(&b.item, &other, Comes::default()), Fits { on: prefixes.clone(), add: false });
        assert_eq!(fits(&b.item, &better, Comes::default()), Fits { on: vec![prefixes[0]], add: false });
        let b = d.on("in its place", Edit::Replace(prefixes[1], other.clone(), Comes::default()));
        assert_eq!((b.item.mods.len(), &b.item.mods[prefixes[1]].data.as_ref().unwrap().text), (6, &other.text));
        assert!(b.steps[b.at].note.starts_with("Replaced "));
        // A fractured one stays, and nothing goes on a corrupted item.
        let b = d.on("fracture", Edit::Mod(prefixes[0], ModEdit::Fracture));
        assert_eq!(fits(&b.item, &better, Comes::default()), Fits::default());
        d.hand("vaal", Do::PickUp("vaal".into()), |b| b.held);
        let b = d.on("vaal", Edit::Slam(None));
        assert_eq!(fits(&b.item, &other, Comes::default()), Fits::default());
    }
}
/// The fluxes share one icon, which keeps to the one last picked; so do the Forgemarks.
#[test]
fn one_icon_for_a_kind() {
    let mut d = Desk::new(true, Duration::from_secs(70));
    d.copy(include_str!("../../../../../../testing/fixtures/poe2/RareRingResLife.txt"));
    let b = d.until("read", |s| s.phase == Phase::Item).bench.clone().unwrap();
    let orb = |b: &Bench, id: &str| { let mut all = b.rail.iter().filter(|o| &*o.id == id); let o = all.next().unwrap(); assert!(all.next().is_none()); (o.now.id.to_string(), o.grades.len(), o.on) };
    let (first, many, _) = orb(&b, "flux");
    assert!(many >= 3 && first != "flux-chaos");
    let b = d.hand("flux", Do::PickUp("flux-chaos".into()), |b| b.held);
    assert_eq!(orb(&b, "flux"), ("flux-chaos".into(), many, true));
    let b = d.hand("let go", Do::LetGo, |b| b.pick.is_none());
    assert_eq!(orb(&b, "flux"), ("flux-chaos".into(), many, false));
    let b = d.hand("the wheel", Do::Grade("flux".into(), false), |b| b.rail.iter().any(|o| &*o.id == "flux" && &*o.now.id != "flux-chaos"));
    assert!(b.pick.is_none());
    assert!(orb(&b, "forge").1 > 3);
}
/// A corrupted item says what that could have done, and what still works on it; it opens there.
#[test]
fn what_corrupting_could_do() {
    for poe2 in [false, true] {
        let all = copies(poe2);
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        let rare = find(&all, &["Item Class: Rings", "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified"]);
        d.copy(&rare);
        d.until("read", |s| s.phase == Phase::Item);
        assert!(d.bench().blocks.is_empty());
        d.hand("vaal", Do::PickUp("vaal".into()), |b| b.held);
        let could = d.bench().corrupting.outcomes.len();
        let mut b = d.on("vaal", Edit::Slam(None));
        // PoE 1's can make another item of it.
        while b.item.rarity != Rarity::Rare || !b.item.corrupted { d.item("undo", Do::Step(-1)); b = d.on("vaal", Edit::Slam(None)); }
        let b = d.hand("let go", Do::LetGo, |b| b.pick.is_none());
        assert_eq!(b.view, View::Corrupting);
        let names: Vec<_> = b.blocks.iter().map(|x| x.currency).collect();
        assert_eq!((names.last(), b.blocks.last().unwrap().outcomes.len()), (Some(&"Vaal Orb"), could));
        assert_eq!(names.contains(&"Architect's Orb"), poe2, "{names:?}");
        // A copy of a corrupted item opens there too.
        d.copy(&format!("{rare}\n--------\nCorrupted"));
        let b = d.until("read", |s| s.bench.as_ref().is_some_and(|b| b.steps.len() == 1 && b.item.corrupted)).bench.clone().unwrap();
        assert_eq!(b.view, View::Corrupting);
        d.hand("the mods", Do::View(View::Mods), |b| b.view == View::Mods);
    }
}

/// PoE 1's crafting bench: one crafted modifier for its price, three with the modifier for that, and off again.
#[test]
fn the_crafting_bench() {
    let all = copies(false);
    let mut d = Desk::new(false, Duration::from_secs(70));
    d.copy(&find(&all, &["Item Class: Rings", "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Crafted", "Split", "Fractured"]));
    d.until("read", |s| s.phase == Phase::Item);
    // One of each side stays.
    for g in Gen::BOTH { while d.bench().slots[g].used > 1 { let at = d.bench().item.mods.iter().position(|m| m.side == g).unwrap(); d.on("room", Edit::TakeOff(at)); } }
    let before = d.bench().item.mods.len();
    let b = d.hand("the bench", Do::PickUp("bench".into()), |b| b.held);
    assert!(!b.can_use && b.narrow && Gen::BOTH.iter().all(|g| b.lists[*g].rows.is_empty() && !b.crafts[*g].is_empty()));
    let find = |b: &Bench, text: &str| Gen::BOTH.into_iter().flat_map(|g| b.crafts[g].iter()).find(|r| r.of.text.starts_with(text) && r.addable).map(|r| r.of.tiers[0].data.clone());
    let bench = Comes { crafted: true, ..Comes::default() };
    let many = find(&b, "Can have up to 3 Crafted Modifiers").unwrap();
    let b = d.on("three", Edit::Add(many, bench));
    assert_eq!(b.steps[b.at].cost.iter().map(|c| (c.0, &*c.1)).collect::<Vec<_>>(), [(2, "Divine Orb")]);
    let other = Gen::BOTH.into_iter().flat_map(|g| b.crafts[g].iter()).find(|r| r.addable).unwrap().of.tiers[0].data.clone();
    let b = d.on("another", Edit::Add(other.clone(), bench));
    assert_eq!(b.item.mods.iter().filter(|m| m.crafted).count(), 2);
    assert_eq!(b.item.mods.len(), before + 2);
    // Off again, and then only one goes on.
    d.hand("take them off", Do::PickUp("bench:remove".into()), |b| b.can_use);
    let b = d.on("off", Edit::Slam(None));
    assert_eq!(b.item.mods.len(), before);
    let b = d.on("one", Edit::Add(other, bench));
    assert!(Gen::BOTH.iter().all(|g| b.crafts[*g].iter().all(|r| !r.addable)));
    assert!(Gen::BOTH.iter().flat_map(|g| b.crafts[*g].iter()).any(|r| r.of.why.contains("crafted modifier already")));
}
/// What the item's own modifiers forbid holds for the bench's rerolls and Harvest, and the lists say what a press does.
#[test]
fn locks() {
    use woke_craft::actions::action;
    use woke_craft::engine::outcome;
    use woke_craft::item::{CraftItem, ItemMod};
    use woke_craft::sim::{Extra, press, rolled_mod};
    let all = copies(false);
    let mut d = Desk::new(false, Duration::from_secs(70));
    d.copy(&find(&all, &["Item Class: Rings", "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Crafted", "Split", "Fractured", "Synthesised", "Shaper Item", "Elder Item", "Crusader Item", "Hunter Item", "Redeemer Item", "Warlord Item"]));
    let b = d.until("read", |s| s.phase == Phase::Item).bench.clone().unwrap();
    let pool = &b.pool;
    let mut seed = 11u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    let rolled = |g: Gen, end: &str| pool.mods.iter().find(|m| m.side == g && m.text.ends_with(end)).unwrap_or_else(|| panic!("{end}"));
    let made = |text: &str, rnd: &mut dyn FnMut() -> f64| ItemMod { crafted: true, ..rolled_mod(pool.bench.iter().find(|m| &*m.text == text).unwrap_or_else(|| panic!("{text}")), rnd) };
    let mut rest: Vec<ItemMod> = vec![];
    for m in pool.mods.iter().filter(|m| m.side == Gen::Prefix) { if rest.len() < 3 && rest.iter().all(|x| !m.clashes(x.data.as_ref().unwrap().families())) { rest.push(rolled_mod(m, &mut rnd)) } }
    let item = |mods: Vec<ItemMod>| CraftItem { rarity: Rarity::Rare, ..b.item.with(mods) };
    let three = action(Game::Poe1, "bench:three").unwrap();
    // The lock may go itself: the prefixes still stay.
    let locked = item(rest.iter().cloned().chain([made("Prefix Modifiers cannot be changed", &mut rnd)]).collect());
    for _ in 0..20 { assert!(press(&locked, pool, three, &[], &mut rnd, &Extra::default()).unwrap().item.mods.iter().filter(|m| m.side == Gen::Prefix).count() == 3) }
    // Attack modifiers come once what keeps them off is gone, as often as said.
    rest.truncate(1);
    let blocked = item(rest.iter().cloned().chain([made("Cannot roll Attack Modifiers", &mut rnd)]).collect());
    let one = action(Game::Poe1, "bench:one").unwrap();
    let says: f64 = outcome(&blocked, pool, one, &[]).lines().flat_map(|l| &l.tiers).filter(|t| t.0.attack).filter_map(|t| t.1).sum();
    let came = (0..700).filter(|_| press(&blocked, pool, one, &[], &mut rnd, &Extra::default()).unwrap().item.mods.last().unwrap().data.as_ref().unwrap().attack).count() as f64 / 700.;
    assert!(says > 0.02 && (says - came).abs() < 0.07, "attack: {came}, says {says}");
    // One suffix stays, picked each time: the craft always finds the one it can turn.
    let some = item(vec![made("1 Suffix Modifier cannot be changed", &mut rnd), rolled_mod(rolled(Gen::Suffix, "to Cold Resistance"), &mut rnd), rolled_mod(rolled(Gen::Suffix, "to Dexterity"), &mut rnd)]);
    let turn = action(Game::Poe1, "harvest:resistance-cold-fire").unwrap();
    assert_eq!(outcome(&some, pool, turn, &[]).removes, [(1, 1.)]);
    for _ in 0..20 { assert!(press(&some, pool, turn, &[], &mut rnd, &Extra::default()).unwrap().item.mods[1].lines[0].ends_with("Fire Resistance")) }
    // A low essence's modifier turns into a low one.
    let e = pool.essences.iter().filter(|e| e.text.ends_with("increased Cold Damage")).min_by_key(|e| e.level).unwrap();
    let low = item(vec![rolled_mod(&Arc::new(e.as_mod(e.side)), &mut rnd)]);
    let got = press(&low, pool, action(Game::Poe1, "harvest:damage-cold-fire").unwrap(), &[], &mut rnd, &Extra::default()).unwrap().item.mods[0].data.clone().unwrap();
    assert!(got.tier > 1, "{} became {} (T{})", e.text, got.text, got.tier);
    // A bench modifier dragged onto the crafted one is paid for too.
    let crafted = |g: Gen| pool.bench.iter().filter(move |m| m.side == g && !m.text.contains("odifier"));
    let was = crafted(Gen::Suffix).next().unwrap();
    let new = crafted(Gen::Suffix).find(|m| m.words != was.words && !m.clashes(was.families())).unwrap();
    let on = item(vec![rest[0].clone(), ItemMod { crafted: true, ..rolled_mod(was, &mut rnd) }]);
    let bench = Comes { crafted: true, ..Comes::default() };
    assert_eq!(woke_craft::edits::fits(&on, new, bench).on, [1]);
    assert_eq!(woke_craft::edits::replace_step(&on, 1, new, &mut rnd, bench).cost, new.cost);
}
/// Harvest's crafts bring what they say, as often as the lists say.
#[test]
fn harvest() {
    use woke_craft::actions::{Op, action, actions};
    use woke_craft::engine::outcome;
    use woke_craft::harvest::Harvest;
    use woke_craft::sim::{Extra, press};
    let all = copies(false);
    let mut d = Desk::new(false, Duration::from_secs(70));
    let mut seed = 7u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    let mut turned = 0;
    for has in ["Item Class: Rings", "Item Class: Bows", "Item Class: Helmets"] {
        d.copy(&find(&all, &[has, "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Synthesised", "Fractured", "Shaper Item", "Elder Item", "Crusader Item", "Hunter Item", "Redeemer Item", "Warlord Item", "Searing", "Eater"]));
        let b = d.until("read", |s| s.phase == Phase::Item && s.bench.as_ref().is_some_and(|b| b.steps.len() == 1)).bench.clone().unwrap();
        let (item, pool) = (&b.item, &b.pool);
        let mut worked = 0;
        for a in actions(Game::Poe1).iter().filter(|a| a.harvest.is_some() || &*a.id == "bench:one" || &*a.id == "bench:three") {
            let o = outcome(item, pool, a, &[]);
            if !o.ok() { assert!(press(item, pool, a, &[], &mut rnd, &Extra::default()).is_none(), "{} on {has}", a.name); continue }
            worked += 1;
            let sure = a.harvest.and_then(Harvest::sure);
            // The likeliest modifier comes as often as its row says.
            let top = o.lines().flat_map(|l| &l.tiers).filter(|t| sure.is_none_or(|s| pool.counts.is(&t.0, s))).filter_map(|t| Some((t.0.clone(), t.1?))).max_by(|x, y| x.1.total_cmp(&y.1));
            // Counted for a few, looked at for all.
            let count = matches!(&*a.id, "harvest" | "harvest:with-life" | "harvest:add-life" | "bench:three");
            let (mut came, n) = (0, if count { 700 } else { 12 });
            for _ in 0..n {
                let got = press(item, pool, a, &[], &mut rnd, &Extra::default()).unwrap().item;
                let new = || got.mods.iter().skip(match a.op { Op::Reroll => 0, Op::Swap => item.mods.len() - a.count.unwrap_or(1).min(item.mods.len()), _ => 0 }).filter_map(|m| m.data.as_ref());
                if let Some(s) = sure { assert!(new().any(|m| pool.counts.is(m, s)), "{} on {has}: {:?}", a.name, got.mods) }
                if let Some((m, _)) = &top && a.op != Op::Flux && new().next().is_some_and(|x| std::sync::Arc::ptr_eq(x, m)) { came += 1 }
                if let Some(Harvest::Turn(_, _, to)) = a.harvest { assert_eq!(got.mods.len(), item.mods.len()); assert!(got.mods.iter().zip(&item.mods).any(|(x, y)| x.lines != y.lines && x.lines.iter().any(|l| l.contains(to)))); turned += 1 }
                if a.op == Op::Swap { assert_eq!(got.mods.len(), item.mods.len()) }
            }
            // One drawn first: a sure one, or the first of those swapped in.
            if let Some((m, p)) = top && count && a.op != Op::Flux && (sure.is_some() || a.op == Op::Swap) {
                let was = came as f64 / n as f64;
                assert!((was - p).abs() < 0.07, "{} on {has}: {} came {was}, says {p}", a.name, m.text);
            }
        }
        assert!(worked > 15, "{has}: {worked}");
        // Ten times as likely, a tenth as likely: the same types come more and less.
        let kept = pool.counts.on(&item.mods);
        let mut shared = |id: &str| (0..100).map(|_| press(item, pool, action(Game::Poe1, id).unwrap(), &[], &mut rnd, &Extra::default()).unwrap().item.mods.iter().filter(|m| m.data.as_ref().is_some_and(|x| pool.counts.share(x, kept))).count()).sum::<usize>();
        assert!(shared("harvest:same") > shared("harvest:other"));
    }
    assert!(turned > 0);
    // Other influences bring their own modifiers.
    d.copy(&find(&all, &["Rarity: Rare", "Shaper Item", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified", "Item Class: Maps", "Fractured", "Synthesised"]));
    let b = d.until("influenced", |s| s.phase == Phase::Item && s.bench.as_ref().is_some_and(|b| !b.item.influences.is_empty() && b.steps.len() == 1)).bench.clone().unwrap();
    let (many, implicits) = (b.item.influences.len(), b.implicits.clone());
    let own = |b: &Bench| Gen::BOTH.iter().flat_map(|g| &b.lists[*g].rows).filter(|r| r.of.on.is_some()).count();
    let had = own(&b);
    d.hand("influences", Do::PickUp("harvest:influences".into()), |b| b.can_use);
    let b = d.on("other influences", Edit::Slam(None));
    assert_eq!((b.item.influences.len(), &b.implicits), (many, &implicits));
    assert!(b.item.mods.len() >= 4 && b.item.mods.iter().all(|m| m.data.is_some()));
    d.hand("influence modifier", Do::PickUp("harvest:with-influence".into()), |b| b.can_use);
    let b = d.on("with one", Edit::Slam(None));
    assert!(b.item.mods.iter().any(|m| m.data.as_ref().is_some_and(|x| x.influence)));
    assert_eq!(b.steps[b.at].cost.len(), 2);
    // Back at the start its own modifiers are still known as on it, whatever influences came between.
    d.hand("again", Do::PickUp("harvest:influences".into()), |b| b.can_use);
    for _ in 0..8 { d.on("again", Edit::Slam(None)); }
    d.hand("back", Do::Go(0), |b| b.at == 0);
    assert_eq!(own(&d.bench()), had);
}
/// "Ways to get it": what one use makes of a modifier is what pressing it does.
#[test]
fn ways_to_get_it() {
    use woke_craft::actions::action;
    use woke_craft::engine::{Once, once, outcome};
    use woke_craft::sim::{Extra, press};
    use woke_craft::ways::{By, Chance, ways};
    let mut seed = 11u64;
    let mut rnd = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    for poe2 in [false, true] {
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        d.h.act(Do::Shown(true));
        d.until("bases", |s| s.bases.is_some());
        d.h.act(Do::Start("Ruby Ring".into(), 82));
        d.until("the ring", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Ruby Ring"));
        let mut b = d.item("rare", Do::Rarity(Rarity::Rare));
        for g in [Gen::Prefix, Gen::Suffix, Gen::Suffix] { let m = b.lists[g].rows.iter().find(|r| r.of.state == woke_craft::rows::State::Can).unwrap().of.tiers.iter().rfind(|t| !t.too_high).unwrap().data.clone(); b = d.on("add", Edit::Add(m, Comes::default())) }
        let (item, pool) = (&b.item, &b.pool);
        for id in if poe2 { &["exalt", "chaos"][..] } else { &["chaos", "exalt", "harvest:with-life", "harvest:same", "bench:three"] } {
            let a = action(game, id).unwrap();
            let life: Vec<_> = pool.mods.iter().filter(|m| &*m.words == "+# to maximum Life" || m.text.ends_with(" to maximum Life")).cloned().collect();
            assert!(life.len() > 3);
            let is = |m: &woke_craft::pool::CraftMod| life.iter().any(|l| std::ptr::eq(&**l, m));
            assert!(outcome(item, pool, a, &[]).ok(), "{id}");
            let Some(Once::Odds(says)) = once(item, pool, a, &is) else { panic!("{id} can bring life") };
            let n = 600;
            let came = (0..n).filter(|_| press(item, pool, a, &[], &mut rnd, &Extra::default()).unwrap().item.mods.iter().skip(if *id == "exalt" { item.mods.len() } else { 0 }).any(|m| m.data.as_ref().is_some_and(|m| is(m)))).count() as f64 / n as f64;
            assert!((came - says).abs() < 0.065, "{id}: came {came}, says {says}");
        }
        let life: Vec<_> = pool.mods.iter().filter(|m| m.side == Gen::Prefix && m.text.ends_with(" to maximum Life") && m.level <= 82).cloned().collect();
        let all = ways(item, pool, &life);
        let odds: Vec<f64> = all.iter().filter_map(|w| match w.chance { Chance::Odds(p) => Some(p), _ => None }).collect();
        assert!(odds.len() > 1 && odds.is_sorted_by(|a, b| a >= b), "{odds:?}");
        let has = |id: &str| all.iter().any(|w| matches!(&w.by, By::Action(a) if &*a.id == id));
        assert!(has("chaos") && has("exalt"));
        // Gone, or a jewel at the bench: nothing.
        assert!(ways(&woke_craft::item::CraftItem { gone: Some(woke_craft::item::Gone::Destroyed), ..(**item).clone() }, pool, &life).is_empty());
        let jewel = ways(&woke_craft::item::CraftItem { class: "Jewels".into(), ..(**item).clone() }, pool, &life);
        assert!(!jewel.is_empty() && !jewel.iter().any(|w| w.name.starts_with("Crafting bench")));
        // Harvest only where its type is the modifier's, and the bench with what it goes up to.
        if !poe2 { assert!(has("harvest:with-life") && !has("harvest:with-cold") && all.iter().any(|w| w.name == "Crafting bench" && w.gives.is_some() && w.chance == Chance::Like), "{:?}", all.iter().map(|w| &w.name).collect::<Vec<_>>()) }
    }
}

/// Opened by a tag of the price check: the lists are asked for that one, and the next copy asks for none.
#[test]
fn a_tag_of_a_price_check() {
    for (poe2, item) in [(false, "items/rare-body-armour-tiers"), (true, "poe2/HighDamageRareItem")] {
        let mut d = Desk::new(poe2, Duration::from_secs(70));
        let text = std::fs::read_to_string(public().join(format!("../../testing/fixtures/{item}.txt"))).unwrap();
        d.all.told(topics::ITEM, &json!({ "target": TARGET, "text": text, "tag": "Physical", "position": { "x": 5, "y": 5 }, "screen": { "w": 1280, "h": 720 } }));
        let s = d.until("the item", |s| s.bench.is_some() && s.tag.1.is_some());
        let b = s.bench.as_ref().unwrap();
        let has = |tag: &str| b.lists.iter().flat_map(|l| &l.rows).filter(|r| woke_craft::tags::has(tag, &r.of.text, r.of.tiers.first().map(|t| &*t.data).or(r.of.data.as_deref()), &b.pool.counts, &b.item.types)).map(|r| r.of.text.clone()).collect::<Vec<_>>();
        let all = b.lists.iter().map(|l| l.rows.len()).sum::<usize>();
        for (tag, word) in [("Physical", "Physical"), ("Resistance", "Resistance"), ("Elemental", "Fire")] {
            let found = has(tag);
            assert!(found.len() < all, "{poe2} {tag}: {found:?}");
            assert!(found.is_empty() || found.iter().any(|t| t.contains(word)), "{poe2} {tag}: {found:?}");
        }
        assert!(!has("Physical").is_empty() && !has("Physical").iter().any(|t| t.contains("maximum Life")), "{poe2}");
        d.copy(&text);
        d.until("no tag", |s| s.tag.1.is_none());
    }
}
