//! Draws a module's views into picture files, off screen and without the app: `node tools/check.mjs` asks for them.
//! In a module of its own, so that changing a view doesn't build the Windows side of the drawing again.
//! A module with pictures has a `pictures.txt` and a test `pictures::draw`, as crates/panel has.
use gpui::*;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;
use woke_net::art::Pictures;

/// What is done to a view once it stands: menus opened, words typed.
pub type After = Box<dyn FnOnce(&mut Window, &mut App)>;
pub struct Shot {
    pub name: String,
    pub size: (f32, f32),
    pub open: Box<dyn FnOnce(&mut Window, &mut App) -> (AnyView, After)>,
}

/// Where a test finds what the app is given by its installer.
pub struct Places { pub public: PathBuf, pub fixtures: PathBuf, assets: PathBuf, pub kept: PathBuf, out: PathBuf, only: Vec<String> }

/// `WOKE_PICTURES`: the folder they go to, then parts of the names of those that are wanted, a `|` between them.
pub fn places() -> Places {
    let said = std::env::var("WOKE_PICTURES").expect("node tools/check.mjs draws these: WOKE_PICTURES=<folder>|<part of a name>|...");
    let mut said = said.split('|').map(str::to_owned);
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let at = |var: &str, own: &str| std::env::var_os(var).map_or_else(|| native.join(own), PathBuf::from);
    let public = at("WOKE_NATIVE_DATA", "../../renderer/public");
    Places { fixtures: public.join("../../testing/fixtures"), public, assets: at("WOKE_NATIVE_ASSETS", "out/assets"), kept: at("WOKE_NATIVE_KEPT", "out/kept"), out: said.next().unwrap().into(), only: said.collect() }
}
impl Places {
    pub fn wants(&self, name: &str) -> bool { self.only.is_empty() || self.only.iter().any(|o| name.contains(o.as_str())) }
}

struct Shown(AnyView);
impl Render for Shown { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.0.clone() } }

/// Art being read now, and how much was asked for at all.
static READING: AtomicUsize = AtomicUsize::new(0);
static ASKED: AtomicUsize = AtomicUsize::new(0);
/// The player's own mouse may stand over a window nobody sees, and light a line up.
fn no_mouse(w: &mut Window, cx: &mut App) {
    w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: point(px(-9999.), px(-9999.)), pressed_button: None, modifiers: Modifiers::none() }), cx);
}
/// What broke while it was drawn. The app draws a line of words there and goes on, but a picture of that line is no picture.
static BROKE: AtomicUsize = AtomicUsize::new(0);
fn count_broken() {
    let before = std::panic::take_hook();
    // Each round draws it again: the first few say it all.
    std::panic::set_hook(Box::new(move |why| if BROKE.fetch_add(1, SeqCst) < 3 { before(why) }));
}
/// Ends the program: well only when all are drawn and nothing broke.
fn end(failed: usize) -> ! {
    let broke = BROKE.load(SeqCst);
    if broke > 0 { eprintln!("Something panicked {broke} times while these were drawn: the first are above.") }
    std::process::exit((failed + broke > 0) as i32)
}

/// So many windows at once: they wait for their art together, and each takes memory.
#[cfg(not(target_os = "linux"))]
const TOGETHER: usize = 8;

/// The app's own way to the internet is Windows' only.
#[cfg(not(windows))]
struct Curl;
#[cfg(not(windows))]
impl woke_net::http::Transport for Curl {
    fn send(&self, r: &woke_net::http::Request) -> Result<woke_net::http::Response, String> {
        let got = std::process::Command::new("curl").args(["-sf", "--max-time", "8", "--", &format!("https://{}{}", r.host, r.path)]).output().map_err(|e| e.to_string())?;
        Ok(woke_net::http::Response { status: if got.status.success() { 200 } else { 404 }, body: got.stdout, ..Default::default() })
    }
}
/// Art comes from testing/fixtures/icons, else from what was kept, else once from the game's picture site, as in the app.
fn art(at: &Places) {
    #[cfg(windows)]
    let http = woke_net::http::WinHttp::new("woke pictures").ok().map(|h| std::sync::Arc::new(h) as std::sync::Arc<dyn woke_net::http::Transport>);
    #[cfg(not(windows))]
    let http = Some(std::sync::Arc::new(Curl) as std::sync::Arc<dyn woke_net::http::Transport>);
    let (icons, kept) = (at.fixtures.join("icons"), Pictures { dir: at.kept.join("pictures"), http });
    woke_ui::art::set_fetch(move |url| {
        READING.fetch_add(1, SeqCst);
        ASKED.fetch_add(1, SeqCst);
        let found = url.split_once("poecdn.com/").and_then(|(_, p)| std::fs::read(icons.join(p)).ok()).or_else(|| kept.get(url));
        READING.fetch_sub(1, SeqCst);
        found
    });
}
fn again(w: &mut Window, cx: &mut App) { no_mouse(w, cx); w.refresh(); w.draw(cx).clear(cx) }
/// A drawing asks for the art it shows, and the next places what hangs on something drawn: until nothing new was asked
/// for or is on its way, then once more.
#[derive(Default)]
struct Still { rounds: usize, asked: Option<usize> }
impl Still {
    fn is(&mut self) -> bool {
        let now = Some(ASKED.load(SeqCst));
        self.rounds = if now == self.asked && READING.load(SeqCst) == 0 { self.rounds + 1 } else { 0 };
        self.asked = now;
        self.rounds == 2
    }
}
/// 10 s at most for the art of those drawn together.
const ROUNDS: usize = 160;
const ROUND: Duration = Duration::from_millis(60);

/// Draws them all in one start, then ends the program: with 1 when one failed. On the main thread, as Windows wants it:
/// `--test-threads=1`.
#[cfg(not(target_os = "linux"))]
pub fn draw(at: Places, shots: Vec<Shot>) {
    assert!(!shots.is_empty(), "no picture has that in its name");
    std::fs::create_dir_all(&at.out).unwrap();
    art(&at);
    count_broken();
    gpui_platform::application().run(move |cx| {
        woke_ui::init(&at.assets, cx);
        cx.spawn(async move |cx| {
            let (mut failed, mut first) = (0, true);
            let mut left = shots.into_iter().peekable();
            while left.peek().is_some() {
                let mut open = vec![];
                for shot in left.by_ref().take(TOGETHER) {
                    let full = size(px(shot.size.0), px(shot.size.1));
                    let after = Rc::new(Cell::new(None));
                    let keep = after.clone();
                    let win = cx.open_window(WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
                        titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
                    }, move |w, cx| { let (view, then) = (shot.open)(w, cx); keep.set(Some(then)); cx.new(|_| Shown(view)) }).await.unwrap();
                    win.update(cx, |_, w, cx| { w.resize(full); no_mouse(w, cx); after.take().unwrap()(w, cx) }).unwrap();
                    open.push((shot.name, AnyWindowHandle::from(win)));
                }
                let mut still = Still::default();
                for _ in 0..ROUNDS {
                    for (_, win) in &open { win.update(cx, |_, w, cx| again(w, cx)).unwrap() }
                    if still.is() { break }
                    cx.background_executor().timer(ROUND).await;
                }
                // The first one stays open: an app without a window ends.
                for (name, win) in open {
                    let file = at.out.join(format!("{name}.png"));
                    let done = win.update(cx, |_, w, _| { let i = w.render_to_image(); if !first { w.remove_window() } i }).unwrap();
                    if let Err(e) = done.and_then(|i| Ok(i.save(&file)?)) { failed += 1; eprintln!("{name}: {e}") }
                    first = false;
                }
            }
            end(failed)
        }).detach();
    });
}

/// The same on Linux, where a window can't give its picture: drawn without one, so no screen is needed. Its letters are
/// a little different, so compare its pictures only with its own.
#[cfg(target_os = "linux")]
pub fn draw(at: Places, shots: Vec<Shot>) {
    use std::sync::Arc;
    assert!(!shots.is_empty(), "no picture has that in its name");
    std::fs::create_dir_all(&at.out).unwrap();
    art(&at);
    count_broken();
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    cx.update(|cx| { woke_ui::init(&at.assets, cx); cx.set_reduce_motion(true) });
    let mut failed = 0;
    for shot in shots {
        let after = Rc::new(Cell::new(None));
        let keep = after.clone();
        let win = cx.open_window(size(px(shot.size.0), px(shot.size.1)), move |w, cx| { let (view, then) = (shot.open)(w, cx); keep.set(Some(then)); cx.new(|_| Shown(view)) }).unwrap();
        cx.update(|cx| win.update(cx, |_, w, cx| { no_mouse(w, cx); after.take().unwrap()(w, cx) })).unwrap();
        let mut still = Still::default();
        for _ in 0..ROUNDS {
            cx.run_until_parked();
            // Not the handle that knows the view: it holds it, and drawing needs it too.
            cx.update(|cx| AnyWindowHandle::from(win).update(cx, |_, w, cx| again(w, cx))).unwrap();
            if still.is() { break }
            cx.advance_clock(ROUND);
            if READING.load(SeqCst) > 0 { std::thread::sleep(ROUND) }
        }
        if let Err(e) = cx.capture_screenshot(win.into()).and_then(|i| Ok(i.save(at.out.join(format!("{}.png", shot.name)))?)) { failed += 1; eprintln!("{}: {e}", shot.name) }
        cx.update(|cx| win.update(cx, |_, w, _| w.remove_window())).unwrap();
    }
    end(failed)
}
