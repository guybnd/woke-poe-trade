//! The build over the game's passive tree, and the atlas strategy over its
//! atlas tree: finds where the tree is on screen and follows the mouse while
//! it's dragged. Ported from main/src/woke/tree-overlay.ts.
use crate::fit::{self, Drag, Kind, Points, Shot, Tone};
use crate::later::Later;
use crate::marks::Marks;
use crate::{Emit, Game, Input, Key};
use crate::image::Rect;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_base::sync::Anyway;

/// After the last scroll or key, the game redraws for this long.
const SETTLE: Duration = Duration::from_millis(160);
/// Before another move is told: about a frame.
const MOVE: Duration = Duration::from_millis(14);

#[derive(Default)]
struct State {
    points: Option<Arc<Points>>,
    extra: Arc<Vec<Vec<f32>>>,
    zoom: Option<f64>,
    watching: bool,
    /// Whether the tree's own key is told: until the page has shown its tip.
    tip: bool,
    down: Option<(i32, i32)>,
    moved: bool,
    told: Option<Instant>,
    owed: (f64, f64),
    drag: Drag,
}
struct Told { topic: &'static str, emit: Emit, state: Mutex<State> }
impl Told { fn say(&self, data: Value) { (self.emit)("MAIN->CLIENT::woke-event", json!({ "topic": self.topic, "data": data })) } }

pub struct Tree { game: Arc<dyn Game>, kind: Kind, tone: Tone, told: Arc<Told>, settle: Later, listening: AtomicBool, marks: Arc<Marks> }

fn floats(v: &Value) -> Vec<f32> { v.as_array().map(|a| a.iter().map(|n| n.as_f64().unwrap_or(f64::NAN) as f32).collect()).unwrap_or_default() }
pub fn runs(v: &Value) -> Vec<Vec<f32>> { v.as_array().map(|a| a.iter().map(floats).collect()).unwrap_or_default() }
pub fn points(v: &Value) -> Points { Points { x: floats(&v["x"]), y: floats(&v["y"]), r: floats(&v["r"]) } }

impl Tree {
    pub fn passive(game: Arc<dyn Game>, emit: Emit, marks: Arc<Marks>) -> Tree { Tree::new(game, emit, marks, "tree-overlay", fit::passive(), Tone::Gold) }
    pub fn atlas(game: Arc<dyn Game>, emit: Emit, marks: Arc<Marks>) -> Tree { Tree::new(game, emit, marks, "atlas-overlay", fit::atlas(), Tone::Blue) }
    fn new(game: Arc<dyn Game>, emit: Emit, marks: Arc<Marks>, topic: &'static str, kind: Kind, tone: Tone) -> Tree {
        let told = Arc::new(Told { topic, emit, state: Mutex::default() });
        let late = told.clone();
        let settle = Later::new(move || { let s = late.state.lock().anyway(); if s.watching { late.say(json!({ "kind": "settle" })) } });
        Tree { game, kind, tone, told, settle, listening: AtomicBool::new(false), marks }
    }

    pub fn set_points(&self, args: &Value) {
        let mut s = self.told.state.lock().anyway();
        (s.points, s.zoom) = (Some(Arc::new(points(args))), None);
    }

    /// Where the tree is now, and which lines on it are lit. `fresh`: a new
    /// press of the hotkey, so the last zoom doesn't count.
    pub fn fit(&self, args: &Value) -> Result<Value, String> {
        let (points, extra, hint) = {
            let mut s = self.told.state.lock().anyway();
            let Some(p) = s.points.clone() else { return Ok(json!({ "ok": false, "reason": "no-points" })) };
            // A few thousand lines, so they're sent only when they change.
            if args["extra"].is_array() { s.extra = Arc::new(runs(&args["extra"])) }
            (p, s.extra.clone(), s.zoom.filter(|_| args["fresh"] != true))
        };
        let Some(b) = self.game.bounds() else { return Ok(json!({ "ok": false, "reason": "no-game" })) };
        let from = Instant::now();
        // Our own drawing on the tree leaves the screen first. If it doesn't, the lines it covers read as they can.
        let hidden = self.marks.hide();
        let img = self.game.shot(Rect { x: 0, y: 0, w: b.w, h: b.h })?;
        drop(hidden);
        let taken = from.elapsed();
        let shot = Shot { px: &img.data, w: img.w, h: img.h };
        let ms = |d: Duration| crate::image::round(d.as_secs_f64() * 1e3);
        let Some(f) = fit::fit(shot, &points, hint, &self.kind) else {
            let mut s = self.told.state.lock().anyway();
            s.zoom = None;
            self.unwatch(&mut s);
            return Ok(json!({ "ok": false, "reason": "no-tree", "ms": ms(from.elapsed()) }));
        };
        let fitted = from.elapsed() - taken;
        let lit = fit::lit(shot, &f, &runs(&args["probes"]), self.tone);
        let extra = if extra.is_empty() { vec![] } else { fit::lit_strict(shot, &f, &extra, &points, self.tone, false) };
        let mut s = self.told.state.lock().anyway();
        s.zoom = Some(f.zoom);
        s.drag.fitted(&f, b.w, b.h);
        s.watching = true;
        self.listen(&s);
        Ok(json!({ "ok": true, "fit": { "zoom": f.zoom, "ox": f.ox, "oy": f.oy, "score": f.score, "hits": f.hits }, "lit": lit, "extraLit": extra, "width": b.w, "height": b.h, "ms": { "capture": ms(taken), "fit": ms(fitted) } }))
    }

    pub fn stop(&self) {
        let mut s = self.told.state.lock().anyway();
        s.zoom = None;
        self.unwatch(&mut s);
    }
    fn unwatch(&self, s: &mut State) {
        (s.watching, s.down) = (false, None);
        self.settle.never();
        self.listen(s);
    }
    pub fn tip(&self, on: bool) {
        let mut s = self.told.state.lock().anyway();
        s.tip = on;
        self.listen(&s);
    }
    fn listen(&self, s: &State) { self.listening.store(s.watching || s.tip, Ordering::Relaxed) }
    pub fn listening(&self) -> bool { self.listening.load(Ordering::Relaxed) }

    pub fn input(&self, what: Input) {
        let mut s = self.told.state.lock().anyway();
        if !s.watching {
            if s.tip && matches!(what, Input::Key { key: Key::P, held: false }) && self.game.focused() { self.told.say(json!({ "kind": "tree-key" })) }
            return;
        }
        let step = |(dx, dy): (f64, f64)| json!({ "kind": "move", "dx": dx, "dy": dy });
        match what {
            // The left button drags the tree, in the game only.
            Input::Down { button: 1, x, y } => if self.game.bounds().is_some_and(|b| x >= b.x && y >= b.y && x < b.right() && y < b.bottom()) {
                self.settle.never();
                (s.down, s.moved, s.owed) = (Some((x, y)), false, (0., 0.));
                s.drag.start();
            }
            Input::Move { x, y } => {
                let Some(from) = s.down else { return };
                let (dx, dy) = (x - from.0, y - from.1);
                if !s.moved && dx.abs() + dy.abs() < 3 { return }
                let by = s.drag.moved(dx as f64, dy as f64);
                (s.moved, s.down, s.owed) = (true, Some((x, y)), (s.owed.0 + by.0, s.owed.1 + by.1));
                if s.told.is_some_and(|t| t.elapsed() < MOVE) { return }
                s.told = Some(Instant::now());
                self.told.say(step(std::mem::take(&mut s.owed)));
            }
            Input::Up { button: 1, .. } if s.down.is_some() => {
                s.down = None;
                let owed = std::mem::take(&mut s.owed);
                if owed != (0., 0.) { self.told.say(step(owed)) }
                // A click may have taken a point: look again either way.
                self.settle.after(if s.moved { Duration::from_millis(60) } else { SETTLE });
            }
            // Most keys close the tree or open something over it.
            Input::Wheel | Input::Key { key: Key::P | Key::Esc | Key::Other, .. } => {
                self.told.say(json!({ "kind": "hide" }));
                self.settle.after(SETTLE);
            }
            _ => {}
        }
    }
}

/// Pictures of the atlas tree, pasted or picked in Atlas strategies.
#[derive(Default)]
pub struct Pictures { points: Mutex<Option<Arc<Points>>>, /** One at a time: each takes several cores. */ busy: Mutex<()> }
impl Pictures {
    pub fn set_points(&self, args: &Value) { *self.points.lock().anyway() = Some(Arc::new(points(args))) }
    pub fn read(&self, args: &Value) -> Value {
        let no = |why: &str| json!({ "ok": false, "reason": why });
        let Some(points) = self.points.lock().anyway().clone() else { return no("no-points") };
        let img = match args["image"].as_str().map(crate::picture::data_url) {
            Some(Ok(img)) => img,
            Some(Err(crate::picture::Bad::TooBig)) => return no("too-big"),
            _ => return no("format"),
        };
        let _one = self.busy.lock().unwrap_or_else(|e| e.into_inner());
        match fit::picture(Shot { px: &img.data, w: img.w, h: img.h }, &points, &runs(&args["probes"]), &runs(&args["extra"])) {
            Some(p) => json!({ "ok": true, "lit": p.lit, "extraLit": p.extra, "width": p.w, "height": p.h, "bare": p.bare }),
            None => no("no-tree"),
        }
    }
}
