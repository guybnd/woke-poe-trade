//! The scan modes: while one is on and the game is in front, it looks at the
//! screen a few times a second and tells the page what it reads. Ported from
//! main/src/woke/map-scan.ts and runeshape-scan-vision.ts.
//!
//! A scan is one thread, there only while it runs, and asleep while paused.
use crate::image::{Image, Line, Rect, round};
use crate::later::Later;
use crate::marks::{Clean, Marks, fill, overlap};
use crate::ocr::Ocr;
use crate::rumour;
use crate::tooltip::{self, Look};
use crate::{Emit, Game, Input, Key, runes};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use woke_base::sync::{Anyway, on_panic};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Essence, Runeshape }
pub const KINDS: [Kind; 2] = [Kind::Essence, Kind::Runeshape];
impl Kind {
    pub fn topic(self) -> &'static str { if self == Kind::Essence { "essence-scan" } else { "runeshape-scan" } }
    fn name(self) -> &'static str { if self == Kind::Essence { "Essence Scan Mode" } else { "Runeshape Scan" } }
    fn frame(self) -> Duration { Duration::from_millis(if self == Kind::Essence { 200 } else { 400 }) }
}

/// After Esc or a click: the panel's closing has to have been drawn. Also when
/// the mouse was still moving, or something new was found: it's read once a
/// second look matches.
const QUICK: Duration = Duration::from_millis(120);

/// Why the next look comes soon.
#[derive(Clone, Copy, PartialEq)]
enum Why { Moved, New }

struct One {
    kind: Kind,
    running: bool,
    /// Another scan has the screen.
    paused: bool,
    /// Started by entering a map: town stops it.
    auto: bool,
    /// A single look: any click in the game puts it away.
    once: bool,
    /// Asked for by its key: with none of Expedition's panels there, it's the essence labels (PoE 2).
    essences: bool,
    /// When a single look ends by itself: nothing found, or what it found is gone.
    ends: Option<Instant>,
    /// Counts starts and stops, so a frame of an older run is dropped.
    run: u64,
    /// Counts Escs, so a frame from before one is dropped.
    hidden: u64,
    due: Instant,
    in_frame: bool,
    soon: bool,
    why: Option<Why>,
    /// Read this soon after it showed, a panel may still have been fading in:
    /// the next look reads it once more if its texts have changed since.
    again: bool,
    /// What was last told: its lines and data.
    told: Option<(Vec<String>, Option<Value>)>,
    /// Read the next frame without waiting for a second like it.
    instant: bool,
    mouse: (i32, i32),
    /// The mouse was here with nothing to read: no looks until it moves.
    empty_at: Option<(i32, i32)>,
    prev: Option<String>,
    read: Option<String>,
    read_at: Instant,
    active_at: Instant,
    failures: u32,
    /// The last picture without our marks in it, while there's a reading.
    clean: Option<Clean>,
    /// What the picture gives with their places filled, when that isn't what it was read as.
    filled: Option<String>,
}
impl One {
    /// What was read last are essence labels.
    fn on_labels(&self) -> bool { self.read.as_ref().is_some_and(|r| r.starts_with("e:")) }
}
/// What a look is at. `first`: the Combinations panel's place alone comes first.
struct View { /** What was read last had nothing in it. */ empty: bool, mouse: (i32, i32), size: (i32, i32), area: Option<[f64; 4]>, first: bool, essences: bool, crop: Rect }
struct All { scans: [One; 2], owner: Option<Kind>, waiting: Vec<Kind>, area: Option<[f64; 4]>, threads: Vec<JoinHandle<()>>, gone: bool }

struct Inner { game: Arc<dyn Game>, marks: Arc<Marks>, emit: Emit, ocr: Arc<Ocr>, all: Mutex<All>, wake: Condvar, rest: Later, /** The last read of every label. Kept as long as the reader. */ last: Arc<Mutex<Option<Arc<Labels>>>>, listening: AtomicBool, /** Shorter in tests. */ minute: Duration, /** How many times as often it looks, in tests. */ faster: u32 }
pub struct Scans(Arc<Inner>);

/// What a frame held. `sig`: tells one panel from another. `lines`: read now.
#[derive(Default)]
pub struct Seen { pub sig: Option<String>, pub lines: Option<Vec<String>>, pub data: Option<Value> }

impl Scans {
    pub fn new(game: Arc<dyn Game>, emit: Emit, ocr: Arc<Ocr>, minute: Duration, faster: u32, marks: Arc<Marks>) -> Scans {
        let now = Instant::now();
        let one = |kind| One { kind, running: false, paused: false, auto: false, once: false, essences: false, ends: None, run: 0, hidden: 0, due: now, in_frame: false, soon: false, why: None, again: false, told: None, instant: false, mouse: (0, 0), empty_at: None, prev: None, read: None, read_at: now, active_at: now, failures: 0, clean: None, filled: None };
        let all = Mutex::new(All { scans: KINDS.map(one), owner: None, waiting: vec![], area: None, threads: vec![], gone: false });
        let (reader, last) = (ocr.clone(), Arc::<Mutex<Option<Arc<Labels>>>>::default());
        let old = last.clone();
        Scans(Arc::new(Inner { marks, game, emit, ocr, all, wake: Condvar::new(), last, rest: Later::new(move || { *old.lock().anyway() = None; reader.rest() }), listening: AtomicBool::new(false), minute, faster }))
    }

    pub fn marks(&self) -> Arc<Marks> { self.0.marks.clone() }

    /// `essences`: a single look of the Expedition Solver's finds those labels too.
    pub fn start(&self, kind: Kind, auto: bool, once: bool, essences: bool) -> Result<Value, String> {
        let me = &self.0;
        me.check()?;
        let mut all = me.all.lock().anyway();
        let s = &mut all.scans[kind as usize];
        // Started to watch from here on, a single look no longer ends at a click or by itself.
        let other = s.running && s.once != once;
        (s.auto, s.once, s.essences) = (auto, once, once && essences && kind == Kind::Runeshape);
        if !once { s.ends = None } else if other || !s.running || s.paused { s.ends = Some(Instant::now() + me.nothing()) }
        if !s.running {
            (s.running, s.paused, s.in_frame, s.soon, s.instant) = (true, false, false, false, true);
            s.run += 1;
            let run = s.run;
            me.fresh(s);
            me.rest.never();
            // Asked for by the player, so there's most likely something to read.
            if !auto { me.ocr.soon() }
            me.claim(&mut all, kind);
            all.threads.retain(|t| !t.is_finished());
            let inner = me.clone();
            all.threads.push(std::thread::Builder::new().name("woke-scan".into()).spawn(move || inner.watch(kind, run)).map_err(|e| e.to_string())?);
            me.state(&all.scans[kind as usize], None);
        } else if s.paused {
            me.claim(&mut all, kind);
            let s = &mut all.scans[kind as usize];
            s.paused = false;
            me.fresh(s);
            me.state(s, None);
        } else if other { me.state(s, None) }
        me.listen(&all);
        drop(all);
        me.wake.notify_all();
        Ok(json!({ "running": true }))
    }

    /// Entering a map: never takes the screen from another scan, and does
    /// nothing with the game in the background.
    pub fn auto_start(&self, kind: Kind) -> Result<Value, String> {
        let told = |s: &One| json!({ "running": s.running, "auto": s.auto });
        {
            let all = self.0.all.lock().anyway();
            let s = &all.scans[kind as usize];
            if s.running || all.owner.is_some_and(|o| o != kind) || !self.0.game.active() { return Ok(told(s)) }
        }
        self.start(kind, true, false, false)?;
        Ok(told(&self.0.all.lock().anyway().scans[kind as usize]))
    }
    /// Town: stops only what `auto_start` began.
    pub fn auto_stop(&self, kind: Kind) -> Value {
        let mut all = self.0.all.lock().anyway();
        if all.scans[kind as usize].running && all.scans[kind as usize].auto { self.0.stop(&mut all, kind, None) }
        json!({ "running": all.scans[kind as usize].running })
    }
    pub fn stop(&self, kind: Kind) -> Value {
        self.0.stop(&mut self.0.all.lock().anyway(), kind, None);
        json!({ "running": false })
    }
    pub fn reread(&self, kind: Kind) -> Value { self.again(kind, false) }
    /// `essences`: at the player's key while it watches, so the essence labels too, this once.
    pub fn again(&self, kind: Kind, essences: bool) -> Value {
        let mut all = self.0.all.lock().anyway();
        let s = &mut all.scans[kind as usize];
        (s.read, s.empty_at) = (None, None);
        if essences && kind == Kind::Runeshape && s.running { (s.essences, s.instant, s.due) = (true, true, Instant::now()) }
        drop(all);
        if essences { self.0.wake.notify_all() }
        json!({ "ok": true })
    }
    pub fn status(&self, kind: Kind) -> Value {
        let all = self.0.all.lock().anyway();
        let s = &all.scans[kind as usize];
        json!({ "running": s.running, "paused": s.paused, "auto": s.auto, "once": s.once })
    }
    /// Where Runeshape scan looks, set by hand as parts of the window; what
    /// isn't an area puts back its own place, which is the answer.
    pub fn area(&self, area: &Value) -> Value {
        let n = |k: &str| area[k].as_f64().filter(|n| n.is_finite());
        let set = (|| Some([n("x")?, n("y")?, n("width")?, n("height")?]))().filter(|a| a[2] > 0.02 && a[3] > 0.02);
        self.0.all.lock().anyway().area = set;
        self.reread(Kind::Runeshape);
        let auto = self.0.game.bounds().map(|b| part(runes::region(b.w, b.h), b.w, b.h));
        json!({ "auto": auto })
    }

    /// Whether a click or key would be looked at.
    pub fn listening(&self) -> bool { self.0.listening.load(Ordering::Relaxed) }
    pub fn input(&self, what: Input) {
        let me = &self.0;
        let mut all = me.all.lock().anyway();
        for kind in KINDS {
            let s = &mut all.scans[kind as usize];
            if !s.running { continue }
            let quick = kind == Kind::Runeshape && !s.paused;
            match what {
                Input::Down { button, x, y } => {
                    let Some(b) = me.game.bounds().filter(|b| x >= b.x && y >= b.y && x < b.right() && y < b.bottom()) else { continue };
                    if !me.game.active() { continue }
                    if quick && button == 2 { me.send(kind, json!({ "type": "right-click", "at": { "x": (x - b.x) as f64 / b.w as f64, "y": (y - b.y) as f64 / b.h as f64 } })) }
                    // It may close the panel.
                    if quick && button == 1 && s.read.is_some() { me.soon(s) }
                    if quick && !s.once && s.on_labels() { me.put_away(s) }
                    if s.once { me.stop(&mut all, kind, None) }
                }
                // Esc closes the game's panel: its marks go now. Still open
                // after all: the next frame shows them again. With the app open it's the app's.
                Input::Key { key: Key::Esc, .. } if quick && s.on_labels() && me.game.focused() => if s.once { me.stop(&mut all, kind, None) } else { me.put_away(s) },
                Input::Key { key: Key::Esc, .. } if quick && s.read.is_some() && me.game.focused() => {
                    (s.read, s.prev, s.instant) = (None, None, true);
                    s.hidden += 1;
                    me.over(s);
                    me.send(kind, json!({ "type": "clear" }));
                    me.soon(s);
                }
                _ => {}
            }
        }
        drop(all);
        me.wake.notify_all();
    }

    /// Every essence label on screen, read once.
    ///
    /// Again with our marks on it, they stay up: on the very screen of last time
    /// the answer is last time's, and while the labels are where they were, what
    /// the marks cover is too. Only once a label moved or changed do they go for a grab.
    pub fn labels(&self) -> Result<Value, String> {
        let (img, found) = match self.under_marks() {
            Some(Under::Same(answer)) => return Ok(answer),
            Some(Under::Filled(img, found)) => (img, found),
            None => {
                if !self.0.marks.places().is_empty() { eprintln!("[essence-scan] a label moved, or isn't known: the marks go for this read") }
                let img = self.0.screen()?.0;
                let found = tooltip::all(&img);
                (img, found)
            }
        };
        let (lines, rest): (Vec<_>, Vec<_>) = found.into_iter().map(|t| (t.lines, (t.places, t.at))).unzip();
        let counts: Vec<usize> = lines.iter().map(Vec::len).collect();
        let mut texts = self.once_read(&lines.into_iter().flatten().collect::<Vec<_>>())?.into_iter();
        let labels: Vec<Value> = counts.into_iter().zip(&rest).filter_map(|(n, (_, (x, y)))| {
            let lines: Vec<String> = texts.by_ref().take(n).filter(|t| t.len() > 2).collect();
            (!lines.is_empty()).then(|| json!({ "lines": lines, "at": { "x": x / img.w as f64, "y": y / img.h as f64 } }))
        }).collect();
        let answer = json!({ "labels": labels });
        let last = Labels { tiles: Tiles::of(&img, &[]), img, places: rest.into_iter().map(|r| r.0).collect(), answer: answer.clone() };
        *self.0.last.lock().anyway() = Some(Arc::new(last));
        Ok(answer)
    }
    fn under_marks(&self) -> Option<Under> {
        let b = self.0.game.bounds()?;
        let mut marks = self.0.marks.places();
        if marks.is_empty() { return None }
        let last = self.0.last.lock().anyway().clone()?;
        let mut img = self.0.game.shot(Rect { x: 0, y: 0, ..b }).ok()?;
        // One that came during the grab.
        marks.extend(self.0.marks.places());
        if Tiles::of(&img, &marks).same(&last.tiles) { return Some(Under::Same(last.answer.clone())) }
        let all = Rect { x: 0, y: 0, w: img.w, h: img.h };
        if (img.w, img.h) != (last.img.w, last.img.h) { return None }
        // The marks' own labels tell whether anything moved. What else looks like one may be a glow in the game.
        let mut under = last.places.iter().filter(|l| l.iter().any(|r| marks.iter().any(|m| overlap(*m, *r).is_some()))).peekable();
        if under.peek().is_none() || !under.all(|l| stands(&last.img, &img, l, &marks)) { return None }
        for m in marks.iter().filter_map(|m| overlap(*m, all)) { img.fill(m, Some((&last.img, m.x, m.y))) }
        let found = tooltip::all(&img);
        // One that reaches under a mark is known only if it was there before, line by line.
        let near = |a: &Rect, b: &Rect| [a.x - b.x, a.y - b.y, a.right() - b.right(), a.bottom() - b.bottom()].iter().all(|d| d.abs() <= 3);
        let old = |t: &tooltip::Tip| last.places.iter().any(|l| l.len() == t.places.len() && l.iter().zip(&t.places).all(|(a, b)| near(a, b)));
        let free = |t: &tooltip::Tip| t.places.iter().all(|r| {
            let r = Rect { x: r.x - r.h, y: r.y - 2 * r.h, w: r.w + 2 * r.h, h: 5 * r.h };
            marks.iter().all(|m| overlap(*m, r).is_none())
        });
        found.iter().all(|t| free(t) || old(t)).then_some(Under::Filled(img, found))
    }
    /// The text of the tooltip by the mouse, read once.
    pub fn tooltip(&self) -> Result<Value, String> {
        self.0.check()?;
        self.0.ocr.soon();
        let mouse = self.0.game.cursor();
        let (img, b) = self.0.screen()?;
        let lines = self.0.reading(|read| rumour::text_near(&img, (mouse.0 - b.x, mouse.1 - b.y), img.h, read));
        self.done();
        Ok(json!({ "lines": lines? }))
    }
    /// The game's own list of the area's mods, when it's open.
    pub fn area_mods(&self, delay: f64) -> Result<Value, String> {
        const NONE: Value = Value::Null;
        if !self.0.ocr.there() { return Ok(json!({ "lines": NONE, "ocrMissing": true })) }
        if delay > 0. { std::thread::sleep(Duration::from_secs_f64((delay / 1e3).min(10.))) }
        // What's in front of the game would be read too.
        let Some(b) = self.0.game.bounds().filter(|_| self.0.game.focused()) else { return Ok(json!({ "lines": NONE })) };
        let w = b.w.min(round(b.h as f64 * 0.7));
        let img = self.0.unmarked(Rect { x: b.w - w, y: 0, w, h: round(b.h as f64 * 0.75) })?;
        // A closed list costs one picture: no reader is loaded for it.
        let Some(lines) = blue(&img, b.h).then(|| tooltip::area_mods(&img, b.h)).flatten() else { return Ok(json!({ "lines": NONE })) };
        Ok(json!({ "lines": self.once_read(&lines)?.into_iter().filter(|t| t.len() > 2).collect::<Vec<_>>() }))
    }

    fn once_read(&self, lines: &[Line]) -> Result<Vec<String>, String> {
        let read = self.0.ocr.lines(lines);
        self.done();
        read
    }
    /// A scan tool's window was opened: the reader loads now, so the first read
    /// doesn't wait for it.
    pub fn warm(&self) -> bool {
        let ok = self.0.ocr.there() && (self.0.ocr.loaded() || self.0.ocr.warm().is_ok());
        self.done();
        ok
    }
    /// The reader's memory goes back once nothing was read for a while.
    fn done(&self) {
        let all = self.0.all.lock().anyway();
        if all.scans.iter().any(|s| s.running) { return }
        self.0.game.rest();
        self.0.rest.after(self.0.kept())
    }
}
impl Drop for Scans {
    fn drop(&mut self) {
        let threads = {
            let mut all = self.0.all.lock().anyway();
            all.gone = true;
            std::mem::take(&mut all.threads)
        };
        self.0.wake.notify_all();
        for t in threads { let _ = t.join(); }
        self.0.rest.never();
    }
}

impl Inner {
    fn check(&self) -> Result<(), String> { match crate::missing(&self.ocr) { Some(m) => Err(m), None => Ok(()) } }
    fn screen(&self) -> Result<(Image, Rect), String> {
        self.check()?;
        let b = self.game.bounds().ok_or("Game window not found.")?;
        Ok((self.unmarked(Rect { x: 0, y: 0, w: b.w, h: b.h })?, b))
    }
    /// A picture none of our marks is in: off the screen for it, if one is there.
    fn unmarked(&self, part: Rect) -> Result<Image, String> {
        let _hidden = self.marks.places().iter().any(|m| overlap(*m, part).is_some()).then(|| self.marks.hide());
        self.game.shot(part)
    }
    fn send(&self, kind: Kind, data: Value) { (self.emit)("MAIN->CLIENT::woke-event", json!({ "topic": kind.topic(), "data": data })) }
    fn state(&self, s: &One, message: Option<String>) {
        let mut data = json!({ "type": "state", "running": s.running, "paused": s.paused, "auto": s.auto, "once": s.once });
        if let Some(m) = message { data["message"] = m.into() }
        self.send(s.kind, data);
    }
    /// How long the reader stays after a read. It holds 20 to 30 MB, and a read
    /// that starts it takes 10 to 20 ms longer (on Linux).
    fn kept(&self) -> Duration { 2 * self.minute }
    /// A single look with nothing to show stops after 3 seconds, and 1.5 after what it showed is gone.
    fn nothing(&self) -> Duration { self.minute / 20 }
    /// Essence labels read while it watches: gone at a click, as a single look's are.
    fn put_away(&self, s: &mut One) {
        (s.read, s.prev, s.clean, s.essences) = (None, None, None, false);
        s.hidden += 1;
        self.send(s.kind, json!({ "type": "clear" }));
    }
    fn over(&self, s: &mut One) { if s.once { s.ends = Some(Instant::now() + self.minute / 40) } }
    fn listen(&self, all: &All) { self.listening.store(all.scans.iter().any(|s| s.running && (s.once || s.kind == Kind::Runeshape)), Ordering::Relaxed) }

    /// Reads from scratch, where the mouse is now.
    fn fresh(&self, s: &mut One) {
        let now = Instant::now();
        (s.prev, s.read, s.empty_at, s.failures, s.clean, s.filled) = (None, None, None, 0, None, None);
        (s.why, s.again) = (None, false);
        (s.active_at, s.read_at, s.due) = (now, now, now);
        s.mouse = self.game.cursor();
    }
    fn soon(&self, s: &mut One) { if s.in_frame { s.soon = true } else { s.due = Instant::now() + QUICK / self.faster } }

    /// One scan has the screen; another waits, and goes on when this one stops.
    fn claim(&self, all: &mut All, kind: Kind) {
        if all.owner == Some(kind) { return }
        all.waiting.retain(|k| *k != kind);
        if let Some(was) = all.owner {
            all.waiting.push(was);
            let s = &mut all.scans[was as usize];
            if s.running && !s.paused {
                s.paused = true;
                self.send(was, json!({ "type": "clear" }));
                self.state(s, Some(format!("Paused while {} is on. Resumes when it stops.", kind.name())));
            }
        }
        all.owner = Some(kind);
    }
    fn stop(&self, all: &mut All, kind: Kind, reason: Option<&str>) {
        let s = &mut all.scans[kind as usize];
        (s.auto, s.once, s.ends) = (false, false, None);
        if s.running {
            (s.running, s.paused, s.clean) = (false, false, None);
            s.run += 1;
            all.waiting.retain(|k| *k != kind);
            if all.owner == Some(kind) {
                all.owner = all.waiting.pop();
                if let Some(next) = all.owner {
                    let s = &mut all.scans[next as usize];
                    if s.running && s.paused { s.paused = false; self.fresh(s); self.state(s, None) }
                }
            }
            if all.scans.iter().all(|s| !s.running) { self.rest.after(self.kept()); self.game.rest() }
            self.state(&all.scans[kind as usize], reason.map(str::to_string));
        }
        self.listen(all);
        self.wake.notify_all();
    }

    /// A scan's thread, from its start to its stop.
    fn watch(&self, kind: Kind, run: u64) {
        // Or its key would find it still running, with nobody reading.
        let _ended = on_panic(|| {
            let mut all = self.all.lock().anyway();
            if all.scans[kind as usize].run == run { self.stop(&mut all, kind, None) }
        });
        let mut all = self.all.lock().anyway();
        let mut warm = false;
        loop {
            let gone = all.gone;
            let s = &mut all.scans[kind as usize];
            if gone || !s.running || s.run != run { return }
            let now = Instant::now();
            if s.ends.is_some_and(|e| e <= now) { self.stop(&mut all, kind, None); return }
            let left = s.ends.map(|e| e - now);
            if s.paused { all = match left { Some(l) => self.wake.wait_timeout(all, l).anyway().0, None => self.wake.wait(all).anyway() }; continue }
            if now < s.due { let wait = (s.due - now).min(left.unwrap_or(Duration::MAX)); all = self.wake.wait_timeout(all, wait).anyway().0; continue }
            s.in_frame = true;
            all = self.frame(all, kind, run);
            let s = &mut all.scans[kind as usize];
            if s.run != run { return }
            s.in_frame = false;
            let wait = if std::mem::take(&mut s.soon) || s.why.is_some() { QUICK } else { kind.frame() };
            s.due = Instant::now() + wait / self.faster;
            // Nothing to read at once: the reader is loaded while it waits.
            if !warm && s.running && !s.paused {
                warm = true;
                drop(all);
                if !self.ocr.loaded() { let _ = self.ocr.warm(); }
                all = self.all.lock().anyway();
            }
        }
    }

    fn frame<'a>(&'a self, mut all: MutexGuard<'a, All>, kind: Kind, run: u64) -> MutexGuard<'a, All> {
        let now = Instant::now();
        let s = &mut all.scans[kind as usize];
        let why = s.why.take();
        if !self.game.active() {
            // Time away isn't time with nothing to read.
            s.read_at = now;
            let away = now - s.active_at;
            if s.auto && away > 10 * self.minute { self.stop(&mut all, kind, None) }
            else if away > 30 * self.minute { self.stop(&mut all, kind, Some("Stopped after 30 minutes away from the game.")) }
            return all;
        }
        s.active_at = now;
        // The app is open over it: its own windows lie on what was read, which stays as it is.
        if s.read.is_some() && !self.game.focused() { s.read_at = now; return all }
        let Some(b) = self.game.bounds() else { return all };
        let at = self.game.cursor();
        let moved = std::mem::replace(&mut s.mouse, at) != at;
        let mouse = (at.0 - b.x, at.1 - b.y);
        let whole = kind == Kind::Runeshape;
        if !whole && (mouse.0 < 0 || mouse.1 < 0 || mouse.0 >= b.w || mouse.1 >= b.h) { s.read_at = now; return all }
        if whole && now - s.read_at > 10 * self.minute { self.stop(&mut all, kind, Some("Stopped: nothing to read for 10 minutes.")); return all }
        // Waits for the mouse to rest, and not again where nothing was.
        if !whole && moved { s.why = Some(Why::Moved); return all }
        if !whole && s.empty_at == Some(at) { return all }
        let instant = std::mem::take(&mut s.instant);
        // Not once its marks were taken down: then it's a reading like any other.
        let mut again = std::mem::take(&mut s.again) && s.read.is_some();
        let (hidden, prev, read, filled, clean) = (s.hidden, s.prev.clone(), s.read.clone(), s.filled.clone(), s.clean.take());
        let told = s.told.as_ref().and_then(|t| t.1.clone());
        let essences = s.essences;
        let area = all.area;
        drop(all);

        let from = Instant::now();
        let crop = if whole { Rect { x: 0, y: 0, w: b.w, h: b.h } } else {
            let half = round(b.h as f64 * 0.3);
            let x = (mouse.0 - half).max(0);
            Rect { x, y: 0, w: b.w.min(mouse.0 + half) - x, h: b.h }
        };
        let first = instant || prev.as_ref().is_some_and(|p| p.starts_with("c:"));
        let window = View { empty: read.is_some() && told.is_none(), mouse, size: (b.w, b.h), area, first, essences, crop };
        let new = |sig: &Option<String>| sig.is_some() && *sig != read && *sig != filled;
        let mut hidden_marks = None;
        // Looked at as it is, our marks' places filled: only a picture without any is read.
        let mut seen = self.see(kind, &window, clean.as_ref(), instant, prev.as_deref(), read.as_deref());
        let (mut odd, mut late) = (None, false);
        if let Ok((found, _, true)) = &seen {
            // Just started under marks that were there before: what's beneath isn't known.
            if instant && clean.is_none() || new(&found.sig) && (instant || found.sig == prev) {
                hidden_marks = self.marks.hide();
                // Not gone in time: the next look tries again.
                if hidden_marks.is_some() {
                    odd = found.sig.clone();
                    seen = self.see(kind, &window, None, true, None, read.as_deref());
                }
            }
        }
        // Our marks' places are the old picture's own, so only the game's can differ.
        again &= matches!(&seen, Ok((found, Some(now), _)) if found.lines.is_none() && found.sig == read && clean.as_ref().is_some_and(|c| changed(c, now, &texts(told.as_ref(), (b.w, b.h)))));
        if again {
            if matches!(&seen, Ok((_, _, true))) { hidden_marks = self.marks.hide(); late = hidden_marks.is_none() }
            if !late { seen = self.see(kind, &window, None, true, None, None) }
        }
        let seen = seen.map(|(found, picture, marked)| {
            // The same after all: only the filling made it look new.
            if odd.is_none() && marked && found.sig.is_some() && found.sig == filled { return (Seen { sig: read.clone(), ..Default::default() }, None) }
            (found, picture.filter(|_| !marked))
        });

        let mut all = self.all.lock().anyway();
        let gone = all.gone;
        let s = &mut all.scans[kind as usize];
        // Stopped, paused or put away meanwhile: too late.
        if gone || !s.running || s.run != run || s.paused || s.hidden != hidden {
            // The grab may have come after the stop closed it.
            if gone || all.scans.iter().all(|s| !s.running) { self.game.rest() }
            return all;
        }
        s.clean = clean;
        // While it watches, they're looked for once, and on while they're there.
        if !s.once && essences && !matches!(&seen, Ok((f, ..)) if f.sig.as_ref().is_some_and(|g| g.starts_with("e:"))) { s.essences = false }
        let (seen, picture) = match seen {
            Ok(seen) => seen,
            Err(e) => {
                s.failures += 1;
                if s.failures == 1 { eprintln!("error [{}] {e}", kind.topic()) }
                if s.failures >= 5 { self.stop(&mut all, kind, Some(&format!("OCR failed: {e}. Check that the OCR files are installed."))) }
                return all;
            }
        };
        s.failures = 0;
        // With our marks in the way, it's looked at again once they've gone.
        s.empty_at = (seen.sig.is_none() && picture.is_some()).then_some(s.mouse);
        let Some(sig) = seen.sig else {
            (s.prev, s.clean, s.filled) = (None, None, None);
            if s.read.take().is_some() { self.over(s); self.send(kind, json!({ "type": "clear" })) }
            return all;
        };
        // An item's tooltip doesn't keep Runeshape scan going.
        if !whole || seen.data.is_some() || sig.starts_with("c:") || sig.starts_with("r:") { s.read_at = Instant::now() }
        // Just appeared, or just changed from what was read. Something that never
        // holds still is looked at as often as ever.
        if seen.lines.is_none() && s.read.as_ref() != Some(&sig) && (prev.is_none() || prev == s.read) { s.why = Some(Why::New) }
        // The marks weren't gone in time: the next look tries again.
        s.again = late;
        if odd.is_some() { s.filled = odd.filter(|_| s.read.as_ref() == Some(&sig)) }
        s.prev = Some(sig.clone());
        // It's what the marks are filled from while they're up.
        if picture.is_some() && (seen.lines.is_some() || hidden_marks.is_some()) { s.clean = picture }
        if let Some(lines) = seen.lines {
            s.read = Some(sig.clone());
            // An essence label that fades in is another one to the scan as it is.
            s.again = whole && !again && (instant || why == Some(Why::New));
            let new = Some((lines.clone(), seen.data.clone()));
            let same = again && s.told == new;
            s.told = new;
            if same { return all }
            let mut reading = json!({ "lines": lines, "at": { "x": mouse.0 as f64 / b.w as f64, "y": mouse.1 as f64 / b.h as f64 }, "sig": sig, "ocrMs": round(from.elapsed().as_secs_f64() * 1e3) });
            if let Some(d) = seen.data { reading["data"] = d; s.ends = None } else if s.ends.is_none() { self.over(s) }
            self.send(kind, json!({ "type": "reading", "reading": reading }));
        }
        all
    }

    /// One look: what's there, the picture, and whether our marks were in it
    /// (then it's read by nobody).
    fn see(&self, kind: Kind, v: &View, clean: Option<&Clean>, instant: bool, stable: Option<&str>, last_read: Option<&str>) -> Result<(Seen, Option<Clean>, bool), String> {
        let shot = |part: Rect| -> Result<(Clean, bool), String> {
            let mut marks = self.marks.places();
            let mut img = self.game.shot(part)?;
            // One that came during the grab.
            marks.extend(self.marks.places());
            marks.retain(|m| overlap(*m, part).is_some());
            fill(&mut img, part, &marks, clean);
            Ok((Clean { at: part, img }, !marks.is_empty()))
        };
        let look = |marked: bool, x: i32| Look { cursor: (v.mouse.0 - x, v.mouse.1), instant: instant && !marked, origin: (x, 0), ref_h: v.size.1, whole: false, stable: stable.filter(|_| !marked), last_read };
        if kind == Kind::Essence {
            let (c, marked) = shot(v.crop)?;
            let seen = self.reading(|r| essence(&c.img, &look(marked, v.crop.x), r))?;
            return Ok((seen, Some(c), marked));
        }
        // Its place alone is a quarter or less of the picture: grabbed first
        // at the first look and while the panel's up. With no panel there,
        // and at every look without one, it's the whole window.
        if v.first {
            let there = region(v.size.0, v.size.1, v.area);
            let (c, marked) = shot(there)?;
            if let Some(seen) = self.reading(|r| combos(&c.img, there, v.size, &look(marked, 0), r))? { return Ok((seen, Some(c), marked)) }
        }
        let (c, marked) = shot(v.crop)?;
        let seen = self.reading(|r| {
            let mut look = look(marked, 0);
            // Labels read already stay while they're there. A click puts them away before a panel opens.
            let theirs = v.essences && last_read.is_some_and(|s| s.starts_with("e:"));
            if theirs && let Some(seen) = labels(&c.img, &look, r) { return seen }
            let seen = if v.first { others(&c.img, &look, r) } else { runeshape(&c.img, &look, v.area, r) };
            // What Expedition's own readers found, or wait for, comes first.
            let its = seen.data.is_some() || seen.sig.is_some() && seen.lines.is_none() && !(v.empty && seen.sig.as_deref() == last_read);
            if its || theirs || !v.essences { return seen }
            // Read as an island's and wasn't one: it held still already.
            look.instant |= seen.lines.is_some();
            labels(&c.img, &look, r).unwrap_or(seen)
        })?;
        Ok((seen, Some(c), marked))
    }

    /// Runs with a reader; a failure of the reader is the answer.
    fn reading<T>(&self, f: impl FnOnce(rumour::Read) -> T) -> Result<T, String> { reading(&self.ocr, f) }
}
pub fn reading<T>(ocr: &Ocr, f: impl FnOnce(rumour::Read) -> T) -> Result<T, String> {
    let bad = RefCell::new(None);
    let out = f(&|lines| ocr.lines(lines).unwrap_or_else(|e| { *bad.borrow_mut() = Some(e); vec![String::new(); lines.len()] }));
    match bad.into_inner() { Some(e) => Err(e), None => Ok(out) }
}

/// A read of every label: the screen without marks, where each label's lines are, and the answer.
struct Labels { tiles: Tiles, img: Image, places: Vec<Vec<Rect>>, answer: Value }
/// What a screen with our marks on it gives without taking them down. `Filled`:
/// what they cover comes from the last picture.
enum Under { Same(Value), Filled(Image, Vec<tooltip::Tip>) }

/// Whether a label still says the same at the same place: its lines, piece by
/// piece. A piece under a mark may differ, as long as a third of them all is seen
/// to be the same. A shadow or other light on it is no difference.
fn stands(was: &Image, is: &Image, lines: &[Rect], marks: &[Rect]) -> bool {
    let (mut same, mut all) = (0, 0);
    for l in lines {
        let wide = (2 * l.h).max(1);
        for x in (l.x..l.right()).step_by(wide as usize) {
            let r = Rect { x, w: wide.min(l.right() - x), ..*l };
            let Some(alike) = alike(was, is, r) else { continue };
            all += 1;
            if alike { same += 1 } else if marks.iter().all(|m| overlap(*m, r).is_none()) { return false }
        }
    }
    all > 0 && same * 3 >= all
}
/// Whether two pictures have the same shapes there. None: there were none.
fn alike(was: &Image, is: &Image, r: Rect) -> Option<bool> {
    let light = |p: [u8; 3]| p.iter().map(|v| *v as f64).sum::<f64>() / 3.;
    let (mut a, mut b, mut aa, mut bb, mut ab, n) = (0., 0., 0., 0., 0., (r.w * r.h) as f64);
    for y in r.y..r.bottom() { for x in r.x..r.right() {
        let (p, q) = (light(was.at(x, y)), light(is.at(x, y)));
        (a, b, aa, bb, ab) = (a + p, b + q, aa + p * p, bb + q * q, ab + p * q);
    } }
    let (va, vb) = ((aa - a * a / n) / n, (bb - b * b / n) / n);
    // Less than text on its ground.
    (va > 150.).then(|| vb > 0. && (ab - a * b / n) / n >= 0.9 * (va * vb).sqrt())
}

/// A picture as a number for each small square of it. None: one of our marks is there.
#[derive(Clone)]
struct Tiles { size: (i32, i32), of: Vec<Option<u64>> }
impl Tiles {
    const SIDE: i32 = 32;
    fn of(img: &Image, marks: &[Rect]) -> Tiles {
        let (across, down) = ((img.w + Self::SIDE - 1) / Self::SIDE, (img.h + Self::SIDE - 1) / Self::SIDE);
        let one = |i: i32| {
            let r = overlap(Rect { x: i % across * Self::SIDE, y: i / across * Self::SIDE, w: Self::SIDE, h: Self::SIDE }, Rect { x: 0, y: 0, w: img.w, h: img.h })?;
            if marks.iter().any(|m| overlap(*m, r).is_some()) { return None }
            let mut n = 0u64;
            for y in r.y..r.bottom() {
                let from = (y * img.w + r.x) as usize * 4;
                for p in img.data[from..from + r.w as usize * 4].chunks(8) {
                    let mut b = [0; 8];
                    b[..p.len()].copy_from_slice(p);
                    n = (n.rotate_left(5) ^ u64::from_le_bytes(b)).wrapping_mul(0x517c_c1b7_2722_0a95);
                }
            }
            Some(n)
        };
        Tiles { size: (img.w, img.h), of: (0..across * down).map(one).collect() }
    }
    /// The same wherever neither has a mark, and most of it hasn't.
    fn same(&self, other: &Tiles) -> bool {
        let both = || self.of.iter().zip(&other.of).filter_map(|(a, b)| a.zip(*b));
        self.size == other.size && both().count() * 2 > self.of.len() && both().all(|(a, b)| a == b)
    }
}

/// Where the texts are that were read, in the window.
fn texts(told: Option<&Value>, (w, h): (i32, i32)) -> Vec<Rect> {
    let Some(d) = told else { return vec![] };
    let of = |list: &str, at: &'static str| d[list].as_array().into_iter().flatten().map(move |l| &l[at]);
    of("rows", "textRect").chain(of("lines", "rect")).chain(d["labels"].as_array().into_iter().flatten().flat_map(|l| l["lines"].as_array()).flatten().map(|l| &l["rect"])).chain(d.get("rect")).filter_map(|p| {
        let n = |k: &str, by: i32| p[k].as_f64().map(|v| round(v * by as f64));
        Some(Rect { x: n("x", w)?, y: n("y", h)?, w: n("width", w)?, h: n("height", h)? })
    }).collect()
}
/// Whether a text looks another way than in the picture it was read from:
/// more than one in 50 of its pixels.
fn changed(old: &Clean, now: &Clean, texts: &[Rect]) -> bool {
    let same = overlap(old.at, now.at);
    texts.iter().filter_map(|t| overlap(*t, same?)).any(|t| {
        let row = |c: &Clean, y: i32| { let from = ((y - c.at.y) * c.img.w + t.x - c.at.x) as usize * 4; from..from + t.w as usize * 4 };
        let other: usize = (t.y..t.bottom()).map(|y| {
            let (a, b) = (&old.img.data[row(old, y)], &now.img.data[row(now, y)]);
            a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 10)).count()
        }).sum();
        other * 50 > (t.w * t.h) as usize
    })
}

/// An essence label by the mouse.
pub fn essence(img: &Image, look: &Look, read: rumour::Read) -> Seen {
    let Some(found) = tooltip::hovered(img, look, true) else { return Seen::default() };
    let lines = found.lines.map(|l| read(&l.into_iter().map(|(l, _)| l).collect::<Vec<_>>()).into_iter().filter(|t| t.len() > 2).collect());
    Seen { sig: Some(found.sig), lines, data: None }
}

/// Every essence label on the window, wherever the mouse is: each line's text and place.
/// None: no label. One that names no essence is read once, then left alone. What was read stays while its labels
/// stand where they did; once one moved it's gone, and read anew when it stands still.
pub fn labels(img: &Image, look: &Look, read: rumour::Read) -> Option<Seen> {
    // Read already: looked for first, and most often still there.
    let known = look.last_read.is_some_and(|s| s.starts_with("e:o"));
    if known && let Some(seen) = options(img, look, read) { return Some(seen) }
    let tips = tooltip::all(img);
    let sig = |tips: &[tooltip::Tip]| "e:".to_string() + &tips.iter().map(|t| format!("{},{}", round(t.at.0), round(t.at.1))).collect::<Vec<_>>().join("|");
    let stand = |was: &str| was.strip_prefix("e:").is_some_and(|was| {
        let near = |x: f64, y: f64| tips.iter().any(|t| (t.at.0 - x).hypot(t.at.1 - y) <= look.ref_h as f64 / 120.);
        !was.is_empty() && was.split('|').all(|p| p.split_once(',').and_then(|(x, y)| Some(near(x.parse().ok()?, y.parse().ok()?))) == Some(true))
    });
    let same = |s: Option<&str>| s.filter(|s| stand(s)).map(|s| Seen { sig: Some(s.into()), ..Default::default() });
    if let Some(seen) = same(look.last_read) { return Some(seen) }
    if !known && let Some(seen) = options(img, look, read) { return Some(seen) }
    if tips.is_empty() { return None }
    if !look.instant && !look.stable.is_some_and(stand) { return Some(Seen { sig: Some(sig(&tips)), ..Default::default() }) }
    let all = sig(&tips);
    let mut texts = read(&tips.iter().flat_map(|t| t.lines.iter().map(Line::clone)).collect::<Vec<_>>()).into_iter();
    let read: Vec<(tooltip::Tip, Vec<String>)> = tips.into_iter().map(|t| { let n = t.lines.len(); (t, texts.by_ref().take(n).collect()) }).collect();
    let (tips, said): (Vec<_>, Vec<_>) = read.into_iter().filter(|(_, said)| said.iter().any(|l| l.to_lowercase().contains("essence of"))).unzip();
    if tips.is_empty() { return Some(Seen { sig: Some(all), lines: Some(vec![]), data: None }) }
    let labels: Vec<Value> = tips.iter().zip(said).map(|(t, said)| json!({
        "at": { "x": t.at.0 / img.w as f64, "y": t.at.1 / img.h as f64 },
        "lines": said.iter().zip(&t.places).map(|(text, r)| json!({ "text": text, "rect": part(*r, img.w, img.h) })).collect::<Vec<_>>(),
    })).collect();
    Some(Seen { sig: Some(sig(&tips)), lines: Some(vec!["essences".into()]), data: Some(json!({ "kind": "essences", "labels": labels })) })
}

/// The options of a passive that name essences: each one's text and place. Its sign starts as the labels' does: it's asked for,
/// stays and goes as they do. None: no options, or none names one.
fn options(img: &Image, look: &Look, read: rumour::Read) -> Option<Seen> {
    let (lines, places): (Vec<_>, Vec<_>) = tooltip::options(img)?.into_iter().unzip();
    let sig = "e:o".to_string() + &places.iter().map(|r| round(r.y as f64 / 6.).to_string()).collect::<Vec<_>>().join(".");
    let waits = Some(Seen { sig: Some(sig.clone()), ..Default::default() });
    if look.last_read == Some(&sig) || !look.instant && look.stable != Some(&sig) { return waits }
    let texts = read(&lines);
    // Each names two; a line of a monster's label never does.
    if !texts.iter().any(|t| t.to_lowercase().matches("essence of").count() > 1) { return None }
    let lines: Vec<Value> = texts.iter().zip(&places).map(|(text, r)| json!({ "text": text, "rect": part(*r, img.w, img.h) })).collect();
    Some(Seen { sig: Some(sig), lines: Some(vec!["options".into()]), data: Some(json!({ "kind": "options", "lines": lines })) })
}

fn part(r: Rect, w: i32, h: i32) -> Value {
    let (w, h) = (w as f64, h as f64);
    json!({ "x": r.x as f64 / w, "y": r.y as f64 / h, "width": r.w as f64 / w, "height": r.h as f64 / h })
}

/// The Runeshape Combinations panel, the Uncharted Waters list, or a charted
/// island's tooltip, on the whole window.
pub fn runeshape(img: &Image, look: &Look, area: Option<[f64; 4]>, read: rumour::Read) -> Seen {
    let region = region(img.w, img.h, area);
    combos(&img.crop(region), region, (img.w, img.h), look, read).unwrap_or_else(|| others(img, look, read))
}
/// Where the Combinations panel is in a window of this size.
pub fn region(iw: i32, ih: i32, area: Option<[f64; 4]>) -> Rect {
    let Some([x, y, w, h]) = area else { return runes::region(iw, ih) };
    let (fw, fh) = (iw as f64, ih as f64);
    let (x, y) = (round(x * fw).min(iw - 1).max(0), round(y * fh).min(ih - 1).max(0));
    Rect { x, y, w: round(w * fw).min(iw - x).max(1), h: round(h * fh).min(ih - y).max(1) }
}
/// The Combinations panel, from a picture of just its place in the window.
pub fn combos(panel: &Image, region: Rect, (iw, ih): (i32, i32), look: &Look, read: rumour::Read) -> Option<Seen> {
    let place = |r: Rect| part(r, iw, ih);
    if region.w > 0 && region.h > 0 {
        let rows: Vec<_> = runes::rows(panel).into_iter().filter(|r| r.cells.len() >= 2).collect();
        // A lone row of two boxes is too easy to find elsewhere.
        if rows.len() >= 3 || rows.len() == 2 && rows.iter().all(|r| r.cells.len() >= 3) || rows.iter().any(|r| r.cells.len() >= 5 || !r.keys.is_empty()) {
            // A row the mouse tints gold changes nothing here.
            let sig = "c:".to_string() + &rows.iter().map(|r| format!("{}/{}/{}", round(r.text.y as f64 / 6.), r.cells.len(), r.keys.iter().map(|k| k.cell.to_string()).collect::<Vec<_>>().join("."))).collect::<Vec<_>>().join("|");
            if !look.reads(&sig) { return Some(Seen { sig: Some(sig), ..Default::default() }) }
            let there = |r: Rect| place(Rect { x: r.x + region.x, y: r.y + region.y, ..r });
            let mut texts = read(&rows.iter().filter(|r| r.text.w > 0).map(|r| rumour::line(panel, r.text, false)).collect::<Vec<_>>()).into_iter();
            let rows: Vec<Value> = rows.iter().map(|r| json!({
                "text": if r.text.w > 0 { texts.next().unwrap_or_default() } else { String::new() },
                "textRect": there(r.text),
                "cellCount": r.cells.len(),
                "keys": r.keys.iter().map(|k| json!({ "cellIndex": k.cell, "cellCount": r.cells.len(), "rect": there(k.rect), "hash": format!("{:016x}", k.hash), "hue": k.hue })).collect::<Vec<_>>(),
            })).collect();
            return Some(Seen { sig: Some(sig), lines: Some(vec!["combos".into()]), data: Some(json!({ "kind": "combos", "rows": rows })) });
        }
    }
    None
}
/// What else is read: it can be anywhere, so it takes the whole window.
pub fn others(img: &Image, look: &Look, read: rumour::Read) -> Seen {
    let place = |r: Rect| part(r, img.w, img.h);
    if let Some(p) = rumour::panel(img, look.ref_h) {
        let six = |n: i32| round(n as f64 / 6.);
        let sig = format!("r:{},{}/{}", six(p.header.x), six(p.header.y), p.lines.iter().map(|l| six(l.y).to_string()).collect::<Vec<_>>().join("."));
        if !look.reads(&sig) { return Seen { sig: Some(sig), ..Default::default() } }
        // Not the list after all: read once, then left alone while it stays.
        let Some(texts) = rumour::rumours(img, &p, read) else { return Seen { sig: Some(sig), lines: Some(vec![]), data: None } };
        let lines: Vec<Value> = texts.into_iter().zip(&p.lines).map(|(text, r)| json!({ "text": text, "rect": place(*r) })).collect();
        return Seen { sig: Some(sig), lines: Some(vec!["rumours".into()]), data: Some(json!({ "kind": "rumours", "body": place(p.body), "lines": lines })) };
    }

    let (x, y) = look.cursor;
    if x < 0 || y < 0 || x >= img.w || y >= img.h { return Seen::default() }
    // By the mouse and from the window's middle: an island's panel opened by
    // a click stays up while the mouse is elsewhere. The first that reads wins.
    let mut tips: Vec<rumour::Tip> = rumour::island(img, look.cursor, look.ref_h).into_iter().collect();
    let middle = (round(img.w as f64 / 2.), round(img.h as f64 / 2.));
    tips.extend(rumour::island(img, middle, look.ref_h).filter(|m| tips.first().is_none_or(|n| n.title.y != m.title.y)));
    for at in [look.cursor, middle] {
        if let Some(t) = rumour::plain(img, at, look.ref_h) && tips.iter().all(|o| (o.title.y - t.title.y).abs() > t.title.h) { tips.push(t) }
    }
    if tips.is_empty() { return Seen::default() }
    let six = |n: i32| round(n as f64 / 6.);
    let sig = "m:".to_string() + &tips.iter().map(|t| format!("{},{},{}", six(t.title.x), six(t.title.y), six(t.title.w))).collect::<Vec<_>>().join("/");
    if !look.reads(&sig) { return Seen { sig: Some(sig), ..Default::default() } }
    match tips.iter().find_map(|t| Some((rumour::island_name(img, t, read)?, t))) {
        None => Seen { sig: Some(sig), lines: Some(vec![]), data: None },
        Some((title, t)) => Seen { sig: Some(sig), lines: Some(vec!["map".into()]), data: Some(json!({ "kind": "map", "title": title, "rect": place(t.title), "mods": t.mods.map(place) })) },
    }
}

/// Any of the mod list's blue. Loose on purpose: `area_mods` looks properly.
fn blue(img: &Image, ref_h: i32) -> bool {
    let k = ref_h as f64 / 1080.;
    let need = round(k * k * 400.).max(1) as usize;
    img.data.as_chunks::<4>().0.iter().filter(|p| { let [b, g, r] = [p[0], p[1], p[2]].map(|v| v as i32); b > 110 && b * 10 > r * 13 && b * 10 > g * 13 }).take(need).count() >= need
}
