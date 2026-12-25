//! Reading a line of text off a picture. The engines are Tesseract's, several
//! at once: a line takes one core, and a tooltip has up to a dozen.
//!
//! Nothing is loaded until the first line is asked for (or `warm`), and `rest`
//! gives the memory back.
use crate::apart::{self, Apart, Helper};
use crate::image::Line;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_base::sync::Anyway;

/// What tooltips are written with; the rest is noise.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789%+-.,:'() ";
/// Each engine holds about 20 MB, and the game wants its cores.
const MOST: usize = 4;

unsafe extern "C" {
    fn woke_ocr_new(model: *const c_char, size: c_int, letters: *const c_char) -> *mut c_void;
    fn woke_ocr_line(engine: *mut c_void, pixels: *const u8, width: c_int, height: c_int) -> *mut c_char;
    fn woke_ocr_free(text: *mut c_char);
    fn woke_ocr_drop(engine: *mut c_void);
}

struct Engine(*mut c_void);
// One thread at a time uses it.
unsafe impl Send for Engine {}
impl Drop for Engine { fn drop(&mut self) { unsafe { woke_ocr_drop(self.0) } } }

impl Engine {
    fn new(model: &[u8]) -> Result<Engine, String> {
        let letters = CString::new(LETTERS).unwrap();
        let engine = unsafe { woke_ocr_new(model.as_ptr().cast(), model.len() as c_int, letters.as_ptr()) };
        if engine.is_null() { Err("Could not initialize tesseract.".into()) } else { Ok(Engine(engine)) }
    }
    fn line(&mut self, l: &Line) -> String {
        if l.w <= 0 || l.h <= 0 || l.data.len() < (l.w * l.h) as usize { return String::new() }
        let text = unsafe { woke_ocr_line(self.0, l.data.as_ptr(), l.w, l.h) };
        if text.is_null() { return String::new() }
        let read = unsafe { CStr::from_ptr(text) }.to_string_lossy().split_whitespace().collect::<Vec<_>>().join(" ");
        unsafe { woke_ocr_free(text) };
        read
    }
}

pub struct Ocr {
    model: PathBuf,
    most: usize,
    /// Read in a process of its own, and that process while it runs.
    helper: Option<Helper>,
    late: Duration,
    apart: Mutex<Option<Apart>>,
    bytes: Mutex<Option<Arc<Vec<u8>>>>,
    free: Mutex<Vec<Engine>>,
}

/// In this process.
impl<P: Into<PathBuf>> From<P> for Ocr { fn from(model: P) -> Ocr { Ocr::new(model) } }
impl Ocr {
    pub fn new(model: impl Into<PathBuf>) -> Ocr { Ocr::with(model, MOST) }
    /// With up to `most` engines at once.
    pub fn with(model: impl Into<PathBuf>, most: usize) -> Ocr { Ocr { model: model.into(), most, helper: None, late: apart::LATE, apart: Mutex::default(), bytes: Mutex::default(), free: Mutex::default() } }
    /// In a process of its own: a fault in the reader is an error here, and
    /// the next line starts it again.
    pub fn apart(mut self, helper: Helper) -> Ocr { self.helper = Some(helper); self }
    #[doc(hidden)]
    pub fn process(&self) -> Option<u32> { self.apart.lock().anyway().as_ref().map(Apart::id) }
    /// Breaks the process, for the tests: it must have WOKE_READER_FAULT set.
    #[doc(hidden)]
    pub fn fault(&self, stuck: bool) -> Result<serde_json::Value, String> { self.across(self.helper.as_ref().expect("apart"), |a| a.fault(stuck)) }
    #[doc(hidden)]
    pub fn late(mut self, late: Duration) -> Ocr { self.late = late; self }
    fn across<T>(&self, helper: &Helper, f: impl FnOnce(&mut Apart) -> Result<Result<T, String>, String>) -> Result<T, String> {
        let mut held = self.apart.lock().anyway();
        let running = match held.take() { Some(a) => a, None => Apart::start(helper, &self.model, self.most, self.late)? };
        // Lost, it's dropped here and not kept.
        f(held.insert(running)).unwrap_or_else(|e| { *held = None; Err(e) })
    }
    pub fn model(&self) -> &Path { &self.model }
    pub fn there(&self) -> bool { self.model.is_file() }

    fn engine(&self) -> Result<Engine, String> {
        if let Some(e) = self.free.lock().anyway().pop() { return Ok(e) }
        let bytes = {
            let mut held = self.bytes.lock().anyway();
            match &*held {
                Some(b) => b.clone(),
                None => held.insert(Arc::new(std::fs::read(&self.model).map_err(|e| crate::said(&e, &self.model))?)).clone(),
            }
        };
        Engine::new(&bytes)
    }

    /// Loads the engines, so the first tooltip doesn't wait for them.
    pub fn warm(&self) -> Result<(), String> {
        if let Some(h) = &self.helper { return self.across(h, |a| a.lines(&[])).map(|_| ()) }
        let made = std::thread::scope(|s| {
            let all: Vec<_> = (0..self.workers(self.most)).map(|_| s.spawn(|| self.engine())).collect();
            all.into_iter().map(|t| t.join().unwrap()).collect::<Result<Vec<_>, _>>()
        })?;
        self.free.lock().anyway().extend(made);
        // Each engine has its own copy.
        *self.bytes.lock().anyway() = None;
        Ok(())
    }

    /// A read is about to come: its process starts now, beside the work before
    /// it. Until it's there, `lines`, `loaded` and `rest` wait for it.
    pub fn soon(self: &Arc<Self>) {
        // Held: it's being read with, so it's there.
        if self.helper.is_none() || !self.apart.try_lock().is_ok_and(|a| a.is_none()) || !self.there() { return }
        let me = self.clone();
        // It fails again, and says so, at the read.
        let _ = std::thread::Builder::new().name("woke-reader-start".into()).spawn(move || me.warm());
    }

    /// The text of each, in order.
    pub fn lines(&self, lines: &[Line]) -> Result<Vec<String>, String> {
        if lines.is_empty() { return Ok(vec![]) }
        if let Some(h) = &self.helper { return self.across(h, |a| a.lines(lines)) }
        let next = AtomicUsize::new(0);
        let work = || -> Result<Vec<(usize, String)>, String> {
            let mut engine = self.engine()?;
            let mut read = vec![];
            while let i = next.fetch_add(1, Ordering::Relaxed) && let Some(l) = lines.get(i) { read.push((i, engine.line(l))) }
            self.free.lock().anyway().push(engine);
            Ok(read)
        };
        let mut all = std::thread::scope(|s| {
            let others: Vec<_> = (1..self.workers(lines.len())).map(|_| s.spawn(work)).collect();
            let mut all = work()?;
            for o in others { all.extend(o.join().unwrap()?) }
            Ok::<_, String>(all)
        })?;
        all.sort_by_key(|(i, _)| *i);
        Ok(all.into_iter().map(|(_, t)| t).collect())
    }

    /// Frees the engines; the next line loads them again.
    pub fn rest(&self) {
        *self.apart.lock().anyway() = None;
        self.free.lock().anyway().clear();
        *self.bytes.lock().anyway() = None;
    }
    pub fn loaded(&self) -> bool { !self.free.lock().anyway().is_empty() || self.apart.lock().anyway().is_some() }

    fn workers(&self, lines: usize) -> usize {
        let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
        lines.min(self.most).min((cores / 2).max(1))
    }
}
