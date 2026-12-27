//! The Labyrinth at work, with no window open: which lab you're in, and the
//! day's layout, read before you need it. PoE 1 only.
use crate::lab::{Lab, is_plaza, of_room, stale, until_reset};
use serde_json::{Value, json};
use std::time::Duration;
use woke_base::time::utc_date;
use woke_feature::facts::Facts;
use woke_feature::zone::{Kind, Said, Zone};
use woke_feature::{Cx, Feature, Lane, Log, Played};
use woke_settings::{Game, is_on};

pub const LAB: &str = "woke-lab";
/// So much of the log says where you are as the app starts.
const LOOK_BACK: i64 = 3 * 3_600_000;

pub enum Do {
    Open(Lab),
    /// The layout goes; back to that of the lab you're in, if any.
    Close,
    /// In the plaza: which one you're about to run.
    Pick(Lab),
    Again,
    /// In the player's own browser.
    Browser(Lab),
    /// The hotkey while you play: the card stays up, or is let go.
    Hold,
    /// The card was let go of some other way. `opens`: for its window.
    LetGo { opens: bool },
    /// The day's layout in the window.
    Show(Lab),
    /// Its picture's address, read from poelab's page in the window: poelab may
    /// answer the app itself with nothing but a check of the browser.
    Found(Lab, String),
    /// The window shows poelab's whole page, or just the layout.
    WholePage(bool),
}
#[derive(Clone, PartialEq, Debug)]
pub enum Picture { Loading, /** Its address. */ Here(String), Failed(String) }
#[derive(Clone, PartialEq, Debug)]
pub struct Layout { pub lab: Lab, pub picture: Picture }
impl Layout { pub fn stale(&self, now: i64) -> Option<&str> { if let Picture::Here(url) = &self.picture { stale(url, now) } else { None } } }

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Shown {
    pub in_lab: bool,
    pub plaza: bool,
    /// The room says so.
    pub room: Option<Lab>,
    /// Opened by hand.
    pub open: Option<Lab>,
    pub layout: Option<Layout>,
    /// poelab's page of that layout.
    pub page: Option<String>,
    /// The window shows all of that page rather than the picture.
    pub whole_page: bool,
    /// The hotkey keeps the card up.
    pub held: bool,
    /// Word that a layout is there, to show for a moment: another number, another word.
    pub peek: Option<(u32, String)>,
    /// Layouts load by themselves.
    pub by_itself: bool,
    /// The one the hotkey opens, and that key.
    pub usual: Option<Lab>,
    pub key: Option<String>,
    /// The player's own words.
    pub notes: String,
    /// Of the character levelling, where the guide knows it.
    pub level: Option<i64>,
}
impl Shown {
    /// The icon is there.
    pub fn shows(&self) -> bool { self.in_lab || self.open.is_some() }
    /// What the icon and its card are about: the one you opened, the room you're in, or the plaza's guess.
    pub fn lab(&self) -> Option<Lab> { self.open.or(self.room).or_else(|| self.layout.as_ref().filter(|_| self.in_lab && self.by_itself).map(|l| l.lab)) }
    /// Only a guess: your last lab, until the first room.
    pub fn last_run(&self) -> bool { self.lab().is_some() && self.room.is_none() && self.open.is_none() }
    pub fn picks(&self) -> bool { self.plaza && self.open.is_none() && self.by_itself }
}

pub struct Labs { game: Game, facts: &'static Facts, zone: Zone, now: Shown, /** The lab day of the layout. */ day: String, /** Of the load that counts. */ load: u64, tool: Value }
impl Default for Labs {
    fn default() -> Labs { Labs { game: Game::Poe1, facts: Facts::of(Game::Poe1), zone: Zone::default(), now: Shown::default(), day: String::new(), load: 0, tool: Value::Null } }
}
impl Labs {
    fn read(&mut self, cx: &Cx<Self>) {
        self.tool = if is_on(self.game, &cx.settings(), LAB) { cx.tool(LAB) } else { Value::Null };
        self.now.by_itself = self.tool["autoOpen"] != false;
        self.now.whole_page = self.tool["fullPage"] == true;
        self.now.usual = Some(self.usual());
        self.now.key = self.tool["hotkeyOverlay"].as_str().map(Into::into);
        self.now.notes = woke_base::text::trim(self.tool["notes"].as_str().unwrap_or("")).into();
        self.now.level = cx.tool(crate::feature::GUIDE)["state"]["level"].as_i64();
    }
    fn setting(&self, k: &str) -> Option<Lab> { Lab::of(self.tool[k].as_str()?) }
    fn usual(&self) -> Lab { self.setting("defaultDifficulty").unwrap_or(Lab::Uber) }
    fn page(&self, lab: Lab) -> String { lab.page(self.tool["urls"][lab.id()].as_str()).into() }
    fn ran(&mut self, lab: Lab, cx: &mut Cx<Self>) {
        if self.setting("lastDifficulty") == Some(lab) { return }
        cx.change_tool(LAB, |w| w["lastDifficulty"] = lab.id().into());
        self.tool["lastDifficulty"] = lab.id().into();
    }

    /// `say`: a word on the icon when it's there.
    fn load(&mut self, lab: Lab, say: bool, cx: &mut Cx<Self>) {
        // The same lab day's only, and not yesterday's because today's wasn't up yet.
        let (now, today) = (cx.now(), utc_date(cx.now() as f64));
        if self.day == today && self.now.layout.as_ref().is_some_and(|l| l.lab == lab && matches!(l.picture, Picture::Here(_)) && l.stale(now).is_none()) { return }
        self.day = today;
        self.load += 1;
        self.now.layout = Some(Layout { lab, picture: Picture::Loading });
        self.now.page = Some(self.page(lab));
        cx.changed();
        let load = self.load;
        cx.ask_later(Lane::Aside, "lab-layout-image", json!({ "url": self.page(lab) }), move |said, f, cx| {
            let Some(l) = f.now.layout.as_mut().filter(|_| f.load == load) else { return };
            l.picture = match said.and_then(|t| serde_json::from_str::<Option<String>>(&t).map_err(|e| e.to_string())) {
                Ok(Some(url)) if !url.is_empty() => Picture::Here(url),
                Ok(_) => Picture::Failed("no layout on the page".into()),
                Err(e) => Picture::Failed(e),
            };
            if say && matches!(l.picture, Picture::Here(_)) { f.now.peek = Some((f.now.peek.as_ref().map_or(0, |p| p.0) + 1, format!("{} lab · today's layout is ready here", lab.name()))) }
            cx.changed();
        });
    }
    fn clear(&mut self) { (self.now.layout, self.now.page) = (None, None); self.load += 1 }
    fn open(&mut self, lab: Lab, cx: &mut Cx<Self>) {
        self.now.open = Some(lab);
        // Left open, it goes when the labs change.
        cx.tick_in(Duration::from_millis(until_reset(cx.now()) as u64));
        self.load(lab, false, cx);
    }
    fn close(&mut self, cx: &mut Cx<Self>) {
        if self.now.open.take().is_none() { return }
        match self.now.room.filter(|_| self.now.in_lab && self.now.by_itself) { Some(room) => self.load(room, false, cx), None => self.clear() }
    }
    fn let_go(&mut self, cx: &mut Cx<Self>) { self.now.held = false; if !self.now.in_lab { self.close(cx) } }

    /// You went somewhere (`new`), or the place got its name.
    fn entered(&mut self, new: bool, cx: &mut Cx<Self>) {
        let was = std::mem::replace(&mut self.now.in_lab, self.zone.kind == Some(Kind::Lab));
        let in_lab = self.now.in_lab;
        self.now.room = of_room(&self.zone.area, self.zone.level.map(i64::from)).filter(|_| in_lab);
        self.now.plaza = in_lab && is_plaza(&self.zone.area);
        if was && !in_lab { (self.now.open, self.now.held) = (None, false); self.clear() }
        if let Some(room) = self.now.room { self.ran(room, cx) }
        // The plaza can't tell, so it starts with the lab you ran last, and the first room corrects it.
        let guess = self.setting("lastDifficulty").unwrap_or(self.usual());
        let lab = self.now.open.or(if self.now.plaza { Some(guess) } else { self.now.room });
        // From room to room the layout you run stays, whatever the clock says; one
        // that failed is tried again at the next plaza.
        let Some(lab) = lab.filter(|_| new && in_lab && self.now.by_itself) else { return };
        if self.now.plaza || self.now.layout.as_ref().is_none_or(|l| l.lab != lab) { self.load(lab, true, cx) }
    }
}

impl Feature for Labs {
    const KINDS: &'static [&'static str] = &[LAB];
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) { self.game = cx.played().game; self.read(cx) }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { (self.game == Game::Poe1).then(|| cx.now() - LOOK_BACK) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        if self.game != Game::Poe1 { return }
        let (mut went, mut new) = (false, false);
        for said in log.lines().iter().filter_map(|l| l.said.as_ref()) {
            went |= self.zone.hear(self.facts, said, log.live());
            new |= matches!(said, Said::Area { .. });
        }
        if went { self.entered(new, cx); cx.changed() }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        self.game = cx.played().game;
        if was.game == self.game { return }
        let peek = self.now.peek.take();
        self.load += 1;
        *self = Labs { game: self.game, load: self.load, ..Labs::default() };
        self.now.peek = peek;
        self.read(cx);
        cx.changed();
    }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let was = (self.tool["wmWants"] == "show").then(|| self.now.clone());
        self.read(cx);
        // Its window was closed: the layout goes with it, unless its card is held up.
        if was.is_some() && self.tool["wmWants"] == "hide" && !self.now.held { self.close(cx) }
        if was.is_none_or(|w| w != self.now) { cx.changed() }
    }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(lab) => self.open(lab, cx),
            Do::Close => { self.now.held = false; self.close(cx) }
            Do::Pick(lab) => { self.ran(lab, cx); self.load(lab, false, cx) }
            Do::Again => if let Some(lab) = self.now.layout.as_ref().map(|l| l.lab).or(self.now.lab()) { self.load(lab, false, cx) },
            Do::Browser(lab) => cx.link(&self.page(lab)),
            Do::Hold if self.now.held => self.let_go(cx),
            Do::Hold => {
                if self.now.open.is_none() && !(self.now.in_lab && self.now.layout.is_some()) { let lab = self.usual(); self.open(lab, cx) }
                self.now.held = true;
            }
            // The layout goes on in the window.
            Do::LetGo { opens } => if self.now.held { if opens || cx.tool(LAB)["wmWants"] == "show" { self.now.held = false } else { self.let_go(cx) } },
            Do::Show(lab) => { self.open(lab, cx); cx.open(LAB, Value::Null) }
            Do::WholePage(on) => {
                cx.change_tool(LAB, |w| w["fullPage"] = on.into());
                self.tool["fullPage"] = on.into();
                self.now.whole_page = on;
            }
            // Not one of another lab, whose page a click on that one led to.
            Do::Found(lab, url) => if !crate::lab::of_another(&url, lab) && let Some(l) = self.now.layout.as_mut().filter(|l| l.lab == lab && matches!(l.picture, Picture::Failed(_))) { l.picture = Picture::Here(url) },
        }
        cx.changed();
    }
    fn key(&mut self, _kind: &str, _id: i64, what: &str, cx: &mut Cx<Self>) {
        match what {
            // Over the game its card is what shows; with no icon there, or the overlay up, the window.
            "overlay" if !cx.overlay_up() && !cx.settings()["woke"]["dock"]["hidden"].as_array().is_some_and(|h| h.iter().any(|i| i == "lab")) => self.act(Do::Hold, cx),
            "overlay" if self.now.open.is_some() => { cx.change_tool(LAB, |w| w["wmWants"] = "hide".into()); self.act(Do::Close, cx) }
            "overlay" if cx.overlay_up() => { let lab = self.usual(); self.act(Do::Show(lab), cx) }
            // Seen once the overlay is.
            "overlay" => { let lab = self.usual(); cx.change_tool(LAB, |w| w["wmWants"] = "show".into()); self.act(Do::Open(lab), cx) }
            "external" => { let lab = self.usual(); self.act(Do::Browser(lab), cx) }
            _ => {}
        }
    }
    /// The labs changed: a layout left open is yesterday's.
    fn tick(&mut self, cx: &mut Cx<Self>) { if !self.now.in_lab { self.now.held = false; self.close(cx) } cx.changed() }
}
