//! The Trades icon over the game: how many wait, a line for each buyer, and
//! the offers with their buttons in its card (WidgetTrade.vue's DockItem).
use super::*;
use crate::book::Reply;
use crate::desk::{DockLine, Stays};
use std::collections::HashSet;
use woke_dock::play::look::{Choice, Led, Look, Tone};
use woke_dock::play::{Id, Ink, Tool, World, notes, row};

const ID: Id = "trade";
/// The hint at the card's foot, by the name it's put away under.
const HINT: &str = "trade-step-key";
/// Ages count seconds.
const SECOND: f64 = 1000.;
const HOUR: i64 = 3_600_000;

pub struct TradesIcon {
    feature: Handle<Trades>,
    /// The lines it put up last, and those of them that went before the desk took them off its list.
    had: Vec<DockLine>,
    gone: HashSet<String>,
    /// Those of the shelf when it last said so. With its pop-ups off, or the icon put away, a line never gets there.
    up: Vec<String>,
    /// `Shown::anew` of those.
    anew: u32,
    /// The last note, and when it's over.
    note: u32,
    note_over: Option<f64>,
    open: bool,
    clock: Option<f64>,
    /// How many of the history's rows are made.
    older: usize,
}
impl TradesIcon {
    pub fn new(feature: Handle<Trades>) -> TradesIcon { TradesIcon { feature, had: vec![], gone: HashSet::new(), up: vec![], anew: 0, note: 0, note_over: None, open: false, clock: None, older: history::PAGE } }
    /// What there is to show in this game.
    fn state(&self, w: &World) -> Option<Arc<Shown>> { self.feature.state().filter(|s| (s.game == Game::Poe2) == w.poe2()) }
    /// Drawn anew each second only while an age on the card has seconds.
    fn wind(&mut self, w: &World) {
        let young = |o: &crate::book::Offer| w.now as i64 - o.closed_at.unwrap_or(o.at) < HOUR;
        let ages = self.open && self.state(w).is_some_and(|s| s.offers.iter().any(|r| young(&r.offer)) || (s.history_open && s.older.iter().any(young)));
        self.clock = ages.then(|| self.clock.filter(|at| *at > w.now).unwrap_or(w.now + SECOND));
    }
    fn put_lines(&mut self, s: &Shown, w: &mut World) {
        let anew = std::mem::replace(&mut self.anew, s.anew) != s.anew;
        if s.lines == self.had && !anew { return }
        // One that is up keeps its place: to get another it goes first.
        let again = |key: &str| anew && s.offers.iter().any(|r| r.offer.id == key);
        for l in self.had.iter().filter(|l| again(&l.key) || !s.lines.iter().any(|n| n.key == l.key)) { w.unpeek(ID, Some(&l.key)) }
        self.gone.retain(|k| s.lines.iter().any(|l| l.key == *k && self.had.contains(l)));
        // All of them again: put up together, the last is on top.
        for l in s.lines.iter().filter(|l| !self.gone.contains(&l.key)) {
            // The desk knows which you closed. One on its way there is still among those it had.
            if !self.had.iter().any(|h| h.key == l.key && h.text == l.text) { w.let_back(ID, &l.key) }
            match l.stays {
                Stays::Listed => w.peek_as(ID, &l.key, &l.text, Some(f64::INFINITY)),
                Stays::Until(at) => if at as f64 > w.now { w.peek_as(ID, &l.key, &l.text, Some(at as f64 - w.now)) },
                // Its time runs from when it came.
                Stays::Usual => if !self.had.contains(l) { w.peek_as(ID, &l.key, &l.text, None) },
            }
        }
        self.had = s.lines.clone();
    }
    fn put_note(&mut self, s: &Shown, w: &mut World) {
        let Some(n) = s.note.as_ref().filter(|n| n.n != self.note) else { return };
        self.note = n.n;
        if s.window { return }
        let number = n.n.to_string();
        w.note(ID, &n.text, n.undo.then_some(("undo", number.as_str())));
        self.note_over = Some(w.now + notes::STAYS);
    }
}

impl Tool for TradesIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.state(w) else { return Look::of(w.facts, ID, "Trades", false) };
        let open = s.offers.iter().filter(|r| r.offer.is_open()).count();
        let mut menu = vec![];
        // Sends one chat line, from this click.
        if let Some(o) = s.offers.iter().map(|r| &r.offer).find(|o| Some(&o.id) == s.front.as_ref()) && let Some(step) = o.next() { menu.push(Choice::new(format!("{} {}", replies::name(step), o.who), "fas fa-reply", "step").arg(format!("{} {}", replies::name(step), o.id))) }
        menu.push(Choice { disabled: open == 0, ..Choice::new(if open > 1 { format!("Clear all {open} offers") } else { "Clear the offer".into() }, "fas fa-broom", "clear") });
        menu.push(Choice::new("Sound on new offers", "fas fa-volume-up", "ping").checked(pings(w)));
        Look {
            badge: if s.unseen { Some("!".into()) } else { (s.count > 0).then(|| s.count.to_string()) },
            tone: if s.unseen { Tone::Warn } else if s.here { Tone::Up } else { Tone::Accent },
            led: s.afk.then_some(Led::Warn), wm_id: Some(w.window(KIND)), wake: s.told * 1000 + s.count as u32, card_width: 368., menu,
            ..Look::of(w.facts, ID, "Trades", s.in_dock)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let f = self.feature.clone();
        let tell: Tell = Rc::new(move |what| f.act(what));
        let afk = s.afk.then(|| div().placed("afk").px(px(PAD)).py(px(2.)).text_size(XS).text_color(WARN).child("You're AFK: buyers get your autoreply."));
        let more = { let more = ink.tells("older", ""); on(move |(), _: &mut Window, cx: &mut App| more(cx)) };
        let hint = (s.step_key.is_none() && !row::Row::of(&w.settings.borrow()).tip_closed(HINT)).then(|| {
            let (tell, close) = (tell.clone(), ink.tells("close-hint", ""));
            div().flex().items_center().justify_between().gap(px(8.)).px(px(PAD)).pt(px(4.)).pb(px(6.))
                .child(chip("set-key").child(icon('\u{f11c}', XS)).child("set key").tooltip(tip(SET_KEY)).on_click(move |_, _, _| tell(Do::Settings)))
                .child(div().placed("close-hint").flex_none().px(px(2.)).text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f00d}', XS)).tooltip(tip("Don't show this again")).on_click(move |_, _, cx| close(cx)))
        });
        // A pinned card can be smaller.
        gpui::zoomed(ink.z, div().flex().flex_col().body(MD).children(afk).children(offers(&s, Some(ink.popups()), &tell)).children(history::history(&s, self.older, more, Some(ink.popups()), &tell)).children(hint)).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        match act {
            // The line that was clicked, or none: they may have come a step further under the mouse.
            "step" => if let Some((name, id)) = arg.split_once(' ') && let Some(step) = self.state(w).and_then(|s| s.offers.iter().find(|r| r.offer.id == id)?.offer.next()).filter(|s| replies::name(*s) == name) { self.feature.act(Do::Reply(id.into(), Reply::Step(step))) },
            "clear" => self.feature.act(Do::ClearAll),
            "ping" => self.feature.act(Do::Ping(!pings(w))),
            "undo" => if let Ok(n) = arg.parse() { self.note_over = None; self.feature.act(Do::Undo(n)) },
            "older" => self.older += history::PAGE,
            "close-hint" => w.change(|s| row::close_tip(s, HINT)),
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, w: &mut World) {
        self.open = on;
        self.feature.act(Do::Card(on));
        self.wind(w);
    }
    fn lines(&mut self, up: &[String], w: &mut World) {
        // One whose time is over wasn't closed: the desk knows that time, and may have more by now.
        let over = |l: &DockLine| matches!(l.stays, Stays::Until(at) if at as f64 <= w.now + 1.);
        for l in self.had.iter().filter(|l| self.up.contains(&l.key) && !over(l)) { if !up.contains(&l.key) && self.gone.insert(l.key.clone()) { self.feature.act(Do::LineClosed(l.key.clone(), l.text.clone())) } }
        self.up = up.to_vec();
    }
    fn changed(&mut self, w: &mut World) {
        let Some(s) = self.state(w) else { return };
        self.put_lines(&s, w);
        self.put_note(&s, w);
        self.wind(w);
    }
    fn next(&self) -> Option<f64> { [self.clock, self.note_over].into_iter().flatten().min_by(f64::total_cmp) }
    fn tick(&mut self, w: &mut World) {
        if self.note_over.is_some_and(|at| at <= w.now) { self.note_over = None; self.feature.act(Do::NoteOver(self.note)) }
        self.wind(w);
    }
}
fn pings(w: &World) -> bool { w.settings.borrow().widget(KIND)["ping"] != false }
