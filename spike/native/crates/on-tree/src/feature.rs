//! Draws a plan on the tree that is open in the game, and keeps it there: by the
//! key, by a tool's icon or its card. The one key tries both trees, the last
//! one first (TreeOverlay.vue, AtlasOverlay.vue, tree-toggle.ts).
use crate::plan::{Course, Plan, Tree};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::log::Log;
use woke_feature::zone::Said;
use woke_feature::{Asked, Cx, Feature, Lane, Played, topics};
use woke_ui::tips;

const BUILDS: &str = "woke-pob-builds";
const ATLAS: &str = "woke-atlas-strategies";
/// Done with once a build was drawn: the builds window's tip and the mark on its button.
pub const DRAWN: &str = "tree-overlay";
/// The one time the game's own key opened the tree and nothing was drawn.
const KEY_TIP: &str = "tree-overlay-key";
/// To the page: the key, with what to say if its atlas tree isn't open either.
pub const PAGE_KEY: &str = "tree-key";
const SAID: Duration = Duration::from_secs(3);
const TIP: Duration = Duration::from_secs(8);
/// For a card over the tree to fade, before the screen is read.
const FADE: Duration = Duration::from_millis(200);
/// For the tool whose plan it is to hear of changed settings too.
const AFTER: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which { /** The build in use, on the passive tree. */ Build, /** The picked strategy, on the atlas tree. */ Atlas }
impl Which {
    fn ops(self) -> [&'static str; 3] { match self { Which::Build => ["tree-overlay-points", "tree-overlay-fit", "tree-overlay-stop"], Which::Atlas => ["atlas-overlay-points", "atlas-overlay-fit", "atlas-overlay-stop"] } }
    fn topic(self) -> &'static str { match self { Which::Build => "tree-overlay", Which::Atlas => "atlas-overlay" } }
    /// crates/over's name for it.
    fn of(self) -> &'static str { match self { Which::Build => "build", Which::Atlas => "atlas" } }
    fn closed(self) -> &'static str { match self { Which::Build => "Open the passive tree first (no tree found on screen).", Which::Atlas => "Open the atlas tree first (no tree found on screen)." } }
}
/// Why there is no plan, in words for the player.
#[derive(Clone, Debug, PartialEq)]
pub enum No { /** None is picked, or its tool is off. */ Picked(String), /** There is one, but it can't be drawn: always said. */ Broken(String) }
/// The plan as it is now. Asked on this feature's own thread, at each press.
pub type Source = Arc<dyn Fn() -> Result<Plan, No> + Send + Sync>;
#[derive(Clone, Default)]
pub struct Sources { pub build: Option<Source>, /** None: the page still draws the atlas tree, and has the key when the passive tree isn't open. */ pub atlas: Option<Source> }
/// What it needs of the app: a drawing over the game (`tree-marks` of crates/over), and a note.
pub trait Outside: Send + Sync + 'static {
    fn draw(&self, what: Value);
    fn say(&self, text: &str, stays: Duration);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Else { /** That the tree isn't open. */ Say, /** The tool's window opens instead. */ Open }
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its key: whichever tree is open, or away with what is drawn.
    Press,
    /// Its icon, card or menu.
    Toggle(Which, Else),
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Shown {
    /// What is drawn now, for the ticks and buttons of the tools.
    pub on: Option<Which>,
    /// The screen is being read for it.
    pub busy: bool,
}

struct Drawn { which: Which, course: Arc<Course>, /** The first look found it. */ found: bool, reading: bool, /** Something changed while the screen was read. */ again: bool, /** The reader has this course's other lines. */ sent: bool }
/// Trees still to be tried. `last`: said when none was open.
#[derive(Default)]
struct Tries { left: VecDeque<(Which, Plan)>, last: Option<String>, open: Option<&'static str>, /** Its key was pressed. */ key: bool }

pub struct OnTree {
    outside: Arc<dyn Outside>,
    from: Sources,
    on: Option<Drawn>,
    tries: Tries,
    /// Which was drawn last: most likely the one that's open again.
    atlas_first: bool,
    /// The trees whose points the reader has.
    points: [Option<Arc<Tree>>; 2],
    /// Another one each time something starts or stops: a late answer is for nobody.
    turn: u32,
    /// The reader tells the game's own key for the tree.
    tip: bool,
}

impl OnTree {
    pub fn new(outside: Arc<dyn Outside>, from: Sources) -> OnTree { OnTree { outside, from, on: None, tries: Tries::default(), atlas_first: false, points: [None, None], turn: 0, tip: false } }
    fn plan(&self, w: Which) -> Result<Plan, No> {
        let (from, none) = match w { Which::Build => (&self.from.build, "Pick an active build in PoB builds first."), Which::Atlas => (&self.from.atlas, "Select an atlas strategy with a tree first.") };
        from.as_ref().map_or(Err(No::Picked(none.into())), |f| f())
    }
    fn say(&self, text: &str) { self.outside.say(text, SAID) }

    fn press(&mut self, cx: &mut Cx<Self>) {
        // Two reads at once would see each other's marks.
        if self.on.as_ref().is_some_and(|o| !o.found) { return }
        if self.on.is_some() { return self.stop(cx) }
        if cx.played().poe2() { return }
        let (mut both, mut why, mut broken) = (vec![], None, None);
        for w in if self.atlas_first { [Which::Atlas, Which::Build] } else { [Which::Build, Which::Atlas] } {
            if w == Which::Atlas && self.from.atlas.is_none() { continue }
            match self.plan(w) {
                Ok(p) => both.push((w, p)),
                Err(No::Broken(e)) => broken = Some(e),
                // About a tool that's off there is nothing to pick.
                Err(No::Picked(e)) => if w == Which::Build || why.is_none() { why = Some(e) },
            }
        }
        let last = match both[..] { [] => { if let Some(e) = broken.or(why) { self.none_open(e, cx) } return } [(w, _)] => w.closed(), _ => "Open the passive tree or the atlas tree first (neither found on screen)." };
        if let Some(e) = broken { self.say(&e) }
        self.tries = Tries { left: both.into(), last: Some(last.into()), open: None, key: true };
        self.next(cx)
    }
    /// The key found nothing to draw on.
    fn none_open(&self, why: String, cx: &Cx<Self>) { if self.from.atlas.is_some() { self.say(&why) } else { cx.tell_page(PAGE_KEY, why.into()) } }
    fn toggle(&mut self, w: Which, or: Else, cx: &mut Cx<Self>) {
        // Not read off the screen yet in PoE 2.
        if cx.played().poe2() { if or == Else::Open { self.open(w, cx) } return }
        if self.on.as_ref().is_some_and(|o| !o.found) { return }
        if self.on.as_ref().is_some_and(|o| o.which == w) { return self.stop(cx) }
        match self.plan(w) {
            Ok(p) => {
                self.stop(cx);
                self.tries = Tries { left: [(w, p)].into(), last: (or == Else::Say).then(|| w.closed().into()), open: (or == Else::Open).then_some(match w { Which::Build => BUILDS, Which::Atlas => ATLAS }), key: false };
                // What was clicked goes first, or it's over the tree in the picture.
                self.turn += 1;
                let turn = self.turn;
                cx.later(Lane::Aside, || std::thread::sleep(FADE), move |(), f, cx| if f.turn == turn { f.next(cx) });
            }
            Err(No::Picked(_) | No::Broken(_)) if or == Else::Open => self.open(w, cx),
            Err(No::Picked(e) | No::Broken(e)) => self.say(&e),
        }
    }
    fn open(&self, w: Which, cx: &Cx<Self>) { cx.open(match w { Which::Build => BUILDS, Which::Atlas => ATLAS }, Value::Null) }
    /// The next tree to try; none left: nothing is open.
    fn next(&mut self, cx: &mut Cx<Self>) {
        self.turn += 1;
        cx.changed();
        if let Some((which, plan)) = self.tries.left.pop_front() {
            self.on = Some(Drawn { which, course: Arc::new(Course::new(&Arc::new(plan), 0)), found: false, reading: false, again: false, sent: false });
            return self.read(true, cx)
        }
        let t = std::mem::take(&mut self.tries);
        if let Some(e) = t.last { if t.key { self.none_open(e, cx) } else { self.say(&e) } }
        if let Some(kind) = t.open { cx.open(kind, Value::Null) }
    }
    fn stop(&mut self, cx: &mut Cx<Self>) {
        self.turn += 1;
        self.tries = Tries::default();
        let Some(o) = self.on.take() else { return };
        self.outside.draw(json!({ "kind": "tree-marks", "of": o.which.of(), "marks": null }));
        cx.ask_later(Lane::Aside, o.which.ops()[2], Value::Null, |_, _, _| {});
        cx.changed();
    }

    /// Looks where the tree is and which lines are lit. `fresh`: a new press, so nothing is known of it.
    fn read(&mut self, fresh: bool, cx: &mut Cx<Self>) {
        let Some(o) = &mut self.on else { return };
        if std::mem::replace(&mut o.reading, true) { o.again = true; return }
        o.again = false;
        let (which, course, sent, turn) = (o.which, o.course.clone(), o.sent, self.turn);
        let known = &mut self.points[which as usize];
        let tree = &course.plan().tree;
        if !known.as_ref().is_some_and(|k| Arc::ptr_eq(k, tree)) {
            *known = Some(tree.clone());
            let points = tree.points();
            cx.ask_later(Lane::Aside, which.ops()[0], points, move |a, f, cx| match a { Ok(_) => f.look(which, course, sent, fresh, turn, cx), Err(e) => f.answered(which, course, fresh, turn, Err(e), cx) });
        } else { self.look(which, course, sent, fresh, turn, cx) }
    }
    fn look(&mut self, which: Which, course: Arc<Course>, sent: bool, fresh: bool, turn: u32, cx: &mut Cx<Self>) {
        if turn != self.turn { return }
        let mut ask = json!({ "probes": course.probes(), "fresh": fresh });
        // A few thousand lines: only when they're others.
        if !sent { ask["extra"] = json!(course.off_probes()) }
        cx.ask_later(Lane::Aside, which.ops()[1], ask, move |a, f, cx| f.answered(which, course, fresh, turn, a, cx));
    }
    fn answered(&mut self, which: Which, course: Arc<Course>, fresh: bool, turn: u32, said: Asked, cx: &mut Cx<Self>) {
        if turn != self.turn { return }
        let Some(o) = &mut self.on else { return };
        o.reading = false;
        let r: Value = match said.and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())) {
            Ok(r) => r,
            Err(e) => { cx.log(&format!("on tree: {e}")); self.say(&e); return self.stop(cx) }
        };
        // Another reader than the one that got the points (the game was started again).
        if r["reason"] == "no-points" && self.points[which as usize].take().is_some() && !o.again { o.sent = false; return self.read(fresh, cx) }
        // This look was for another plan.
        if !Arc::ptr_eq(&o.course, &course) { return self.read(fresh, cx) }
        if r["ok"] != true {
            if o.found { return self.stop(cx) }
            self.on = None;
            return self.next(cx)
        }
        let lit = |v: &Value| v.as_array().into_iter().flatten().map(|b| b == true).collect::<Vec<_>>();
        let mut off = lit(&r["extraLit"]);
        o.sent = off.len() == course.off();
        if !o.sent { off.clear() }
        let f = course.found(&lit(&r["lit"]), &off);
        if !std::mem::replace(&mut o.found, true) {
            self.tries = Tries::default();
            self.atlas_first = which == Which::Atlas;
            if which == Which::Build { 
                tips::retire(DRAWN);
                if std::mem::take(&mut self.tip) { cx.ask_later(Lane::Aside, "tree-overlay-tip", false.into(), |_, _, _| {}) }
            }
            cx.changed();
        }
        // All of this one is taken: on to the next. The labyrinth's points don't come with levels, so they don't count.
        if f.left == 0 && course.stage + 1 < course.plan().stages.len() {
            (o.course, o.sent) = (Arc::new(Course::new(course.plan(), course.stage + 1)), false);
            return self.read(false, cx)
        }
        let view = json!({ "zoom": r["fit"]["zoom"], "ox": r["fit"]["ox"], "oy": r["fit"]["oy"], "width": r["width"], "height": r["height"] });
        self.outside.draw(json!({ "kind": "tree-marks", "of": which.of(), "marks": course.marks(&f, view) }));
        if o.again { self.read(false, cx) }
    }

    /// The reader tells the game's key for the tree for as long as the tip about it is still to come.
    fn tell_tip(&mut self, cx: &mut Cx<Self>) {
        let on = !cx.played().poe2() && !tips::gone(DRAWN) && tips::shows(KEY_TIP) == 0 && self.plan(Which::Build).is_ok();
        if std::mem::replace(&mut self.tip, on) != on { cx.ask_later(Lane::Aside, "tree-overlay-tip", on.into(), |_, _, _| {}) }
    }
    fn show_tip(&mut self, cx: &mut Cx<Self>) {
        if self.on.is_some() || self.plan(Which::Build).is_err() || tips::gone(DRAWN) || !tips::take(KEY_TIP, 1) { return }
        let tool = cx.tool(BUILDS);
        let key = tool.get("treeHotkey").map_or(Some("Alt + T"), |k| k.as_str());
        self.outside.say(&match key {
            Some(k) => format!("Tip: press {k} to draw your build on the passive tree. Clicking the build's dock icon does it too."),
            None => "Tip: click the build's dock icon to draw your build on the passive tree.".into(),
        }, TIP);
        self.tell_tip(cx)
    }
}

impl Feature for OnTree {
    const KINDS: &'static [&'static str] = &[BUILDS, ATLAS];
    /// The hotkeys of both tools are their own; its one key comes as `Do::Press`.
    const ONLY_LISTENS: bool = true;
    type State = Shown;
    type Do = Do;
    fn state(&self) -> Shown { Shown { on: self.on.as_ref().filter(|o| o.found).map(|o| o.which), busy: self.on.as_ref().is_some_and(|o| !o.found) } }
    fn start(&mut self, cx: &mut Cx<Self>) { cx.tick_in(AFTER) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) { match what { Do::Press => self.press(cx), Do::Toggle(w, or) => self.toggle(w, or, cx) } }
    fn settings(&mut self, cx: &mut Cx<Self>) { cx.tick_in(AFTER) }
    fn tick(&mut self, cx: &mut Cx<Self>) {
        self.tell_tip(cx);
        // Another plan, or drawn another way.
        let Some((which, name)) = self.on.as_ref().map(|o| (o.which, o.course.plan().name.clone())) else { return };
        match self.plan(which) {
            Ok(p) if p.name == name => {}
            Ok(p) => { if let Some(o) = &mut self.on { (o.course, o.sent) = (Arc::new(Course::new(&Arc::new(p), 0)), false) } self.read(false, cx) }
            Err(_) => self.stop(cx),
        }
    }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        if let Log::Live(all) = log && all.iter().any(|l| matches!(l.said, Some(Said::Area { .. } | Said::Zone(_)))) { self.stop(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.game == cx.played().game { return }
        self.stop(cx);
        (self.points, self.tip) = ([None, None], false);
        cx.tick_in(AFTER);
    }
    fn told(&mut self, topic: &str, data: &Value, cx: &mut Cx<Self>) {
        match topic {
            // Panels come up over the tree, or everything is hidden.
            topics::OVERLAY | topics::HIDDEN => if *data == true { self.stop(cx) },
            _ if topic == Which::Build.topic() && data["kind"] == "tree-key" => self.show_tip(cx),
            // The drag is followed where it's drawn. After it, or a click or the wheel, the tree is looked at again.
            _ if data["kind"] == "settle" && self.on.as_ref().is_some_and(|o| o.found && o.which.topic() == topic) => self.read(false, cx),
            _ => {}
        }
    }
    fn stop(&mut self, cx: &mut Cx<Self>) {
        OnTree::stop(self, cx);
        if std::mem::take(&mut self.tip) { cx.ask_later(Lane::Aside, "tree-overlay-tip", false.into(), |_, _, _| {}) }
    }
}
