//! The loot filter's part of the app: its window over the game, prices for it,
//! and the saved filter kept up with them. Nothing here loads before the
//! window is first opened, but for a saved filter's rewrite when prices change.
//!
//! `woke-app loot <poe1|poe2> [--offline]` opens the editor in a window of its
//! own, without a game; `--time` keeps it unseen, prints how long and how much
//! memory opening takes, and ends.
use crate::paths;
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::*;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_filter_ui as ui;
use woke_filter_ui::{Disk, Editor, EditorEvent, Filter};
use woke_loot::Str;
use woke_loot::clusters::ClusterPrice;
use woke_loot::compose::{LeagueStart, league_start};
use woke_loot::economy::Price;
use woke_loot::tuning::Game as LootGame;
use woke_net::prices::book::PriceBook;
use woke_net::prices::clusters::Clusters;

pub fn game_of(g: Game) -> LootGame { if g == Game::Poe2 { LootGame::Poe2 } else { LootGame::Poe1 } }

/// What a filter needs of the price book. Reads a table, so off the window's
/// thread. Asks for PoE 1's cluster jewel prices when they're due: they come later.
pub fn market_of(book: &PriceBook, clusters: Option<&Clusters>, league: &str, started: Option<f64>) -> ui::Market {
    let mut out = ui::Market { league: league.into(), at: book.updated_at, ..Default::default() };
    if book.is_empty() { return out }
    let now = ui::store::now();
    let snap = if book.poe2 { woke_loot::ninja::snapshot2(book) } else {
        woke_loot::ninja::snapshot(book, priced(clusters, league), &day1(league, started, now))
    };
    let game = if book.poe2 { LootGame::Poe2 } else { LootGame::Poe1 };
    out.start = league_start(game, &LeagueStart { league, started_at: started, now, off_in: None, settled_in: None }, &snap.items)
        .map(|cap| (cap, ((started.unwrap_or(now) + 3. * 86_400_000. - now) / 86_400_000.).ceil().max(1.) as u32));
    out.prices = Some(Arc::new(snap));
    out.book = Some(Arc::new(book.clone()));
    out
}
fn priced(clusters: Option<&Clusters>, league: &str) -> Vec<ClusterPrice> {
    clusters.and_then(|c| c.page(league)).and_then(|page| woke_loot::ninja::cluster_page(&page).ok()).unwrap_or_default()
}
/// Last league's first days, for what has no price yet in a new league's first week.
fn day1(league: &str, started: Option<f64>, now: f64) -> Vec<Price> {
    #[derive(serde::Deserialize)]
    struct Meta { league: String }
    let meta = include_str!("../../../../../renderer/src/web/woke/loot-filter/day1-prices.meta.json");
    let from = serde_json::from_str::<Meta>(meta).map(|m| m.league).unwrap_or_default();
    if !woke_loot::economy::day1_applies(league, &from, started, now) { return vec![] }
    #[derive(serde::Deserialize)]
    struct Table { items: Vec<(Str, Str, Str, f64)> }
    let table = include_str!("../../../../../renderer/src/web/woke/loot-filter/day1-prices.json");
    serde_json::from_str::<Table>(table).map(|t| t.items.into_iter().map(|(kind, name, variant, chaos)| Price { kind, name, variant, chaos, ..Price::default() }).collect()).unwrap_or_default()
}

/// Where filters are written: the game's folder or the one named in Settings, and
/// the app's own when this isn't the app at play. In a test the game's folder is
/// one in a made-up home (crates/home), or the app stops.
pub fn disk(game: Game, named: Option<&str>) -> Disk {
    let (kept, own) = (paths::kept(), game_of(game));
    if !in_game() { return Disk::new(&kept, own) }
    let two = if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 };
    let disk = Disk::for_game(&kept, own, woke_setup::windows::places().documents.join("My Games").join(woke_setup::game::folder(two)));
    if named.is_some() { disk.in_folder(named) } else { disk }
}
pub fn editor(filter: Entity<Filter>, window: &mut Window, cx: &mut App) -> Entity<Editor> {
    cx.new(|cx| Editor::new(filter, reload(), window, cx))
}
/// The Alt+F card, with the editor's own reload.
pub fn card(filter: Entity<Filter>, cx: &mut App) -> Entity<ui::ItemCard> {
    cx.new(|cx| ui::ItemCard::new(filter, reload(), cx))
}
pub fn filter(public: PathBuf, disk: Disk, game: Game, data: Option<Arc<GameData>>, cx: &mut App) -> Entity<Filter> {
    ui::app_version(env!("CARGO_PKG_VERSION"));
    Filter::open(public, disk, game_of(game), data, Default::default(), cx)
}
/// Our filters lie in PoE's own folder, so the game can load them. Only for the app
/// that plays over the game: `loot`, `draw`, `bench` and unit tests keep theirs in
/// the app's own, where the game never looks, and show none of its buttons.
static PLAYS: AtomicBool = AtomicBool::new(false);
pub fn plays() { PLAYS.store(true, Ordering::Relaxed) }
pub fn in_game() -> bool { PLAYS.load(Ordering::Relaxed) }
pub fn reload_line(file: &str) -> String { format!("/itemfilter {}", file.strip_suffix(".filter").unwrap_or(file)) }
/// Types it in the game's chat, once a click. What the file holds goes with it: one
/// saved again is reloaded however soon that follows.
pub fn reload() -> Option<ui::Reload> {
    in_game().then(|| Rc::new(move |file: &Path, _: &mut App| {
        // Another filter of that name may lie in the player's real folder.
        if woke_made_up::TEST { return eprintln!("A test build types no /itemfilter: {}", file.display()) }
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut h = DefaultHasher::new();
        std::fs::read(file).unwrap_or_default().hash(&mut h);
        crate::platform::send_chat(&reload_line(&file.file_name().unwrap_or_default().to_string_lossy()), Some(h.finish().to_string()));
    }) as ui::Reload)
}

/// Memory this program uses now, in MB.
fn memory() -> f64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: a plain struct of the size given, for this process.
    unsafe { let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size); }
    m.PagefileUsage as f64 / 1048576.
}

struct Alone { editor: Entity<Editor>, _events: Subscription }
impl Render for Alone {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().key_context("Overlay").size_full().on_action(cx.listener(|this, _: &woke_panel::Escape, _, cx| if !this.editor.update(cx, |e, cx| e.back_out(cx)) { cx.quit() })).child(self.editor.clone())
            .children(woke_filter_ui::new_file::steps(self.editor.read(cx).filter(), cx).map(|s| div().absolute().top(gpui::relative(0.18)).left_0().right_0().flex().justify_center().child(s)))
    }
}

pub fn run(args: &[String]) {
    let game = if args.first().is_some_and(|a| a == "poe2") { Game::Poe2 } else { Game::Poe1 };
    let flag = |f: &str| args.iter().any(|a| a == f);
    let time = flag("--time");
    let offline = time || flag("--offline");
    gpui_platform::application().run(move |cx| {
        crate::overlay::start(offline, cx);
        woke_panel::item_tip::set_data_root(paths::data());
        cx.bind_keys([KeyBinding::new("escape", woke_panel::Escape, Some("Overlay"))]);
        let books = GameData::load(&paths::data(), game).ok().map(Arc::new);
        let (start, before) = (Instant::now(), memory());
        let full = size(px(ui::SIZE.0), px(ui::SIZE.1));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, full, cx)), titlebar: (!time).then(Default::default), focus: !time, show: !time,
            kind: if time { WindowKind::PopUp } else { WindowKind::Normal }, ..Default::default()
        }, move |w, cx| cx.new(|cx| {
            let filter = filter(paths::data(), disk(game, None), game, books, cx);
            let editor = editor(filter, w, cx);
            let events = cx.subscribe(&editor, |_, _, e, cx| if matches!(e, EditorEvent::Close) { cx.quit() });
            Alone { editor, _events: events }
        }));
        cx.spawn(async move |cx| {
            let Ok(win) = opening.await else { return };
            let Ok(filter) = win.update(cx, |a, _, cx| a.editor.read(cx).filter().clone()) else { return };
            let win: AnyWindowHandle = win.into();
            if time {
                let _ = win.update(cx, |_, w, cx| w.draw(cx).clear(cx));
                println!("loot: first frame {:.1} ms", ms(start.elapsed()));
                while !cx.update(|cx| { let f = filter.read(cx); f.built.is_some() || f.error.is_some() }) { cx.background_executor().timer(Duration::from_millis(2)).await }
                println!("loot: filter built {:.1} ms", ms(start.elapsed()));
                let t = Instant::now();
                let _ = win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) });
                println!("loot: page drawn in {:.1} ms; memory {:.0} MB before, {:.0} MB with it", ms(t.elapsed()), before, memory());
                return cx.update(|cx| cx.quit());
            }
            if offline { return }
            // Prices in the league a new player starts in, as over the game.
            let (tell, mut heard) = mpsc::unbounded();
            let told = tell.clone();
            let Ok(market) = crate::overlay::market(game == Game::Poe2, None, move || { let _ = tell.unbounded_send(()); }) else { return };
            let client = market.client.clone();
            let clusters = Clusters::new(&client, move || { let _ = told.unbounded_send(()); });
            let Ok(list) = cx.background_spawn(async move { client.leagues().wait() }).await else { return };
            let ids: Vec<String> = list.iter().map(|l| l.id.clone()).collect();
            let Some(league) = woke_net::trade::leagues::fallback(&ids, None) else { return };
            let started = list.iter().find(|l| l.id == league).and_then(|l| l.start_at);
            market.prices.play(&woke_settings::played::Played::new(crate::overlay::settings_game(game), &league));
            market.prices.want();
            while heard.next().await.is_some() {
                while heard.try_recv().is_ok() {}
                let (book, clusters, league) = (market.prices.book(), clusters.clone(), league.clone());
                let m = cx.background_spawn(async move { market_of(&book, Some(&clusters), &league, started) }).await;
                filter.update(cx, |f, cx| f.set_market(m, cx));
            }
        }).detach();
    });
}
fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

#[cfg(test)]
mod tests {
    use super::{Game, disk, paths, reload};
    /// Nothing but the app at play reaches the game's folder: not a test, and not `loot`, `draw` or `bench`.
    #[test]
    fn only_the_app_at_play_writes_into_the_game() {
        for g in [Game::Poe1, Game::Poe2] {
            for named in [None, Some(""), Some("C:\\Somewhere")] {
                let d = disk(g, named);
                assert!(!d.in_game() && d.filters().starts_with(paths::kept()), "{}", d.filters().display());
            }
        }
        assert!(reload().is_none());
        // `plays` is said once, right before the app itself runs.
        let main = include_str!("main.rs").replace('\r', "");
        assert_eq!(main.matches("loot::plays()").count(), 1);
        assert!(main.contains("if woke_home::is_test() || !tries { loot::plays() }\n    overlay::run(&args);"));
    }
}
