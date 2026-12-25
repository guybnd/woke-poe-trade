//! How long the builds window takes, on forty real builds: `builds_speed [poe1|poe2]`. On
//! Linux, off screen. For each thing you do: when the window has it, and how long its own
//! thread drew for that (without the graphics card). Off screen, work of other threads
//! (pictures read, the tree painted) runs on this one too, so "there" is the worst case.
//! testing/perf/builds-speed.spec.ts times today's, with the same steps on the same builds.
#[cfg(target_os = "linux")]
#[path = "../tests/made/mod.rs"]
mod made;
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
mod linux {
use super::{made, stage};
use made::{public, two};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_builds::feature::{Do, KIND, Shown};
use woke_builds::ui::BuildsWindow;
use woke_settings::Game;

struct Play { r: stage::Run, m: made::Run, tag: &'static str }
impl Play {
    fn time(&mut self, name: &str, click: &str, go: impl FnOnce(&mut Self), done: impl Fn(&Shown) -> bool, there: &str) {
        std::thread::sleep(Duration::from_millis(150));
        self.r.settle();
        let at = (!click.is_empty()).then(|| self.r.at(click).center());
        let start = Instant::now();
        let (mut longest, mut draws, mut n) = (Duration::ZERO, Duration::ZERO, 0);
        match at { Some(p) => self.r.left(p), None => go(self) }
        loop {
            let ready = self.m.h.state().is_some_and(|s| done(&s));
            let (drawn, took) = self.r.once(there);
            (longest, draws, n) = (longest.max(took), draws + took, n + 1);
            if ready && (drawn || there.is_empty()) { break }
            assert!(start.elapsed() < Duration::from_secs(20), "{name}");
            std::thread::sleep(Duration::from_millis(1));
            self.r.with(|_, _, _| ());
        }
        let ms = |d: Duration| d.as_secs_f64() * 1000.;
        println!("{} {name:<22} there {:7.1}  drawing {:6.1} in {n}, longest {:6.1}", self.tag, ms(start.elapsed()), ms(draws), ms(longest));
    }
}

pub fn main() {
    let only = std::env::args().nth(1);
    let icons = public().join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public());
    woke_ui::parts::passive::set(woke_panel::item_tip::passive_tip);
    for game in [Game::Poe1, Game::Poe2] {
        let (poe2, tag) = (two(game), if two(game) { "poe2" } else { "poe1" });
        if only.as_deref().is_some_and(|o| o != tag) { continue }
        // The first of them is put in front by the tests.
        let names: Vec<String> = (0..40).map(|i| format!("Build {i:02}.xml")).collect();
        let files: Vec<(&str, usize)> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i + 1)).collect();
        let m = made::run("speed", game, &files, json!({}), json!({ "charName": "", "level": 1, "act": 1, "className": "", "gemsGot": [] }));
        let mut entry = <BuildsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 5, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        let h = m.h.clone();
        let r = stage::Run::new(std::env::temp_dir().join("builds-speed"), tag, poe2, (1920., 1080.), vec![entry], move |a| a.add(move |at, w, cx| BuildsWindow::new(at, h.clone(), None, w, cx)));
        let mut p = Play { r, m, tag };
        // The app has it before any window opens.
        let data = Arc::new(woke_core::GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        p.r.with(|s, _, cx| s.all.update(cx, |a, cx| a.use_data(Some(data), cx)));
        p.time("open, first time", "", |p| p.r.open_now(0, None), |s| s.builds.len() == 40, "Build 39");
        for (round, i) in [("first", 0), ("again", 11), ("back", 0)] {
            let rel = names[i].clone();
            let rel2 = rel.clone();
            p.time(&format!("a build, {round}"), "", move |p| p.m.h.act(Do::Pick(Some(rel))), move |s| s.open().is_some_and(|o| o.rel == rel2), "detail-body");
        }
        p.time("gear", "Gear", |_| (), |_| true, "gear");
        p.time("tree, first time", "open-tree", |_| (), |s| s.passives.is_some(), "tree-map");
        p.time("tree closed", "tree-close", |_| (), |_| true, "gear");
        p.time("tree again", "open-tree", |_| (), |_| true, "tree-map");
        // The first picture of the tree by itself: in the app the window shows without it until then.
        let s = p.m.h.state().unwrap();
        let (tree, passives) = (s.open().unwrap().trees()[0].clone(), s.passives.clone().unwrap());
        let map = woke_builds::map::Map::new(&passives, &tree, None, "");
        let a = map.area();
        let (w, h) = (1916., 1540.);
        let zoom = (w / a.w).min(h / a.h);
        let view = woke_builds::passives::View { zoom, ox: w / 2. - (a.x + a.w / 2.) * zoom, oy: h / 2. - (a.y + a.h / 2.) * zoom };
        let art = woke_builds::paint::Kept::default();
        for name in ["read and painted", "painted again"] {
            let t = Instant::now();
            art.with(&passives, woke_ui::art::fetched, |a| woke_builds::paint::paint(&map, a, view, (w as u32, h as u32), 1., None).unwrap());
            println!("{tag} tree picture, {name}: {:.1}", t.elapsed().as_secs_f64() * 1000.);
        }
        while p.r.back(5) { p.r.settle() }
        p.time("open again", "", |p| p.r.open_now(0, None), |s| s.builds.len() == 40, "Build 39");
        std::mem::forget(p);
    }
    std::process::exit(0);
}
}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(not(target_os = "linux"))]
fn main() {}
