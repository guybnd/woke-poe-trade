//! What was found, in the form of spike/native/tools/test (`results.json`, `summary.md`),
//! written again after every check: a run that is cut off leaves what it had.
use crate::it::{Mode, mode, plan};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

pub type Got = Result<(), String>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Installer, Updates, Previous, Startup, Moving }
impl Part {
    const ALL: [Part; 5] = [Part::Installer, Part::Updates, Part::Previous, Part::Startup, Part::Moving];
    fn id(self) -> &'static str { match self { Part::Installer => "installer", Part::Updates => "updates", Part::Previous => "previous-version", Part::Startup => "start-with-windows", Part::Moving => "moving-over" } }
    fn row(self) -> &'static str { match self { Part::Installer => "Installer", Part::Updates => "Updates", Part::Previous => "Previous version", Part::Startup => "Start with Windows", Part::Moving => "Moving from today's app" } }
    pub fn named(id: &str) -> Option<Part> { Self::ALL.into_iter().find(|p| p.id() == id) }
}

/// `ok`: None is "not run". `game`: 0 for both.
struct Check { part: Part, game: u8, name: String, ok: Option<bool>, saw: String }
struct Shot { part: Part, game: u8, file: String, what: String }
struct Run { dir: PathBuf, build: String, started: String, clock: Instant, spent: [f32; 5], last: Instant, checks: Vec<Check>, shots: Vec<Shot>, ended: Option<String>, stopped: Option<String> }
static RUN: Mutex<Option<Run>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Run) -> T) -> T { f(RUN.lock().unwrap_or_else(|e| e.into_inner()).as_mut().expect("begun")) }

pub fn dir() -> PathBuf { with(|r| r.dir.clone()) }

/// The PC's own clock: "20261225-093000", and the same for reading.
fn now() -> (String, String) {
    // SAFETY: only reads.
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond), format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond))
}

pub fn begin(here: &Path) {
    let (name, started) = now();
    let dir = here.join("out").join("test").join(name);
    for d in ["logs", "pictures"] { if let Err(e) = std::fs::create_dir_all(dir.join(d)) { println!("REFUSED: {} can't be made: {e}\nNothing was installed or changed.", dir.display()); std::process::exit(2) } }
    let build = std::fs::read_to_string(here.join("build.txt")).unwrap_or_else(|_| "unknown".into()).trim().to_string();
    println!("{}\nBuild {build}\nResults go to {}\n", woke_install::win::system(), dir.display());
    *RUN.lock().unwrap() = Some(Run { dir, build, started, clock: Instant::now(), spent: [0.; 5], last: Instant::now(), checks: vec![], shots: vec![], ended: None, stopped: None });
    with(write);
}

pub fn say(line: &str) {
    use std::io::Write;
    println!("{line}");
    with(|r| { let _ = std::fs::File::options().create(true).append(true).open(r.dir.join("logs/run.log")).and_then(|mut f| writeln!(f, "{:>6.1} {line}", r.clock.elapsed().as_secs_f32())); })
}
pub fn stage(what: &str) { super::pc::wait_if_over(); say(&format!("\n== {what}")) }

fn add(part: Part, game: u8, name: &str, ok: Option<bool>, saw: &str) {
    super::pc::wait_if_over();
    let of = if game == 0 || name.contains("PoE") { String::new() } else { format!(" (PoE {game})") };
    say(&format!("{}  {name}{of}{}", match ok { Some(true) => "PASS", Some(false) => "FAIL", None => "NOT RUN" }, if saw.is_empty() || ok == Some(true) && name.starts_with("stand-in") { String::new() } else { format!("  [{saw}]") }));
    with(|r| {
        r.spent[part as usize] += r.last.elapsed().as_secs_f32();
        r.last = Instant::now();
        r.checks.push(Check { part, game, name: name.into(), ok, saw: saw.into() });
        write(r);
    })
}
pub fn check(part: Part, game: u8, name: &str, ok: bool, saw: &str) { add(part, game, name, Some(ok), saw) }
/// Never a pass: `why` it couldn't.
pub fn not_run(part: Part, game: u8, name: &str, why: &str) { add(part, game, name, None, why) }
/// For a person to look at: whether it looks right isn't judged here.
pub fn shot(part: Part, game: u8, file: &str, what: &str) {
    say(&format!("PICTURE  {what}: pictures/{file}"));
    with(|r| { r.shots.push(Shot { part, game, file: file.into(), what: what.into() }); write(r) })
}

/// The words of tools/test for one part and game, and why.
fn verdict(all: &[&Check], stopped: bool) -> (&'static str, String) {
    let bad: Vec<_> = all.iter().filter(|c| c.ok == Some(false)).collect();
    let open: Vec<_> = all.iter().filter(|c| c.ok.is_none()).collect();
    if !bad.is_empty() { return ("FAIL", bad.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join("; ")) }
    if all.iter().all(|c| c.ok.is_none()) { return ("NOT REACHED", "not run".into()) }
    if !open.is_empty() { return (if stopped { "NOT REACHED" } else { "UNPROVEN" }, format!("not run: {}", open.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join("; "))) }
    ("PASS", String::new())
}

fn write(r: &mut Run) {
    let (system, stopped) = (woke_install::win::system(), r.stopped.is_some() || r.ended.is_none());
    let missing: Vec<Check> = plan().filter(|(p, g, n)| !r.checks.iter().any(|c| c.part == *p && c.game == *g && c.name == *n)).map(|(p, g, n)| Check { part: *p, game: *g, name: n.to_string(), ok: None, saw: "it wasn't reached".into() }).collect();
    let all: Vec<&Check> = r.checks.iter().chain(&missing).collect();
    let (mut results, mut table) = (vec![], String::new());
    for p in Part::ALL {
        for game in [1u8, 2] {
            let of: Vec<&Check> = all.iter().filter(|c| c.part == p && (c.game == 0 || c.game == game)).copied().collect();
            let (word, why) = verdict(&of, stopped);
            let pictures: Vec<_> = r.shots.iter().filter(|s| s.part == p && (s.game == 0 || s.game == game)).map(|s| format!("pictures/{}", s.file)).collect();
            let (passed, seconds) = (of.iter().filter(|c| c.ok == Some(true)).count(), r.spent[p as usize].round());
            table += &format!("| {} | PoE {game} | {word} | {seconds} | {passed} of {} | {} |\n", p.row(), of.len(), why.replace('|', "/"));
            results.push(json!({ "id": p.id(), "game": game, "result": word, "why": why, "checks": of.iter().map(|c| json!({ "name": c.name, "ok": c.ok, "saw": c.saw })).collect::<Vec<Value>>(), "seconds": seconds, "pictures": pictures, "log": "logs/run.log" }));
        }
    }
    let whole = json!({ "build": r.build, "run": format!("{:?}", mode()), "windows": system, "started": r.started, "ended": r.ended, "stopped": r.stopped, "results": results });
    let _ = std::fs::write(r.dir.join("results.json"), serde_json::to_vec_pretty(&whole).unwrap_or_default());
    let mut text = format!("# Installer, updates, previous version, start with Windows and moving from today's app\n\n{}Build {}, started {}, {}.\n\n", match mode() { Mode::First => "The FIRST part (`--first`): what a release rests on. The rest is `--rest`, and isn't in these results.\n\n", Mode::Rest => "The REST (`--rest`): what `--first` left out.\n\n", _ => "" }, r.build, r.started, match (&r.ended, &r.stopped) { (_, Some(w)) => format!("STOPPED: {w}"), (None, None) => "NOT ENDED: it was cut off".into(), (Some(e), None) => format!("ended {e}, {} minutes", (r.clock.elapsed().as_secs_f32() / 6.).round() / 10.) });
    text += &format!("| Part | Game | Result | Seconds | Checks | Why |\n|---|---|---|---|---|---|\n{table}");
    let open: Vec<_> = all.iter().filter(|c| c.ok != Some(true)).collect();
    if !open.is_empty() { text += "\n## Not passed\n\n"; for c in open { text += &format!("- {}: {} ({}){}\n", if c.ok.is_none() { "not run" } else { "FAIL" }, c.name, c.part.row(), if c.saw.is_empty() { String::new() } else { format!(": {}", c.saw) }) } }
    if !r.shots.is_empty() { text += "\n## Pictures to look at (not judged here)\n\n"; for s in &r.shots { text += &format!("- pictures/{}: {}\n", s.file, s.what) } }
    text += "\n## In short\n\n";
    for l in short(&all, stopped) { text += &format!("- {l}\n") }
    text += &format!("- {system}\n");
    let _ = std::fs::write(r.dir.join("summary.md"), text);
}
fn short(all: &[&Check], stopped: bool) -> Vec<String> {
    Part::ALL.into_iter().map(|p| {
        let of: Vec<&Check> = all.iter().filter(|c| c.part == p).copied().collect();
        let (n, open) = (of.iter().filter(|c| c.ok == Some(true)).count(), of.iter().filter(|c| c.ok.is_none()).count());
        let bad = of.len() - n - open;
        let word = match verdict(&of, stopped).0 { "NOT REACHED" => "not run to its end", w => w };
        format!("{}: {word}, {n} of {} checks passed{}{}", p.row(), of.len(), if bad > 0 { format!(", {bad} failed") } else { String::new() }, if open > 0 { format!(", {open} not run") } else { String::new() })
    }).collect()
}

/// The last word, also on the screen. 0: every check passed.
pub fn end(stopped: Option<&str>) -> i32 {
    with(|r| {
        (r.ended, r.stopped) = (Some(now().1), stopped.map(String::from));
        write(r);
        println!("\n{}\n", std::fs::read_to_string(r.dir.join("summary.md")).unwrap_or_default());
        println!("All of it: {}", r.dir.join("summary.md").display());
        if stopped.is_some() || r.checks.iter().any(|c| c.ok == Some(false)) { 1 } else if r.checks.iter().any(|c| c.ok.is_none()) || plan().any(|(p, g, n)| !r.checks.iter().any(|c| c.part == *p && c.game == *g && c.name == *n)) { 3 } else { 0 }
    })
}
