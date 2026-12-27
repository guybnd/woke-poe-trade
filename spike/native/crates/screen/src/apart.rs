//! The text reader in a process of its own: it's C++, and a memory fault in it
//! would take the app down with it. Only cut-out lines of text go across.
//!
//! The process starts at the first line, reads its orders from its input and
//! ends when that closes, which it does when the app goes, however it goes.
//! A message is two lengths (4 bytes each, low first), then JSON, then bytes:
//!   {"op":"lines","of":[[w,h],…]} and their pixels, a byte each
//!   {"op":"runeshape"|"essence"|"labels"|"area-mods"|"near", …} and a
//!   screenshot, for an app without this crate (`look`, below)
//! The answer: {"ok":…} or {"error":"…"}, no bytes.
use crate::image::{Image, Line, round};
use crate::ocr::Ocr;
use crate::{rumour, scan, tooltip, tooltip::Look};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

/// The first word of its command line.
pub const FLAG: &str = "--woke-reader";
/// A reader this late is stuck. The longest read of our test pictures takes
/// under half a second with four readers and a whole one with one.
pub(crate) const LATE: Duration = Duration::from_secs(5);
/// The first answer has the process's start in it: a cold disk, a virus scan.
const START: Duration = Duration::from_secs(15);
/// A 5K screenshot is 59 MB.
const MOST: usize = 256 << 20;

/// What to start: the app's own program, or one that only does this.
#[derive(Clone)]
pub struct Helper { pub program: PathBuf, /** Before the flag. */ pub args: Vec<OsString> }

fn send(to: &mut impl Write, head: &Value, parts: &[&[u8]]) -> std::io::Result<()> {
    let head = head.to_string();
    let mut all = Vec::with_capacity(8 + head.len() + parts.iter().map(|p| p.len()).sum::<usize>());
    all.extend((head.len() as u32).to_le_bytes());
    all.extend((parts.iter().map(|p| p.len()).sum::<usize>() as u32).to_le_bytes());
    all.extend(head.as_bytes());
    for p in parts { all.extend_from_slice(p) }
    to.write_all(&all)?;
    to.flush()
}
fn receive(from: &mut impl Read) -> Option<(Value, Vec<u8>)> {
    let mut n = [0; 8];
    from.read_exact(&mut n).ok()?;
    let [head, body] = [0, 4].map(|i| u32::from_le_bytes([n[i], n[i + 1], n[i + 2], n[i + 3]]) as usize);
    if head > MOST || body > MOST { return None }
    let get = |from: &mut dyn Read, n: usize| { let mut v = Vec::with_capacity(n); (from.take(n as u64).read_to_end(&mut v).ok()? == n).then_some(v) };
    let head = get(from, head)?;
    Some((serde_json::from_slice(&head).ok()?, get(from, body)?))
}

/// The reader's process, 0 for none.
static RUNNING: AtomicU32 = AtomicU32::new(0);
/// Its id while it runs, to weigh it with the app.
pub fn running() -> Option<u32> { Some(RUNNING.load(Relaxed)).filter(|id| *id != 0) }

/// The process as the app sees it. Dropped, it's gone.
pub(crate) struct Apart { child: Child, to: Option<ChildStdin>, answers: Receiver<Value>, late: Duration, first: bool, _tied: tie::Tie }
impl Apart {
    pub fn start(helper: &Helper, model: &Path, readers: usize, late: Duration) -> Result<Apart, String> {
        let mut c = Command::new(&helper.program);
        c.args(&helper.args).arg(FLAG).arg(model).arg(readers.to_string()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // no console window
        let mut child = c.spawn().map_err(|e| format!("The text reader didn't start: {}", crate::said(&e, &helper.program)))?;
        let tied = tie::Tie::to(&child);
        let (to, mut from) = (child.stdin.take(), child.stdout.take().unwrap());
        let (tell, answers) = channel();
        // Ends with the process.
        let made = std::thread::Builder::new().name("woke-reader".into()).spawn(move || while let Some((v, _)) = receive(&mut from) { if tell.send(v).is_err() { break } });
        let me = Apart { child, to, answers, late, first: true, _tied: tied };
        made.map_err(|e| e.to_string())?;
        RUNNING.store(me.id(), Relaxed);
        Ok(me)
    }
    /// The answer, or `Err` once the process is no use any more.
    fn ask(&mut self, head: &Value, parts: &[&[u8]]) -> Result<Result<Value, String>, String> {
        let gone = |why: &str| format!("The text reader {why}. The next read starts it again.");
        let to = self.to.as_mut().ok_or_else(|| gone("stopped"))?;
        if send(to, head, parts).is_err() { return Err(gone("crashed")) }
        match self.answers.recv_timeout(self.late + if std::mem::take(&mut self.first) { START } else { Duration::ZERO }) {
            Ok(mut v) => Ok(match v["error"].as_str() { Some(e) => Err(e.into()), None => Ok(v["ok"].take()) }),
            Err(RecvTimeoutError::Timeout) => Err(gone("got stuck")),
            Err(RecvTimeoutError::Disconnected) => Err(gone("crashed")),
        }
    }
    pub fn lines(&mut self, lines: &[Line]) -> Result<Result<Vec<String>, String>, String> {
        let head = json!({ "op": "lines", "of": lines.iter().map(|l| [l.w, l.h]).collect::<Vec<_>>() });
        let said = self.ask(&head, &lines.iter().map(|l| l.data.as_slice()).collect::<Vec<_>>())?;
        Ok(said.map(|v| v.as_array().into_iter().flatten().map(|t| t.as_str().unwrap_or_default().to_string()).collect()))
    }
    pub fn fault(&mut self, stuck: bool) -> Result<Result<Value, String>, String> { self.ask(&json!({ "op": "fault", "stuck": stuck }), &[]) }
    pub fn id(&self) -> u32 { self.child.id() }
}
impl Drop for Apart {
    fn drop(&mut self) {
        self.to = None;
        // Unless another has started since.
        let _ = RUNNING.compare_exchange(self.id(), 0, Relaxed, Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// First thing in a program's `main`: when it was started as the reader, this
/// is all it does, and it doesn't come back.
pub fn run_if_asked() {
    let args: Vec<OsString> = std::env::args_os().collect();
    let Some(i) = args.iter().position(|a| a == FLAG) else { return };
    #[cfg(windows)]
    tie::quiet();
    let readers = args.get(i + 2).and_then(|n| n.to_str()?.parse().ok()).unwrap_or(4);
    if let Some(model) = args.get(i + 1) { serve(&Ocr::with(PathBuf::from(model), readers)) }
    std::process::exit(0)
}
fn serve(ocr: &Ocr) {
    // The engines load while the first order comes in.
    std::thread::scope(|s| {
        let mut loading = Some(s.spawn(|| ocr.warm()));
        let (mut from, mut to) = (std::io::stdin().lock(), std::io::stdout().lock());
        while let Some((head, body)) = receive(&mut from) {
            if let Some(l) = loading.take() { let _ = l.join(); }
            let said = match look(ocr, &head, body) { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "error": e }) };
            if send(&mut to, &said, &[]).is_err() { break }
        }
        std::process::exit(0)
    })
}

/// One order. A screenshot's `w` and `h`; `refH`: the window's height; `cursor`,
/// `origin`: [x, y]; `area`: parts of the window; `stable`, `lastRead`: the
/// last frames' signs; `instant`: as in today's ScanOptions.
#[doc(hidden)]
pub fn look(ocr: &Ocr, o: &Value, body: Vec<u8>) -> Result<Value, String> {
    let n = |v: &Value| v.as_f64().map_or(0, round);
    let two = |v: &Value| (n(&v[0]), n(&v[1]));
    let op = o["op"].as_str().unwrap_or_default();
    if op == "lines" {
        let mut at = 0;
        let mut lines = vec![];
        for s in o["of"].as_array().into_iter().flatten() {
            let (w, h) = two(s);
            let size = w.max(0) as usize * h.max(0) as usize;
            lines.push(Line { w, h, data: body.get(at..at + size).ok_or("a line's pixels are missing")?.to_vec() });
            at += size;
        }
        return Ok(json!(ocr.lines(&lines)?));
    }
    if op == "fault" && std::env::var_os("WOKE_READER_FAULT").is_some() {
        while o["stuck"] == true { std::hint::spin_loop() }
        unsafe { std::ptr::null_mut::<u8>().write_volatile(1) }
    }
    let (w, h) = (n(&o["w"]), n(&o["h"]));
    if w <= 0 || h <= 0 || body.len() != w as usize * h as usize * 4 { return Err("the screenshot's size is wrong".into()) }
    let img = Image { w, h, data: body.into() };
    let ref_h = match n(&o["refH"]) { 0 => h, r => r };
    let look = Look { cursor: two(&o["cursor"]), instant: o["instant"] == true, origin: two(&o["origin"]), ref_h, whole: false, stable: o["stable"].as_str(), last_read: o["lastRead"].as_str() };
    let seen = |s: scan::Seen| json!({ "sig": s.sig, "lines": s.lines, "data": s.data });
    let long = |t: Vec<String>| t.into_iter().filter(|t| t.len() > 2).collect::<Vec<_>>();
    match op {
        "runeshape" => {
            let area = o["area"].as_array().filter(|a| a.len() == 4).map(|a| [0, 1, 2, 3].map(|i| a[i].as_f64().unwrap_or(0.)));
            scan::reading(ocr, |r| scan::runeshape(&img, &look, area, r)).map(seen)
        }
        "essence" => scan::reading(ocr, |r| scan::essence(&img, &look, r)).map(seen),
        "area-mods" => tooltip::area_mods(&img, ref_h).map(|l| ocr.lines(&l)).transpose().map(|l| json!(l)),
        "near" => scan::reading(ocr, |r| rumour::text_near(&img, look.cursor, ref_h, r)).map(|l| json!(l)),
        "labels" => {
            let found = tooltip::all(&img);
            let mut texts = ocr.lines(&found.iter().flat_map(|t| t.lines.iter().cloned()).collect::<Vec<_>>())?.into_iter();
            Ok(json!(found.iter().filter_map(|t| {
                let (lines, at) = (long(texts.by_ref().take(t.lines.len()).collect()), t.at);
                (!lines.is_empty()).then(|| json!({ "lines": lines, "at": at }))
            }).collect::<Vec<_>>()))
        }
        _ => Err(format!("the reader has no {op:?}")),
    }
}

/// Nothing of it may outlive the app.
#[cfg(not(windows))]
mod tie {
    /// Its input closes with the app; that's enough.
    pub struct Tie;
    impl Tie { pub fn to(_: &std::process::Child) -> Tie { Tie } }
}
/// Windows: also a job that ends its processes when its last handle closes,
/// which Windows does for an app that crashed. For a reader stuck in a read.
#[cfg(windows)]
mod tie {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    type H = *mut c_void;
    #[repr(C)]
    #[derive(Default)]
    struct Limits { times: [i64; 2], flags: u32, sets: [usize; 2], processes: u32, affinity: usize, classes: [u32; 2], io: [u64; 6], memory: [usize; 4] }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(security: H, name: *const u16) -> H;
        fn SetInformationJobObject(job: H, what: i32, info: *const Limits, size: u32) -> i32;
        fn AssignProcessToJobObject(job: H, process: H) -> i32;
        fn CloseHandle(h: H) -> i32;
        fn SetErrorMode(mode: u32) -> u32;
    }
    pub struct Tie(H);
    unsafe impl Send for Tie {}
    impl Tie {
        pub fn to(child: &std::process::Child) -> Tie {
            unsafe {
                let job = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
                if !job.is_null() {
                    // JobObjectExtendedLimitInformation, KILL_ON_JOB_CLOSE
                    SetInformationJobObject(job, 9, &Limits { flags: 0x2000, ..Default::default() }, size_of::<Limits>() as u32);
                    AssignProcessToJobObject(job, child.as_raw_handle().cast());
                }
                Tie(job)
            }
        }
    }
    impl Drop for Tie { fn drop(&mut self) { if !self.0.is_null() { unsafe { CloseHandle(self.0); } } } }
    /// No "has stopped working" window over the game.
    pub fn quiet() { unsafe { SetErrorMode(0x0001 | 0x0002); } }
}
