//! A whole price check on the live trade site, signed out: copied item text in,
//! the app's own window with real listings out, drawn off screen.
//! `live_check <out folder> <poe1|poe2> <item text file>...`
//! At most six items a run, 15 seconds apart, and nothing more after a refusal.
use gpui::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, parse};
use woke_net::client::{SystemClock, user_agent};
use woke_net::http::{Request, Response, Transport, WinHttp};
use woke_net::prices::store::Prices;
use woke_net::trade::leagues::{Leagues, Saved};
use woke_net::{Client, ClientOptions};
use woke_panel::{Kit, Market, Panel};
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;

/// The real site, with what went over the wire kept beside the pictures.
struct Watched { http: WinHttp, out: PathBuf, now: Arc<Mutex<String>>, count: AtomicUsize, refused: Arc<AtomicBool>, last: Arc<Mutex<Instant>>, began: Instant }
impl Transport for Watched {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let trade = req.host.ends_with("pathofexile.com") && req.path.contains("/api/trade");
        if trade && self.refused.load(Ordering::SeqCst) { return Err("the site refused: nothing more is sent".into()) }
        let sent = Instant::now();
        let answer = self.http.send(req);
        *self.last.lock().unwrap() = Instant::now();
        let answer = answer?;
        if trade {
            let n = self.count.fetch_add(1, Ordering::SeqCst);
            let item = self.now.lock().unwrap().clone();
            println!("  {:.1}s, took {} ms: {} {}: {}, {} bytes", self.began.elapsed().as_secs_f32(), sent.elapsed().as_millis(), item, req.path.split('?').next().unwrap_or("").chars().take(60).collect::<String>(), answer.status, answer.body.len());
            let _ = std::fs::write(self.out.join(format!("{item}-{n}.json")), &answer.body);
            if let Some(b) = &req.body { let _ = std::fs::write(self.out.join(format!("{item}-{n}-asked.json")), b); }
            if answer.status != 200 || !answer.body.trim_ascii_start().starts_with(b"{") { self.refused.store(true, Ordering::SeqCst) }
        }
        Ok(answer)
    }
}

struct Stage(Option<Entity<Panel>>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().bg(rgb(0x203040)).children(self.0.clone()) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, poe2) = (PathBuf::from(&args[1]), args[2] == "poe2");
    let items: Vec<PathBuf> = args[3..].iter().take(6).map(PathBuf::from).collect();
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    woke_panel::item_tip::set_data_root(public.clone());
    let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
    let data = Arc::new(GameData::load(&public, game).unwrap());
    let (now, refused) = (Arc::new(Mutex::new(String::new())), Arc::new(AtomicBool::new(false)));
    let last = Arc::new(Mutex::new(Instant::now()));
    let site = Watched { http: WinHttp::new(&user_agent()).unwrap(), out: out.clone(), now: now.clone(), count: AtomicUsize::new(0), refused: refused.clone(), last: last.clone(), began: Instant::now() };
    let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(site), Box::new(SystemClock::default()));
    let mut leagues = Leagues::new(poe2, Saved::default());
    leagues.loaded(client.leagues().wait(), client.now(), 0.0);
    let league = leagues.selected().expect("a league").to_string();
    println!("{} league {league}", args[2]);
    let kept = out.join("kept");
    let prices = Prices::new(&client, kept.clone(), public.join("data"), || {});
    let market = Market { client, prices: Arc::new(prices) };
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(woke_panel::WIDTH), px(1200.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for (i, file) in items.iter().enumerate() {
                if refused.load(Ordering::SeqCst) { println!("refused: stopping"); break }
                if i > 0 { cx.background_executor().timer(Duration::from_secs(15)).await }
                let name = file.file_stem().unwrap().to_string_lossy().into_owned();
                *now.lock().unwrap() = name.clone();
                let text = std::fs::read_to_string(file).unwrap();
                win.update(cx, |view, w, cx| {
                    let tables = Tables::load(&public.join("data"), game).unwrap();
                    let kit = Arc::new(Kit::new(data.clone(), tables, &public.join("data"), &kept.join("kit")));
                    let item = parse(&data, &text).unwrap_or_else(|e| panic!("{name}: {}", e.as_str()));
                    let presets = create_presets(&data, &kit.tables, &item, &Options::new(&league)).unwrap();
                    let panel = cx.new(|cx| Panel::new(kit, Check { item: Arc::new(item), presets }, league.clone(), cx).with_market(market.clone()));
                    panel.update(cx, |p, cx| p.search(false, false, cx));
                    view.downcast::<Stage>().unwrap().update(cx, |s, cx| { s.0 = Some(panel); cx.notify() });
                    w.refresh();
                }).unwrap();
                // Until the site has been quiet for 7 seconds: the first page waits up to 5 for its turn.
                let asked = Instant::now();
                *last.lock().unwrap() = asked;
                while asked.elapsed().as_secs() < 60 && last.lock().unwrap().elapsed().as_secs() < 7 || asked.elapsed().as_secs() < 14 {
                    cx.background_executor().timer(Duration::from_millis(500)).await;
                }
                for _ in 0..2 {
                    cx.background_executor().timer(Duration::from_millis(400)).await;
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                }
                win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap().save(out.join(format!("{name}.png"))).unwrap();
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
