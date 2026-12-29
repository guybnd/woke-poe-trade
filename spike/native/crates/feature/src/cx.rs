//! What a feature has at hand while it hears of something.
use crate::app::{App, Asked};
use crate::sound::Sound;
use crate::run::Msg;
use crate::{Feature, Played};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use woke_net::prices::book::PriceBook;
use woke_settings::Game;

/// Work away from the feature's thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane { /** Saves and reads of files: one after the other, as asked for, and all of it before the app ends. */ Files, /** What asks a site or waits: beside everything else, in no order, and given up when the app ends. */ Aside }

type Job = Box<dyn FnOnce() + Send>;

pub struct Cx<F: Feature> {
    pub(crate) app: Arc<dyn App>,
    pub(crate) played: Played,
    pub(crate) prices: Arc<PriceBook>,
    pub(crate) changed: bool,
    pub(crate) tick: Option<Instant>,
    /// While it hears a key: whether the overlay was open at the press.
    pub(crate) at_press: Option<bool>,
    pub(crate) again: bool,
    /// The entry it belongs to; none: its tool's first.
    pub(crate) entry: Option<i64>,
    pub(crate) me: Sender<Msg<F>>,
    files: Option<(Sender<Job>, std::thread::JoinHandle<()>)>,
}

impl<F: Feature> Cx<F> {
    pub(crate) fn new(app: Arc<dyn App>, played: Played, entry: Option<i64>, me: Sender<Msg<F>>) -> Cx<F> { let prices = no_prices(&played); Cx { app, played, prices, changed: true, tick: None, at_press: None, again: false, entry, me, files: None } }
    pub(crate) fn no_prices(&mut self) { self.prices = no_prices(&self.played) }

    /// Its windows and card are drawn anew, from `state`.
    pub fn changed(&mut self) { self.changed = true }
    pub fn played(&self) -> &Played { &self.played }
    pub fn now(&self) -> i64 { woke_base::time::now_ms() }

    // ---- prices ----

    /// poe.ninja's for the league played now, the same the price check and the
    /// dock use; empty until they're there. Its `rates` turn chaos into what is shown.
    pub fn prices(&self) -> &Arc<PriceBook> { &self.prices }

    /// "Try again" beside prices that didn't load: poe.ninja is asked now, not at the next turn.
    /// New ones come to `prices` as ever. After "too many requests" every reader of
    /// poe.ninja waits: then nothing is asked, and this is how long is left, to show.
    pub fn prices_again(&self) -> Duration { self.app.prices_again() }

    /// The folder with the newest items, mods and tables of the game played now, as
    /// `GameData::load` takes it. When it becomes another, `told` hears `topics::DATA`.
    pub fn data_root(&self) -> PathBuf { self.app.data_root(self.played.game) }

    // ---- time ----

    /// `tick` is called once then. One at a time: this replaces the last.
    pub fn tick_in(&mut self, wait: Duration) { self.tick = Some(Instant::now() + wait) }
    pub fn no_tick(&mut self) { self.tick = None }

    // ---- the log ----

    /// Once this is heard, `log` gets the log again as at a start: `Log::Back` with
    /// `anew`, from `back_to` on. For a feature of several tools when one of them is
    /// switched on again. Nothing comes before the log of the game played is open:
    /// that comes by itself.
    pub fn read_log_again(&mut self) { self.again = true }

    // ---- the settings ----

    pub fn settings(&self) -> Arc<Value> { self.app.settings() }
    /// Its own entry when it's of that kind, else that tool's first.
    fn is_it<'a>(&self, kind: &'a str) -> impl Fn(&Value) -> bool + 'a {
        let id = self.entry.filter(|_| F::KINDS[0] == kind);
        move |w| w["wmType"] == kind && id.is_none_or(|id| w["wmId"] == id)
    }
    /// The settings of a tool; null when it was never used. Of one that is there twice the first, or
    /// this feature's own (`OWN_COPY`).
    pub fn tool(&self, kind: &str) -> Value { let is = self.is_it(kind); widgets(&self.settings()).find(|w| is(w)).cloned().unwrap_or(Value::Null) }
    /// This one is for another entry of its tool than the first (`OWN_COPY`): what comes once is the first's to do.
    pub fn is_copy(&self) -> bool { self.entry.is_some() }
    /// Changes one thing in the settings as they are now. Set only what is meant:
    /// a value read earlier and put back undoes what others did meanwhile.
    pub fn change(&self, f: impl FnOnce(&mut Value)) {
        let mut f = Some(f);
        self.app.change(&mut |v| if let Some(f) = f.take() { f(v) });
    }
    /// The same for what `tool` reads. Nothing happens when there is none.
    pub fn change_tool(&self, kind: &str, f: impl FnOnce(&mut Value)) { self.change(|v| if let Some(w) = self.tool_in(v, kind) { f(w) }) }
    /// The same for what a player sets on a tool's card, where its window may never have been opened: with no entry
    /// it gets the one its window would begin with.
    pub fn set_tool(&self, kind: &str, f: impl FnOnce(&mut Value)) {
        self.change(|v| {
            if self.tool_in(v, kind).is_none() {
                let mut all = woke_settings::Settings::new(self.played.game, v.take());
                all.place(kind);
                *v = all.value;
            }
            if let Some(w) = self.tool_in(v, kind) { f(w) }
        })
    }
    /// What `tool` reads, in the settings that `change` has at hand: for a change of more than that.
    pub fn tool_in<'a>(&self, settings: &'a mut Value, kind: &str) -> Option<&'a mut Value> { let is = self.is_it(kind); settings["widgets"].as_array_mut()?.iter_mut().find(|w| is(w)) }

    // ---- files and sites ----

    // What asks for a file is about the game played as it's asked, however late
    // its turn comes. In `played` that is the new one: what is still to be saved
    // of the last game goes through `ask_later_in(was.game, ..)`.

    /// Waits for the answer: for small files, and in `start`.
    pub fn ask(&self, op: &str, args: &Value) -> Asked { self.app.ask(Some(self.played.game), op, args) }
    /// `ask` for work given to `later`, about that game.
    pub fn asker(&self, game: Game) -> impl Fn(&str, &Value) -> Asked + Send + Sync + 'static {
        let app = self.app.clone();
        move |op, args| app.ask(Some(game), op, args)
    }
    /// Away from this thread. `then` hears the answer here, after what came
    /// meanwhile: another game or league may be played by then.
    pub fn ask_later(&mut self, lane: Lane, op: &'static str, args: Value, then: impl FnOnce(Asked, &mut F, &mut Cx<F>) + Send + 'static) {
        self.ask_later_in(self.played.game, lane, op, args, then)
    }
    pub fn ask_later_in(&mut self, game: Game, lane: Lane, op: &'static str, args: Value, then: impl FnOnce(Asked, &mut F, &mut Cx<F>) + Send + 'static) {
        let app = self.app.clone();
        self.later(lane, move || app.ask(Some(game), op, &args), then);
    }
    pub fn later<R: Send + 'static>(&mut self, lane: Lane, work: impl FnOnce() -> R + Send + 'static, then: impl FnOnce(R, &mut F, &mut Cx<F>) + Send + 'static) {
        let me = self.me.clone();
        let app = self.app.clone();
        let job: Job = Box::new(move || match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
            Ok(r) => { let _ = me.send(Msg::Done(Box::new(move |f, cx| then(r, f, cx)))); }
            Err(_) => app.log("a feature's work away from its thread failed"),
        });
        let thread = std::thread::Builder::new().name(format!("{} {lane:?}", F::KINDS[0]));
        if lane == Lane::Aside { thread.spawn(job).expect("a thread"); return }
        let (jobs, _) = self.files.get_or_insert_with(|| {
            let (jobs, asked) = channel::<Job>();
            let thread = thread.spawn(move || for job in asked { job() }).expect("a thread");
            (jobs, thread)
        });
        let _ = jobs.send(job);
    }
    /// The files' lane to its end. What is aside goes on by itself, and nobody hears of it.
    pub(crate) fn finish(&mut self) {
        if let Some((jobs, thread)) = self.files.take() { drop(jobs); let _ = thread.join(); }
    }

    // ---- the game and the player ----

    /// The overlay is open over the game. False: you play, or are in another program.
    pub fn overlay_up(&self) -> bool { self.at_press.unwrap_or_else(|| self.app.overlay_up()) }

    /// Types it into the game's chat; `sent` hears what became of it, by this number.
    /// The feature tells the player when it was lost: nobody else does.
    pub fn chat(&self, text: &str) -> u32 { self.app.chat(text) }
    pub fn search_stash(&self, text: &str) { self.app.search_stash(text) }
    pub fn sound(&self, sound: Sound) { self.app.sound(sound) }
    /// A tool's window; its own when it has one of several.
    pub fn open(&self, kind: &str, to: Value) { match self.entry.filter(|_| F::KINDS[0] == kind) { Some(id) => self.app.open_copy(kind, id, to), None => self.app.open(kind, to) } }
    /// Its window waits for the overlay: a change of `wmWants` in the settings doesn't open one.
    pub fn show(&self, kind: &str) { self.app.show(kind) }
    pub fn marks(&self, target: &str) { self.app.marks(target) }
    /// A web page in the player's own browser; nothing but http and https opens.
    pub fn link(&self, url: &str) { self.app.link(url) }
    pub fn alert(&self, title: &str, body: &str) { self.app.alert(title, body) }
    /// Something over the game: `App::over`.
    pub fn over(&self, what: Value) { self.app.over(what) }
    pub fn tell_page(&self, topic: &str, data: Value) { self.app.tell_page(topic, data) }
    pub fn log(&self, line: &str) { self.app.log(line) }
}

fn no_prices(p: &Played) -> Arc<PriceBook> { Arc::new(PriceBook::empty(&p.league, p.poe2())) }
fn widgets(v: &Value) -> impl Iterator<Item = &Value> { v["widgets"].as_array().into_iter().flatten() }
