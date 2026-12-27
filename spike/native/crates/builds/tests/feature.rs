//! PoB builds inside a made-up app, in both games and with no window open: the
//! folder and its files, whose build is in use, sets, and your character.
#[path = "made/mod.rs"]
mod made;
use made::*;
use serde_json::json;
use woke_builds::change::Pick;
use woke_builds::feature::{Do, Look};
use woke_builds::open::GemList;
use woke_settings::Game;
use woke_tree::{Change, Folders};

const GAMES: [Game; 2] = [Game::Poe1, Game::Poe2];
fn three(tag: &str, g: Game, mine: serde_json::Value) -> Run {
    let r = run(tag, g, &[("a.xml", 0), ("b.xml", 1), ("In/c.xml", 2)], mine, json!({ "charName": "", "level": 20, "act": 2, "className": "", "gemsGot": [] }));
    r.until("listed", |s| s.builds.len() == 3);
    r
}
fn rels(s: &woke_builds::feature::Shown) -> Vec<&str> { s.builds.iter().map(|b| b.e.rel_path.as_str()).collect() }

#[test]
fn files_move_with_all_that_names_them() {
    for g in GAMES {
        let r = three("move", g, json!({ "activeBuild": "a.xml", "pinned": ["b.xml", "a.xml"], "myNotes": { "a.xml": "mine" }, "loadouts": { "a.xml": { "skillSet": "x" } } }));
        let (was, regexes) = (r.tool(), r.regexes());
        let s = r.until("in use", |s| s.in_use.is_some());
        // Pinned first, then the latest save.
        let list = s.tree("", None);
        assert_eq!(list.sorted.unwrap(), ["b.xml", "a.xml", "In/c.xml"].map(|x| r.id(x)));
        let id = r.id("a.xml");
        r.act(Do::Pick(Some("a.xml".into())));
        r.act(Do::Tree(vec![Change::Rename(id, "Zed: one".into())]));
        let s = r.said("Renamed to Zed one");
        assert_eq!((r.id("Zed one.xml"), s.picked.as_ref().unwrap().0.as_str(), s.active()), (id, "Zed one.xml", Some("Zed one.xml")));
        assert_eq!((&r.tool()["pinned"][1], &r.tool()["myNotes"]), (&json!("Zed one.xml"), &json!({ "Zed one.xml": "mine" })));
        assert!(r.regexes().to_string().contains("PoB builds/Zed one"));
        r.undo();
        r.until("back", |s| s.at("a.xml").is_some() && !s.loading);
        assert_eq!((r.tool(), r.regexes(), r.id("a.xml")), (was.clone(), regexes, id));

        // Two into a folder, as a drag says it.
        r.act(Do::Tree(vec![Change::Refile(id, "In".into()), Change::Refile(r.id("b.xml"), "In".into()), Change::Folders(Folders { kept: vec![], order: None, closed: vec![] })]));
        r.said("Moved 2 builds to In");
        assert_eq!(r.files(), ["In/a.xml", "In/b.xml", "In/c.xml"]);
        r.undo();
        r.until("moved back", |s| s.at("a.xml").is_some() && s.at("b.xml").is_some() && !s.loading);
        assert_eq!((r.tool()["activeBuild"].clone(), r.files()), (json!("a.xml"), vec!["In/c.xml".to_string(), "a.xml".into(), "b.xml".into()]));

        // A folder: the disk has the last word on its name.
        r.act(Do::Tree(vec![Change::Moved { from: "In".into(), to: "Out: 2".into() }, Change::Folders(Folders { kept: vec!["Out: 2".into()], order: None, closed: vec!["Out: 2".into()] })]));
        r.said("Moved \"In\" to \"Out 2\"");
        r.until("there", |s| s.at("Out 2/c.xml").is_some() && s.mine()["closedFolders"] == json!(["Out 2"]));
        r.undo();
        let s = r.until("folder back", |s| s.at("In/c.xml").is_some() && !s.loading);
        assert_eq!((&s.mine()["folders"], r.files()), (&json!(["In"]), vec!["In/c.xml".to_string(), "a.xml".into(), "b.xml".into()]));
        assert_eq!(r.tool()["byGame"], was["byGame"]);
        assert!(r.app.faults.lock().unwrap().is_empty());
    }
}

/// The Toolkit warns of it, with no window open.
#[test]
fn the_one_in_use_is_not_there() {
    for g in GAMES {
        let r = three("lost", g, json!({ "activeBuild": "lost.xml" }));
        let s = r.until("why", |s| s.unread.is_some());
        assert!(s.in_use.is_none());
        r.act(Do::Use("a.xml".into()));
        r.until("another", |s| s.in_use.is_some() && s.unread.is_none());
    }
}

#[test]
fn builds_go_and_come_back() {
    for g in GAMES {
        let r = three("gone", g, json!({ "activeBuild": "b.xml", "pinned": ["a.xml", "b.xml"], "buildOrder": ["b.xml", "In/c.xml", "a.xml"], "sortBy": "manual" }));
        let was = r.tool();
        assert_eq!(rels(&r.h.state().unwrap()), ["b.xml", "In/c.xml", "a.xml"]);
        r.act(Do::Pick(Some("a.xml".into())));
        r.act(Do::Tree(vec![Change::Remove(vec![r.id("a.xml"), r.id("b.xml")])]));
        let s = r.said("Moved 2 builds to the Recycle Bin");
        assert_eq!((r.files(), r.app.desk.bin.lock().unwrap().len(), s.active(), s.picked.is_none()), (vec!["In/c.xml".to_string()], 2, None, true));
        r.undo();
        let s = r.until("all back", |s| s.builds.len() == 3 && !s.loading);
        assert_eq!((r.tool(), s.active()), (was, Some("b.xml")));
        // A copy is looked at, and its name is typed.
        r.act(Do::Copy("a.xml".into()));
        let s = r.until("a copy", |s| s.rename.is_some());
        let copy = s.build(s.rename.unwrap().1).unwrap().e.rel_path.clone();
        assert_eq!((s.picked.as_ref().unwrap().0.clone(), s.builds.len()), (copy.clone(), 4));
        // One that went without being told: what's wrong is said.
        std::fs::remove_file(r.app.dir.join("builds").join(&copy)).unwrap();
        r.act(Do::Pick(None));
        r.act(Do::Pick(Some(copy.clone())));
        r.until("unread", |s| matches!(&s.picked, Some((_, Look::Unread(_)))));
        r.act(Do::Refresh { anew: false });
        r.until("three", |s| s.builds.len() == 3);
        // What isn't a build isn't taken.
        r.act(Do::Import("nonsense".into()));
        r.until("refused", |s| matches!(&s.imported, (1, Some(Err(_)))) && !s.importing);
    }
}

#[test]
fn it_opens_on_the_one_in_use_and_follows_your_character() {
    for g in GAMES {
        let r = run("follow", g, &[("a.xml", 0), ("Karui leveling.xml", 1), ("Live/Karui.xml", 2)], json!({ "activeBuild": "a.xml" }), json!({ "charName": "", "level": 5, "act": 1, "className": "" }));
        r.act(Do::Refresh { anew: true });
        let s = r.until("open", |s| s.open().is_some());
        assert!(std::sync::Arc::ptr_eq(s.open().unwrap(), s.in_use.as_ref().unwrap()));
        assert!(s.note.is_none());
        let me = |r: &Run, name: &str, level: i64| r.set(|s| { let c = &mut s["widgets"][1]; let st = if two(g) { &mut c["poe2"]["state"] } else { &mut c["state"] }; st["charName"] = name.into(); st["level"] = level.into(); });
        me(&r, "Karui", 6);
        let s = r.said("Now using Karui leveling for Karui");
        assert!(s.note.as_ref().unwrap().over_game);
        assert_eq!((s.active(), &s.mine()["followChars"]["Karui"]), (Some("Karui leveling.xml"), &json!("Karui leveling.xml")));
        r.undo();
        r.until("mine again", |s| s.active() == Some("a.xml") && s.mine()["followOff"] == json!(["Karui"]));
        // Stopped: neither a new list nor a level brings it back.
        r.act(Do::Refresh { anew: false });
        me(&r, "Karui", 7);
        r.until("level 7", |s| s.me.level == Some(7) && !s.loading);
        assert_eq!(r.tool()["activeBuild"], "a.xml");
        r.act(Do::Follow("Live/Karui.xml".into(), true));
        r.until("by hand", |s| s.active() == Some("Live/Karui.xml") && s.mine()["followOff"] == json!([]));
        // Short names are in everything.
        me(&r, "a", 8);
        r.until("a", |s| s.me.name == "a");
        assert_eq!(r.tool()["activeBuild"], "Live/Karui.xml");
    }
}

#[test]
fn what_is_shown_of_a_build() {
    for g in GAMES {
        let all = xmls(g);
        // The one with the most sets.
        let sets = (0..all.len()).max_by_key(|i| all[*i].matches("<SkillSet ").count()).unwrap();
        let r = run("shown", g, &[("sets.xml", sets), ("trees.xml", 0)], json!({ "activeBuild": "trees.xml" }), json!({ "charName": "Me", "level": 12, "act": 1, "className": "", "gemsGot": ["Cleave"] }));
        let s = r.until("the next tree's names", |s| s.in_use.as_ref().is_some_and(|o| o.next.tree.as_ref().is_some_and(|t| t.1.is_some())) && s.passives.is_some());
        let o = s.in_use.clone().unwrap();
        println!("{g:?} next {:?} +{}", o.next.title(), o.next.tree.as_ref().unwrap().1.as_ref().unwrap().added);
        r.act(Do::Pick(Some("sets.xml".into())));
        let s = r.until("open", |s| s.open().is_some_and(|o| !o.gems.is_empty()));
        let o = s.open().unwrap();
        assert_eq!(matches!(o.gems, GemList::Cuts(_)), two(g));
        // A set by hand, for every window.
        let titles: Vec<String> = o.d.skill_sets.iter().filter(|x| !x.divider).map(|x| x.title.clone()).collect();
        let last = titles.last().unwrap().clone();
        r.act(Do::SetPick("sets.xml".into(), Pick { skills: Some(last.clone()), gear: None }));
        r.until("the last set", |s| s.open().is_some_and(|o| o.loadout().skills.unwrap().item.title == last));
        r.act(Do::SetPick("sets.xml".into(), Pick::default()));
        r.until("by level", |s| s.mine()["loadouts"] == json!({}));
        r.act(Do::Got("Cleave".into()));
        r.act(Do::Got("Arc".into()));
        r.until("ticked", |s| s.got.as_ref().is_some_and(|g| g.contains("Arc") && !g.contains("Cleave")));
        // What it costs, only while it's on screen.
        assert!(r.h.state().unwrap().costs.is_none());
        r.act(Do::Want { costs: true, character: false, tree: false });
        r.until("costs", |s| s.costs.as_ref().is_some_and(|c| !c.is_empty()));
        r.act(Do::Want { costs: false, character: false, tree: false });
        r.until("no costs", |s| s.costs.is_none());
        r.act(Do::Notes { poe2: two(g), rel: "sets.xml".into(), text: "buy a ring".into() });
        r.act(Do::Set("nextFolded", true.into()));
        r.until("notes", |s| s.mine()["myNotes"]["sets.xml"] == "buy a ring" && s.tool["nextFolded"] == true);
    }
}

#[test]
fn your_character_beside_it() {
    // PoE 1: from pathofexile.com, once you're signed in.
    let r = three("me1", Game::Poe1, json!({ "activeBuild": "a.xml" }));
    let read = reads().remove(0);
    *r.app.character.lock().unwrap() = json!({ "snapshot": read, "error": null, "pending": false });
    r.act(Do::ReadCharacter);
    r.act(Do::Want { costs: false, character: true, tree: false });
    r.act(Do::Pick(Some("b.xml".into())));
    r.until("open", |s| s.open().is_some());
    assert!(r.h.state().unwrap().character.read.is_none());
    r.all.told("personal", &json!({ "on": true, "signedIn": true }));
    let s = r.until("compared", |s| s.character.against.as_ref().is_some_and(|a| a.defences.is_some()));
    assert!(s.character.tree.is_some() && s.character.gems.is_some());
    // It's a build of its own too, never the one picked.
    let live = woke_pob::live_path(read["character"]["name"].as_str().unwrap());
    let s = r.until("saved", |s| s.at(&live).is_some());
    assert_eq!((s.active(), s.picked.as_ref().unwrap().0.as_str()), (Some("a.xml"), "b.xml"));
    assert_eq!(r.app.asked.lock().unwrap().iter().filter(|a| a.0 == "pob-live-save").count(), 1);
    r.all.told("personal", &json!({ "on": true, "signedIn": false }));
    r.until("signed out", |s| s.character.read.is_none() && s.character.against.is_none());

    // PoE 2: what PoB imported from the character you play.
    let all = xmls(Game::Poe2);
    let i = all.iter().position(|x| x.contains("lastCharacterHash"));
    println!("an import among the builds: {i:?}");
    let r = three("me2", Game::Poe2, json!({}));
    let hash = woke_builds::character::sha1_hex("Monkey");
    let file = r.app.dir.join("builds/a.xml");
    let xml = std::fs::read_to_string(&file).unwrap();
    let start = xml.find("<Build ").unwrap();
    std::fs::write(&file, format!("{}<Import lastCharacterHash=\"{hash}\"/>{}", &xml[..start], &xml[start..])).unwrap();
    r.set(|s| s["widgets"][1]["poe2"]["state"]["charName"] = "Monkey".into());
    r.act(Do::Want { costs: false, character: true, tree: false });
    r.act(Do::Pick(Some("b.xml".into())));
    r.act(Do::ReadCharacter);
    let s = r.until("compared", |s| s.character.against.is_some());
    assert_eq!((s.character.import.as_ref().unwrap().rel.as_str(), s.character.pending, s.character.tree.is_some()), ("a.xml", false, true));
    r.act(Do::Pick(Some("a.xml".into())));
    r.until("itself", |s| s.open().is_some_and(|o| o.rel == "a.xml") && s.character.against.is_none());
}

#[test]
fn the_other_game_has_its_own() {
    for g in GAMES {
        let r = three("other", g, json!({ "activeBuild": "a.xml" }));
        r.act(Do::Pick(Some("a.xml".into())));
        r.until("open", |s| s.open().is_some());
        let theirs = r.app.dir.join("theirs");
        std::fs::create_dir_all(&theirs).unwrap();
        let other = if two(g) { Game::Poe1 } else { Game::Poe2 };
        std::fs::write(theirs.join("theirs.xml"), &xmls(other)[0]).unwrap();
        let was = r.tool();
        r.all.played(woke_feature::Played::new(other, "Mirage"));
        let s = r.until("theirs", |s| s.poe2 == two(other) && !s.loading && s.in_use.is_some());
        assert_eq!((rels(&s), s.picked.is_none(), s.active()), (vec!["theirs.xml"], true, Some("theirs.xml")));
        r.act(Do::Pin("theirs.xml".into()));
        r.until("pinned", |s| s.pinned("theirs.xml"));
        let mut now = r.tool();
        let key = if two(g) { "poe1" } else { "poe2" };
        assert_eq!(now["byGame"][key]["pinned"], json!(["theirs.xml"]));
        now["byGame"][key] = was["byGame"][key].clone();
        assert_eq!(now, was);
    }
}

#[test]
fn your_pick_stays_and_late_notes_find_their_game() {
    for g in GAMES {
        // Linked to one, and another was picked: a start or the other game and back is no new character.
        let r = run("stays", g, &[("a.xml", 0), ("b.xml", 1)], json!({ "activeBuild": "b.xml", "followChars": { "Karui": "a.xml" } }), json!({ "charName": "Karui", "level": 5, "act": 1, "className": "" }));
        r.until("open", |s| s.in_use.is_some() && s.me.name == "Karui");
        let other = if two(g) { Game::Poe1 } else { Game::Poe2 };
        r.all.played(woke_feature::Played::new(other, "Mirage"));
        r.until("the other game", |s| s.poe2 != two(g) && !s.loading);
        r.act(Do::Notes { poe2: two(g), rel: "a.xml".into(), text: "typed before".into() });
        r.all.played(woke_feature::Played::new(g, "Mirage"));
        let s = r.until("back", |s| s.poe2 == two(g) && !s.loading && s.in_use.is_some());
        assert_eq!((s.active(), &s.mine()["myNotes"], s.note.is_none()), (Some("b.xml"), &json!({ "a.xml": "typed before" }), true));
        // Path of Building saved the one in use: the overlay's opening has it read again.
        let file = r.app.dir.join("builds/b.xml");
        std::fs::write(&file, std::fs::read_to_string(&file).unwrap().replacen(" level=\"", " level=\"1", 1)).unwrap();
        let was = s.in_use.as_ref().unwrap().d.summary.level;
        r.all.told(woke_feature::topics::OVERLAY, &json!(true));
        r.until("read again", |s| s.in_use.as_ref().is_some_and(|o| o.d.summary.level != was));
    }
}
