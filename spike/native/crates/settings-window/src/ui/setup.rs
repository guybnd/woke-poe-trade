//! First setup, a window of its own on the desktop: which game, its league, the tools,
//! updates, and the keys to know. Each pick is saved as it's made. It's for the game
//! picked in it, which needn't be the one the app runs for: that follows at Finish.
use super::{Cell, SettingsWindow, small};
use crate::feature::{Do, GAMES, Options};
use crate::{icons, keys, pages, says};
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Window, div, point, prelude::*, px};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use woke_feature::Handle;
use woke_options::{Docs, Page, See};
use woke_ui::parts::bits::{ghost, keys as caps};
use woke_ui::parts::carved;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey;
use woke_ui::places::{Placed as _, spot, word};
use woke_ui::widgets::{button, choice};
use woke_window::{At, Say, Shelf};

pub const TITLE: &str = "Woke PoE Trade · Setup";
pub const SIZE: (f32, f32) = (820., 600.);
pub const LEAST: (f32, f32) = (640., 480.);
const STEPS: [&str; 5] = ["Game", "League", "Tools", "Updates", "Ready"];
const NAMES: [&str; 2] = ["Path of Exile", "Path of Exile 2"];
const LOGS: [&str; 2] = ["logs-poe1", "logs-poe2"];

pub struct SetupWindow {
    feature: Handle<Options>,
    focus: FocusHandle,
    popups: Entity<Popups>,
    /// The rows of each game's steps, as Settings draws them.
    rows: [Entity<SettingsWindow>; 2],
    pages: [[Rc<Page>; 2]; 2],
    updates: Rc<Page>,
    scroll: ScrollHandle,
    step: usize,
    poe2: bool,
    /// The app's preferences were here: the game picked before is taken over once.
    began: bool,
    /// Automatic went to the only game found here, once for each pick of it.
    found: bool,
    finishing: bool,
    note: Option<SharedString>,
}
impl Focusable for SetupWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// Everything a draw goes by.
struct Now { docs: Docs, /** The game the app runs for. */ app: bool, choice: String }
impl Now {
    fn logs(&self, poe2: bool) -> &[Value] { self.docs.facts["asked"][LOGS[usize::from(poe2)]].as_array().map_or(&[], |l| l) }
    fn searched(&self, poe2: bool) -> bool { self.docs.facts["asked"][LOGS[usize::from(poe2)]].is_array() }
    fn searching(&self, poe2: bool) -> bool { self.docs.facts["asking"][LOGS[usize::from(poe2)]] == true }
    fn log(&self, poe2: bool) -> String { See { docs: &self.docs, tool: None, poe2 }.get(&pages::game_log()).as_str().unwrap_or("").into() }
    /// Automatic plays both: each gets its league.
    fn both(&self, poe2: bool) -> bool { self.docs.app["game"] == "auto" && (!self.logs(poe2).is_empty() || !self.log(poe2).is_empty()) && !self.logs(!poe2).is_empty() }
    fn asks_game(&self, poe2: bool) -> bool { poe2 || !self.logs(!poe2).is_empty() || self.choice != "auto" || self.searched(poe2) && !self.searching(poe2) && self.logs(poe2).is_empty() }
}

impl SetupWindow {
    pub fn new(feature: Handle<Options>, w: &mut Window, cx: &mut Context<Self>) -> SetupWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(); cx.notify() }).is_err() { break } }).detach();
        let me = cx.entity();
        let popups = cx.new(|cx| Popups::new(&me, cx));
        let rows = [false, true].map(|poe2| {
            let (at, f) = (At { id: 0, poe2, data: Shelf::default(), popups: popups.clone() }, feature.clone());
            let rows = cx.new(|cx| { let mut s = SettingsWindow::new(at, f, w, cx); s.in_setup = true; s });
            cx.observe(&rows, |_, _, cx| cx.notify()).detach();
            cx.subscribe(&rows, |this: &mut Self, _, e, cx| if let Say::Note(what, _) = e { this.note = Some(what.clone()); this.finishing = false; cx.notify() }).detach();
            rows
        });
        let poe2 = feature.state().is_some_and(|s| s.poe2);
        feature.act(Do::Ask("setup-prefs", Value::Null));
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        let mut s = SetupWindow {
            feature, focus, popups, rows, pages: [false, true].map(|p| [Rc::new(pages::setup_league(p)), Rc::new(pages::setup_tools(p))]), updates: Rc::new(pages::setup_updates()),
            scroll: ScrollHandle::new(), step: 0, poe2, began: false, found: false, finishing: false, note: None,
        };
        s.ask_game();
        s.hear();
        s
    }
    fn now(&self) -> Now {
        let (docs, app) = self.feature.state().map(|s| (s.docs.clone(), s.poe2)).unwrap_or_default();
        let choice = docs.app["game"].as_str().unwrap_or("auto").to_string();
        Now { docs, app, choice }
    }
    /// What a start for this game needs to know: its logs, the other game's, and both lists of leagues.
    fn ask_game(&self) {
        self.find_logs();
        self.feature.act(Do::As(LOGS[usize::from(!self.poe2)], "setup-game-logs", json!({ "game": GAMES[usize::from(!self.poe2)], "quick": true })));
        for poe2 in [self.poe2, !self.poe2] {
            // The other game's only once it's known to be played too.
            if (poe2 == self.poe2 || self.now().both(self.poe2)) && !self.now().docs.facts["leaguesOf"][GAMES[usize::from(poe2)]].is_object() { self.feature.act(Do::Leagues(poe2)) }
        }
    }
    fn find_logs(&self) { self.feature.act(Do::As(LOGS[usize::from(self.poe2)], "setup-game-logs", json!({ "game": GAMES[usize::from(self.poe2)] }))) }
    fn play(&mut self, poe2: bool) { if self.poe2 != poe2 { self.poe2 = poe2; self.ask_game() } }
    fn hear(&mut self) {
        let now = self.now();
        if !self.began && now.docs.app["game"].is_string() {
            self.began = true;
            if now.choice != "auto" { self.play(now.choice == "poe2") }
        }
        // Automatic when only the other game is on this PC: setup is for that one. Only on
        // a first setup: later on, a game not found here may still be played.
        let first = now.docs.settings["woke"]["setupDone"] != true && !self.finishing;
        if self.began && !self.found && first && now.docs.app["game"] == "auto" && now.searched(self.poe2) && !now.searching(self.poe2) && now.logs(self.poe2).is_empty() && now.log(self.poe2).is_empty() && !now.logs(!self.poe2).is_empty() {
            self.found = true;
            self.play(!self.poe2);
        }
        // Both turned out to be played.
        if now.both(self.poe2) && !now.docs.facts["leaguesOf"][GAMES[usize::from(!self.poe2)]].is_object() { self.feature.act(Do::Leagues(!self.poe2)) }
    }
    fn pick_game(&mut self, choice: &'static str, cx: &mut Context<Self>) {
        let now = self.now();
        if choice == now.choice && (choice == "auto" || choice == GAMES[usize::from(self.poe2)]) { return }
        let mut after = (*now.docs.app).clone();
        after["game"] = choice.into();
        self.feature.act(Do::App { before: now.docs.app.clone(), after: Arc::new(after) });
        self.found = false;
        self.play(match choice { "auto" => now.app, c => c == "poe2" });
        cx.notify();
    }
    fn go(&mut self, to: usize, cx: &mut Context<Self>) {
        self.step = to.min(STEPS.len() - 1);
        self.note = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }
    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.finishing { return }
        (self.finishing, self.note) = (true, None);
        self.feature.act(Do::Finish(self.poe2));
        cx.notify();
    }
    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.key == "escape" && self.popups.read(cx).any() { self.popups.update(cx, |p, cx| p.close(cx)); cx.stop_propagation() }
    }

    // ---- drawing ----

    /// Rows as in Settings, of that game.
    fn drawn(&self, poe2: bool, name: &'static str, page: &Rc<Page>, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let page = page.clone();
        self.rows[usize::from(poe2)].update(cx, |s, cx| { let docs = s.docs(); s.parts(&Cell { key: name.into(), tool: None }, &page, &docs, w, cx) })
    }
    fn rail(&self, now: &Now, cx: &mut Context<Self>) -> Div {
        let app_icon = now.docs.settings["appIcon"].as_str().filter(|i| !i.is_empty()).unwrap_or("eternal-orb").to_string();
        let version = now.docs.app["version"].as_str().unwrap_or("").to_string();
        let set = woke_ui::look::worn();
        div().flex().flex_none().w(px(200.)).child(div().flex().flex_col().flex_1().min_w_0().gap(px(2.)).py(px(16.)).px(px(10.))
            .child(div().flex().items_center().gap(px(10.)).px(px(6.)).pb(px(16.)).child(icons::app(&app_icon)).child(div().child(div().label(LG).line_height(px(20.)).text_color(TITLE_INK).whitespace_nowrap().child("Woke PoE Trade")).when(!version.is_empty(), |d| d.child(div().text_color(FAINT).child(format!("v{version}"))))))
            .children(STEPS.iter().enumerate().map(|(i, name)| {
                let (on, done) = (i == self.step, i < self.step);
                div().placed(SharedString::from(format!("step-{i}"))).relative().flex().items_center().gap(px(8.)).py(px(6.)).pl(px(30.)).pr(px(10.)).body(LG).line_height(px(20.)).cursor_pointer().reach()
                    .text_color(if on { c(0xfff3d6) } else if done { c(0x8f9a6a) } else { c(0xab774c) }).when(!on, |d| d.hover(|s| s.text_color(c(0xe7d3a8))))
                    .when(on, |d| d.children(spot(|| format!("at step {i}"))).child(carved::marker(set, 6.)))
                    .child(div().flex().justify_center().w(px(16.)).num(XS).child(if done { icon('\u{f00c}', XS) } else { div().child((i + 1).to_string()) })).child(*name)
                    .on_click(cx.listener(move |this, _, _, cx| this.go(i, cx)))
            }))).child(carved::rule_down(set))
    }
    fn game(&self, now: &Now, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (poe2, name) = (self.poe2, NAMES[usize::from(self.poe2)]);
        let mut out = vec![];
        if now.asks_game(poe2) {
            out.push(head("Which game do you play?"));
            out.push(div().flex().flex_wrap().gap(px(8.)).children([("auto", "Automatic"), ("poe1", NAMES[0]), ("poe2", NAMES[1])].map(|(id, label)| {
                let on = now.choice == id;
                choice(SharedString::from(format!("game-{id}")), on).px(px(26.)).when(!on, |d| d.opacity(0.8)).reach().children(on.then(|| spot(|| format!("picked {id}"))).flatten())
                    .child(label).on_click(cx.listener(move |this, _, _, cx| this.pick_game(id, cx)))
            })).into_any_element());
            out.push(says_(match now.choice.as_str() { "poe1" => "Always Path of Exile, even when the other game is running.", "poe2" => "Always Path of Exile 2, even when the other game is running.", _ => "Automatic follows the game you start, and switches when you start the other one." }, FAINT));
        }
        out.push(head(format!("Where is {name}?")));
        out.push(says_(if poe2 { "Tools that follow your zones and runs read the game's log file, Client.txt. Price checks work without it." } else { "The campaign tracker, run timer, league mechanics and loot filter tools read the game's log file, Client.txt. Price checks work without it." }, DIM));
        let brought = match now.docs.app["migration"].as_str() { Some("apt-settings") => "Your Awakened PoE Trade settings (league, hotkeys) were brought over.", Some("toolkit") => "Your settings and market history from the earlier build were brought over.", _ => "" };
        if !brought.is_empty() { out.push(boxed().flex().items_center().gap(px(8.)).px(px(12.)).py(px(8.)).child(icon('\u{f00c}', SM).text_color(UP)).child(brought).into_any_element()) }

        let picked = now.log(poe2);
        let logs = now.logs(poe2);
        let mut list = boxed().flex().flex_col();
        let row = |i: usize, path: String, top: AnyElement, under: SharedString| {
            let on = picked == path;
            div().placed(SharedString::from(format!("log-{i}"))).flex().items_center().gap(px(10.)).px(px(12.)).py(px(8.)).when(i > 0, |d| d.border_t_1().border_color(ROW_LINE)).cursor_pointer().reach().hover(|s| s.bg(ca(0xffffff, 0.03))).when(on, |d| d.shadow(vec![shadow(0., 0., 0., 1., c(0xa8834c), true), shadow(0., 0., 14., 0., ca(0xa8834c, 0.35), true)]))
                .child(div().flex().flex_none().items_center().justify_center().size(woke_ui::look::tall(16.)).rounded_full().border_1().bg(WELL).border_color(if on { FRAME_LIT } else { FRAME }).when(on, |d| d.child(div().size(px(7.)).rounded_full().bg(GOLD_HI))))
                .child(div().min_w_0().flex_1().child(top).child(div().text_color(FAINT).child(under)))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_log(&path, cx)))
        };
        list = list.child(row(0, String::new(), div().flex().items_center().gap(px(8.)).child("Automatic").child(div().label(MD).spaced(0.06).text_color(TITLE_INK).child("recommended")).into_any_element(), "Follows whichever copy of the game is running, on any drive.".into()));
        let mine = (!picked.is_empty() && !logs.iter().any(|l| l["path"] == *picked)).then(|| json!({ "path": picked, "mine": true }));
        for (i, l) in logs.iter().chain(&mine).enumerate() {
            let path = l["path"].as_str().unwrap_or("").to_string();
            let source = match l["source"].as_str() { Some("running") => "Running now", Some("standalone") => "Standalone client", Some("steam") => "Steam", _ => "Found on disk" };
            let under = if l["mine"] == true { "Picked by you".into() } else { format!("{source} · written {}", says::ago(&l["modified"], &now.docs.facts)) };
            list = list.child(row(i + 1, path.clone(), div().mono(MD).truncate().child(path).into_any_element(), under.into()));
        }
        let line = |t: &'static str| div().px(px(12.)).py(px(8.)).border_t_1().border_color(ROW_LINE).text_color(DIM).children(word(|| t)).child(t);
        if now.searching(poe2) { list = list.child(line("Looking on every drive…")) } else if logs.is_empty() { list = list.child(line("No Client.txt found yet. That's fine: Automatic picks it up when you start the game.")) }
        out.push(list.into_any_element());
        let searching = now.searching(poe2);
        out.push(div().flex().gap(px(8.)).child(signed("browse", '\u{f07c}', "Browse…").on_click(cx.listener(|this, _, _, cx| {
            let rows = this.rows[usize::from(this.poe2)].clone();
            rows.update(cx, |s, _| s.browse(&Cell { key: "log".into(), tool: None }, &pages::game_log(), &"Game log".into(), Some(&["txt"]), "", "setup-browse-log"));
        }))).child(ghost("again").children(word(|| "Search again")).child(icon('\u{f021}', XS)).child("Search again").when(searching, |b| b.opacity(0.45).cursor_default()).when(!searching, |b| b.on_click(cx.listener(|this, _, _, _| this.find_logs())))).into_any_element());
        out
    }
    fn pick_log(&mut self, path: &str, cx: &mut Context<Self>) {
        let to = if path.is_empty() { Value::Null } else { path.into() };
        self.rows[usize::from(self.poe2)].update(cx, |s, cx| s.put(&Cell { key: "log".into(), tool: None }, &pages::game_log(), to, "Game log".into(), false, cx));
        cx.notify();
    }
    fn league(&self, now: &Now, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = vec![head("Which league do you play?"), says_("Price checks, poe.ninja prices and trade searches use this league.", DIM)];
        let both = now.both(self.poe2);
        for poe2 in [self.poe2, !self.poe2].into_iter().take(1 + usize::from(both)) {
            if both { out.push(div().label(LG).text_color(c(0xe3c48d)).mt(px(6.)).child(NAMES[usize::from(poe2)]).into_any_element()) }
            let of = &now.docs.facts["leaguesOf"][GAMES[usize::from(poe2)]];
            out.push(if of["failed"] == true {
                boxed().flex().flex_wrap().items_center().gap(px(8.)).px(px(12.)).py(px(8.)).child(icon('\u{f071}', SM).text_color(DOWN)).child("Couldn't load the league list from pathofexile.com.")
                    .child(small(SharedString::from(format!("try-{}", GAMES[usize::from(poe2)])), "Try again").on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Leagues(poe2)))))
                    .child(div().text_color(DIM).child("You can also pick it later in the overlay's settings.")).into_any_element()
            } else if of["ids"].is_array() { self.drawn(poe2, "league", &self.pages[usize::from(poe2)][0], w, cx).into_any_element() } else { says_("Loading leagues…", DIM) });
        }
        out.push(says_("The game is read in English: set the game client to English for price checks and the tools that read its log.", FAINT));
        out
    }
    fn ready(&self, now: &Now) -> Vec<AnyElement> {
        let name = NAMES[usize::from(self.poe2)];
        let mut out = vec![head("You're set"), says_(format!("Open {name}, then use these keys in game:"), DIM)];
        if now.docs.app["game"].is_string() && self.poe2 != now.app {
            let t = if now.docs.app["canRestart"] == true { format!("The app restarts for {name} when you press Finish.") } else { format!("Quit the app and start it again to use it with {name}.") };
            out.push(boxed().flex().items_center().gap(px(8.)).px(px(12.)).py(px(8.)).child(icon('\u{f05a}', SM).text_color(GOLD)).child(div().relative().children(word(|| t.clone())).child(t)).into_any_element());
        }
        let see = See { docs: &now.docs, tool: None, poe2: self.poe2 };
        let all: Vec<_> = keys::all_keys(&see, now.docs.app["stashReader"] == true).into_iter().filter(|k| !k.off).filter_map(|k| Some((k.whole(&see)?, k))).collect();
        let mut rows: Vec<(String, String)> = all.iter().filter(|(_, k)| k.id == "overlay").map(|(now, _)| (now.clone(), "Open or close the overlay".into())).collect();
        if let Some((now, _)) = all.iter().find(|(_, k)| k.id == "pc").or(all.iter().find(|(_, k)| k.id == "pc-locked")) { rows.push((now.clone(), "Price check the item under your cursor".into())) }
        // Then those of the tools placed.
        rows.extend(all.iter().filter(|(_, k)| k.id.starts_with(|c: char| c.is_ascii_digit())).map(|(now, k)| (now.clone(), k.label.clone())));
        rows.truncate(10);
        out.push(div().flex().flex_col().gap(px(8.)).children(rows.into_iter().map(|(key, what)| div().flex().items_center().gap(px(14.)).child(div().flex().flex_none().w(px(150.)).child(caps(&key))).child(div().relative().children(word(|| what.clone())).child(what)))).into_any_element());
        out.push(says_("Settings are behind the cog once the overlay is open. Every key can be changed in Settings → Hotkeys. The app keeps running in the tray: right-click its icon to quit or run this setup again.", DIM));
        out
    }
}
const TITLE_INK: gpui::Rgba = c(0xe3c48d);
const ROW_LINE: gpui::Rgba = ca(0x3d3121, 0.6);
const GROUND: gpui::Rgba = c(0x0a0807);
/// A button with a sign before its words.
fn signed(id: &'static str, sign: char, words: &'static str) -> gpui::Stateful<Div> { button(id).reach().children(word(|| words)).child(icon(sign, XS)).child(words) }
fn head(t: impl Into<SharedString>) -> AnyElement { let t = t.into(); div().relative().flex_none().label(XL * 1.2).line_height(px(26.)).spaced(0.02).text_color(TITLE_INK).children(word(|| t.clone())).child(t).into_any_element() }
fn says_(t: impl Into<SharedString>, ink: gpui::Rgba) -> AnyElement { div().flex_none().max_w(px(420.)).text_color(ink).child(t.into()).into_any_element() }
fn boxed() -> Div { div().flex_none().bg(ca(0, 0.55)).border_1().border_color(c(0x3d3121)).shadow(vec![shadow(0., 0., 0., 1., c(0), true), shadow(0., 2., 6., 0., c(0), true), shadow(0., 0., 16., 0., ca(0, 0.9), true)]) }

impl Render for SetupWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        woke_ui::look::draws(self.poe2);
        let now = self.now();
        let body: Vec<AnyElement> = match self.step {
            0 => self.game(&now, cx),
            1 => self.league(&now, w, cx),
            2 => {
                let mut out = vec![head("Which tools do you want?"), says_("Switched-off tools don't load, don't take hotkeys and don't poll anything. Price check is always on.", DIM)];
                if now.both(self.poe2) { out.push(says_(format!("These are {}'s tools. Tools only {} has are in Settings while you play it.", NAMES[usize::from(self.poe2)], NAMES[usize::from(!self.poe2)]), FAINT)) }
                out.push(self.drawn(self.poe2, "tools", &self.pages[usize::from(self.poe2)][1], w, cx).mx(px(-26.)).into_any_element());
                out
            }
            3 => vec![head("Updates and problems"), if now.docs.app["game"].is_string() { self.drawn(self.poe2, "updates", &self.updates, w, cx).into_any_element() } else { says_("Loading…", DIM) }],
            _ => self.ready(&now),
        };
        let last = self.step == STEPS.len() - 1;
        let foot = div().relative().flex().flex_none().items_center().gap(px(8.)).px(px(16.)).py(px(10.)).shadow(vec![shadow(0., -6., 10., -6., c(0), false)])
            .child(match &self.note { Some(n) => div().flex_1().min_w_0().text_color(DOWN).child(n.clone()), None => div().flex_1().min_w_0().text_color(FAINT).child("You can change all of this later in Settings.") })
            .when(self.step > 0, |d| d.child(ghost("back").children(word(|| "Back")).child("Back").on_click(cx.listener(|this, _, _, cx| this.go(this.step - 1, cx)))))
            .child(small("next", if last { "Finish" } else { "Next" }).when(self.finishing, |b| b.opacity(0.45).cursor_default()).on_click(cx.listener(move |this, _, _, cx| if last { this.finish(cx) } else { this.go(this.step + 1, cx) })));
        div().relative().size_full().flex().child(woke_ui::art::floor_on(woke_ui::look::worn(), GROUND, 1.)).text_color(FG).body(MD).track_focus(&self.focus).on_key_down(cx.listener(Self::key)).child(self.rail(&now, cx)).child(gpui::selectable("words",
            div().flex().flex_col().flex_1().min_w_0().child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().id("step").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).gap(px(12.)).px(px(26.)).py(px(22.)).children(body))).child(foot)))
            .child(self.popups.clone())
    }
}
