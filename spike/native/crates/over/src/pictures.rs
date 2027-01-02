//! The marks' pictures, one a line in ../pictures.txt: `node tools/check.mjs` draws them (crates/pictures).
use crate::{Over, Sources};
use core::prelude::v1::test;
use gpui::{Context, Entity, RenderImage, Window, div, img, prelude::*};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use woke_net::prices::{book::PriceBook, poe2};
use woke_pictures::Shot;
use woke_settings::{Book, Game, Settings};

struct Stage { game: Arc<RenderImage>, over: Entity<Over> }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().relative().child(img(self.game.clone()).absolute().top_0().left_0().size_full()).child(self.over.clone()) }
}

#[test]
#[ignore = "draws pictures: node tools/check.mjs"]
fn draw() {
    let at = woke_pictures::places();
    let blocks: Vec<String> = ["Currency", "Essences"].iter().map(|t| {
        let feed: Value = serde_json::from_slice(&std::fs::read(at.fixtures.join(format!("poe2-ninja/{t}.json"))).unwrap()).unwrap();
        let mut rows = poe2::exchange_rows(t, &feed).unwrap();
        // The two are of different leagues: a Vaal Orb as dear as in the essences' own.
        let exalt = rows.iter().find(|r| r.name == "Exalted Orb").map(|r| r.chaos);
        for r in rows.iter_mut().filter(|r| r.name == "Vaal Orb") { r.chaos = 3.9 * exalt.unwrap() }
        // Made-up prices for a boss's drops, in exalts.
        if *t == "Currency" && let Some(like) = rows.first().cloned() {
            rows.extend([("Medved's Crest of the Circle", 0.2), ("Verisium", 0.03), ("Vestige of Darkness", 2.)].map(|(name, ex)| { let mut r = like.clone(); (r.name, r.chaos) = (name.into(), ex * exalt.unwrap()); r }));
        }
        poe2::dense_block(t, &rows, |_| vec![], false)
    }).collect();
    let book = Arc::new(PriceBook::read(format!("{{\"currencyOverviews\":[{}],\"itemOverviews\":[]}}", blocks.join(",")), "Standard", true, 1.).unwrap());
    let icons: Rc<HashMap<String, String>> = Rc::new(std::fs::read_to_string(at.public.join("data/poe2/en/items.ndjson")).unwrap_or_default().lines()
        .filter_map(|l| { let v: Value = serde_json::from_str(l).ok()?; Some((v["refName"].as_str()?.into(), v["icon"].as_str()?.into())) }).collect());
    let ocr = woke_screen::Ocr::from(at.public.join("data/ocr/poe.traineddata"));
    let shots = include_str!("../pictures.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split(" | ").collect::<Vec<_>>()).filter(|l| at.wants(l[0])).map(|l| {
        let file = std::fs::read(at.fixtures.join(format!("screens/{}.png", l[1]))).unwrap();
        let screen = woke_screen::picture::decode(&file, u64::MAX).unwrap();
        let held: Vec<&str> = l.get(2).map_or(vec![], |l| l.split(", ").collect());
        let look = woke_screen::tooltip::Look { cursor: (0, 0), instant: true, origin: (0, 0), ref_h: screen.h, whole: false, stable: None, last_read: None };
        let data = if l[0].starts_with("over-p2-boss") {
            let look = woke_screen::tooltip::Look { cursor: (screen.w / 2, screen.h * 48 / 100), ..look };
            let mut data = woke_screen::scan::others(&screen, &look, &|lines| ocr.lines(lines).unwrap()).data.unwrap();
            if let [map] = held[..] { data["title"] = map.into() }
            data
        } else { woke_screen::scan::labels(&screen, &look, &|lines| {
            let mut names = held.iter();
            // A picture from PoE 2 itself keeps its names.
            ocr.lines(lines).unwrap().into_iter().map(|t| if !held.is_empty() && crate::rules::essence::match_line(&t).is_some() { names.next().copied().unwrap_or_default().to_owned() } else { t }).collect()
        }).unwrap().data.unwrap() };
        let mut game = image::load_from_memory(&file).unwrap().into_rgba8();
        for p in game.chunks_exact_mut(4) { p.swap(0, 2) }
        let (book, icons) = (book.clone(), icons.clone());
        Shot { name: l[0].into(), size: (screen.w as f32, screen.h as f32), open: Box::new(move |_, cx| {
            let from = Sources {
                ask: Arc::new(|_, _| None), settings: Rc::new(RefCell::new(Settings::new(Game::Poe2, Book::of(Game::Poe2).default.clone()))),
                book: Rc::new(move || Some(book.clone())), unid: Rc::new(|n| Some((2100., n.len() % 2 == 0))), unit: Rc::new(Default::default), tip: Rc::new(|_| None), icon: Rc::new(move |n| icons.get(n).map(|i| i.clone().into())), marks: Arc::default(), file: Arc::new(|_| None),
            };
            let over = cx.new(|cx| Over::new(from, cx));
            over.update(cx, |o, cx| for data in [json!({ "type": "state", "running": true }), json!({ "type": "reading", "reading": { "data": data } })] { o.heard(&json!({ "topic": "runeshape-scan", "data": data }), cx); });
            let stage = cx.new(|_| Stage { game: Arc::new(RenderImage::new(vec![image::Frame::new(game)])), over });
            (stage.into(), Box::new(|_, _| ()))
        }) }
    }).collect();
    woke_pictures::draw(at, shots);
}
