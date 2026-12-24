//! An app with older data than "master" (this checkout's own files, a version
//! further), both games, and every way a download can go wrong. No network.
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use woke_core::{Game, GameData, Namespace, parse};
use woke_live::{Set, Sets, next_check};
use woke_net::http::Response;
use woke_pages::live_data::hash;
use woke_pages::web::Fetch;
use woke_price::filters::{Options, create_presets};
use woke_price::tables::Tables;

const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];
fn renderer() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer") }
fn dir(game: Game) -> &'static str { if game == Game::Poe2 { "poe2/en" } else { "en" } }
/// Taken out of the older app's data: a unique and a base of a real item each, by its file in testing/fixtures.
fn news(game: Game) -> [(&'static str, &'static str, Namespace); 2] {
    match game {
        Game::Poe1 => [("items/unique-impresence-fire", "Impresence", Namespace::Unique), ("items/rare-body-armour-tiers", "", Namespace::Item)],
        Game::Poe2 => [("poe2/UniqueMageblood", "Mageblood", Namespace::Unique), ("poe2/RareSpear", "", Namespace::Item)],
    }
}
fn item(file: &str) -> String { fs::read_to_string(renderer().join(format!("../testing/fixtures/{file}.txt"))).unwrap().replace('\r', "") }

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("live-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}
impl Drop for Folder { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
impl std::ops::Deref for Folder { type Target = Path; fn deref(&self) -> &Path { &self.0 } }

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for f in fs::read_dir(from).unwrap().flatten() {
        let name = f.file_name();
        if ["ru", "ko", "cmn-Hant", "ocr"].iter().any(|n| name == *n) { continue }
        if f.path().is_dir() { copy(&f.path(), &to.join(name)) } else { fs::copy(f.path(), to.join(name)).unwrap(); }
    }
}
/// The base each game's second item is made on, as its data names it.
fn base(game: Game, file: &str) -> String {
    static FULL: [OnceLock<GameData>; 2] = [OnceLock::new(), OnceLock::new()];
    let data = FULL[usize::from(game == Game::Poe2)].get_or_init(|| GameData::load(&renderer().join("public"), game).unwrap());
    parse(data, &item(file)).unwrap().info.ref_name.clone()
}
/// An app of a version ago, without those items.
fn old_app(at: &Path) -> PathBuf {
    let public = at.join("public");
    copy(&renderer().join("public/data"), &public.join("data"));
    fs::create_dir_all(public.join("images/poe2-art")).unwrap();
    fs::copy(renderer().join("public/images/poe2-art/files.json"), public.join("images/poe2-art/files.json")).unwrap();
    copy(&renderer().join("src/web/woke/loot-filter"), &at.join("src/web/woke/loot-filter"));
    let mut sheet = master();
    sheet["version"] = json!(sheet["version"].as_i64().unwrap() - 1);
    for game in GAMES {
        let file = public.join("data").join(dir(game)).join("items.ndjson");
        let gone: Vec<String> = news(game).iter().map(|(f, name, _)| if name.is_empty() { base(game, f) } else { name.to_string() }).collect();
        let text = fs::read_to_string(&file).unwrap();
        let left: String = text.split_inclusive('\n').filter(|l| !gone.iter().any(|g| l.contains(&format!(r#""refName":"{g}""#)))).collect();
        assert!(left.len() < text.len());
        fs::write(&file, &left).unwrap();
        sheet["files"][dir(game)]["items"] = json!(hash(&left));
    }
    fs::write(public.join("data/data-version.json"), sheet.to_string()).unwrap();
    public
}
/// One for every test that doesn't change it.
fn shared() -> &'static Path {
    static APP: OnceLock<PathBuf> = OnceLock::new();
    APP.get_or_init(|| {
        let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join("live-app");
        let _ = fs::remove_dir_all(&at);
        old_app(&at)
    })
}
/// This checkout's data as the next version.
fn master() -> Value {
    let mut v: Value = serde_json::from_slice(&fs::read(renderer().join("public/data/data-version.json")).unwrap()).unwrap();
    v["version"] = json!(v["version"].as_i64().unwrap() + 1);
    v
}

/// GitHub: the sheet, files other than the checkout's, and what was asked for.
#[derive(Default)]
struct Site { sheet: Value, files: HashMap<String, Result<Vec<u8>, u16>>, asked: Vec<String> }
type Hub = Arc<Mutex<Site>>;
fn hub() -> (Hub, Fetch) {
    let site: Hub = Arc::new(Mutex::new(Site { sheet: master(), ..Default::default() }));
    let s = site.clone();
    (site, Arc::new(move |r| {
        assert_eq!(r.host, "raw.githubusercontent.com");
        let name = r.path.strip_prefix("/guybnd/woke-poe-trade/master/renderer/public/data/").unwrap().to_string();
        let mut s = s.lock().unwrap();
        s.asked.push(name.clone());
        let (status, body) = match s.files.get(&name) {
            Some(Ok(b)) => (200, b.clone()),
            Some(Err(0)) => return Err("Failed to fetch".into()),
            Some(Err(n)) => (*n, vec![]),
            None if name == "data-version.json" => (200, s.sheet.to_string().into_bytes()),
            None => (200, fs::read(renderer().join("public/data").join(&name)).unwrap()),
        };
        Ok(Response { status, body, ..Default::default() })
    }))
}
/// Publishes `text` as a file of a game's items, its hash right.
fn publish(site: &Hub, game: Game, file: &str, text: &str) {
    let mut s = site.lock().unwrap();
    s.sheet["files"][dir(game)][file] = json!(hash(text));
    s.files.insert(format!("{}/{file}.ndjson", dir(game)), Ok(text.into()));
}
fn next(site: &Hub) { let mut s = site.lock().unwrap(); s.sheet["version"] = json!(s.sheet["version"].as_i64().unwrap() + 1); }
fn asked(site: &Hub) -> Vec<String> { std::mem::take(&mut site.lock().unwrap().asked) }

/// What the app does every time, from what it uses now.
fn update(sets: &Sets, game: Game) -> Result<Option<Set>, String> {
    let now = sets.now(game).map(|s| s.version);
    sets.download(game)?;
    sets.fresh(game, now)
}
/// A check of an item as the app makes it.
fn checked(root: &Path, game: Game, text: &str) -> Result<String, String> {
    let data = GameData::load(root, game).map_err(|e| e.to_string())?;
    let tables = Tables::load(&root.join("data"), game).map_err(|e| e.to_string())?;
    let item = parse(&data, text).map_err(|e| e.as_str().to_string())?;
    let made = create_presets(&data, &tables, &item, &Options::new("Standard")).map_err(|e| e.to_string())?;
    Ok(format!("{:?} {made:?}", item.info))
}
fn full() -> PathBuf { renderer().join("public") }
/// Every price check of the set is the one this checkout's data gives.
fn right(root: &Path, game: Game) { for (f, ..) in news(game) { assert_eq!(checked(root, game, &item(f)), checked(&full(), game, &item(f)), "{f}") } }
fn files(at: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn into(at: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) { for f in fs::read_dir(at).unwrap().flatten() { if f.path().is_dir() { into(&f.path(), out) } else { out.insert(f.path(), fs::read(f.path()).unwrap()); } } }
    let mut out = BTreeMap::new();
    into(at, &mut out);
    out
}

#[test]
fn new_items_price_after_a_download_and_after_a_restart() {
    for game in GAMES {
        let kept = Folder::new(&format!("new-{game:?}"));
        let (site, fetch) = hub();
        let sets = Sets::new(shared(), &kept, fetch.clone());
        assert_eq!(sets.now(game), None);
        for (f, ..) in news(game) { assert_ne!(checked(shared(), game, &item(f)), checked(&full(), game, &item(f)), "{f} isn't new") }
        let set = update(&sets, game).unwrap().expect("a set");
        assert_eq!(set.version, sets.own_version() + 1);
        right(&set.root, game);
        // Only what differs came down.
        assert_eq!(asked(&site), ["data-version.json".to_string(), format!("{}/items.ndjson", dir(game))]);
        assert!(sets.is_sound(&set));
        // The next start.
        let sets = Sets::new(shared(), &kept, fetch);
        assert_eq!(sets.now(game), Some(set));
        // Nothing newer: one small question.
        assert_eq!(update(&sets, game), Ok(None));
        assert_eq!(asked(&site), ["data-version.json"]);
    }
}

/// Every item text the tests have, read by the set and by the data it stands for.
#[test]
fn every_real_item_checks_as_with_the_new_data_built_in() {
    for game in GAMES {
        let kept = Folder::new(&format!("all-{game:?}"));
        let set = update(&Sets::new(shared(), &kept, hub().1), game).unwrap().unwrap();
        let at = renderer().join("../testing/fixtures").join(if game == Game::Poe2 { "poe2" } else { "items" });
        let (one, two) = (GameData::load(&set.root, game).unwrap(), GameData::load(&full(), game).unwrap());
        let tables = Tables::load(&full().join("data"), game).unwrap();
        let (mut n, mut priced) = (0, 0);
        for f in fs::read_dir(at).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "txt")) {
            let text = fs::read_to_string(f.path()).unwrap().replace('\r', "");
            let check = |data: &GameData| parse(data, &text).map_err(|e| e.as_str().to_string()).and_then(|i| create_presets(data, &tables, &i, &Options::new("Standard")).map(|p| format!("{:?} {p:?}", i.info)).map_err(|e| e.to_string()));
            let made = check(&one);
            assert_eq!(made, check(&two), "{:?}", f.path());
            (n, priced) = (n + 1, priced + usize::from(made.is_ok()));
        }
        println!("{game:?}: {n} items, {priced} priced");
        assert!(priced > 50, "{game:?}: {priced} of {n}");
    }
}

#[test]
fn a_broken_download_leaves_what_there_was() {
    for game in GAMES {
        let kept = Folder::new(&format!("broken-{game:?}"));
        let (site, fetch) = hub();
        let sets = Sets::new(shared(), &kept, fetch);
        let first = update(&sets, game).unwrap().unwrap();
        let before = files(&first.root);
        let stats = fs::read_to_string(full().join("data").join(dir(game)).join("stats.ndjson")).unwrap();
        let more = format!("{stats}{}", stats.lines().last().unwrap()) + "\n";
        next(&site);
        publish(&site, game, "stats", &more);
        let name = format!("{}/stats.ndjson", dir(game));
        // Cut short, another file, an error page, nothing at all, none there, an odd answer.
        for bad in [Ok(more.as_bytes()[..more.len() / 2].to_vec()), Ok(b"404: Not Found".to_vec()), Ok(vec![]), Err(404), Err(500), Err(0), Ok(vec![0xff; 64])] {
            site.lock().unwrap().files.insert(name.clone(), bad);
            assert!(update(&sets, game).is_err());
            assert_eq!(sets.now(game).as_ref(), Some(&first));
        }
        for bad in [&b"{\"format\":1,\"version\":9"[..], b"null", b"[]", b"<html>", b"", br#"{"format":1,"version":"999","files":{"en":{"items":"a","stats":"b"},"poe2/en":{"items":"a","stats":"b"}}}"#, br#"{"format":1,"version":999,"files":{}}"#] {
            site.lock().unwrap().files.insert("data-version.json".into(), Ok(bad.to_vec()));
            assert!(update(&sets, game).is_err(), "{}", String::from_utf8_lossy(bad));
        }
        site.lock().unwrap().files.remove("data-version.json");
        assert_eq!(files(&first.root), before);
        // And whole again.
        site.lock().unwrap().files.insert(name, Ok(more.into_bytes()));
        let second = update(&sets, game).unwrap().unwrap();
        right(&second.root, game);
        // What was open keeps reading its own version.
        assert_eq!(files(&first.root), before);
        assert_eq!(sets.now(game), Some(second));
    }
}

/// The other game's data changed: this one has nothing to read twice.
#[test]
fn a_version_without_news_for_this_game_is_left_alone() {
    for game in GAMES {
        let kept = Folder::new(&format!("same-{game:?}"));
        let (site, fetch) = hub();
        for (file, name) in [("items", "items.ndjson"), ("stats", "stats.ndjson")] { publish(&site, game, file, &fs::read_to_string(shared().join("data").join(dir(game)).join(name)).unwrap()) }
        let sets = Sets::new(shared(), &kept, fetch);
        assert_eq!(update(&sets, game), Ok(None));
        assert_eq!(sets.now(game), None);
        // And back to the app's own items from a set that had others.
        next(&site);
        publish(&site, game, "items", &fs::read_to_string(full().join("data").join(dir(game)).join("items.ndjson")).unwrap());
        assert!(update(&sets, game).unwrap().is_some());
        next(&site);
        publish(&site, game, "items", &fs::read_to_string(shared().join("data").join(dir(game)).join("items.ndjson")).unwrap());
        let back = update(&sets, game).unwrap().unwrap();
        assert_eq!(fs::read(back.root.join("data").join(dir(game)).join("items.ndjson")).unwrap(), fs::read(shared().join("data").join(dir(game)).join("items.ndjson")).unwrap());
    }
}

/// Published like that, so its hash is right.
#[test]
fn data_this_app_cannot_use_is_left_alone() {
    for game in GAMES {
        let kept = Folder::new(&format!("odd-{game:?}"));
        let (site, fetch) = hub();
        let sets = Sets::new(shared(), &kept, fetch);
        let first = update(&sets, game).unwrap().unwrap();
        let good = fs::read_to_string(full().join("data").join(dir(game)).join("items.ndjson")).unwrap();
        let other = fs::read_to_string(full().join("data").join(dir(if game == Game::Poe1 { Game::Poe2 } else { Game::Poe1 })).join("items.ndjson")).unwrap();
        let half: String = good.lines().take(good.lines().count() / 3).map(|l| format!("{l}\n")).collect();
        let odd: Vec<(&str, String)> = vec![
            ("cut in a line", good[..good.len() - 20].into()),
            ("a third of it", half),
            ("nothing", String::new()),
            ("the other game's", other),
            // One item in a form only a newer app reads.
            ("an item that no longer reads", good.replacen(r#""namespace":"#, r#""icon":7,"namespace":"#, 1).replacen(r#""icon":""#, r#""icon2":""#, 1)),
        ];
        for (what, text) in odd {
            next(&site);
            publish(&site, game, "items", &text);
            let said = update(&sets, game).expect_err(what);
            println!("{game:?} {what}: {said}");
            assert_eq!(sets.now(game).as_ref(), Some(&first), "{what}");
            // Not tried over and over.
            asked(&site);
            assert_eq!(update(&sets, game), Ok(None), "{what}");
            assert_eq!(asked(&site), ["data-version.json"]);
        }
        next(&site);
        // An item this app never knew, in a form it can't read: the rest still comes.
        publish(&site, game, "items", &format!("{}{}\n", good, r#"{"name":"Later","refName":"Later","namespace":"SOMETHING_NEW","icon":""}"#));
        let set = update(&sets, game).unwrap().unwrap();
        right(&set.root, game);
        // A table of another shape.
        let table = if game == Game::Poe2 { "poe2/uniques.json" } else { "tips/uniques.json" };
        next(&site);
        { let mut s = site.lock().unwrap(); s.sheet["shared"][table] = json!(hash("[1]")); s.files.insert(table.into(), Ok(b"[1]".to_vec())); }
        assert!(update(&sets, game).unwrap_err().contains("something else"));
        assert_eq!(sets.now(game), Some(set));
    }
}

#[test]
fn a_newer_format_waits_for_a_newer_app() {
    let kept = Folder::new("format");
    let (site, fetch) = hub();
    let sets = Sets::new(shared(), &kept, fetch);
    site.lock().unwrap().sheet["formats"]["poe2"] = json!(2);
    assert_eq!(update(&sets, Game::Poe2), Ok(None));
    assert!(update(&sets, Game::Poe1).unwrap().is_some());
    next(&site);
    site.lock().unwrap().sheet["format"] = json!(2);
    assert_eq!(update(&sets, Game::Poe1), Ok(None));
    // The set it had stays.
    assert_eq!(sets.now(Game::Poe1).unwrap().version, sets.own_version() + 1);
}

#[test]
fn damage_on_disk_is_seen_and_mended() {
    for game in GAMES {
        let kept = Folder::new(&format!("disk-{game:?}"));
        let (site, fetch) = hub();
        let sets = Sets::new(shared(), &kept, fetch.clone());
        let set = update(&sets, game).unwrap().unwrap();
        let items = set.root.join("data").join(dir(game)).join("items.ndjson");
        let good = fs::read(&items).unwrap();
        // Shorter, or gone: seen at the start.
        fs::write(&items, &good[..good.len() / 2]).unwrap();
        assert_eq!(Sets::new(shared(), &Folder::new("none"), fetch.clone()).now(game), None);
        assert_eq!(sets.now(game), None);
        fs::remove_file(&items).unwrap();
        assert_eq!(sets.now(game), None);
        // Zeros of the right size, as a power cut leaves: seen by the first check.
        fs::write(&items, vec![0; good.len()]).unwrap();
        assert_eq!(sets.now(game).as_ref(), Some(&set));
        assert!(GameData::load(&set.root, game).is_err());
        assert!(!sets.is_sound(&set));
        sets.drop_set(&set);
        assert_eq!(sets.now(game), None);
        // Made again from the download, with nothing asked.
        asked(&site);
        let again = sets.fresh(game, None).unwrap().unwrap();
        assert!(asked(&site).is_empty());
        right(&again.root, game);
        // The download itself damaged: given up, and brought whole by the next check.
        sets.drop_set(&again);
        let down = kept.join("live-data").join(if game == Game::Poe2 { "poe2" } else { "en" });
        fs::write(down.join("items.ndjson"), "{}").unwrap();
        assert!(sets.fresh(game, None).is_err());
        assert_eq!(sets.fresh(game, None), Ok(None));
        right(&update(&sets, game).unwrap().unwrap().root, game);
        // Its version file damaged.
        sets.drop_set(&sets.now(game).unwrap());
        fs::write(down.join("sheet.json"), "{").unwrap();
        assert!(update(&sets, game).is_err() || sets.now(game).is_some());
        assert!(sets.now(game).is_some() || update(&sets, game).unwrap().is_some());
    }
}

#[test]
fn an_app_update_comes_first() {
    let (app, kept) = (Folder::new("app"), Folder::new("app-kept"));
    let own = old_app(&app);
    let (site, fetch) = hub();
    let sets = || Sets::new(&own, &kept, fetch.clone());
    let game = Game::Poe1;
    let set = update(&sets(), game).unwrap().unwrap();
    // Half made, when the app was ended.
    fs::create_dir_all(kept.join("data-sets/poe1-999-1.new/public/data")).unwrap();
    // The same data, but a table the download never has: made anew, with that table.
    let table = "data/wanted-mods.json";
    fs::write(own.join(table), fs::read_to_string(own.join(table)).unwrap() + "\n").unwrap();
    let after = sets();
    assert_eq!(after.now(game), None);
    asked(&site);
    let again = after.fresh(game, None).unwrap().unwrap();
    assert!(asked(&site).is_empty());
    assert_eq!(fs::read(again.root.join(table)).unwrap(), fs::read(own.join(table)).unwrap());
    right(&again.root, game);
    assert!(!set.root.exists());
    // Newer data in the app than in the download.
    let sheet = own.join("data/data-version.json");
    let mut v = master();
    v["version"] = json!(v["version"].as_i64().unwrap() + 5);
    fs::write(&sheet, v.to_string()).unwrap();
    let after = sets();
    assert_eq!(after.now(game), None);
    assert_eq!(update(&after, game), Ok(None));
    assert_eq!(fs::read_dir(kept.join("data-sets")).unwrap().count(), 0);
}

#[test]
fn the_games_stay_apart() {
    let kept = Folder::new("both");
    let sets = Sets::new(shared(), &kept, hub().1);
    let one = update(&sets, Game::Poe1).unwrap().unwrap();
    assert_eq!(sets.now(Game::Poe2), None);
    let two = update(&sets, Game::Poe2).unwrap().unwrap();
    assert_eq!((sets.now(Game::Poe1), sets.now(Game::Poe2)), (Some(one), Some(two)));
}

/// The same waits as today's app (renderer/test/woke/data-check-delay.test.ts).
#[test]
fn asks_more_often_after_a_league_starts() {
    let (min, hour) = (60_000., 3_600_000.);
    let now = 1e12;
    assert_eq!(next_check(None, now), now + 6. * hour);
    assert_eq!(next_check(Some(now - hour), now), now + 30. * min);
    assert_eq!(next_check(Some(now), now), now + 30. * min);
    assert_eq!(next_check(Some(now - 14. * 24. * hour), now), now + 6. * hour);
    assert_eq!(next_check(Some(now + 2. * hour), now), now + 2. * hour);
    assert_eq!(next_check(Some(now + 48. * hour), now), now + 6. * hour);
    assert_eq!(next_check(Some(now + 10.), now), now + min);
}
