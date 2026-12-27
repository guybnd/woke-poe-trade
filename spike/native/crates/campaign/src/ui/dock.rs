//! What they show over the game: an icon each, and its card. After the dock
//! parts of WidgetCampaign.vue, CampaignBuild.vue, WidgetRunTimer.vue and WidgetLab.vue.
use super::*;
use crate::acts::Band;
use crate::build::Plan;
use crate::feature::{Card, Do, Levelling, Shown, TIMER, Times};
use crate::lab::{LABS, Lab, until_reset};
use crate::labs::{self, LAB, Labs, Layout, Picture};
use crate::marks::{Racing, Tone as Mark, readouts};
use crate::route::{Kind, Part, Step, text};
use crate::runs::{RowState, Run};
use crate::timer::Look as Numbers;
use crate::words::{craft_names, craft_title, duration, kind_icon};
use gpui::{AnyElement, FontWeight, StrikethroughStyle, StyledText, InteractiveText, TextRun, font, relative};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look, Readout, Steady, Tone};
use woke_dock::play::{Held, Id, Ink, PlayEvent, Tool, World};
use woke_feature::Handle;
use woke_net::prices::special::Viscera;
use woke_on_tree::feature::{Do as Draw, Else, OnTree, Which};
use woke_settings::Game;
use woke_ui::art;
use woke_ui::parts::item::{Named, tipped, tooltip};
use woke_ui::parts::item_text::from_name;
use woke_ui::parts::zoomable::across;
use woke_ui::places::word;
use woke_ui::widgets::{Act, item_picture, whole};

const GUIDE_ICON: Id = "campaign";
const TIMER_ICON: Id = "run-timer";
const LAB_ICON: Id = "lab";
/// Of the settings, for all of the guide's.
const PAGE: &str = "Campaign & run timer";
const OFFERING: &str = "/images/app-icons/offering-to-the-goddess.png";
/// Of the reset's countdown.
const HALF_MINUTE: f64 = 30_000.;

/// The game's own: for a moment after the other was started the feature still has that one's.
fn mine(h: &Handle<Levelling>, poe2: bool) -> Option<Arc<Shown>> { h.state().filter(|s| (s.game == Game::Poe2) == poe2) }
fn seen(c: &Card, w: &World) -> bool { c.shows && !w.away.contains(GUIDE_ICON) }
fn ahead(ms: Option<i64>) -> Tone { match ms { None => Tone::Accent, Some(d) if d <= 0 => Tone::Up, Some(_) => Tone::Down } }
fn going(t: &Times) -> Option<&Run> { t.st.run.as_ref().filter(|r| r.going()) }
/// When its time is a second on.
fn next_second(r: &Run, now: f64) -> f64 { now + 1005. - r.elapsed(now as i64).rem_euclid(1000) as f64 }

// ---- the guide ----

/// The campaign guide's.
pub struct GuideIcon { of: Handle<Levelling>, /** Draws the build on the game's tree. */ tree: Handle<OnTree>, open: bool, /** The step and the key it last answered to. */ heard: Option<(Option<u32>, u32)>, next: Option<f64> }
impl GuideIcon {
    pub fn new(of: Handle<Levelling>, tree: Handle<OnTree>) -> GuideIcon { GuideIcon { of, tree, open: false, heard: None, next: None } }
    fn beat(&mut self, w: &World) {
        let s = mine(&self.of, w.poe2());
        let run = s.as_ref().and_then(|s| {
            let c = s.guide.as_ref()?;
            let ticks = w.seen.contains(GUIDE_ICON) && (self.open || w.kept.contains(GUIDE_ICON) || c.pins.iter().any(|p| p.ticks()));
            going(s.timer.as_ref()?).filter(|_| ticks)
        });
        self.next = run.map(|r| next_second(r, w.now));
    }
}
impl Tool for GuideIcon {
    fn id(&self) -> Id { GUIDE_ICON }
    fn look(&self, w: &World) -> Look {
        let s = mine(&self.of, w.poe2());
        let Some((s, c)) = s.as_ref().and_then(|s| Some((s, s.guide.as_ref()?))) else { return Look::of(w.facts, GUIDE_ICON, "Campaign", false) };
        let now = w.now as i64;
        let t = s.timer.as_ref().map(|t| (t, Numbers::of(&t.st, t.rules, now)));
        let racing = t.as_ref().and_then(|(t, n)| Some(Racing { rules: t.rules, run: n.shown.run.as_ref()?, cmp: n.cmp.as_ref(), bosses: t.bosses, act: n.act, delta: n.delta, rough: n.rough() }));
        let mut menu = vec![Choice::new("Next step", "fas fa-step-forward", "step").arg("1"), Choice::new("Previous step", "fas fa-step-backward", "step").arg("-1")];
        if t.is_some() { menu.push(Choice::new("Splits and past runs", "far fa-clock", "runs").arg("splits")) }
        menu.push(Choice::new("Choose what stays on screen", "fas fa-thumbtack", "settings"));
        Look {
            badge: c.badge.clone(),
            tone: ahead(racing.as_ref().and_then(|r| r.delta)),
            progress: c.progress.map(|(done, all)| done as f32 / all.max(1) as f32),
            readouts: readouts(&c.pins, racing.as_ref(), c.level, c.pill.as_ref(), now).into_iter().map(|r| Readout { text: r.text, min_ch: r.room, tone: match r.tone { Mark::Plain => None, Mark::Up => Some(Tone::Up), Mark::Down => Some(Tone::Down), Mark::Dim => Some(Tone::Dim) } }).collect(),
            steady: c.steady.clone().map(|(text, sub)| Steady { text, sub, menu: vec![Choice::new(c.now_is, "fas fa-stopwatch", "hide").arg("now"), Choice::new("Always", "fas fa-eye-slash", "hide").arg("always")] }),
            pinnable: true, wheel: true, card_width: 384., menu,
            ..Look::of(w.facts, GUIDE_ICON, "Campaign", c.shows)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = mine(&self.of, w.poe2()) else { return div().into_any_element() };
        let Some(c) = &s.guide else { return div().into_any_element() };
        let d = Drawn { c, ink, all: w.held.get(GUIDE_ICON) == Some(&Held::Click) };
        ink.col(3.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.)).text_size(ink.px(13.)).line_height(ink.px(20.))
            .child(d.place()).child(d.steps())
            .children((!c.note.is_empty()).then(|| div().mt(ink.px(4.)).px(ink.px(8.)).py(ink.px(4.)).bg(ACCENT_SOFT).border_l(ink.px(2.)).border_color(ACCENT).rounded(px(2.)).child(c.note.clone())))
            .children(c.viscera.iter().map(|v| d.viscera(v)))
            .children(s.timer.as_ref().map(|t| d.run(t, w.now as i64)))
            .children(c.plan.as_ref().filter(|p| !p.is_empty()).map(|p| d.plan(p)))
            .children(d.all.then(|| d.hands()))
            .into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let Some(s) = mine(&self.of, w.poe2()) else { return };
        let Some(c) = &s.guide else { return };
        match act {
            "wheel" if c.asleep => {}
            "wheel" | "step" => self.of.act(Do::Step(if arg == "-1" { -1 } else { 1 })),
            "hide" => self.of.act(Do::HideStep { always: arg == "always" }),
            "follow" => self.of.act(Do::Follow(arg.into())),
            "got" => self.of.act(Do::Got(arg.split('\n').map(Into::into).collect())),
            "settings" => w.say(PlayEvent::Settings(PAGE.into())),
            // The window opens where the card may be.
            "runs" => { self.of.act(Do::Runs(if arg == "history" { "history" } else { "splits" })); if w.held.get(GUIDE_ICON) == Some(&Held::Click) { w.hold(GUIDE_ICON) } }
            "tree" => { w.shut(GUIDE_ICON); self.tree.act(Draw::Toggle(Which::Build, Else::Say)) }
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, w: &mut World) {
        self.open = on;
        if on { self.of.act(Do::Fresh) }
        self.beat(w);
    }
    fn changed(&mut self, w: &mut World) {
        self.beat(w);
        let Some(s) = mine(&self.of, w.poe2()) else { return };
        let Some(c) = &s.guide else { return };
        let now = (c.peek.as_ref().map(|p| p.0), c.hold);
        // What was before the icon was made is no news.
        let Some(was) = self.heard.replace(now) else { return };
        if now.0 != was.0 && c.steady.is_none() && let Some((_, text)) = &c.peek { w.peek(GUIDE_ICON, text) }
        // Back at none: the feature was started again, and nobody pressed.
        if now.1 != was.1 && now.1 != 0 { w.hold(GUIDE_ICON) }
    }
    fn held(&mut self, _: Option<Held>, w: &mut World) { self.beat(w) }
    fn sight(&mut self, w: &mut World) { self.beat(w) }
    fn next(&self) -> Option<f64> { self.next }
    fn tick(&mut self, w: &mut World) { self.beat(w) }
}

fn colour(k: Kind) -> Option<Rgba> {
    Some(match k {
        Kind::Area => ACCENT, Kind::Town | Kind::Waypoint | Kind::Portal => INFO, Kind::Kill => DOWN, Kind::Quest => UP, Kind::Item => WARN,
        Kind::Trial => GEM, Kind::Craft => CURRENCY, Kind::Logout => DIM, Kind::Dir | Kind::Generic => FG, Kind::Text => return None,
    })
}
/// The step's words as they're cut to fit: an item's name stays whole, for its tooltip.
/// Last: its kind's sign goes before it.
fn cut(parts: &[Part]) -> Vec<(Kind, String, bool)> {
    let mut out: Vec<(Kind, String, bool)> = vec![];
    for p in parts {
        let words: Vec<&str> = if p.kind == Kind::Item { vec![&p.text] } else { p.text.split_inclusive(' ').collect() };
        for (i, w) in words.into_iter().enumerate() {
            // A space alone belongs to the word before it.
            match out.last_mut() { Some(last) if w.trim().is_empty() => last.1.push_str(w), _ => out.push((p.kind, w.into(), i == 0)) }
        }
    }
    out
}

struct Drawn<'a> { c: &'a Card, ink: &'a Ink, /** Held open by a click: with its buttons, and all of the build. */ all: bool }
impl Drawn<'_> {
    fn small(&self) -> Div { div().text_size(self.ink.px(11.5)) }
    /// The name of a line's part.
    fn name(&self, words: impl Into<SharedString>) -> Div { div().flex_none().label(self.ink.px(13.)).spaced(0.08).text_color(FAINT).child(words.into()) }
    /// The same on the run line, in ordinary letters.
    fn plain(&self, words: impl Into<SharedString>) -> Div { self.name(words).body(self.ink.px(13.)) }
    /// A part of the card under a line.
    fn under(&self, d: Div) -> Div { d.mt(self.ink.px(4.)).pt(self.ink.px(4.)).border_t_1().border_color(LINE) }
    fn quiet(&self, id: &'static str, act: &str, arg: &str) -> gpui::Stateful<Div> {
        let ink = self.ink;
        ink.does(ink.row(4.).flex_none().h(tall(22. * ink.z)).px(ink.px(6.)).rounded(px(2.)).body(ink.px(11.5)).text_color(DIM).whitespace_nowrap(), id, act, arg).hover(|s| s.text_color(FG).bg(ACCENT_SOFT))
    }

    fn place(&self) -> Div {
        let (c, ink) = (self.c, self.ink);
        let zone = if c.zone.is_empty() { "Waiting for a zone change".to_string() } else { c.zone.clone() };
        let zone = match &c.who { Some(w) => div().placed("zone").min_w_0().truncate().children({ let z = zone.clone(); word(move || z) }).child(zone).tooltip(tip(format!("Following {}'s level-ups", w.name))), None => whole("zone", zone) };
        let level = c.level.map(|l| {
            let chip = c.pill.as_ref().map(|p| {
                let ink_of = match p.band { Band::Safe => UP, Band::Edge => WARN, Band::Penalty => DOWN };
                ink.chip().spaced(0.03).child(div().flex_none().size(ink.px(6.)).rounded_full().bg(ink_of)).child(p.chip.clone())
            });
            let d = ink.row(5.).flex_none().num(ink.px(13.)).whitespace_nowrap().relative().children(word(|| format!("Lv {l}"))).child(format!("Lv {l}")).children(chip).placed("level");
            match &c.pill { Some(p) => d.tooltip(tip(p.title.clone())), None => d }
        });
        ink.row(8.).child(zone.flex_1().label(ink.px(15.)).text_color(ACCENT)).children(level)
    }
    fn sign(&self, k: Kind) -> Option<Div> { Some(self.ink.sign(kind_icon(k)?.rsplit(' ').next()?, 10.2).mr(self.ink.px(3.))) }
    /// A step's words, each in its kind's colour, and the recipes to pick up on the way.
    fn words(&self, id: impl Into<ElementId>, parts: &[Part], crafts: &[String]) -> gpui::Stateful<Div> {
        let ink = self.ink;
        let whole = text(parts);
        div().placed(id).relative().flex().flex_wrap().flex_1().min_w_0().items_center().children(word(move || whole))
            .children(cut(parts).into_iter().enumerate().map(|(i, (kind, text, first))| {
                let mut d = div().id(("word", i)).flex().items_center().max_w_full().children(first.then(|| self.sign(kind)).flatten());
                if kind != Kind::Item { d = d.whitespace_nowrap() }
                if let Some(c) = colour(kind) { d = d.text_color(c) }
                d = match kind { Kind::Logout => d.italic(), Kind::Dir => d.font_family(NUM), Kind::Generic => d.font_weight(FontWeight::MEDIUM), _ => d };
                let item = (kind == Kind::Item).then(|| from_name(&text)).flatten();
                let d = d.child(text);
                match item { Some(n) => tipped(d, n), None => d }
            }))
            .children((!crafts.is_empty()).then(|| {
                let see = |a: f32| Rgba { a, ..CURRENCY };
                ink.row(3.).id("crafts").ml(ink.px(4.)).px(ink.px(4.)).text_size(ink.px(11.7)).line_height(ink.px(16.)).whitespace_nowrap().rounded(px(2.)).border_1().border_color(see(0.45)).bg(see(0.12)).text_color(CURRENCY)
                    .child(ink.sign("fa-hammer", 9.)).child(craft_names(crafts)).tooltip(tip(craft_title(crafts)))
            }))
    }
    /// One that is done: on one line, struck through, whole on hover where it's cut.
    fn struck(&self, s: &Step) -> gpui::Stateful<Div> {
        let (mut line, mut runs, mut items) = (String::new(), vec![], vec![]);
        let mut put = |text: &str, face, ink: Rgba, struck: bool| {
            line.push_str(text);
            let end = line.len();
            let through = struck.then(|| StrikethroughStyle { thickness: px(1.), color: Some(Rgba { a: 0.55, ..FAINT }.into()) });
            runs.push(TextRun { len: text.len(), font: face, color: ink.into(), background_color: None, underline: None, strikethrough: through });
            end - text.len()..end
        };
        for p in &s.parts {
            let ink = colour(p.kind).unwrap_or(FAINT);
            if let Some(sign) = kind_icon(p.kind) {
                let signs = gpui::Font { weight: if cfg!(windows) { FontWeight::NORMAL } else { FontWeight::BLACK }, ..font(ICONS) };
                put(&woke_dock::glyph(sign.rsplit(' ').next().unwrap_or(sign)).to_string(), signs, ink, false);
                put(" ", font(BODY), ink, false);
            }
            let at = put(&p.text, font(if p.kind == Kind::Dir { NUM } else { BODY }), ink, true);
            if let Some(of) = (p.kind == Kind::Item).then(|| from_name(&p.text)).flatten() { items.push((at, of)) }
        }
        let drawn = StyledText::new(line.clone()).with_runs(runs);
        let (as_drawn, full) = (drawn.layout().clone(), text(&s.parts));
        let said = full.clone();
        // An item's own where the mouse is on its name, else the whole step where it's cut.
        let drawn = InteractiveText::new("words", drawn).tooltip_ranges(items.iter().map(|i| i.0.clone()).collect()).tooltip(move |at, w, cx| match items.iter().find(|i| i.0.contains(&at)) {
            Some((_, of)) => tooltip(of, w, cx),
            None => (as_drawn.text() != line).then(|| tip(full.clone())(w, cx)),
        });
        div().id(("done", s.index)).flex_1().min_w_0().truncate().child(drawn).children(word(move || said))
    }
    /// The steps, joined by a line. The wheel over them moves on or back, as over the icon.
    fn steps(&self) -> Div {
        let (c, ink) = (self.c, self.ink);
        if c.steps.is_empty() { return div().text_color(DIM).child("Route finished.").children(word(|| "Route finished.")) }
        let mark = |inner: AnyElement| div().relative().flex_none().w(ink.px(10.)).h(tall(18.2 * ink.z)).flex().items_center().justify_center().child(inner);
        let dot = |of: Div| of.size(ink.px(7.)).into_any_element();
        let head = ink.row(6.).mt(ink.px(4.)).label(ink.px(13.)).text_color(DIM).child(div().flex_1().min_w_0().truncate().children(c.head.clone())).children(c.progress.map(|(done, all)| div().flex_none().num(ink.px(11.5)).child(format!("{done} of {all}"))));
        let bar = c.progress.map(|(done, all)| div().h(ink.px(4.)).mb(ink.px(3.)).rounded(px(2.)).overflow_hidden().bg(LINE).child(div().h_full().w(relative(done as f32 / all.max(1) as f32)).bg(ACCENT)));
        let behind = c.behind.iter().map(|(s, took)| ink.row(6.).items_start().text_size(ink.px(11.5)).line_height(ink.px(18.2)).text_color(FAINT)
            .child(mark(ink.sign("fa-check", 9.).text_color(ACCENT).bg(PANEL_SOLID).into_any_element()))
            .child(self.struck(s))
            .children(took.map(|t| div().flex_none().num(ink.px(11.5)).child(clock(t)).id(("took", s.index)).tooltip(tip("How long this step took")))));
        let ahead = c.steps.iter().enumerate().map(|(i, s)| {
            let now = i == 0;
            let sign = if now {
                // Turned on its corner.
                diamond(ink.px(10.)).into_any_element()
            } else { dot(div().rounded_full().border_1().border_color(FAINT).bg(PANEL_SOLID)) };
            let low = s.level.zip(c.level).is_some_and(|(want, have)| have < want);
            let want = s.level.map(|l| div().flex_none().id(("wants", s.index)).pl(ink.px(6.)).num(ink.px(11.5)).text_color(if low { DOWN } else { FAINT }).child(format!("lv {l}"))
                .tooltip(tip(if low { format!("Recommended level {l}: you are under it") } else { format!("Recommended level {l}") })));
            // Those of the zone you're in go with the step you're on.
            let line = ink.row(6.).items_start().child(mark(sign)).child(self.words(("step", s.index), &s.parts, if now { &c.crafts } else { &s.crafts })).children(want);
            let subs = s.subs.iter().take(if now { usize::MAX } else { 0 }).enumerate().map(|(j, sub)| div().pl(ink.px(16.)).text_size(ink.px(11.5)).text_color(DIM).child(self.words(("sub", j), sub, &[])));
            let d = div().relative().flex().flex_col().child(line).children(subs);
            if now { d.mx(ink.px(-12.)).px(ink.px(12.)).py(ink.px(3.)).bg(ACCENT_SOFT).shadow(vec![shadow(2. * ink.z, 0., 0., 0., ACCENT, true)]) } else { d.text_color(DIM) }
        });
        let rail = ink.col(3.).relative().child(div().absolute().left(ink.px(4.5)).top(tall(8. * ink.z)).bottom(tall(8. * ink.z)).w(px(1.)).bg(LINE)).children(behind).children(ahead);
        ink.steps(ink.col(3.).child(head).children(bar).child(rail))
    }
    fn viscera(&self, v: &Viscera) -> Div {
        let ink = self.ink;
        let gold = || div().flex_none().label(ink.px(13.)).text_color(GOLD);
        let from = v.act.as_ref().map(|a| {
            let d = div().id("boss").flex_none().text_color(DIM).whitespace_nowrap().child(a.boss.clone());
            if a.unsure { d.border_b_1().border_dashed().border_color(DIM).tooltip(tip("Not confirmed")) } else { d }
        });
        ink.col(1.).pt(ink.px(4.)).border_t_1().border_color(LINE).text_size(ink.px(11.5)).line_height(ink.px(17.))
            .child(ink.row(6.).child(gold().child("Viscera")).child(tipped(div().placed("viscera").min_w_0().truncate().children({ let n = v.name.clone(); word(move || n) }).child(v.name.clone()), Named::new(v.name.clone()).kind(Some("Viscera")))).child(div().flex_none().text_color(DIM).child(format!("· {}", v.slot))).child(div().flex_1()).children(from))
            .children(v.tiers.iter().map(|t| ink.row(8.).items_start().child(gold().min_w(ink.px(40.)).child(t.label.clone())).child(div().flex_1().min_w_0().text_color(MAGIC).child(t.text.clone()))))
    }

    /// The run going against your best, or that none is; a click away from the splits and the past runs.
    fn run(&self, t: &Times, now: i64) -> Div {
        let (ink, n) = (self.ink, Numbers::of(&t.st, t.rules, now));
        let time = |ms: i64| div().flex_none().num(ink.px(13.)).child(clock(ms));
        let why = "Timed before town and AFK time were kept, so this still has some of them in";
        let count = t.st.history.len();
        let runs = self.quiet("runs", "runs", "history").tooltip(tip("Past runs")).child(ink.sign("fa-list", 12.)).child("Runs").children((count > 0).then(|| div().num(ink.px(11.5)).text_color(FAINT).child(count.to_string())));
        // Bigger text takes a second line.
        let line = self.under(ink.row(6.)).flex_wrap().whitespace_nowrap();
        let Some(run) = &t.st.run else {
            let line = if count == 0 { line.child(self.plain("No run yet")).child(div().min_w_0().truncate().text_color(FAINT).child(format!("Starts in {}", t.rules.first_zone().replacen("the ", "The ", 1)))) } else {
                let best = n.best.map(|(id, ms)| {
                    let about = t.st.history.iter().any(|r| r.id == id && r.is_rough(t.st.leave()));
                    ink.row(4.).flex_none().child(div().text_color(FAINT).child("Best")).child(time(ms).text_color(DIM).child("").when(about, |d| d.flex().child(rough("best-rough", true, why).unwrap()))).into_any_element()
                });
                line.child(self.plain("No run going")).children(best)
            };
            return line.child(div().flex_1()).child(runs)
        };
        let paused = !run.finished && run.running_since.is_none();
        let open = ink.does(ink.row(6.).flex_none(), "run-times", "runs", "splits").tooltip(tip("Open your splits")).hover(|s| s.text_color(ACCENT))
            .child(self.plain("Run")).child(time(n.total).relative().children(word(|| clock(n.total)))).children(n.act.map(|a| ink.row(6.).ml(ink.px(4.)).child(self.plain("Act")).child(time(a))));
        let delta = n.delta.map(|d| ink.chip().spaced(0.03).children(rough("run-rough", n.rough(), why)).child(delta(d)));
        line.child(open).child(div().flex_1()).children(delta)
            .children(paused.then(|| ink.chip().text_color(WARN).placed("paused").child(ink.sign("fa-pause", 9.)).tooltip(tip("Paused"))))
            .child(ink.row(6.).flex_none().child(self.quiet("splits", "runs", "splits").tooltip(tip("Splits: each act against your best run")).child(ink.sign("fa-stopwatch", 12.)).child("Splits")).child(runs))
    }

    fn gem(&self, id: impl Into<ElementId>, name: &str, shown: &str) -> gpui::Stateful<Div> {
        let full = woke_pob::gems::Gems::load().find(name).map_or_else(|| name.to_string(), |g| g.name);
        tipped(div().placed(id).text_color(GEM).child(shown.to_string()).children({ let n = shown.to_string(); word(move || n) }), Named::new(full).kind(Some("SkillGem")))
    }
    /// The button that says one was bought or taken.
    fn tick(&self, id: impl Into<ElementId>, gems: &[String], why: &'static str) -> Option<gpui::Stateful<Div>> {
        let ink = self.ink;
        self.all.then(|| ink.does(div().flex().flex_none().items_center().justify_center().size(ink.px(16.)).text_color(DIM), id, "got", &gems.join("\n")).hover(|s| s.text_color(ACCENT)).child(tick_box(false, ink.px(11.))).tooltip(tip(why)))
    }
    /// What the build in use says to get.
    fn plan(&self, p: &Plan) -> Div {
        let (c, ink) = (self.c, self.ink);
        let bare = |n: &str| n.strip_suffix(" Support").unwrap_or(n).to_string();
        let row = || ink.row(6.).min_w_0();
        let right = |words: String| self.small().flex_none().text_color(DIM).whitespace_nowrap().child(words);
        let mut d = self.under(ink.col(1.));
        if let Some((title, url)) = p.tree.as_ref().filter(|_| self.all) {
            let words = format!("Tree: {title}");
            // Its tooltip has the address: a build's file may be from someone else.
            let title = match url {
                Some(u) => { let u = u.clone(); ink.row(5.).min_w_0().placed("tree").text_color(ACCENT).cursor_pointer().hover(|s| s.underline()).tooltip(tip(u.clone())).on_click(move |_, _, cx| cx.open_url(&u)).child(ink.sign("fa-external-link-alt", 11.)).child(div().min_w_0().truncate().child(words)) }
                None => whole("tree", words),
            };
            let how = format!("Open the passive tree in game, then click{}. A second click takes it off again.", c.tree_key.as_ref().map(|k| format!(" (or press {k})")).unwrap_or_default());
            d = d.child(row().child(title).child(div().flex_1()).child(ink.button("draw", "tree", "").child(ink.sign("fa-diagram-project", 11.)).child("Draw on tree").tooltip(tip(how))));
        }
        if !p.buys.is_empty() {
            let mut from: Vec<&str> = vec![];
            for b in &p.buys { if !from.contains(&b.npc.as_str()) { from.push(&b.npc) } }
            d = d.child(self.name(format!("In town · buy from {}", from.join(", ")))).children(p.buys.iter().enumerate().map(|(i, b)| {
                let early = c.level.is_some_and(|l| b.level > l).then(|| div().flex_none().text_color(ACCENT).child(format!("at lv {} · ", b.level)));
                row().children(self.tick(("bought", i), std::slice::from_ref(&b.name), "Got it: stop listing this gem")).child(self.gem(("buy", i), &b.name, &b.name).min_w_0().truncate()).child(div().flex_1())
                    .child(right(b.npc.clone()).flex().id(("from", i)).tooltip(tip(format!("Unlocked by {} (Act {})", b.quest, b.act))).children(early).flex_row_reverse())
            }));
        } else if let Some(n) = &p.next {
            d = d.child(row().child(div().flex_none().text_color(DIM).child("Next gem")).child(self.gem("next-gem", &n.name, &bare(&n.name)).min_w_0().truncate()).child(div().flex_none().num(ink.px(11.5)).text_color(FAINT).child(format!("· lv {}", n.level))))
                .children(n.from.clone().map(|f| whole("next-from", f).text_size(ink.px(11.5)).text_color(DIM)));
        }
        if !p.rewards.is_empty() {
            d = d.child(self.name("Quest rewards this act")).children(p.rewards.iter().enumerate().map(|(i, r)| {
                let gems = r.gems.iter().enumerate().flat_map(|(j, g)| [(j > 0).then(|| div().flex_none().text_color(GEM).child(" or ").into_any_element()), Some(self.gem(("reward", i * 100 + j), g, g).flex_none().into_any_element())]).flatten();
                row().children(self.tick(("taken", i), &r.gems, "Taken: stop listing these")).child(div().flex().flex_1().min_w_0().flex_wrap().gap_x(ink.px(4.)).children(gems))
                    .child(whole(("quest", i), r.quest.clone()).max_w(relative(0.45)).text_size(ink.px(11.5)).text_color(DIM))
            }));
        }
        if !p.links.is_empty() {
            let title = match &p.set { Some(s) => format!("Your links · {s}"), None => "Your links".into() };
            d = d.child(self.name(title)).children(p.links.iter().take(if self.all { 2 } else { 1 }).enumerate().map(|(i, l)| {
                let gems = l.gems.iter().enumerate().flat_map(|(j, g)| [(j > 0).then(|| div().flex_none().text_color(GEM).child("·").into_any_element()), Some(self.gem(("link", i * 100 + j), g, &bare(g)).flex_none().into_any_element())]).flatten();
                row().items_start().child(div().h(tall(20. * ink.z)).flex().items_center().child(self.sockets(i, &l.colours))).child(div().flex().flex_1().min_w_0().flex_wrap().gap_x(ink.px(4.)).children(gems))
            }));
        }
        d
    }
    fn sockets(&self, i: usize, colours: &[char]) -> impl IntoElement + use<> {
        let ink = self.ink;
        let of = |k: char| match k { 'r' => (0xc8463d, "red"), 'g' => (0x59a64a, "green"), 'b' => (0x4a78d0, "blue"), _ => (0xd9d4c8, "white") };
        let title = colours.iter().map(|k| of(*k).1).collect::<Vec<_>>().join(" - ");
        div().flex().flex_none().items_center().id(("sockets", i)).tooltip(tip(title)).children(colours.iter().enumerate().flat_map(|(j, k)| [
            (j > 0).then(|| div().w(ink.px(4.)).h(ink.px(2.)).bg(FAINT)),
            Some(div().size(ink.px(8.)).rounded_full().bg(gpui::rgb(of(*k).0)).border_1().border_color(Rgba { r: 0., g: 0., b: 0., a: 0.35 })),
        ]).flatten())
    }

    /// Steps by hand, the other character, and what the mouse and the keys do.
    fn hands(&self) -> Div {
        let (c, ink) = (self.c, self.ink);
        let arrow = |id: &'static str, sign: &str, title: &'static str, by: &str| ink.button(id, "step", by).w(tall(24. * ink.z)).px_0().justify_center().child(ink.sign(sign, 11.)).tooltip(tip(title));
        let other = c.other.as_ref().map(|o| self.quiet("follow", "follow", &o.name).child(ink.sign("fa-exchange-alt", 12.)).child(o.name.clone()).tooltip(tip(format!("Follow {} ({}, level {}) instead", o.name, o.class, o.level))));
        let keys = [&c.back_key, &c.on_key].into_iter().flatten().map(|k| ink.keys(k)).collect::<Vec<_>>();
        let does = |act: Act, words: &'static str| ink.row(4.).child(act.sign()).child(words);
        let known = !keys.is_empty();
        let line = ink.row(10.).flex_wrap().text_size(ink.px(11.)).text_color(FAINT).whitespace_nowrap().child(does(Act::Wheel, "Step"))
            .children(known.then(|| ink.row(4.).children(keys).child("Step"))).child(does(Act::Click, "Unpin")).child(div().flex_1())
            .children((!known).then(|| ink.does(ink.keys("Set keys"), "set-keys", "settings", "").hover(|s| s.text_color(FG)).tooltip(tip("Set step keys in Settings"))));
        ink.col(3.).child(self.under(ink.row(4.)).child(arrow("back", "fa-chevron-left", "Step back", "-1")).child(arrow("on", "fa-chevron-right", "Step done", "1")).child(div().flex_1()).children(other)).child(line)
    }
}
/// The step you're on: a square on its corner, with a glow.
fn diamond(size: gpui::Pixels) -> Div {
    div().relative().size(size).child(div().absolute().inset_0().m(size * 0.3).rounded_full().shadow(vec![shadow(0., 0., 5., 1., ACCENT, false)]))
        .child(gpui::canvas(|_, _, _| (), |b, _, w, _| {
            let mut p = gpui::PathBuilder::fill();
            p.move_to(gpui::point(b.center().x, b.top()));
            for to in [gpui::point(b.right(), b.center().y), gpui::point(b.center().x, b.bottom()), gpui::point(b.left(), b.center().y)] { p.line_to(to) }
            p.close();
            if let Ok(p) = p.build() { w.paint_path(p, ACCENT) }
        }).absolute().inset_0())
}

// ---- the run timer ----

/// The run timer's: there only where the guide's isn't.
pub struct TimerIcon { of: Handle<Levelling>, open: bool, next: Option<f64> }
impl TimerIcon {
    pub fn new(of: Handle<Levelling>) -> TimerIcon { TimerIcon { of, open: false, next: None } }
    /// Past the campaign, and where the guide's icon is, it has nothing to add.
    fn shows(s: &Shown, w: &World) -> bool {
        s.timer.as_ref().is_some_and(|t| t.st.run.as_ref().is_some_and(|r| !r.finished)) && !s.guide.as_ref().is_some_and(|c| c.asleep || seen(c, w))
    }
    fn beat(&mut self, w: &World) {
        let s = mine(&self.of, w.poe2());
        // Its badge has seconds too.
        self.next = s.as_ref().filter(|_| w.seen.contains(TIMER_ICON)).and_then(|s| going(s.timer.as_ref()?)).map(|r| next_second(r, w.now));
    }
}
impl Tool for TimerIcon {
    fn id(&self) -> Id { TIMER_ICON }
    fn look(&self, w: &World) -> Look {
        let s = mine(&self.of, w.poe2()).filter(|s| TimerIcon::shows(s, w));
        let Some(t) = s.as_ref().and_then(|s| s.timer.as_ref()) else { return Look::of(w.facts, TIMER_ICON, "Run timer", false) };
        let past = Numbers::of(&t.st, t.rules, w.now as i64).delta;
        let pause = if going(t).is_some() { Choice::new("Pause run", "fas fa-pause", "pause") } else { Choice::new("Resume run", "fas fa-play", "pause") };
        Look { badge: past.map(delta), tone: ahead(past), wm_id: Some(w.window(TIMER)), card_width: 272., menu: vec![pause, Choice::new("End run", "fas fa-flag-checkered", "end")], ..Look::of(w.facts, TIMER_ICON, "Run timer", true) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let s = mine(&self.of, w.poe2());
        let Some((t, run)) = s.as_ref().and_then(|s| { let t = s.timer.as_ref()?; Some((t, t.st.run.as_ref()?)) }) else { return div().into_any_element() };
        let now = w.now as i64;
        let (n, total) = (Numbers::of(&t.st, t.rules, now), run.elapsed(now));
        let row = |name: String, right: Div| ink.row(8.).justify_between().num(ink.px(13.)).child(div().body(ink.px(13.)).min_w_0().truncate().text_color(DIM).child(name)).child(right.flex_none());
        let time = |ms: i64| div().child(clock(ms));
        let act = n.rows.iter().find(|r| r.state == RowState::Current);
        let raced = n.cmp.as_ref().filter(|c| n.best.map(|b| b.0) != Some(c.id)).map_or("PB".into(), |c| date(c.started_at));
        let head = match &run.zone { z if z.is_empty() => t.rules.label(run.act), z => format!("{} · {z}", t.rules.label(run.act)) };
        ink.col(4.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(8.)).line_height(ink.px(20.))
            .child(whole("where", head).label(ink.px(15.)).text_color(ACCENT))
            .child(row("Run".into(), time(n.total)))
            .when(n.town > 0, |d| d.child(row("Out of town".into(), time(total - n.town))).child(row("Town & hideout".into(), time(n.town))))
            .children(act.map(|a| row("Act".into(), time(a.segment.unwrap_or(0)).flex().children(a.cmp_segment.map(|c| div().text_color(FAINT).whitespace_nowrap().child(format!(" / {}", clock(c))))))))
            .child(row("Zone".into(), time(total - run.zone_since_ms)))
            .children(n.delta.map(|d| row(format!("vs {raced}"), div().text_color(tone(Some(d))).child(delta(d)))))
            .children(run.running_since.is_none().then(|| div().flex().child(ink.chip().text_color(WARN).child(ink.sign("fa-pause", 9.)).child("Paused"))))
            .into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, _: &mut World) { match act { "pause" => self.of.act(Do::Pause), "end" => self.of.act(Do::End), _ => {} } }
    fn opened(&mut self, on: bool, w: &mut World) { self.open = on; self.beat(w) }
    fn changed(&mut self, w: &mut World) { self.beat(w) }
    fn held(&mut self, _: Option<Held>, w: &mut World) { self.beat(w) }
    fn sight(&mut self, w: &mut World) { self.beat(w) }
    fn next(&self) -> Option<f64> { self.next }
    fn tick(&mut self, w: &mut World) { self.beat(w) }
}

// ---- the lab ----

/// The Labyrinth's, with the day's layout. PoE 1 only.
pub struct LabIcon { of: Handle<Labs>, open: bool, /** The word it last said, and whether its card was to be held. */ heard: (Option<u32>, bool), new: bool, next: Option<f64> }
impl LabIcon {
    pub fn new(of: Handle<Labs>) -> LabIcon { LabIcon { of, open: false, heard: (None, false), new: true, next: None } }
    fn beat(&mut self, w: &World) { self.next = (w.seen.contains(LAB_ICON) && (self.open || w.kept.contains(LAB_ICON))).then_some(w.now + HALF_MINUTE) }
}
impl Tool for LabIcon {
    fn id(&self) -> Id { LAB_ICON }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.of.state().filter(|s| s.shows()) else { return Look::of(w.facts, LAB_ICON, "Labyrinth", false) };
        let menu = s.room.map(|_| vec![Choice::new("Open today's layout", "fas fa-map", "show"), Choice::new("Open poelab in your browser", "fas fa-external-link-alt", "room-page")]).unwrap_or_default();
        Look { badge: s.lab().map(|l| l.name()[..1].into()), wm_id: Some(w.window(LAB)), card_width: 720., menu, ..Look::of(w.facts, LAB_ICON, "Labyrinth", true) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.of.state() else { return div().into_any_element() };
        let now = w.now as i64;
        let left = duration(until_reset(now));
        let small = || div().text_size(ink.px(11.)).text_color(DIM);
        let head = ink.row(8.).px(ink.px(12.)).py(ink.px(4.)).text_size(ink.px(11.)).text_color(DIM)
            .child(ink.row(4.).flex_1().when(s.last_run(), |d| d.text_color(FG)).relative().children(s.lab().and_then(|l| word(|| format!("{} Labyrinth", l.name())))).child(s.lab().map_or("Labyrinth".into(), |l| format!("{} Labyrinth", l.name())))
                .children(s.last_run().then(|| ink.chip().id("last-run").child("Last run").tooltip(tip("Your last lab, until the first room")))))
            .child(ink.row(4.).flex_none().whitespace_nowrap().id("resets").child(outline_icon('\u{f017}', ink.px(11.))).child(div().num(ink.px(11.)).child(left.clone())).tooltip(tip(format!("Resets in {left} (labs reset at midnight UTC)"))));
        let picks = s.picks().then(|| div().flex().flex_wrap().gap(ink.px(4.)).px(ink.px(12.)).pb(ink.px(4.)).children(LABS.into_iter().map(|l| {
            let on = s.lab() == Some(l);
            ink.does(ink.chip(), ("lab", l as usize), "pick", l.id()).hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)).when(on, |d| d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON)).child(l.name())
        })));
        let old = s.layout.as_ref().and_then(|l| l.stale(now)).map(|d| banner(WARN, format!("Today's layout isn't posted yet. This one is from {d}.")));
        let body = match &s.layout {
            Some(l) => LayoutCard { layout: l.clone(), z: ink.z, failed: self.failed(ink, l) }.into_any_element(),
            None => ink.col(8.).items_center().px(ink.px(12.)).py(ink.px(20.)).child(item_picture(OFFERING, 32. * ink.z)).child(ink.chip().id("plaza").child("Aspirants' Plaza").tooltip(tip("Loads when you enter"))).into_any_element(),
        };
        div().child(head).children(picks).child(body).children(old)
            .children((!s.notes.is_empty()).then(|| small().px(ink.px(12.)).py(ink.px(4.)).child(s.notes.clone()))).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, _: &mut World) {
        let room = self.of.state().and_then(|s| s.room);
        match (act, Lab::of(arg), room) {
            ("pick", Some(l), _) => self.of.act(labs::Do::Pick(l)),
            ("page", Some(l), _) | ("room-page", _, Some(l)) => self.of.act(labs::Do::Browser(l)),
            ("show", Some(l), _) | ("show", _, Some(l)) => self.of.act(labs::Do::Show(l)),
            ("again", ..) => self.of.act(labs::Do::Again),
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, w: &mut World) { self.open = on; self.beat(w) }
    fn held(&mut self, by: Option<Held>, w: &mut World) {
        self.beat(w);
        if by.is_none() { self.of.act(labs::Do::LetGo { opens: w.opens(w.window(LAB)) }) }
    }
    fn changed(&mut self, w: &mut World) {
        let Some(s) = self.of.state() else { return };
        let was = std::mem::replace(&mut self.heard, (s.peek.as_ref().map(|p| p.0), s.held));
        if !std::mem::replace(&mut self.new, false) && was.0 != self.heard.0 && let Some((_, text)) = &s.peek { w.peek(LAB_ICON, text) }
        // By its key: up until the next press.
        if s.held != was.1 && s.held != w.held.contains_key(LAB_ICON) { w.hold(LAB_ICON) }
    }
    fn sight(&mut self, w: &mut World) { self.beat(w) }
    fn next(&self) -> Option<f64> { self.next }
    fn tick(&mut self, w: &mut World) { self.beat(w) }
}
impl LabIcon {
    fn failed(&self, ink: &Ink, l: &Layout) -> AnyElement {
        let why = if let Picture::Failed(why) = &l.picture { why.clone() } else { "the picture didn't come".into() };
        banner(DOWN, "Couldn't load the layout").id("failed").tooltip(tip(format!("Couldn't load the layout: {why}")))
            .child(ink.button("again", "again", "").child(ink.sign("fa-redo", 11.)).child("Try again"))
            .child(ink.button("show", "show", l.lab.id()).tooltip(tip("Open poelab's page in the Labyrinth window")).child("Show the page"))
            .child(ink.does(div().flex().flex_none().items_center().justify_center().size(ink.px(24.)).text_color(DIM), "page", "page", l.lab.id()).hover(|s| s.text_color(GOLD_HI)).child(ink.sign("fa-external-link-alt", 11.)).tooltip(tip("Open poelab's page in your browser"))).into_any_element()
    }
}
/// The picture as wide as the card, once it's in.
#[derive(IntoElement)]
struct LayoutCard { layout: Layout, z: f32, failed: AnyElement }
impl gpui::RenderOnce for LayoutCard {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let waits = div().h(px(192. * self.z)).mx(px(12. * self.z)).mb(px(6. * self.z)).rounded(px(2.)).bg(PANEL_2).into_any_element();
        match &self.layout.picture {
            Picture::Loading => waits,
            Picture::Failed(_) => self.failed,
            Picture::Here(url) => match art::web(url, w, cx) { Some(p) => across(p).into_any_element(), None if art::web_failed(url, w, cx) => self.failed, None => waits },
        }
    }
}
