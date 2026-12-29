//! Challenges as a part of the app that works with no window open: what the guide
//! and your profile said, the count for the icon, and the reading of the profile
//! (its page is this one's, never shown: `ui::led`). The guide's page is the
//! window's: it tells what it reads there, and ticks what `State::ticks` names.
use crate::KIND;
use crate::pages::{self, PRIVACY, Reached, Read, Told};
use crate::progress::{self, Merged};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_base::text::trim;
use woke_feature::{Cx, Feature, Lane};
use woke_window::place::move_size;

/// How wide the window is without the guide.
pub const LIST: f32 = 296.;
/// Opened with a profile read longer ago than this, it's read again.
const AGAIN: i64 = 5 * 60_000;
/// Twenty reads a second apart, and the time the browser may take to start.
const GIVES_UP: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq)]
pub enum Problem { NoAccount, Nobody(String), Private, Failed, /** The guide is another league's. */ Other }

#[derive(Clone, Debug, Default)]
pub struct State {
    /// The guide's address.
    pub guide: String,
    pub merged: Arc<Merged>,
    /// The guide was read since the app started.
    pub known: bool,
    pub synced: Option<i64>,
    pub problem: Option<Problem>,
    /// Your profile's page while it's read, and which read it is.
    pub reads: Option<(String, u32)>,
    /// To be ticked in the guide, once: the number is another each time.
    pub ticks: Option<(u32, Arc<Vec<i64>>)>,
    /// The one gone to last, by its place in the guide, and whether finished ones are left out.
    pub here: Option<String>,
    pub hide_done: bool,
    pub hotkey: Option<String>,
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight.
    Opened,
    Sync,
    /// The guide, or your privacy settings, in your own browser.
    Browser,
    Privacy,
    /// The icon's: with its window open.
    OpenSync,
    /// What the guide's page shows now.
    Guide(Vec<Told>),
    Ticked(u32),
    Here(String),
    HideDone(bool),
    /// What your profile's page answered in that read; none when the page is gone.
    Profile(u32, Option<Value>),
}

/// Your profile is being read: which read it is, its address, and how many answers had nothing.
struct Reads { visit: u32, url: String, tries: u32 }
#[derive(Default)]
pub struct Challenges {
    /// Its entry in the settings, as last read.
    tool: Value,
    account: String,
    /// Who is signed in to pathofexile.com: read where Settings has no other name.
    signed: String,
    guide: Vec<Told>,
    profile: Option<Vec<Reached>>,
    merged: Arc<Merged>,
    problem: Option<Problem>,
    reads: Option<Reads>,
    count: u32,
    /// Your profile is new, and what it says isn't ticked yet.
    fresh: bool,
    ticks: Option<(u32, Arc<Vec<i64>>)>,
    /// The window is let go soon after it's shut, and opened again in the middle of a fight.
    here: Option<String>,
    hide_done: bool,
}
impl Challenges {
    fn word(&self, key: &str) -> Option<String> { self.tool[key].as_str().filter(|s| !s.is_empty()).map(Into::into) }
    fn guide_url(&self) -> &str { pages::guide(self.tool["url"].as_str().unwrap_or("")) }
    fn read(&mut self, cx: &mut Cx<Self>) {
        if !cx.tool(KIND)["wokeSizes"]["guide"].is_null() { cx.change_tool(KIND, |w| { move_size(w, "guide", Some(LIST.into())); }) }
        let all = cx.settings();
        let typed = trim(all["accountName"].as_str().unwrap_or(""));
        let (tool, account) = (cx.tool(KIND), if typed.is_empty() { &self.signed } else { typed }.to_string());
        if account != self.account {
            // What another account reached isn't yours.
            (self.profile, self.reads, self.problem, self.fresh, self.ticks) = (None, None, None, false, None);
            cx.no_tick();
            self.account = account;
            self.merge(cx);
            cx.changed();
        }
        if tool != self.tool {
            if pages::guide(tool["url"].as_str().unwrap_or("")) != self.guide_url() {
                // Its numbers are its own.
                (self.guide, self.ticks, self.here) = (vec![], None, None);
                self.merge(cx)
            }
            self.tool = tool;
            cx.changed();
        }
    }
    fn signed_is(&mut self, who: &Value, cx: &mut Cx<Self>) {
        let who = who["account"].as_str().unwrap_or("");
        if self.signed == who { return }
        self.signed = who.into();
        self.read(cx)
    }
    fn merge(&mut self, cx: &mut Cx<Self>) {
        self.merged = Arc::new(progress::merge(&self.guide, self.profile.as_deref()));
        cx.changed();
    }
    /// Once for each read of the profile: one you take away after stays so until the next. Only by
    /// what the page shows now: the rows of before may be another league's.
    fn tick_off(&mut self) {
        if !std::mem::take(&mut self.fresh) || self.profile.is_none() { return }
        if self.merged.matched == 0 { self.problem = Some(Problem::Other); return }
        if !self.merged.to_tick.is_empty() { self.count += 1; self.ticks = Some((self.count, Arc::new(self.merged.to_tick.clone()))) }
    }
    /// For the icon: the guide itself loads only with the window. It was read in this league, so its count is this one's.
    fn keep(&mut self, cx: &mut Cx<Self>) {
        if self.guide.is_empty() { return }
        let (sum, league) = (progress::summary(&self.merged.rows), cx.played().league.to_string());
        if self.tool["summary"] == sum && self.tool["summaryLeague"] == league.as_str() { return }
        cx.change_tool(KIND, |w| { w["summary"] = sum; w["summaryLeague"] = league.into() });
        self.tool = cx.tool(KIND);
    }
    fn sync(&mut self, cx: &mut Cx<Self>) {
        if self.reads.is_some() { return }
        cx.changed();
        if self.account.is_empty() { self.problem = Some(Problem::NoAccount); return }
        self.count += 1;
        (self.problem, self.reads) = (None, Some(Reads { visit: self.count, url: pages::profile(&self.account), tries: 0 }));
        cx.tick_in(GIVES_UP);
    }
    fn answered(&mut self, answer: Option<Value>, cx: &mut Cx<Self>) {
        let Some(Reads { tries, .. }) = &mut self.reads else { return };
        *tries += 1;
        let how = match answer { None => Err(Problem::Failed), Some(a) => match pages::read(&a, *tries) {
            Read::Waits => return,
            Read::Got(rows) => Ok(rows),
            Read::Nobody => Err(Problem::Nobody(self.account.clone())),
            Read::Private => Err(Problem::Private),
        } };
        self.reads = None;
        cx.no_tick();
        cx.changed();
        match how {
            Err(p) => self.problem = Some(p),
            Ok(rows) => {
                (self.profile, self.fresh) = (Some(rows), true);
                let now = cx.now();
                cx.change_tool(KIND, |w| w["lastSynced"] = now.into());
                self.tool = cx.tool(KIND);
                self.merge(cx);
            }
        }
    }
}

impl Feature for Challenges {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        State {
            guide: self.guide_url().into(), merged: self.merged.clone(), known: !self.guide.is_empty(), synced: self.tool["lastSynced"].as_i64().filter(|t| *t > 0),
            problem: self.problem.clone(), reads: self.reads.as_ref().map(|r| (r.url.clone(), r.visit)), ticks: self.ticks.clone(), here: self.here.clone(), hide_done: self.hide_done, hotkey: self.word("hotkey"), title: self.word("wmTitle"),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) {
        self.read(cx);
        cx.ask_later(Lane::Files, "stash-auth-status", json!({}), |said, me, cx| if let Some(v) = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) { me.signed_is(&v, cx) })
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) { if topic == "stash-reader" { self.signed_is(data, cx) } }
    fn settings(&mut self, cx: &mut Cx<Self>) { self.read(cx) }
    fn tick(&mut self, cx: &mut Cx<Self>) { self.answered(None, cx) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Opened => if self.profile.is_none() || cx.now() - self.tool["lastSynced"].as_i64().unwrap_or(0) > AGAIN { self.sync(cx) },
            Do::Sync => self.sync(cx),
            Do::OpenSync => { cx.open(KIND, json!({})); self.sync(cx) }
            Do::Browser => cx.link(self.guide_url()),
            Do::Privacy => cx.link(PRIVACY),
            Do::Guide(rows) => {
                // It loads: what it had before stays till then.
                if rows.is_empty() { return }
                if rows != self.guide || self.fresh { self.guide = rows; self.merge(cx); self.tick_off() }
                self.keep(cx)
            }
            Do::Ticked(n) => if self.ticks.take_if(|t| t.0 == n).is_some() { cx.changed() },
            Do::Here(at) => { self.here = Some(at); cx.changed() }
            Do::HideDone(on) => { self.hide_done = on; cx.changed() }
            Do::Profile(visit, answer) => if self.reads.as_ref().is_some_and(|r| r.visit == visit) { self.answered(answer, cx) },
        }
    }
}
/// What a new entry of the tool in the settings has.
pub fn first() -> Value {
    json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Challenges", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "url": "", "hotkey": null, "dockIcon": false, "summary": null, "lastSynced": null })
}
