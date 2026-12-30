//! What the app reads off the screen, for both games: essence labels (PoE 1),
//! Expedition's panels (PoE 2), the area's mods, the passive and atlas trees,
//! and which unique an unidentified one looks like.
//!
//! `Screen::answer` takes the ops today's main process does and gives the same
//! data; it may block, and may be called from any thread. Events go to the
//! `emit` given, by name and payload, as the page gets them today. It must be
//! quick and must not call back in.
//!
//! Made, it does nothing: no thread, no timer, no reader in memory. A scan is
//! a thread from its start to its stop. Dropped, everything has stopped.
//! See README.md for the ops by window.
pub mod apart;
#[doc(hidden)]
pub mod art;
#[doc(hidden)]
pub mod fit;
#[doc(hidden)]
pub mod image;
mod edges;
mod later;
pub mod marks;
#[doc(hidden)]
pub mod ocr;
#[doc(hidden)]
pub mod picture;
#[doc(hidden)]
pub mod rumour;
#[doc(hidden)]
pub mod runes;
#[doc(hidden)]
pub mod scan;
#[doc(hidden)]
pub mod tooltip;
mod tree;
mod unid;

pub use image::{Image, Pixels, Rect};
pub use ocr::Ocr;
use scan::{Kind, Scans};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tree::{Pictures, Tree};
use unid::Unid;

/// The game's window. Everything is in screen pixels.
pub trait Game: Send + Sync {
    /// Where it is; None when there's none, or it has no size.
    fn bounds(&self) -> Option<Rect>;
    /// It, or the app over it, is in front.
    fn active(&self) -> bool;
    /// It itself has the keyboard.
    fn focused(&self) -> bool;
    /// What's on screen in a part of it, counted from its corner.
    fn shot(&self, part: Rect) -> Result<Image, String>;
    fn cursor(&self) -> (i32, i32);
    /// Nothing will be looked at for now: what `shot` keeps open can go. It's
    /// quick, and may come with nothing open.
    fn rest(&self) {}
}
/// An event's name and its payload.
pub type Emit = Arc<dyn Fn(&str, Value) + Send + Sync>;
/// An icon's bytes from its address, within about 8 seconds.
pub type Fetch = dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync;

/// What the mouse and keyboard hooks saw. Buttons: 1 left, 2 right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input { Down { button: u8, x: i32, y: i32 }, Up { button: u8, x: i32, y: i32 }, Move { x: i32, y: i32 }, Wheel, /** `held`: with Ctrl, Alt, Shift or Win. */ Key { key: Key, held: bool } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key { Esc, P, /** Ctrl, Alt, Shift or Win itself. */ Modifier, Other }

pub struct Screen { game: Arc<dyn Game>, ocr: Arc<Ocr>, scans: Scans, tree: Tree, atlas: Tree, pictures: Pictures, unid: Unid }

fn said(e: &std::io::Error, file: &Path) -> String { format!("{e}, open '{}'", file.display()) }
/// Why nothing can be read, when the reader's file isn't there.
fn missing(ocr: &Ocr) -> Option<String> { (!ocr.there()).then(|| format!("OCR files missing: {}. Install the app again to get them back.", ocr.model().display())) }

impl Screen {
    /// `reader`: the path of the app's data/ocr/poe.traineddata, or an `Ocr`
    /// made `apart` to read in a process of its own.
    pub fn new(game: Arc<dyn Game>, emit: Emit, reader: impl Into<Ocr>, icons: Option<Arc<Fetch>>) -> Screen { Screen::with(game, emit, reader, icons, Duration::from_secs(60), 1, Arc::default()) }
    /// Sharing what is drawn over the game with the readers before and after it: one per game played.
    pub fn under(marks: Arc<marks::Marks>, game: Arc<dyn Game>, emit: Emit, reader: impl Into<Ocr>, icons: Option<Arc<Fetch>>) -> Screen { Screen::with(game, emit, reader, icons, Duration::from_secs(60), 1, marks) }
    /// With its long waits counted in shorter minutes, and `faster` times as many looks, for the tests.
    #[doc(hidden)]
    pub fn with_minute(game: Arc<dyn Game>, emit: Emit, reader: impl Into<Ocr>, icons: Option<Arc<Fetch>>, minute: Duration, faster: u32) -> Screen { Screen::with(game, emit, reader, icons, minute, faster, Arc::default()) }
    fn with(game: Arc<dyn Game>, emit: Emit, reader: impl Into<Ocr>, icons: Option<Arc<Fetch>>, minute: Duration, faster: u32, marks: Arc<marks::Marks>) -> Screen {
        let ocr = Arc::new(reader.into());
        Screen {
            scans: Scans::new(game.clone(), emit.clone(), ocr.clone(), minute, faster, marks.clone()), tree: Tree::passive(game.clone(), emit.clone(), marks.clone()), atlas: Tree::atlas(game.clone(), emit, marks), pictures: Pictures::default(),
            unid: Unid::new(game.clone(), icons), game, ocr,
        }
    }

    /// What draws over the game says here where its marks are, so none is read.
    pub fn marks(&self) -> Arc<marks::Marks> { self.scans.marks() }

    /// Whether the reader is in memory, for the tests.
    #[doc(hidden)]
    pub fn reader_loaded(&self) -> bool { self.ocr.loaded() }

    #[doc(hidden)]
    pub fn reader_process(&self) -> Option<u32> { self.ocr.process() }

    /// Whether `input` has anyone to tell: ask before passing a mouse move on.
    pub fn listening(&self) -> bool { self.scans.listening() || self.tree.listening() || self.atlas.listening() }
    /// From the hooks, on any thread: it's quick.
    pub fn input(&self, what: Input) {
        if self.scans.listening() { self.scans.input(what) }
        if self.tree.listening() { self.tree.input(what) }
        if self.atlas.listening() { self.atlas.input(what) }
    }

    /// At the price check key, once the item's text is there and before
    /// anything is drawn: `mouse` is where it was at the press.
    pub fn keep_unid_art(&self, item_text: &str, mouse: (i32, i32)) { self.unid.keep(item_text, mouse) }
    /// The box of the item under the mouse, both in screen pixels: at the price check key, before anything is drawn over it.
    pub fn item_at(&self, mouse: (i32, i32)) -> Option<image::Rect> { edges::item_at(&*self.game, mouse) }
    pub fn forget_unid_art(&self) { self.unid.forget() }

    /// None: not one of these.
    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        for kind in scan::KINDS {
            let Some(what) = op.strip_prefix(kind.topic()).and_then(|o| o.strip_prefix('-')) else { continue };
            return Some(Ok(match what {
                "start" => return Some(self.scans.start(kind, false, args["once"] == true, args["essences"] == true)),
                "auto-start" => return Some(self.scans.auto_start(kind)),
                "stop" => self.scans.stop(kind),
                "auto-stop" => self.scans.auto_stop(kind),
                "reread" => self.scans.again(kind, args["essences"] == true),
                "status" => self.scans.status(kind),
                "once" if kind == Kind::Essence => return Some(self.scans.labels()),
                "tooltip" if kind == Kind::Runeshape => return Some(self.scans.tooltip()),
                "area" if kind == Kind::Runeshape => self.scans.area(&args["area"]),
                "cursor" if kind == Kind::Runeshape => match self.game.bounds() {
                    Some(b) => { let (x, y) = self.game.cursor(); json!({ "x": (x - b.x) as f64 / b.w as f64, "y": (y - b.y) as f64 / b.h as f64 }) }
                    None => Value::Null,
                },
                _ => return None,
            }));
        }
        let done = |()| Some(Ok(Value::Null));
        match op {
            "ocr-check" => {
                let message = missing(&self.ocr);
                let file = |p: Option<&std::ffi::OsStr>| p.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let lost: Vec<String> = message.iter().map(|_| file(self.ocr.model().file_name())).collect();
                Some(Ok(json!({ "ok": message.is_none(), "windows": cfg!(windows), "dir": file(self.ocr.model().parent().map(Path::as_os_str)), "missing": lost, "message": message })))
            }
            "ocr-warm" => Some(Ok(json!({ "ok": self.scans.warm() }))),
            "area-mods-read" => Some(self.scans.area_mods(args["delayMs"].as_f64().unwrap_or(0.))),
            "tree-overlay-points" => done(self.tree.set_points(args)),
            "tree-overlay-fit" => Some(self.tree.fit(args)),
            "tree-overlay-stop" => done(self.tree.stop()),
            "tree-overlay-tip" => done(self.tree.tip(*args == true)),
            "atlas-overlay-points" => done(self.atlas.set_points(args)),
            "atlas-overlay-fit" => Some(self.atlas.fit(args)),
            "atlas-overlay-stop" => done(self.atlas.stop()),
            "atlas-shot-points" => done(self.pictures.set_points(args)),
            "atlas-shot-read" => Some(Ok(self.pictures.read(args))),
            "unid-art-guess" => Some(Ok(self.unid.guess(args))),
            _ => None,
        }
    }
}
