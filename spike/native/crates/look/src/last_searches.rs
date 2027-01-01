//! The toolbar's icon of your last searches, and the price check that grows out of it: click a line of its card.
//! `WOKE_SLOW_MOVES=20` before the command shows it on its way.
use crate::Ask;
use gpui::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use woke_dock::play::tools::past::{ID, SHOWN};
use woke_dock::play::{Play, PlayEvent};
use woke_panel::past::{read_all, read_one, sample};
use woke_panel::{Kit, Panel};
use woke_ui::parts::moves;

struct Stage { play: Entity<Play>, open: Option<(Entity<Panel>, Moving)>, count: usize, _heard: Subscription }
impl Render for Stage {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window = |p: &Entity<Panel>| div().absolute().top_0().right(px(300.)).w(px(woke_panel::WIDTH)).h(px(860.)).child(p.clone());
        let all = self.open.iter().map(|(p, m)| moves::part(0, window(p)).moving(Some(m.clone()), self.count).goes(moves::shuts)).collect();
        div().size_full().relative().children(moves::come_and_go("windows", all, w, cx)).child(self.play.clone())
    }
}

pub fn view(ask: &Ask, window: &mut Window, cx: &mut App) -> AnyView {
    let (data, dir) = (ask.data(), ask.public.join("data"));
    let read = |name: &str| std::fs::read_to_string(ask.public.join("../../testing/fixtures").join(name)).unwrap();
    let texts: Vec<String> = if ask.poe2 { ["poe2/RareRingResLife.txt", "poe2/BowThreeAugments.txt", "poe2/RareMap.txt", "poe2/HighDamageRareItem.txt", "poe2/UniqueItem.txt"] } else { ["items/rare-sword-ele-chaos.txt", "items/rare-body-armour-tiers.txt", "items/map-rare-t16.txt", "items/rare-body-armour-es.txt", "items/unique-headhunter.txt"] }.map(read).into();
    let tables = woke_price::tables::Tables::load(&dir, ask.game()).unwrap();
    woke_ui::parts::item::set(Some(Rc::new(woke_panel::Names { data: data.clone(), league: "Standard".into() })));
    let kit = Arc::new(Kit::new(data, tables, &dir, &ask.kept));
    let (shelf, market) = (sample::shelf(), sample::market(&kit, &ask.kept, &dir));
    sample::fill(&kit, &shelf, &texts);
    let game = if ask.poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
    let mut s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
    s.value["woke"]["setupDone"] = true.into();
    let poe2 = ask.poe2;
    cx.new(|cx: &mut Context<Stage>| {
        let play = cx.new(|cx| {
            let mut p = Play::new(Rc::new(RefCell::new(s)), woke_panel::chart::local(0.) / 60_000., cx);
            p.state(true, true, false, cx);
            p.from_page(serde_json::json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "icon": "fas fa-comments-dollar", "badge": "2" }, { "id": "boss-runs", "title": "Boss Runs", "show": true, "icon": "fas fa-skull" }] }), cx);
            let last: Vec<_> = read_all(&shelf, poe2).into_iter().rev().take(SHOWN).collect();
            p.tell(ID, "kept", &serde_json::to_value(last).unwrap(), cx);
            p
        });
        let _heard = cx.subscribe_in(&play, window, move |this: &mut Stage, play, e: &PlayEvent, w, cx| if let PlayEvent::Past { ts, .. } = e {
            let from = play.read(cx).icon_at(ID).map_or_else(|| w.mouse_position(), |b| b.center());
            let Some(past) = read_all(&shelf, poe2).into_iter().find(|e| e.ts == *ts).and_then(|e| read_one(&kit, &shelf, e)) else { return };
            this.count += 1;
            this.open = Some((sample::Beside::opened(&kit, &shelf, &market, &past, cx), moves::grows(from)));
            cx.notify();
        });
        Stage { play, open: None, count: 0, _heard }
    }).into()
}
