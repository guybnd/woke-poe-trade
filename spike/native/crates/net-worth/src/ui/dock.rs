//! The Net worth icon over the game: a number of your choice on it, and in its
//! card what your stash is worth and what changed, or the run going on
//! (WidgetNetWorth.vue's DockItem and NetWorthCard.vue). PoE 2's has the same
//! parts, of your public tabs and your sales: today's app shows only the sales there.
use super::bits::*;
use super::hold::{self, rate_tip, rate_window};
use super::{line, money_of, parts, runs as tab, two};
use crate::feature::{Do, KIND, NetWorth, Phase, State};
use crate::glance::{self, Shows};
use crate::ledger::{self, Drawn, Range};
use crate::poe2::Start;
use crate::rates::{self, HOUR, span};
use crate::runs::{self, count_label, rated_ms, unit_of};
use crate::words;
use gpui::{AnyElement, App, Div, Rgba, SharedString, WeakEntity, Window, div, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_dock::play::look::{Choice, Look, Readout, Tone};
use woke_dock::play::{Id, Ink, Tool, World, notes};
use woke_feature::Handle;
use woke_net::prices::units::format_amount;
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour};
use woke_ui::parts::chart::chart;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::look::*;
use woke_ui::parts::{On, item, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, well};
use woke_ui::widgets::tip;

const ID: Id = "net-worth";
/// Ages and waits move on this often while the card is open.
const CLOCK: f64 = 15_000.;
/// A run that was stopped can't go on: a second click within this time stops it.
const SURE: f64 = 3000.;
const PEEK: f64 = 1500.;
const HIGH: f32 = 48.;
/// The name a run is typed in under.
const NAME: &str = "run-name";
const LONGEST: usize = 40;
/// What the line is made from, and the minute it ends in.
type LineKey = (Same<ledger::Ledger>, Same<crate::history::History>, Option<u64>, usize, i64);

pub struct NetWorthIcon {
    feature: Handle<NetWorth>,
    open: bool,
    clock: f64,
    /// "Stop the run?" until then.
    sure: Option<f64>,
    /// With a run going on: its card, or what the stash is worth.
    worth: bool,
    naming: Option<String>,
    /// The last note, and when it's over.
    note: u32,
    note_over: Option<f64>,
    /// Where the mouse is on the line, and how wide that is.
    part: Rc<Cell<Option<f32>>>,
    room: Rc<Cell<f32>>,
    line: Memo<LineKey, Vec<Drawn>>,
    /// PoE 2's.
    synced: Memo<(Same<Vec<crate::poe2::Point>>, Option<u64>, i64), Vec<Drawn>>,
    known: hold::KnownKept,
}
impl NetWorthIcon {
    pub fn new(feature: Handle<NetWorth>) -> NetWorthIcon { NetWorthIcon { feature, open: false, clock: 0., sure: None, worth: false, naming: None, note: 0, note_over: None, part: Rc::default(), room: Rc::new(Cell::new(376.)), line: Memo::default(), synced: Memo::default(), known: Memo::default() } }
    fn state(&self, w: &World) -> Option<Arc<State>> { self.feature.state().filter(|s| s.poe2 == w.poe2()) }
    fn ui(&self, s: &Arc<State>, ink: &Ink) -> Ui { Ui { money: money_of(s), poe2: s.poe2, now: now_ms(), popups: ink.popups().clone(), me: WeakEntity::new_invalid(), feature: self.feature.clone(), s: s.clone() } }
}
fn shows(s: &State) -> Shows { Shows::read(s.set["glanceShows"].as_str().unwrap_or_default()) }
/// The number under the icon: the run's profit while one goes on, else what the wheel picked.
fn number(s: &State, now: i64) -> Option<Readout> {
    let (g, what) = match &s.run {
        Some(r) => (glance::Glance { league: r.league.clone(), at: r.at, chaos: r.profit_chaos, net_chaos: Some(r.profit_chaos), divine: r.divine, exalt: s.unit.exalt.filter(|_| s.poe2), ..glance::Glance::default() }, Shows::Change),
        None => (s.glance.clone()?, shows(s)),
    };
    let (text, up) = g.words(what, now)?;
    Some(Readout { text, tone: up.map(|u| if u { Tone::Up } else { Tone::Down }), min_ch: 0. })
}
fn signed_out(s: &State) -> bool { s.reader.error.as_ref().is_some_and(|e| e.kind == "signed-out") || s.reader.account.is_none() }

impl Tool for NetWorthIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.state(w) else { return Look::of(w.facts, ID, "Net worth", false) };
        let look = Look { wm_id: Some(w.window(KIND)), card_width: 400., ..Look::of(w.facts, ID, "Net worth", s.set["dockIcon"] != false) };
        let stale = (s.home && s.stale_new && s.stale > 0).then(|| s.stale.to_string());
        let open = Choice::new("Open net worth", "fas fa-window-maximize", "open");
        if s.poe2 {
            // The sync's own way of PoE 1's marks: it reads, it couldn't, or what has been up for long.
            let st = s.sync.as_ref().filter(|_| s.sync_on == Some(true)).map(|x| &x.status);
            let badge = if st.is_some_and(|x| x.running) { Some("…".into()) } else if st.is_some_and(|x| x.error.is_some()) { Some("!".into()) } else { stale };
            let stack = if s.sync_on == Some(false) || s.needs_pick { None } else { number(&s, now_ms()) };
            return Look { badge, wheel: stack.is_some(), glow: s.run.is_some(), stack, menu: std::iter::once(open).chain((s.sync_on == Some(true)).then(|| Choice::new("Sync now", "fas fa-sync-alt", "read"))).collect(), ..look }
        }
        let badge = if s.reader.running { Some("…".into()) } else if s.reader.error.is_some() { Some("!".into()) } else { stale };
        Look { badge, stack: number(&s, now_ms()), glow: s.run.is_some(), wheel: true, menu: vec![open, Choice::new("Read stash now", "fas fa-sync-alt", "read")], ..look }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let ui = self.ui(&s, ink);
        let body = if s.poe2 { self.public(&ui, ink, w.now) } else { self.stash(&ui, ink, w.now) };
        // A pinned card can be smaller.
        gpui::zoomed(ink.z, body.body(SM)).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let Some(s) = self.state(w) else { return };
        match act {
            "open" => w.say(woke_dock::play::PlayEvent::Open(w.window(KIND))),
            "read" => self.feature.act(Do::ReadStash),
            "wheel" => {
                if let Some(r) = &s.run { return w.peek_as(ID, "main", &format!("Run: {}", r.name), Some(PEEK)) }
                let Some(g) = &s.glance else { return };
                let (next, now) = (shows(&s).next(arg == "1"), now_ms());
                self.feature.act(Do::Set("glanceShows", next.id().into()));
                w.peek_as(ID, "main", &format!("{}{}", g.label(next, now), if g.words(next, now).is_some() { "" } else { ": not yet" }), Some(PEEK));
            }
            "undo" => if let Ok(n) = arg.parse() { self.note_over = None; self.feature.act(Do::Undo(n)) },
            "tab" => self.worth = arg == "worth",
            "stop" => if self.sure.take().is_some_and(|at| at > w.now) { self.feature.act(Do::Stop) } else { self.sure = Some(w.now + SURE) },
            "naming" => self.naming = Some(arg.into()),
            NAME => if let Some(n) = &mut self.naming { *n = arg.chars().take(LONGEST).collect() },
            "run-name:escape" | "cancel" => self.naming = None,
            "run-name:enter" | "start" => if can_start(&s) && let Some(name) = self.naming.take() { self.feature.act(Do::Start { name, at: None, kit: None, craft: false }) },
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, w: &mut World) {
        (self.open, self.clock) = (on, w.now + CLOCK);
        // It opens on the run again.
        if !on { (self.worth, self.sure, self.naming) = (false, None, None); self.part.set(None) }
        self.feature.act(Do::Card(on));
    }
    fn changed(&mut self, w: &mut World) {
        let Some(s) = self.state(w) else { return };
        if s.run.is_some() { self.naming = None }
        // What Start and Stop say, told while there was no window to say it.
        let Some(n) = s.note.as_ref().filter(|n| n.n != self.note) else { return };
        self.note = n.n;
        // Its window ends that one.
        if n.in_window { self.note_over = None; return }
        let number = n.n.to_string();
        w.note(ID, &n.text, n.undo.then_some(("undo", number.as_str())));
        self.note_over = Some(w.now + notes::STAYS);
    }
    fn next(&self) -> Option<f64> { [self.open.then_some(self.clock), self.sure, self.note_over].into_iter().flatten().min_by(f64::total_cmp) }
    fn tick(&mut self, w: &mut World) {
        if self.sure.is_some_and(|at| at <= w.now) { self.sure = None }
        if self.note_over.is_some_and(|at| at <= w.now) { self.note_over = None; self.feature.act(Do::NoteOver(self.note)) }
        if self.clock <= w.now { self.clock = w.now + CLOCK }
    }
}
fn can_start(s: &State) -> bool { s.run.is_none() && !s.starting && !s.ledger.points.is_empty() }

// ---- what every part is made of ----

fn frame() -> Div { div().flex().flex_col().gap(px(6.)).px(px(PAD)).py(px(8.)) }
fn dim(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }
/// The strip's numbers, each under its name in a cell as wide as the next.
fn strip(cells: Vec<AnyElement>) -> Div {
    div().placed_strip().flex().border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).children(cells.into_iter().enumerate().map(|(i, c)| div().flex_1().min_w_0().overflow_hidden().px(px(6.)).py(px(4.)).when(i > 0, |d| d.border_l_1().border_color(LINE)).child(c)))
}
impl NetWorthIcon {
    /// What the icon's count is, and the way to them.
    fn stale(ui: &Ui) -> Option<Div> {
        let s = &ui.s;
        (s.stale > 0).then(|| {
            let days = woke_net::js::num(s.set["staleDays"].as_f64().unwrap_or(crate::listed::STALE_DAYS).max(1.));
            let dot = || div().child("·");
            div().flex().flex_wrap().gap_x(px(4.)).body(SM).child(format!("{} unsold for {days}+ days", words::many(s.stale, "listing", "listings"))).child(dot())
                .child(small_link("stale-show", "Show").text_color(ACCENT).on_click(ui.tells(|| Do::Open { tab: "listed", spot: Some("stale") })))
                .when(s.stale_new, |d| d.child(dot()).child(small_link("stale-hide", "Hide").tooltip(tip("Hide the number on the icon until another listing goes stale")).on_click(ui.tells(|| Do::HideStale))))
        })
    }
}
trait Strip { fn placed_strip(self) -> Self; }
impl Strip for Div { fn placed_strip(self) -> Div { self.relative().children(woke_ui::places::spot(|| "strip")) } }
fn cell(id: &'static str, name: impl Into<SharedString>, ink: Rgba, big: bool, value: impl IntoElement) -> gpui::Stateful<Div> {
    div().placed(id).flex().flex_col().gap(px(1.)).child(caps(name)).child(div().flex().items_center().num(if big { px(16.) } else { SM }).text_color(ink).whitespace_nowrap().child(value))
}
/// A small button at the foot: its own room, dimmed when it can't be pressed.
fn small(id: &'static str, sign: Option<char>, text: impl Into<SharedString>, says: Option<&'static str>, off: bool, go: impl Fn(&mut Window, &mut App) + 'static) -> gpui::Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().justify_center().h(px(20.)).px(px(8.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(PANEL_2).body(XS).text_color(FG).whitespace_nowrap().cursor_pointer().when(!off, |d| d.hover(|s| s.border_color(GOLD))).gap(px(5.)).children(sign.map(|c| icon(c, px(10.)))).child(text.into()).when(off, |d| d.opacity(0.55).cursor_default()).when(!off, |d| d.on_click(move |_, w, cx| { cx.stop_propagation(); go(w, cx) })).when_some(says, |d, t| d.tooltip(tip(t)))
}
/// "3 × Divine Orb" and what it comes to.
fn row(ui: &Ui, id: SharedString, icon: &str, count: String, name: &str, of: item::Named, chaos: f64) -> Div {
    div().flex().items_center().gap(px(6.)).child(art(icon, 14.))
        .child(item::names(div().placed(id.clone()).flex_1().min_w_0().truncate().child(format!("{count}{name}")), of, &ui.popups, Vec::new))
        .child(div().placed(SharedString::from(format!("{id}-worth"))).flex_none().text_color(tone(Some(chaos))).child(ui.change(chaos, 12.)).tooltip(tip(ui.money.raw(chaos))))
}

// ---- PoE 2: your public tabs as they were synced, and your sales ----

/// How many of what changed, and of your last sales, the card names.
const NAMED: usize = 4;
impl NetWorthIcon {
    /// As PoE 1's, a point of the line a sync. Without the sync: your sales, and what brings the rest.
    fn public(&self, ui: &Ui, ink: &Ink, now: f64) -> Div {
        let s = &ui.s;
        let synced = s.sync_on == Some(true);
        let (tabs, run) = if synced && !s.needs_pick { self.which(frame().children(Self::stale(ui)), ui, ink) } else { (frame().children(Self::stale(ui)), None) };
        if let Some(r) = run { return self.run(tabs, ui, ink, r, now) }
        let sold = two::sold_today(ui);
        let i = rate_window(s);
        let mut cells: Vec<AnyElement> = vec![];
        let start = s.sync.as_ref().filter(|_| synced).map(|x| x.start(s.signed_in)).filter(|x| !matches!(x, Start::Done | Start::Pick(_)));
        if synced && !s.needs_pick && start.is_none() {
            let total = s.two.as_ref().map(|r| r.chaos).or(s.points.last().map(|p| p.chaos));
            cells.push(cell("card-total", "Public tabs", FG, true, match total { Some(c) => ui.sum(c, 15.), None => div().child("—") }).when_some(total, |d, c| d.tooltip(tip(ui.money.raw(c)))).into_any_element());
            if let Some(c) = s.against.as_ref().and_then(|a| a.today) { cells.push(cell("card-today", "Today", tone(Some(c)), false, two::change(ui, c, 12.)).tooltip(tip(two::TODAY)).into_any_element()) }
            let r = &s.hours.each[i];
            let rate = match r.per_hour { Some(h) => div().flex().child(two::change(ui, h, 12.)).child("/h"), None => div().child(if r.hub_only { "No maps" } else { "—" }) };
            cells.push(cell("card-rate", "Per hour", r.per_hour.map_or(DIM, |h| tone(Some(h))), false, rate).tooltip(tip(two::rate_says(ui, i))).into_any_element());
        }
        if sold.count > 0 { cells.push(cell("card-sold", "Sold today", FG, false, ui.sum(sold.chaos, 12.)).tooltip(tip(format!("From {}", words::many(sold.count, "sale", "sales")))).into_any_element()) }
        let all = tabs.when(!cells.is_empty(), |d| d.child(strip(cells)));
        if synced && s.needs_pick {
            let (lead, more) = Start::Pick(s.sync.as_ref().map_or(0, |x| x.tabs.len())).words(&Default::default(), ui.now);
            return all.child(div().placed("card-pick").child(lead)).children(more.into_iter().map(dim))
                .child(div().flex().child(small("card-pick-tabs", Some('\u{f5fd}'), "Pick tabs", None, false, { let f = ui.feature.clone(); move |_, _| f.act(Do::Open { tab: "holdings", spot: None }) })));
        }
        if let Some(start) = start { return Self::first(all, ui, &start) }
        if synced { return self.synced(all, ui, ink, i) }
        if s.signed_in == Some(false) { return all.child(dim("Sign in to pathofexile.com to see your sales and, with stash sync on, a graph of your public tabs.")).child(div().flex().child(link("sign-in", GOLD).underline().child("Sign in in Settings").on_click(ui.tells(|| Do::Settings("Game & league"))))) }
        let none = (sold.count == 0).then(|| dim(if !s.sales.list.is_empty() { "No sales today." } else if s.sales.reading { "Reading your sales…" } else { "No sales read yet." }));
        let last = (!s.sales.list.is_empty()).then(|| caps("Last sales"));
        all.children(none).children(last).children(two::last_sold(ui, NAMED)).children((s.sync_on == Some(false)).then(|| div().placed("card-sync").flex().items_center().justify_between().gap(px(8.)).pt(px(6.)).border_t_1().border_color(LINE)
            .child(dim("Turn on stash sync to see what your public tabs are worth, with the graph.").min_w_0()).child(small("card-sync-on", None, "Turn on", Some("Opens its switch in Settings"), false, { let f = ui.feature.clone(); move |_, _| f.act(Do::Settings("Net worth")) }).flex_none())))
    }
    /// Nothing read yet, in the window's words.
    fn first(all: Div, ui: &Ui, start: &Start) -> Div {
        let st = ui.s.sync.as_ref().map(|x| x.status.clone()).unwrap_or_default();
        let (lead, more) = start.words(&st, ui.now);
        let waits = st.next_sync_at.is_some_and(|n| n > ui.now);
        let f = ui.feature.clone();
        let go = match start {
            Start::Reading | Start::Done | Start::Pick(_) => None,
            // Where it says what signing in risks.
            Start::SignIn => Some(small("card-sign-in", Some('\u{f2f6}'), "Sign in in Settings", None, false, move |_, _| f.act(Do::Settings("Game & league")))),
            Start::AllOut => Some(small("card-pick-tabs", Some('\u{f5fd}'), "Pick tabs", None, false, move |_, _| f.act(Do::Open { tab: "holdings", spot: None }))),
            Start::Never | Start::Nothing | Start::Failed(_) => Some(small("card-refresh", Some('\u{f2f1}'), if *start == Start::Never { "Read my stash now" } else { "Try again" }, None, waits, move |_, _| f.act(Do::ReadStash))),
        };
        let how_far = st.progress.filter(|p| *start == Start::Reading && p.total > 0).map(|p| div().num(XS).text_color(DIM).child(format!("{} / {}", p.done, p.total)));
        all.child(div().placed("card-first").flex().justify_between().gap(px(8.)).child(lead).children(how_far)).children(more.into_iter().map(dim)).children(go.map(|b| div().flex().child(b)))
    }
    fn synced(&self, all: Div, ui: &Ui, ink: &Ink, i: usize) -> Div {
        let s = &ui.s;
        let st = s.sync.as_ref().map(|x| x.status.clone()).unwrap_or_default();
        let f = ui.clone();
        let pick = div().flex().items_center().gap(px(8.)).child(caps("Per hour"))
            .child(segmented("card-window", i, &[(0, "1h", None, FG), (1, "2h", None, FG), (2, "3h", None, FG), (3, "Today", None, FG)], on(move |i: usize, _: &mut Window, _: &mut App| f.set("rateWindow", rates::WINDOWS[i]))));
        // A sync comes hourly at most: an hour or three of them make no line. It's in divines, whatever the switch says.
        let in_div = Ui { money: words::Money { divine: s.divine, ..ui.money }, ..ui.clone() };
        let week = self.synced.get((Same(s.points.clone()), s.divine.map(f64::to_bits), ui.now / 60_000), || { let end = ui.now.max(s.points.last().map_or(0, |p| p.at)); window(&crate::poe2::series(&s.points, s.divine), end - 7 * ledger::DAY_MS, end) });
        // One sync alone is drawn flat by `window`: not a graph yet.
        let line = if s.points.len() < 2 { dim(if s.points.is_empty() { "The graph starts with the first sync." } else { "The graph starts with the second sync." }).into_any_element() } else {
            div().flex().flex_col().gap(px(2.)).child(caps("Last 7 days")).children(self.spark(&in_div, ink, week)).into_any_element()
        };
        let since = s.against.as_ref().and_then(|a| a.since.as_ref());
        let head = since.map(|x| div().placed("since-read").flex().items_center().gap(px(4.)).child(caps("Since last sync ·")).child(div().num(XS).children(x.chaos.map(|c| two::change(ui, c, 11.)))));
        let none = since.filter(|x| x.changes.is_empty()).map(|_| dim("No changes since last sync"));
        let doing = st.running.then(|| dim(st.words()));
        let off = st.running || st.next_sync_at.is_some_and(|n| n > ui.now) || s.signed_in == Some(false);
        let f = ui.feature.clone();
        let label = if st.running { "Syncing…".into() } else { st.button(ui.now) };
        let foot = div().flex().items_center().gap(px(8.)).mt(px(2.)).children(self.begin(ui, ink, st.read_at.is_some())).child(div().flex_1()).child(Self::read_line(ui))
            .child(small("card-refresh", Some('\u{f2f1}'), label, Some("Reads your public tabs from the trade site. It waits 15 minutes after the last sync"), off, move |_, _| f.act(Do::ReadStash)));
        all.child(line).child(pick).children(head).children(two::changed(ui, NAMED)).children(none).children(doing).children(self.start(ui, ink)).child(foot)
    }
}

// ---- PoE 1 ----

impl NetWorthIcon {
    fn stash(&self, ui: &Ui, ink: &Ink, now: f64) -> Div {
        let s = &ui.s;
        let all = frame().children(Self::stale(ui));
        let reader = &s.reader;
        if !s.open {
            let text = match (&reader.error, reader.last_read_at) { (Some(e), _) => e.message.clone(), _ if reader.running => "Reading your stash…".into(), (_, Some(at)) => format!("Read {}. Click to open.", words::ago_phrase(at, ui.now)), _ => "Not read yet. Click to open.".into() };
            return all.child(dim(text));
        }
        if signed_out(s) { return all.child(dim("Signed out of pathofexile.com.")).child(div().flex().child(link("sign-in", GOLD).underline().child("Sign in in Settings").on_click(ui.tells(|| Do::Settings("Game & league"))))) }
        let all = all.children(reader.error.as_ref().map(|e| div().body(SM).text_color(WARN).child(e.message.clone())));
        let (all, run) = self.which(all, ui, ink);
        match run { Some(r) => self.run(all, ui, ink, r, now), None => self.net_worth(all, ui, ink) }
    }
    /// With a run going on: its card or what the stash is worth, by the two tabs over them.
    fn which<'a>(&self, all: Div, ui: &'a Ui, ink: &Ink) -> (Div, Option<&'a runs::Glance>) {
        let Some(r) = &ui.s.run else { return (all, None) };
        let (go, back) = (ink.tells("tab", "worth"), ink.tells("tab", "run"));
        let all = all.child(div().flex().child(segmented("card-tabs", self.worth, &[(false, "Run", None, FG), (true, "Net worth", None, FG)], on(move |worth: bool, _: &mut Window, cx: &mut App| if worth { go(cx) } else { back(cx) }))));
        (all, (!self.worth).then_some(r))
    }
    fn read_line(ui: &Ui) -> Div {
        if ui.poe2 { return dim(ui.s.sync.as_ref().and_then(|x| x.status.read_at).map_or("Not synced yet".into(), |a| format!("Synced {}", words::ago_phrase(a, ui.now)))).whitespace_nowrap() }
        dim(ui.s.reader.last_read_at.map_or(String::new(), |a| format!("Read {}", words::ago_phrase(a, ui.now)))).whitespace_nowrap()
    }
    /// What it's all worth: the stash, and what is listed when that counts.
    fn total(ui: &Ui) -> Option<(f64, Option<String>)> {
        let (stash, up) = (ui.s.worth.as_ref()?.chaos, ui.s.at_faustus);
        Some((stash + up, (up != 0.).then(|| format!("Stash {} + at Faustus {} ({})", ui.money.text(stash), ui.money.text(up), if ui.money.divine.is_some() { "div" } else { "chaos" }))))
    }
    fn named(&self, ui: &Ui, key: &str, name: &str) -> item::Named {
        let held = hold::known_of(&self.known, &ui.s);
        tab::name_of(held.as_deref(), Some(key), name)
    }

    fn run(&self, all: Div, ui: &Ui, ink: &Ink, r: &runs::Glance, now: f64) -> Div {
        let s = &ui.s;
        let (count, unit) = (r.maps + r.fights, unit_of(r.maps, r.fights));
        let head = div().flex().items_baseline().gap(px(8.)).child(div().placed("run").min_w_0().truncate().label(MD).text_color(GOLD).child(r.name.clone()))
            .child(dim(format!("{} · {}", span((ui.now - r.start_at).max(0) as f64), if r.craft { "Crafting".into() } else { count_label(r.maps, r.fights) })).digits().flex_none());
        let profit = div().flex().items_baseline().gap(px(8.)).child(div().placed("run-profit").num(px(20.)).text_color(tone(Some(r.profit_chaos))).child(ui.change(r.profit_chaos, 18.))).child(dim("profit"));
        let pair = |id: &'static str, name: &'static str, ink: Rgba, c: f64| div().placed(id).flex().justify_between().items_baseline().gap(px(8.)).pb(px(2.)).border_b_1().border_color(LINE).child(div().text_color(ink).child(name)).child(div().text_color(tone(Some(c))).child(ui.change(c, 13.)));
        let outside = (r.faustus_chaos != 0.).then(|| [
            pair("run-outside", if ui.poe2 { "Sold, not in your tabs" } else { "Outside the stash" }, FG, r.faustus_chaos).tooltip(tip(if ui.poe2 { "Sold during the run, and its currency isn't in your public tabs" } else { "Listed at Faustus during the run, sold and not collected yet, and items held outside" })),
            pair("run-total", "Total", GOLD, r.profit_chaos + r.faustus_chaos),
        ]);
        let ms = rated_ms(r.time, (r.time_to.unwrap_or(r.at) - r.start_at) as f64, s.hours.time, r.craft);
        let hour = match per_hour(r.profit_chaos, ms, MIN_RUN) {
            Some(h) => div().id("run-hour").flex().child(ui.change(h, 11.)).child("/h").tooltip(tip(if r.time.is_some() { format!("Per hour, {}. {}", if r.craft && s.hours.time == RateTime::Play { RateTime::Hub } else { s.hours.time }.left_out(), rates::EVERYWHERE) } else { "Per hour of the whole run: Client.txt not read".into() })),
            None => div().id("run-hour").child("Per hour after 10 min"),
        };
        let stats = div().flex().flex_wrap().gap_x(px(12.)).gap_y(px(2.)).num(XS).text_color(DIM)
            .children((!r.craft).then(|| if count > 0. { div().flex().child(ui.change(r.profit_chaos / count, 11.)).child(format!("/{unit}")) } else { div().child("No maps yet") })).child(hour)
            .children(r.cost_per_map_chaos.filter(|_| !r.craft).map(|c| div().flex().child("Costs\u{a0}").child(ui.sum(c, 11.)).child(format!("/{unit}"))));
        let parts: Vec<(&str, f64, Rgba)> = r.time.map_or(vec![], |t| vec![("Maps", t.map + t.play, UP), ("Hideout", t.hub, GOLD), ("Away", t.off, LINE_STRONG)]).into_iter().filter(|p| p.1 >= 60_000.).collect();
        let sum: f64 = parts.iter().map(|p| p.1).sum();
        let time = (sum > 0.).then(|| [
            div().flex().h(px(6.)).gap(px(1.)).rounded(px(2.)).overflow_hidden().children(parts.iter().enumerate().map(|(i, p)| { let mut d = div(); d.style().flex_grow = Some((p.1 / sum) as f32); d.id(("time", i)).h_full().min_w(px(2.)).flex_basis(px(0.)).bg(p.2).tooltip(tip(format!("{}: {}", p.0, span(p.1)))) })),
            div().flex().flex_wrap().items_center().gap_x(px(10.)).gap_y(px(2.)).num(XS).text_color(DIM).children(parts.iter().map(|p| div().flex().items_center().gap(px(4.)).child(div().flex_none().size(px(7.)).rounded_full().bg(p.2)).child(format!("{} {}", p.0, span(p.1))))).child(div().flex_1()).child(parts::times_pick(ui, "card-time")),
        ]);
        let came = s.runs.live.as_ref().filter(|l| l.start_at == r.start_at).map(|l| l.rows().came).unwrap_or_default();
        let most = (!came.is_empty()).then(|| caps("Most income"));
        let rows = came.iter().take(3).map(|(k, t)| row(ui, format!("came-{k}").into(), &t.icon, if t.net() > 1. { format!("{} × ", format_amount(t.net())) } else { String::new() }, &t.name, self.named(ui, k, &t.name).count(t.net()), t.chaos())).collect::<Vec<_>>();
        let over = ink.tells("tab", "worth");
        let fold = div().placed("card-fold").flex().items_baseline().gap(px(8.)).pt(px(4.)).border_t_1().border_color(LINE).cursor_pointer().group("fold").child(div().text_color(DIM).child("Net worth")).children(Self::total(ui).map(|(c, says)| div().id("fold-total").child(ui.sum(c, 13.)).when_some(says, |d, t| d.tooltip(tip(t)))))
            .children(s.today.div.map(|d| { let (label, says) = glance::since(s.since_day.as_deref(), ui.now); div().id("fold-today").num(XS).text_color(tone(Some(d))).child(format!("{} {} {label}", if d >= 0. { "▲" } else { "▼" }, words::signed_shown(d))).tooltip(tip(says)) }))
            .child(div().flex_1()).child(icon('\u{f054}', px(10.)).text_color(DIM).group_hover("fold", |s| s.text_color(GOLD))).tooltip(tip("Show Net worth")).on_click(move |_, _, cx| over(cx));
        let can = !s.ledger.points.is_empty() && s.stopping.is_none();
        let word = match s.stopping { Some(Phase::Stash) => if ui.poe2 { "Syncing…" } else { "Reading stash…" }, Some(Phase::Listings) => "Stopping…", None if self.sure.is_some_and(|at| at > now) => "Stop the run?", None => "Stop" };
        let (stop, f) = (ink.tells("stop", ""), ui.feature.clone());
        let foot = div().flex().items_center().gap(px(8.)).mt(px(2.))
            .child(small("card-stop", Some('\u{f04d}'), word, Some(if can { tab::stop_says(ui.poe2) } else { "Waiting for Net worth to load" }), !can, move |_, cx| stop(cx)).when(can, |d| d.text_color(DOWN)))
            .child(small("card-open-run", None, "Open run", None, false, move |_, _| f.act(Do::Open { tab: "runs", spot: None }))).child(div().flex_1()).child(Self::read_line(ui));
        all.child(head).child(profit).children(outside.into_iter().flatten()).child(stats).children(time.into_iter().flatten()).children(most).children(rows).child(fold).child(foot)
    }

    /// The line over the picked window, from the read before it.
    fn line(&self, ui: &Ui, i: usize) -> Rc<Vec<Drawn>> {
        let s = &ui.s;
        self.line.get((Same(s.ledger.clone()), Same(s.history.clone()), s.divine.map(f64::to_bits), i, ui.now / 60_000), || {
            let end = ui.now.max(s.ledger.points.last().map_or(0, |p| p.at));
            let from = if i == 3 { woke_clock::day_start(end) } else { end - (i as i64 + 1) * HOUR };
            window(&ledger::series(&s.ledger.points, &s.history.days, Range::Week, end, s.divine), from, end)
        })
    }
    fn net_worth(&self, all: Div, ui: &Ui, ink: &Ink) -> Div {
        let (s, i) = (&ui.s, rate_window(&ui.s));
        let all = if s.reader.last_read_at.is_none() { all.children((!s.reader.running).then(|| dim("Not read yet"))) } else if let Some((total, says)) = Self::total(ui) {
            let mut cells = vec![cell("card-total", "Net worth", FG, true, ui.sum(total, 15.)).when_some(says, |d, t| d.tooltip(tip(t))).into_any_element()];
            if let Some(d) = s.today.div {
                let (label, says) = glance::since(s.since_day.as_deref(), ui.now);
                let unit = if s.divine.is_some() { "div" } else { "c" };
                cells.push(cell("card-today", if label == "today" { "Today".into() } else { label }, tone(Some(d)), false, div().flex().items_center().gap(px(4.)).child(icon(if d >= 0. { '\u{f0d8}' } else { '\u{f0d7}' }, px(10.))).child(ui.with_coin_of(words::signed_shown(d), unit, 12.))).tooltip(tip(says)).into_any_element());
            }
            let r = &s.hours.each[i];
            let rate = match r.per_hour { Some(h) => div().flex().child(ui.change(h, 12.)).child("/h"), None => div().child(if r.hub_only { "No maps" } else { "—" }) };
            cells.push(cell("card-rate", "Per hour", r.per_hour.map_or(DIM, |h| tone(Some(h))), false, rate).tooltip_show_delay(std::time::Duration::ZERO).tooltip(help(rate_tip(ui, i))).into_any_element());
            if s.at_faustus != 0. { cells.push(cell("card-faustus", "At Faustus", FG, false, ui.sum(s.at_faustus, 12.)).tooltip(tip("Listed at Faustus, not sold yet: counted in Net worth")).into_any_element()) }
            let f = ui.clone();
            let pick = segmented("card-window", i, &[(0, "1h", None, FG), (1, "2h", None, FG), (2, "3h", None, FG), (3, "Today", None, FG)], on(move |i: usize, _: &mut Window, _: &mut App| f.set("rateWindow", rates::WINDOWS[i])));
            let diff = s.ledger.diffs.last().filter(|d| Some(d.at) == s.history.counted_read_at);
            let since = diff.map(|d| div().placed("since-read").flex().items_center().gap(px(4.)).child(caps("Since last read ·")).child(div().num(XS).text_color(tone(Some(d.net_chaos))).child(ui.change(d.net_chaos, 11.))));
            let changes = diff.map(|d| ledger::card_changes(d, &s.prefs.ignored)).unwrap_or_default();
            let none = changes.is_empty().then(|| dim("No changes since last read"));
            let rows = changes.into_iter().map(|(c, sign)| {
                let count = if sign < 0. { format!("−{} × ", format_amount(c.count)) } else if c.count > 1. { format!("{} × ", format_amount(c.count)) } else { String::new() };
                row(ui, format!("change-{}", c.key).into(), &c.icon, count, &c.name, self.named(ui, &c.key, &c.name).count(c.count), c.chaos * sign)
            }).collect::<Vec<_>>();
            all.child(strip(cells)).child(div().flex().child(pick)).children(self.spark(ui, ink, self.line(ui, i))).children(since).children(rows).children(none)
        } else { all.child(dim("Waiting for poe.ninja prices…")) };
        all.children(self.start(ui, ink)).child(self.foot(ui, ink))
    }
    fn spark(&self, ui: &Ui, ink: &Ink, series: Rc<Vec<Drawn>>) -> Option<AnyElement> {
        if series.len() < 2 { return None }
        let p = line::Piece { series, sales: ui.s.sales.list.clone(), ..line::Piece::default() };
        let (part, again) = (self.part.clone(), ink.tells("hover", ""));
        let point_at: On<Option<f32>> = on(move |at: Option<f32>, _: &mut Window, cx: &mut App| if part.replace(at) != at { again(cx) });
        let (u, piece, known) = (ui.clone(), p.clone(), hold::known_of(&self.known, &ui.s));
        let press = on(move |(n, at): (usize, gpui::Point<gpui::Pixels>), w: &mut Window, cx: &mut App| {
            let field = cx.new(|cx| { let mut f = Field::number("", w, cx).steps(woke_ui::steps::Steps::from(0.).by(0.1)); f.set(line::dropped(&piece.series[n]), cx); f });
            let (was, piece, known) = (u.clone(), piece.clone(), known.clone());
            u.popups.update(cx, |pop, cx| pop.toggle(SharedString::from(format!("read {}", piece.series[n].at)), at, cx, move |w, cx| {
                let Some(s) = was.feature.state() else { return div().into_any_element() };
                line::card(&Ui { s, ..was.clone() }, &piece, n, known.as_deref(), &field, None, w, cx)
            }));
        });
        Some(div().placed("card-spark").relative().h(px(HIGH)).flex_none().child(sized(&self.room, true)).child(chart("card-line", line::chart_of(ui, &p, HIGH, false), line::hover(ui, &p, self.part.get(), self.room.get(), point_at, Some(press)))).into_any_element())
    }
    /// A run's name to type, with the last one's in it.
    fn start(&self, ui: &Ui, ink: &Ink) -> Option<Div> {
        let name = self.naming.as_ref().filter(|_| ui.s.run.is_none())?;
        let (go, no, again) = (ink.tells("start", ""), ink.tells("cancel", ""), ink.types_words(NAME, name));
        let typing = ink.box_of(NAME);
        let shown = if name.is_empty() { div().text_color(FAINT).child("Run name") } else { div().child(name.clone()) };
        let field = well(typing.is_some()).id("run-name").flex().flex_1().min_w_0().items_center().h(px(22.)).px(px(5.)).num(XS)
            .map(|d| match typing { Some(f) => d.child(div().flex_1().min_w_0().child(f)), None => d.cursor_text().child(shown.truncate()).on_click(move |_, w, cx| again(w, cx)) });
        Some(div().flex().items_center().gap(px(8.)).mt(px(2.)).child(field).child(small("card-start-go", None, if ui.s.starting { "Starting…" } else { "Start" }, None, !can_start(&ui.s), move |_, cx| go(cx)))
            .child(div().placed("card-cancel").flex_none().text_color(DIM).cursor_pointer().hover(|s| s.text_color(DOWN)).child(icon('\u{f00d}', XS)).tooltip(tip("Cancel")).on_click(move |_, _, cx| no(cx))))
    }
    fn begin(&self, ui: &Ui, ink: &Ink, read: bool) -> Option<gpui::Stateful<Div>> {
        let s = &ui.s;
        (s.run.is_none() && self.naming.is_none() && read).then(|| {
            let last = s.runs.done.first().map_or("", |r| r.name.as_str());
            let (form, typed, can) = (ink.tells("naming", last), ink.types_words(NAME, last), can_start(s));
            small("card-start", Some('\u{f04b}'), if s.starting { "Starting…" } else { "Start run" }, Some(if can { if ui.poe2 { "Start a strategy run from the last sync" } else { "Start a strategy run from the last read" } } else { "Waiting for Net worth to load" }), !can, move |w, cx| { form(cx); typed(w, cx) })
        })
    }
    fn foot(&self, ui: &Ui, ink: &Ink) -> Div {
        let r = &ui.s.reader;
        let wait = ledger::refresh_wait(r.last_read_at, r.error.as_ref().and_then(|e| e.retry_at), ui.now);
        let label = if r.running { r.progress.as_ref().map_or("reading…".into(), |p| format!("reading {}/{}", p.done, p.total)) } else if wait > 0 { format!("in {} min", (wait + 59_999) / 60_000) } else { "Refresh".to_string() };
        let f = ui.feature.clone();
        div().flex().items_center().gap(px(8.)).mt(px(2.)).children(self.begin(ui, ink, r.last_read_at.is_some())).child(div().flex_1()).child(Self::read_line(ui))
            .child(small("card-refresh", Some('\u{f2f1}'), label, Some(if wait > 0 { "Reads wait 10 minutes after the last one" } else { "Read your stash now" }), r.running || wait > 0 || r.account.is_none(), move |_, _| f.act(Do::ReadStash)))
    }
}
/// The points from `from` on; the read before starts the line at the window's
/// start. With none in it: a flat line from the last one.
fn window(all: &[Drawn], from: i64, end: i64) -> Vec<Drawn> {
    let bare = |d: &Drawn, at: i64| Drawn { at, net: None, top: vec![], ..d.clone() };
    let Some(i) = all.iter().position(|p| p.at >= from) else { return all.last().map_or(vec![], |l| vec![bare(l, from), Drawn { daily: false, ..bare(l, end) }]) };
    let first = i.checked_sub(1).map(|b| bare(&all[b], from.min(all[i].at - 1)));
    first.into_iter().chain(all[i..].iter().cloned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;
    fn at(at: i64, div: f64) -> Drawn { Drawn { at, div, net: Some(1.), top: vec!["a".into()], ..Drawn::default() } }
    fn told(l: Vec<Drawn>) -> Vec<(i64, f64, bool)> { l.iter().map(|d| (d.at, d.div, d.net.is_some())).collect() }
    #[test]
    fn the_line_fills_its_window() {
        let all = [at(10, 1.), at(20, 2.), at(30, 3.)];
        assert_eq!(told(window(&all, 15, 40)), [(15, 1., false), (20, 2., true), (30, 3., true)]);
        assert_eq!(told(window(&all, 20, 40)), [(19, 1., false), (20, 2., true), (30, 3., true)], "never at the same time as the next");
        assert_eq!(told(window(&all, 5, 40)), [(10, 1., true), (20, 2., true), (30, 3., true)], "none before it");
        assert_eq!(told(window(&all, 35, 40)), [(35, 3., false), (40, 3., false)], "nothing read in it");
        assert!(window(&[], 5, 40).is_empty());
    }
}
