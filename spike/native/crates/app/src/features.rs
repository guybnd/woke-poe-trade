//! What works with no window open (crates/feature), and what the app does for
//! it. A new one gets its line in `all`; its window and card take its handle
//! from `host.features.get()`.
use crate::{boss_runs, sessions};
use crate::host::{Host, Word, lock};
use crate::platform;
use futures::channel::mpsc::UnboundedSender;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use woke_atlas::{feature::Atlas, ui::{AtlasIcon, AtlasWindow}};
use woke_boss_runs::feature::BossRuns;
use woke_boss_runs::ui::{BossRunsIcon, BossRunsWindow};
use woke_builds::{feature::Builds, ui::{BuildIcon, BuildsWindow}};
use woke_campaign::{feature::{GUIDE, Levelling}, labs::Labs, ui::{dock::{GuideIcon, LabIcon, TimerIcon}, lab::LabWindow, timer::TimerWindow}};
use woke_challenges::{feature::Challenges, ui::{ChallengesIcon, ChallengesWindow}};
use woke_craft::{feature::Craft, lab_gems::LabGems, ui::{CraftWindow, LabGemsIcon, LabGemsWindow}};
use woke_dock::play::Play;
use woke_feature::{App, Asked, Features, Played, Sound};
use woke_mechanics::{feature::Mechanics, ui::{MechanicsIcon, MechanicsWindow}};
use woke_reads::{essence::Essences, solver::Solver, soul_cores::SoulCores, ui::{EssenceIcon, EssenceWindow, SolverIcon, SolverWindow, SoulCoresWindow, WickermanIcon, WickermanWindow}, wickerman::Wickerman};
use woke_jewels::{feature::Jewels, ui::{EyeWindow, JewelWindow}};
use woke_on_tree::feature::{OnTree, Sources};
use woke_market::ui::{DecksIcon, DecksWindow, DustWindow, FlipsIcon, FlipsWindow, MarketIcon, MarketWindow};
use woke_market::{Flips, Market, Recorder, deck_tool::Decks, dust::Disenchant};
use woke_regex_library::{feature::Regexes, ui::RegexWindow};
use woke_scrying::{feature::Scrying, ui::ScryingWindow};
use woke_net_worth::{feature::NetWorth, ui::{NetWorthIcon, NetWorthWindow}};
use woke_searches::{feature::Searches, ui::{LiveIcon, SearchesWindow}};
use woke_search_rows::{Offers, saved::{Keeps, SavedItems}};
use woke_sessions::{feature::Sessions, ui::{SessionsIcon, SessionsWindow}};
use woke_settings::Game;
use woke_settings_window::{feature::Options, ui::SettingsWindow};
use woke_trades::{feature::{Around, Trades}, ui::{TradesIcon, TradesWindow}};
use woke_item_info::{feature::ItemInfo, ui::ItemInfoWindow};
use woke_map_mods::{feature::MapMods, ui::{MapCheckWindow, MapModsWindow}};
use woke_window::Windows;

/// Every feature of the app, a line each.
fn all(to: &Features, host: &Arc<OnceLock<Weak<Host>>>, drawn: Arc<Drawn>) {
    let kept = host.clone();
    // Outlives the feature: one made anew after a fault doesn't announce the same offers.
    let host = host.clone();
    let around = Around::after(woke_base::time::now_ms(), move || host.get().and_then(Weak::upgrade).is_some_and(|h| h.setup.page_storage().get(woke_trades::feature::FOLD).is_some_and(|v| v == "1")));
    to.add(move || Trades::new(around.clone()).with(Arc::new(boss_runs::Asks { root })));
    to.add(Searches::new);
    to.add(Options::new);
    let runs = kept.clone();
    to.add(move || {
        let host = runs.clone();
        Levelling::as_before(move || host.get().and_then(Weak::upgrade).is_some_and(|h| h.setup.page_storage().get(woke_campaign::feature::FOLD).is_some_and(|v| v == "1")))
    });
    to.add(Labs::default);
    to.add(|| BossRuns::new(Arc::new(boss_runs::Asks { root })));
    to.add(|| Sessions::new(Arc::new(sessions::Asks { root })));
    to.add(move || {
        let host = kept.clone();
        MapMods::after(Box::new(move |name| host.get()?.upgrade()?.setup.page_storage().get(name)?.as_str().map(Into::into)))
    });
    to.add(Mechanics::default);
    to.add(Essences::default);
    to.add(Solver::default);
    to.add(SoulCores::default);
    to.add(Wickerman::default);
    to.add(Craft::new);
    to.add(LabGems::default);
    let builds = to.add(|| Builds::new(Arc::new(boss_runs::Asks { root })));
    let atlas = to.add(|| Atlas::new(crate::paths::data));
    let from = Sources { build: woke_builds::drawn::source(builds), atlas: woke_atlas::drawn::source(atlas) };
    to.add(|| Jewels::new(Arc::new(boss_runs::Asks { root })));
    to.add(move || OnTree::new(drawn.clone(), from.clone()));
    to.add(Recorder::default);
    to.add(Market::default);
    to.add(Flips::default);
    to.add(Decks::default);
    to.add(Disenchant::default);
    to.add(Regexes::default);
    to.add(ItemInfo::default);
    to.add(Challenges::default);
    to.add(|| Scrying::new(Arc::new(crate::scrying::Trade(boss_runs::Asks { root }))));
    to.add(|| NetWorth::new(Arc::new(boss_runs::Asks { root })));
}
/// Every window that is drawn here, a line each. Today's page leaves those out by itself.
pub fn windows(host: &Arc<Host>, to: &mut Windows) {
    let of = &host.features;
    if let Some(h) = of.get::<Trades>() { to.add(move |at, w, cx| TradesWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<Searches>() { to.add(move |at, w, cx| { let mine = h.of(at.id); SearchesWindow::new(at, mine, w, cx) }) }
    if let Some(h) = of.get::<Options>() { to.add(move |at, w, cx| SettingsWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<Levelling>() { to.add(move |at, w, cx| TimerWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Labs>() { to.add(move |at, w, cx| LabWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<BossRuns>() { to.add(move |at, w, cx| BossRunsWindow::new(h.clone(), at, w, cx)) }
    if let Some((h, decks)) = of.get::<Sessions>().zip(of.get::<Decks>()) { to.add(move |at, w, cx| SessionsWindow::new(h.clone(), decks.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Mechanics>() { to.add(move |at, w, cx| MechanicsWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<MapMods>() {
        let card = h.clone();
        to.add(move |at, w, cx| { let mine = h.of(at.id); MapModsWindow::new(at, mine, w, cx) });
        to.add(move |at, w, cx| MapCheckWindow::new(at, card.clone(), w, cx));
    }
    if let Some(h) = of.get::<Essences>() { to.add(move |at, w, cx| EssenceWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Solver>() { to.add(move |at, w, cx| SolverWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<SoulCores>() { to.add(move |at, w, cx| SoulCoresWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Wickerman>() { to.add(move |at, w, cx| WickermanWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Craft>() { to.add(move |at, w, cx| CraftWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<LabGems>() { to.add(move |at, w, cx| LabGemsWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<Builds>() {
        let searches = of.get::<Searches>();
        to.add(move |at, w, cx| BuildsWindow::new(at, h.clone(), searches.clone(), w, cx))
    }
    if let Some(h) = of.get::<Atlas>() { to.add(move |at, w, cx| { let mine = h.of(at.id); AtlasWindow::new(at, mine, w, cx) }) }
    if let Some(h) = of.get::<Jewels>() {
        let (builds, host) = (of.get::<Builds>(), Arc::downgrade(host));
        let (h2, builds2, host2) = (h.clone(), builds.clone(), host.clone());
        to.add(move |at, w, cx| { let saves = saved_searches(&host, at.poe2); JewelWindow::new(at, h.clone(), builds.clone(), Arc::new(boss_runs::Asks { root }), Some(saves), w, cx) });
        to.add(move |at, w, cx| { let saves = saved_searches(&host2, at.poe2); EyeWindow::new(at, h2.clone(), builds2.clone(), Arc::new(boss_runs::Asks { root }), Some(saves), w, cx) });
    }
    if let Some((h, saved)) = of.get::<Market>().zip(of.get::<Recorder>()) { to.add(move |at, w, cx| { let mine = h.of(at.id); MarketWindow::new(at, mine, saved.clone(), w, cx) }) }
    if let Some(h) = of.get::<Flips>() { to.add(move |at, w, cx| { let mine = h.of(at.id); FlipsWindow::new(at, mine, w, cx) }) }
    if let Some(h) = of.get::<Decks>() { to.add(move |at, w, cx| DecksWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<Disenchant>() { to.add(move |at, w, cx| { let mine = h.of(at.id); DustWindow::new(at, mine, w, cx) }) }
    if let Some(h) = of.get::<Regexes>() { to.add(move |at, w, cx| { let mine = h.of(at.id); RegexWindow::new(at, mine, w, cx) }) }
    if let Some(h) = of.get::<ItemInfo>() { to.add(move |at, w, cx| ItemInfoWindow::new(at, h.clone(), w, cx)) }
    if let Some(h) = of.get::<Challenges>() { to.add(move |at, w, cx| ChallengesWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<Scrying>() { to.add(move |at, w, cx| ScryingWindow::new(h.clone(), at, w, cx)) }
    if let Some(h) = of.get::<NetWorth>() {
        let nights = of.get::<Sessions>();
        to.add(move |at, w, cx| NetWorthWindow::new(at, h.clone(), nights.clone(), w, cx))
    }
}
/// Tools with no window among the others, all of whose work is done here: the page leaves them out as well.
pub const NO_WINDOW: [&str; 2] = [GUIDE, woke_settings::opens::SEARCH];
/// What the tools' own work lists in the Ctrl + Space search, a line each.
pub fn searches(of: &Features) -> Vec<Arc<dyn Offers>> {
    let mut saved: Vec<Arc<dyn Keeps>> = vec![];
    if let Some(h) = of.get::<Regexes>() { saved.push(Arc::new(woke_regex_library::search_box::InSearch(h))) }
    if let Some(h) = of.get::<Atlas>() { saved.push(Arc::new(woke_atlas::search_box::InSearch(h))) }
    if let Some(h) = of.get::<Builds>() { saved.push(Arc::new(woke_builds::search_box::InSearch::new(h))) }
    if let Some(h) = of.get::<Searches>() { saved.push(Arc::new(woke_searches::search_box::InSearch(h))) }
    let mut all: Vec<Arc<dyn Offers>> = vec![Arc::new(SavedItems(saved))];
    if let Some(h) = of.get::<Builds>() {
        all.push(Arc::new(woke_builds::search_box::InUse(h.clone())));
        all.push(Arc::new(woke_builds::search_box::Yours(h)));
    }
    all.extend(woke_campaign::offers::all());
    all.extend(woke_market::offers::all());
    all.extend(woke_mechanics::offers::all());
    if let Some(h) = of.get::<NetWorth>() { all.extend(woke_net_worth::offers::all(&h)) }
    all.extend(woke_boss_runs::offers::all());
    if let Some(h) = of.get::<Sessions>() { all.extend(woke_sessions::offers::all(h)) }
    all
}
/// Where a window's bookmark keeps a search: the Trade searches tool's settings, while it's on.
fn saved_searches(host: &Weak<Host>, poe2: bool) -> woke_panel::Searches {
    const KIND: &str = woke_searches::feature::KIND;
    let (host, game) = (host.clone(), if poe2 { Game::Poe2 } else { Game::Poe1 });
    std::rc::Rc::new(move |edit, _| {
        let Some(host) = host.upgrade() else { return };
        host.change(|v| if woke_settings::is_on(game, v, KIND) && let Some(w) = v["widgets"].as_array_mut().and_then(|all| all.iter_mut().find(|w| w["wmType"] == KIND)) { edit(w); });
    })
}
/// Every page of another site that a feature leads, a line each: it stays as long as the feature
/// wants it, with the window shut too.
pub fn sites(of: &Features, cx: &mut gpui::App) {
    if let Some(h) = of.get::<Searches>() { woke_searches::ui::led(&h, cx) }
    if let Some(h) = of.get::<Challenges>() { woke_challenges::ui::led(&h, cx) }
}
/// Every icon over the game that is a feature's, a line each: `if let Some(h) = of.get::<Trades>() { to.add(&h, .., cx) }`.
pub fn icons(of: &Features, to: &mut Play, cx: &mut gpui::Context<Play>) {
    if let Some(h) = of.get::<Trades>() { to.add(&h, |h, _| Some(Box::new(TradesIcon::new(h))), cx); }
    if let Some(h) = of.get::<Searches>() { to.add(&h, |h, _| Some(Box::new(LiveIcon::new(h))), cx); }
    if let Some(h) = of.get::<Levelling>() {
        if let Some(t) = of.get::<OnTree>() { to.add(&h, move |h, _| Some(Box::new(GuideIcon::new(h, t.clone()))), cx); }
        to.add(&h, |h, _| Some(Box::new(TimerIcon::new(h))), cx);
    }
    if let Some(h) = of.get::<Labs>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(LabIcon::new(h)) as _), cx); }
    if let Some(h) = of.get::<BossRuns>() { to.add(&h, |h, _| Some(Box::new(BossRunsIcon::new(h))), cx); }
    if let Some(h) = of.get::<Sessions>() { to.add(&h, |h, _| Some(Box::new(SessionsIcon::new(h))), cx); }
    if let Some(h) = of.get::<NetWorth>() { to.add(&h, |h, _| Some(Box::new(NetWorthIcon::new(h))), cx); }
    if let Some(h) = of.get::<Atlas>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(AtlasIcon::new(h)) as _), cx); }
    if let Some(h) = of.get::<Mechanics>() { to.add(&h, |h, _| Some(Box::new(MechanicsIcon::new(h))), cx); }
    if let Some(h) = of.get::<Essences>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(EssenceIcon::new(h)) as _), cx); }
    if let Some(h) = of.get::<Solver>() { to.add(&h, |h, game| (game == Game::Poe2).then(|| Box::new(SolverIcon::new(h)) as _), cx); }
    if let Some(h) = of.get::<Wickerman>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(WickermanIcon::new(h)) as _), cx); }
    if let (Some(h), Some(t)) = (of.get::<Builds>(), of.get::<OnTree>()) {
        let drawn = t.clone();
        let icon = to.add(&h, move |h, _| Some(Box::new(BuildIcon::new(h, t.clone()))), cx);
        to.also(icon, &drawn, cx);
    }
    if let Some(h) = of.get::<LabGems>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(LabGemsIcon::new(h)) as _), cx); }
    if let Some(h) = of.get::<Market>() { to.add(&h, |h, _| Some(Box::new(MarketIcon(h))), cx); }
    if let Some(h) = of.get::<Flips>() { to.add(&h, |h, _| Some(Box::new(FlipsIcon(h))), cx); }
    if let Some(h) = of.get::<Decks>() { to.add(&h, |h, _| Some(Box::new(DecksIcon(h))), cx); }
    if let Some(h) = of.get::<Challenges>() { to.add(&h, |h, game| (game == Game::Poe1).then(|| Box::new(ChallengesIcon::new(h)) as _), cx); }
}

pub fn new(host: Arc<OnceLock<Weak<Host>>>, tell: UnboundedSender<Word>) -> (Arc<Features>, Arc<Chats>) {
    let chats: Arc<Chats> = Arc::default();
    let features = Arc::new(Features::new(Arc::new(Ours { host: host.clone(), tell: tell.clone(), chats: chats.clone() }), Played::new(Game::Poe1, "")));
    all(&features, &host, Arc::new(Drawn(tell)));
    (features, chats)
}

/// The numbers of the chat lines features sent. They tell the player
/// themselves when one is lost, so no note does.
#[derive(Default)]
pub struct Chats(Mutex<HashSet<u32>>);
impl Chats {
    /// True, once: it was a feature's.
    pub fn take(&self, number: u32) -> bool { lock(&self.0).remove(&number) }
}

/// Where the data in use is, for each game, once it's other than the app's own.
static ROOTS: Mutex<[Option<PathBuf>; 2]> = Mutex::new([None, None]);
static UP: AtomicBool = AtomicBool::new(false);
/// The overlay opened over the game, or went.
pub fn overlay_is(up: bool) { UP.store(up, Relaxed) }
/// That data is used from now on. True: it's another than before.
pub fn data_is(game: Game, root: &std::path::Path) -> bool {
    let mut all = lock(&ROOTS);
    let now = &mut all[usize::from(game == Game::Poe2)];
    if now.as_deref().map_or_else(|| root == crate::paths::data(), |n| n == root) { return false }
    *now = Some(root.into());
    true
}

fn root(game: Game) -> PathBuf { lock(&ROOTS)[usize::from(game == Game::Poe2)].clone().unwrap_or_else(crate::paths::data) }

/// What is put over the game's own tree.
struct Drawn(UnboundedSender<Word>);
impl woke_on_tree::feature::Outside for Drawn {
    fn draw(&self, what: Value) { let _ = self.0.unbounded_send(Word::Over(what)); }
    fn say(&self, text: &str, stays: Duration) { let _ = self.0.unbounded_send(Word::Note(text.into(), stays)); }
}

struct Ours { host: Arc<OnceLock<Weak<Host>>>, tell: UnboundedSender<Word>, chats: Arc<Chats> }
impl Ours {
    /// None as the app ends, and before it has begun.
    fn host(&self) -> Option<Arc<Host>> { self.host.get()?.upgrade() }
    fn say(&self, w: Word) { let _ = self.tell.unbounded_send(w); }
}
impl App for Ours {
    fn settings(&self) -> Arc<Value> { self.host().map(|h| h.setup.settings()).unwrap_or_default() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        let Some(host) = self.host() else { return };
        host.change(f);
    }
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked { self.host().ok_or("The app is closing")?.ask_in(game, op, args) }
    fn read_back(&self, path: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)> { woke_background::read_between(path, since, from, to) }
    fn chat(&self, text: &str) -> u32 {
        // Held meanwhile: what became of the line may be told before this is over.
        let mut chats = lock(&self.chats.0);
        let number = platform::type_line(text);
        chats.insert(number);
        number
    }
    fn search_stash(&self, text: &str) { platform::search_stash(text) }
    fn sound(&self, sound: Sound) { play(sound) }
    fn open(&self, kind: &str, to: Value) { self.say(Word::Open(kind.into(), None, to)) }
    fn open_copy(&self, kind: &str, id: i64, to: Value) { self.say(Word::Open(kind.into(), Some(id), to)) }
    fn show(&self, kind: &str) { self.say(Word::Show(kind.into())) }
    fn marks(&self, target: &str) { self.say(Word::Marks(target.into())) }
    fn over(&self, what: Value) { self.say(Word::Over(what)) }
    fn link(&self, url: &str) {
        use woke_pages::desk::Desk as _;
        // It looks at the address itself, and a test's start opens nothing.
        if let Err(e) = woke_pages::desk::Windows.open_link(url) { self.log(&format!("a link didn't open: {e}")) }
    }
    fn alert(&self, title: &str, body: &str) { crate::tray::say(title, body) }
    fn tell_page(&self, topic: &str, data: Value) { if let Some(h) = self.host() { h.tell_pages("MAIN->CLIENT::woke-event", json!({ "topic": topic, "data": data })) } }
    fn data_root(&self, game: Game) -> PathBuf { root(game) }
    fn prices_again(&self) -> Duration {
        let wait = self.ask(None, woke_net::prices::overview::PAUSED, &Value::Null).ok().and_then(|ms| ms.parse().ok()).map(Duration::from_millis).unwrap_or_default();
        if wait.is_zero() { self.say(Word::PricesAgain) }
        wait
    }
    fn overlay_up(&self) -> bool { UP.load(Relaxed) }
    fn log(&self, line: &str) { self.say(Word::Log(line.into())) }
}

/// One at a time: a new one ends the one before.
fn play(sound: Sound) {
    use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
    use windows::core::PCWSTR;
    woke_base::spawn("sound", move || {
        let wav = sound.wav();
        // Until it's over: Windows reads from `wav` as it plays.
        if !unsafe { PlaySoundW(PCWSTR(wav.as_ptr().cast()), None, SND_MEMORY | SND_SYNC | SND_NODEFAULT) }.as_bool() { crate::faults::note("a sound couldn't be played") }
    });
}
